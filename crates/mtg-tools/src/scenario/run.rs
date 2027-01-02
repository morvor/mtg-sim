//! Plays a [`Scenario`] with the engine and compares its checks.

use super::ask::{self, has_name, is_named, names, seat, Declared, Queued, Script, ScriptedPlayer};
use super::eval::{Seen, Val};
use super::{
    text, Act, Among, Attack, Check, Custom, Forbidden, Later, Name, Op, Placement, Queue, Refused,
    Say, Scenario, Seat, Step, Target, When, Where,
};
use crate::game_guard::Progress;
use mtg_engine::ability::{AbilityDef, AbilityKind};
use mtg_engine::card::{CardDb, CardDef, Layout};
use mtg_engine::decision::{Action, Agent, SpecialAction};
use mtg_engine::game::{AttackSide, Game, GameConfig, GameResult, Variant};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, FaceState, GameObject, ObjKind, Zone};
use mtg_engine::turn::Stage;
use mtg_engine::types::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// How a scenario went.
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    /// Checks that differ, and actions that couldn't be taken. None: it passed.
    pub failures: Vec<String>,
    /// Where the script and the game may have parted (see `ask.rs`).
    pub notes: Vec<String>,
    /// What the scenario said that the game made no use of though every check held, by kind.
    pub loose: Vec<(Loose, String)>,
    /// Every question with its answer, and every action.
    pub trace: Vec<String>,
    /// The game's log.
    pub log: Vec<String>,
}

/// How a scenario can say something a pass makes no use of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Loose {
    /// An answer nobody asked for.
    Answer,
    /// An attack or block the rules didn't allow.
    Declaration,
    /// A check of a name or text that is of nothing in the game: it would hold whatever
    /// happened.
    Nothing,
    /// A check before the game, or anything after its end.
    Outside,
}

impl std::fmt::Display for Loose {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Loose::Answer => "an answer nobody asked for",
            Loose::Declaration => "an illegal attack or block",
            Loose::Nothing => "a check of nothing",
            Loose::Outside => "something before the game or after its end",
        })
    }
}

/// Priority actions after which a scenario is stuck.
const MAX_STEPS: u32 = 20_000;

/// Plays `s`. `Err` if it can't be set up (a card the data doesn't have).
pub fn play(s: &Scenario, progress: Arc<Progress>) -> Result<Outcome, String> {
    let tries = has(s, |op| matches!(op, Op::Refused(_)));
    let script = Arc::new(Mutex::new(Script {
        tries,
        players: s.seats.iter().map(|_| Default::default()).collect(),
        names: s.seats.iter().map(|x| x.name.clone()).collect(),
        strict: s.strict,
        ..Default::default()
    }));
    let agents: Vec<Box<dyn Agent>> = s
        .seats
        .iter()
        .map(|_| {
            Box::new(ScriptedPlayer {
                script: script.clone(),
                progress: progress.clone(),
            }) as Box<dyn Agent>
        })
        .collect();
    let filler = find_card(&s.library.card)?.0;
    let decks = s
        .seats
        .iter()
        .map(|x| {
            if x.library.is_empty() {
                return Ok(vec![filler.clone(); s.library.count as usize]);
            }
            let mut deck = Vec::new();
            for c in &x.library {
                // (Cards of a deck that no scenario asks for by name: any will do.)
                let def = find_card(&c.card).map_or_else(|_| filler.clone(), |(d, _)| d);
                deck.extend(std::iter::repeat_n(def, c.count as usize));
            }
            Ok(deck)
        })
        .collect::<Result<_, String>>()?;
    let config = GameConfig {
        starting_life: s.seats.first().map_or(20, |x| x.life),
        starting_hand_size: 0,
        starting_player: Some(PlayerId(0)),
        skip_mulligans: true,
        max_turns: 1000,
        max_actions: 1_000_000,
        seed: 1,
        variant: match s.table.commander {
            true => Variant::Commander,
            false => Variant::Standard,
        },
        range_of_influence: s.table.range,
        attack_multiple_players: s.table.attack == Attack::Any,
        planechase: has(s, |op| matches!(op, Op::Place(p) if p.zone == Where::Plane)),
        attack_side: (s.table.attack == Attack::Left && s.seats.len() > 2)
            .then_some(AttackSide::Left),
        ..GameConfig::default()
    };
    let mut g = Game::new(config, decks, agents);
    for (p, seat) in g.players.iter_mut().zip(&s.seats) {
        p.name = seat.name.clone();
    }
    g.logging = true;
    for (i, x) in s.seats.iter().enumerate() {
        g.players[i].life = x.life;
    }
    let mut r = Runner {
        g,
        script,
        failures: vec![],
        loose: vec![],
        checked: false,
        kept: BTreeMap::new(),
        seen: Seen::default(),
        custom: vec![],
        started: false,
        chapters: vec![],
        refusals: vec![],
        doing: String::new(),
        with: vec![],
        on_stack_before: Default::default(),
        tries,
        turns: has(s, rolls_back).then(Default::default),
    };
    let mut i = 0;
    while i < s.ops.len() {
        // Everything up to the next `Run` is queued before it, whatever its order.
        let plays = |k: &usize| {
            let op = &s.ops[*k];
            let at_end = matches!(
                op,
                Op::Check(_) | Op::Code(_) | Op::Refused(_) | Op::Rollback { .. }
            );
            at_end || matches!(op, Op::Run { .. })
        };
        let run = (i..s.ops.len()).find(plays);
        let end = run.unwrap_or(s.ops.len());
        r.queue(&s.ops[i..end]);
        if !r.started && matches!(s.ops.get(end), Some(Op::Run { .. })) {
            r.set_up(s, &s.ops[..end])?;
        }
        match s.ops.get(end) {
            Some(Op::Run { turn, step }) => {
                r.refusals.clear();
                r.script().turned_away.clear();
                r.run_until(*turn, *step);
                let (left, unused) = r.left();
                r.failures.extend(left);
                r.loose.extend(unused);
            }
            Some(Op::Check(c)) if r.started => {
                if let Err(e) = r.check(c) {
                    r.failures.push(e);
                }
            }
            Some(Op::Code(c)) if r.started => {
                if let Err(e) = r.code(std::slice::from_ref(c)) {
                    r.failures.push(e);
                }
            }
            Some(Op::Refused(x)) if r.started => r.expect_refused(x),
            Some(Op::Rollback { turns }) if r.started => r.back(*turns),
            Some(c) => r.loose.push((Loose::Outside, format!("{c:?}"))),
            None => {
                let (left, unused) = r.left();
                let after = left.into_iter().chain(unused.into_iter().map(|(_, x)| x));
                r.loose.extend(after.map(|x| (Loose::Outside, x)));
            }
        }
        i = end + 1;
    }
    let mut sc = r.script.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = std::mem::take(&mut sc.failures);
    failures.append(&mut r.failures);
    // A scenario without a check still says what is done and what is asked for, so it
    // passes only if that was all.
    if !r.checked && failures.is_empty() {
        let asked = sc
            .notes
            .iter()
            .filter(|n| s.strict && n.contains("not answered"));
        // (How to pay and in which order are questions only the engine asks.)
        let asked = asked.filter(|n| !n.contains("How will you pay") && !n.contains(" order "));
        let open = r.loose.iter().map(|(k, x)| format!("{k}: {x}"));
        let open = open.chain(asked.cloned()).next();
        failures.extend(open.map(|x| format!("nothing is checked, and {x}")));
    }
    Ok(Outcome {
        failures,
        notes: std::mem::take(&mut sc.notes),
        loose: r.loose,
        trace: std::mem::take(&mut sc.trace),
        log: r
            .g
            .log
            .iter()
            .map(|l| format!("T{} {}", l.turn, l.text))
            .collect(),
    })
}

fn has(s: &Scenario, is: impl Fn(&Op) -> bool) -> bool {
    s.ops.iter().any(is)
}

/// How much mana of each type is in a player's mana pool.
pub(super) fn pool(g: &Game, p: Seat) -> [u32; 6] {
    let mana = &g.player(PlayerId(p)).mana_pool.mana;
    ManaType::ALL.map(|t| mana.iter().filter(|m| m.ty == t).count() as u32)
}

/// Whether the game goes back in time in the operation.
fn rolls_back(op: &Op) -> bool {
    let act = matches!(op, Op::Do { act, .. } if matches!(act, Act::Rollback { .. }));
    act || matches!(op, Op::Rollback { .. })
}

/// A card by name, and the face the name is of; an error if we don't have the card or don't
/// support all of its text, so that a game without some of it says nothing.
pub fn find_card(name: &str) -> Result<(Arc<CardDef>, usize), String> {
    let db = CardDb::global();
    let def = db.get(name).ok_or_else(|| format!("no card {name:?}"))?;
    if !def.is_fully_supported() {
        return Err(format!("unsupported card {name:?}"));
    }
    let face = def
        .faces
        .iter()
        .position(|f| f.chars.name.eq_ignore_ascii_case(name))
        .unwrap_or(0);
    Ok((def, face))
}

pub struct Runner {
    pub(super) g: Game,
    script: Arc<Mutex<Script>>,
    failures: Vec<String>,
    /// What a pass leaves open (see [`Outcome::loose`]).
    pub(super) loose: Vec<(Loose, String)>,
    /// Whether a check said something.
    pub(super) checked: bool,
    /// What the scenario's code keeps, by name (`eval.rs`), and what it looked at since the
    /// last check of it.
    pub(super) kept: BTreeMap<String, Val>,
    pub(super) seen: Seen,
    /// The cards made up for the scenario.
    custom: Vec<(Custom, Arc<CardDef>)>,
    started: bool,
    /// The chapter abilities of the Sagas placed on the battlefield.
    chapters: Vec<mtg_engine::game::PendingTrigger>,
    /// What the game refused in this `Run`.
    refusals: Vec<Refusal>,
    /// The action a player is taking, as scenarios say it.
    doing: String,
    /// What the scenario says with that action (see [`Queued::with`]), as [`Runner::left`]
    /// records it if nobody asks.
    with: Vec<String>,
    /// The spells and abilities on the stack whose targets were looked at
    /// ([`Runner::passed_over`]).
    on_stack_before: std::collections::BTreeSet<ObjectId>,
    /// The scenario tries what the rules don't allow: what it does with a target it can't
    /// have isn't done.
    tries: bool,
    /// The game as each turn began, if the scenario goes back to one.
    turns: Option<std::collections::BTreeMap<u32, Game>>,
}

/// Something the game refused a player, with what was recorded about it.
struct Refusal {
    seat: Seat,
    what: Forbidden,
    /// As in [`Runner::failures`], the scenario's failures or [`Runner::loose`].
    record: String,
    /// Whether it was there to be refused: the card or ability where the player could have
    /// used it if the rules let them, or the thing they chose as they had to choose one. If
    /// not, the game refused nothing: the scenario asked for what didn't come up in it.
    there: bool,
    /// The records of the answers that went with it, which nobody asks for.
    with: Vec<String>,
}

/// Whether the card has that name, or a face of it has.
fn is_face(c: &CardDef, name: &str) -> bool {
    let mut faces = c.faces.iter().map(|f| &f.chars.name);
    c.name.eq_ignore_ascii_case(name) || faces.any(|n| n.eq_ignore_ascii_case(name))
}

/// The record of an answer nobody asked for.
fn never_asked(seat: usize, queue: Queue, x: &Say) -> String {
    let kind = match queue {
        Queue::Target => "target ",
        Queue::Mode => "mode ",
        Queue::Choice => "",
    };
    format!("P{seat} was never asked for {kind}{x:?}")
}

pub(super) type Checked = Result<(), String>;

pub(super) fn same<T: PartialEq + std::fmt::Debug>(what: String, want: T, got: T) -> Checked {
    if want == got {
        Ok(())
    } else {
        Err(format!("{what}: expected {want:?}, got {got:?}"))
    }
}

impl Runner {
    pub(super) fn script(&self) -> std::sync::MutexGuard<'_, Script> {
        self.script.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn queue(&mut self, ops: &[Op]) {
        for op in ops {
            match op {
                Op::Do {
                    seat,
                    turn,
                    step,
                    act,
                } => {
                    self.script().players[*seat as usize].acts.push(Queued {
                        turn: *turn,
                        step: *step,
                        act: act.clone(),
                        with: vec![],
                    });
                }
                Op::Answer {
                    say: Say::Coin(b), ..
                } => self.g.dice.loaded_coins.push_back(*b),
                Op::Answer {
                    seat,
                    say: Say::Die(n),
                    ..
                } => {
                    let dice = &mut self.g.dice;
                    let of = dice.loaded_for.entry(PlayerId(*seat));
                    of.or_default().push_back(*n);
                }
                Op::Answer { seat, queue, say } => {
                    let mut s = self.script();
                    let p = &mut s.players[*seat as usize];
                    let deed =
                        |q: &&mut Queued| !matches!(q.act, Act::WaitStack { .. } | Act::Check(_));
                    if let Some(q) = p.acts.iter_mut().rev().find(deed) {
                        q.with.push((*queue, say.clone()));
                    }
                    match queue {
                        Queue::Target => p.targets.push(say.clone()),
                        Queue::Mode => p.modes.push(say.clone()),
                        Queue::Choice => p.choices.push(say.clone()),
                    }
                }
                Op::ByHand { seat } if self.started => {
                    self.script().players[*seat as usize].by_hand = Some(pool(&self.g, *seat));
                }
                Op::Place(_)
                | Op::Define(_)
                | Op::ClearLibrary { .. }
                | Op::Life { .. }
                | Op::Day { .. }
                    if self.started =>
                {
                    self.fail(format!("can't change the starting position: {op:?}"));
                }
                _ => {}
            }
        }
    }

    /// Builds the starting position and begins the first turn.
    fn set_up(&mut self, s: &Scenario, ops: &[Op]) -> Result<(), String> {
        self.started = true;
        for op in ops {
            if let Op::Define(c) = op {
                self.define(c)?;
            }
        }
        for op in ops {
            if let Op::ClearLibrary { seat } = op {
                for id in std::mem::take(&mut self.g.players[*seat as usize].library) {
                    self.g.objects[id.0 as usize].zone = Zone::Nowhere;
                }
            }
        }
        self.g.turn.starting_player = PlayerId(0);
        self.g.turn.active = PlayerId(0);
        for op in ops {
            if let Op::Day { is } = op {
                self.g.set_day(*is);
            }
        }
        // One player's cards after the other's; each player's battlefield last, so that
        // what enters sees the other zones.
        for i in 0..s.seats.len() {
            for on_battlefield in [false, true] {
                for op in ops {
                    match op {
                        Op::Place(p)
                            if p.seat as usize == i
                                && (p.zone == Where::Battlefield) == on_battlefield =>
                        {
                            self.place(p)?
                        }
                        _ => {}
                    }
                }
            }
        }
        for op in ops {
            if let Op::Life { seat, life } = op {
                self.g.players[*seat as usize].life = *life;
            }
            if let Op::ByHand { seat } = op {
                self.script().players[*seat as usize].by_hand = Some(Default::default());
            }
        }
        // None of this happened in the game, but for the first chapter of a Saga placed there:
        // it has the lore counter it entered with.
        let chapters = std::mem::take(&mut self.chapters);
        self.g.pending_triggers.clear();
        self.g.events.clear();
        self.g.turn_events.clear();
        self.g.history = Default::default();
        if s.shuffle {
            for i in 0..s.seats.len() {
                self.g.shuffle_library(PlayerId(i as u8));
            }
            self.g.events.clear();
            self.g.pending_triggers.clear();
        }
        self.g.recompute();
        self.g.pending_triggers.extend(chapters);
        self.g.turn.number = 0;
        // What's in the libraries is the decks the players start with (CR 103.2a), and their
        // commanders are part of them (CR 702.139b).
        for i in 0..s.seats.len() {
            let p = PlayerId(i as u8);
            let mut deck = self.g.players[i].library.clone();
            deck.extend(self.g.objects.iter().filter_map(|o| {
                let mine = o.is_commander && o.owner == p && o.zone == Zone::Command;
                mine.then_some(o.id)
            }));
            self.g.start.starting_decks.insert(p, deck);
        }
        // Companions (CR 103.2b), and "choose a color before the game begins" (CR 607.2p).
        mtg_engine::start::reveal_companions(&mut self.g);
        mtg_engine::opening_hand::pregame_choices(&mut self.g);
        // The cards in the players' hands are their opening hands (CR 103.6).
        mtg_engine::opening_hand::opening_hand_actions(&mut self.g);
        self.g.begin_turn(PlayerId(0), false);
        Ok(())
    }

    /// A card made up, its text read like any card's.
    fn define(&mut self, c: &Custom) -> Result<(), String> {
        let card = serde_json::json!({
            "id": "",
            "name": c.name,
            "layout": "normal",
            "type_line": c.types,
            "mana_cost": c.cost,
            "oracle_text": c.text,
            "power": c.size.map(|(p, _)| p.to_string()),
            "toughness": c.size.map(|(_, t)| t.to_string()),
        });
        let card = serde_json::from_value(card).map_err(|e| e.to_string())?;
        let def = CardDef::from_scryfall(&card);
        if !def.is_fully_supported() {
            return Err(format!("unsupported text {:?}", c.text));
        }
        if self.custom.iter().any(|(x, _)| x.name == c.name && x != c) {
            return Err(format!("two cards made up as {:?}", c.name));
        }
        self.custom.push((c.clone(), Arc::new(def)));
        Ok(())
    }

    fn place(&mut self, p: &Placement) -> Result<(), String> {
        let made_up = self.custom.iter().find(|(c, _)| c.name == p.card);
        let (def, face) = match made_up {
            Some((_, d)) => (d.clone(), 0),
            None => find_card(&p.card)?,
        };
        let owner = seat(p.seat);
        let back = face > 0
            && matches!(
                def.layout,
                Layout::Transform | Layout::ModalDfc | Layout::Meld
            );
        let zone = match p.zone {
            Where::Battlefield => Zone::Battlefield,
            Where::Hand => Zone::Hand(owner),
            Where::Graveyard => Zone::Graveyard(owner),
            Where::Library => Zone::Library(owner),
            Where::Exile => Zone::Exile,
            Where::Command | Where::Plane => Zone::Command,
            Where::Sideboard => {
                let ids = self.g.add_to_sideboard(owner, vec![def]);
                if let (Some(l), Some(id)) = (&p.label, ids.first()) {
                    self.script().labels.insert(l.clone(), *id);
                }
                return Ok(());
            }
        };
        let id = if zone == Zone::Battlefield {
            let id = self.g.create_card_object(def, owner, Zone::Nowhere);
            let entered = self.g.move_object_ev(mtg_engine::replacement::MoveEv {
                obj: id,
                to: Zone::Battlefield,
                pos: mtg_engine::ability::LibraryPosition::Top,
                cause: mtg_engine::events::MoveCause::Effect,
                by: Some(owner),
                etb: mtg_engine::replacement::EtbInfo {
                    controller: Some(owner),
                    tapped: p.tapped,
                    face: back.then_some(FaceState::Back),
                    ..Default::default()
                },
                source: None,
            });
            let Some(id) = entered.map(|i| self.g.current(i)) else {
                return Err(format!("{} can't be put onto the battlefield", p.card));
            };
            self.g.objects[id.0 as usize].summoning_sick = false;
            if std::mem::take(&mut self.script().untap) {
                self.g.objects[id.0 as usize].tapped = p.tapped;
            }
            if self.g.obj(id).chars.has_subtype("Saga") {
                self.g.flush_events();
                let all = std::mem::take(&mut self.g.pending_triggers);
                self.chapters
                    .extend(all.into_iter().filter(|t| t.source == id));
            }
            self.g.events.clear();
            self.g.pending_triggers.clear();
            self.g.recompute();
            id
        } else {
            let name = def.name.clone();
            let id = mtg_engine::testing::place_card(&mut self.g, owner, def, zone);
            if p.zone == Where::Plane {
                self.g.dirty = true;
            } else if zone == Zone::Command {
                self.g.objects[id.0 as usize].is_commander = true;
                self.g.players[owner.idx()].commander_names.push(name);
                self.g.dirty = true;
            }
            id
        };
        if let Some(l) = &p.label {
            self.script().labels.insert(l.clone(), id);
        }
        Ok(())
    }

    /// The game refused what the scenario says is against the rules: that isn't a failure
    /// then, and if it refused nothing like it, that is one.
    fn expect_refused(&mut self, x: &Refused) {
        self.checked = true;
        let misfits = std::mem::take(&mut self.script().misfits);
        // (Before the answers no question took: it's the plainer refusal.)
        let misfits = misfits.into_iter().map(|(p, name, record)| Refusal {
            seat: p.0,
            what: Forbidden::Choice(Some(name)),
            record,
            there: true,
            with: vec![],
        });
        self.refusals.splice(0..0, misfits);
        let fits = |r: &Refusal| {
            let of = x.seat.is_none_or(|s| s == r.seat);
            let name = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
            of && match (&x.what, &r.what) {
                (Forbidden::Anything, _) => true,
                (Forbidden::Deed, Forbidden::Choice(_)) => false,
                (Forbidden::Deed, _) => true,
                (Forbidden::Act(a), Forbidden::Act(b)) => {
                    b.to_lowercase().starts_with(&a.to_lowercase())
                }
                (Forbidden::Attack(a), Forbidden::Attack(b))
                | (Forbidden::Block(a), Forbidden::Block(b)) => name(a, b),
                (Forbidden::Choice(None), Forbidden::Choice(_)) => true,
                (Forbidden::Choice(Some(a)), Forbidden::Choice(Some(b))) => name(a, b),
                _ => false,
            }
        };
        let Some(i) = self.refusals.iter().position(|r| r.there && fits(r)) else {
            let records = |there: bool| {
                let of = self.refusals.iter().filter(|r| r.there == there);
                of.map(|r| r.record.as_str()).collect::<Vec<_>>()
            };
            let (seen, not) = (records(true), records(false));
            let mut why = format!("the game didn't refuse {x:?} (it refused {seen:?})");
            if !not.is_empty() {
                why += &format!("; what never came up isn't refused: {not:?}");
            }
            self.failures.push(why);
            return;
        };
        let r = self.refusals.remove(i);
        let trace = format!("refused, as expected: {}", r.record);
        self.script().trace.push(trace);
        self.failures.retain(|f| *f != r.record);
        self.script().failures.retain(|f| *f != r.record);
        for record in [&r.record].into_iter().chain(&r.with) {
            let i = self.loose.iter().position(|(_, what)| what == record);
            i.map(|i| self.loose.remove(i));
        }
    }

    /// Back to the beginning of this turn, or of the one that many turns before it: the
    /// players agree to play on from there. The dice and coins to come stay as they are.
    fn back(&mut self, turns: u32) {
        let to = self.g.turn.number.saturating_sub(turns);
        let Some(then) = self.turns.as_ref().and_then(|t| t.get(&to)).cloned() else {
            self.fail(format!("can't go back to turn {to}"));
            return;
        };
        let now = std::mem::replace(&mut self.g, then);
        self.g.dice.loaded_coins = now.dice.loaded_coins;
        self.g.dice.loaded_for = now.dice.loaded_for;
        self.script()
            .trace
            .push(format!("back to the beginning of turn {to}"));
    }

    /// Keeps the game as a turn begins, if the scenario goes back to one.
    fn keep_turn(&mut self) {
        let n = self.g.turn.number;
        if let Some(t) = &mut self.turns {
            t.entry(n).or_insert_with(|| self.g.clone());
        }
    }

    /// Plays until `step` of turn `turn` has ended (`Untap`: until the turn would begin).
    fn run_until(&mut self, turn: u32, step: Step) {
        let mut turn = turn;
        let mut before = None;
        for _ in 0..MAX_STEPS {
            if self.g.result.is_some() {
                return;
            }
            self.keep_turn();
            let t = &self.g.turn;
            let past = t.number > turn || (t.number == turn && t.step > step);
            if step == Step::Untap {
                // The turn before has ended: its cleanup step is done.
                if t.number >= turn
                    || (t.number + 1 == turn && t.step == Step::Cleanup && t.stage == Stage::End)
                {
                    // The turn number changes with the turn.
                    if t.number + 1 == turn {
                        self.g.advance();
                    }
                    return;
                }
            } else if past {
                // A turn that an effect ended before that step: it's the next turn's.
                let ended = t.number == turn && t.step == Step::Cleanup;
                if !(ended && before.is_some_and(|s| s < step)) {
                    return;
                }
                turn += 1;
            } else if t.number == turn && t.step == step && t.stage == Stage::End {
                if step != Step::Cleanup {
                    self.g.advance();
                }
                return;
            }
            before = Some(self.g.turn.step);
            if self.g.turn.stage == Stage::Priority {
                self.declared();
                self.g.settle();
                if self.g.result.is_some() {
                    return;
                }
                // (A player who has just left the game has none: the next one gets it.)
                let left = |p: &PlayerId| !self.g.player(*p).in_game();
                if let Some(p) = self.g.turn.priority.filter(|p| !left(p)) {
                    self.priority(p);
                    continue;
                }
            }
            self.g.advance();
        }
        self.failures.push("the game is stuck".into());
    }

    /// Whether the game took the attackers or blockers a player just declared: it declares
    /// others where a declaration is illegal (CR 508.1, 509.1).
    fn declared(&mut self) {
        self.refused();
        let Some(d) = self.script().declared.take() else {
            return;
        };
        let g = &self.g;
        let c = g.combat.as_ref();
        let name = |o: ObjectId| g.obj(o).chars.name.to_string();
        let wrong: Vec<(PlayerId, String, Forbidden)> = match &d {
            Declared::Attackers(p, v) => v
                .iter()
                .filter(|x| !c.is_some_and(|c| c.declared_attackers.contains(x)))
                .map(|(o, _)| {
                    let n = name(*o);
                    (
                        *p,
                        format!("{p} can't attack with {n}"),
                        Forbidden::Attack(n),
                    )
                })
                .collect(),
            Declared::Blockers(p, v) => v
                .iter()
                .filter(|x| !c.is_some_and(|c| c.block_history.contains(x)))
                .map(|(b, a)| {
                    let n = name(*a);
                    let what = format!("{p} can't block {n} with {}", name(*b));
                    (*p, what, Forbidden::Block(n))
                })
                .collect(),
        };
        // (A scenario may well try what the rules don't allow; the checks say what comes of it.
        // A declaration is refused as a whole.)
        let at = self.at();
        let all: Vec<String> = wrong.iter().map(|(_, w, _)| format!("{at} {w}")).collect();
        for ((p, _, what), record) in wrong.into_iter().zip(all.clone()) {
            self.refusals.push(Refusal {
                seat: p.0,
                what,
                record: record.clone(),
                there: true,
                with: all.clone(),
            });
            self.loose.push((Loose::Declaration, record));
        }
    }

    /// What is still to be declared this turn of creatures that are there: attacks and blocks
    /// the game had no place for (it doesn't ask a player who can declare none).
    fn refused(&mut self) {
        let step = self.g.turn.step;
        if !matches!(step, Step::DeclareAttackers | Step::DeclareBlockers) {
            return;
        }
        let turn = self.g.turn.number;
        for i in 0..self.g.players.len() {
            let p = PlayerId(i as u8);
            let acts: Vec<Act> = {
                let s = self.script();
                let now = s.players[i].acts.iter().filter(|q| q.turn == turn);
                now.map(|q| q.act.clone()).collect()
            };
            for act in acts {
                let there = |n: &Name| self.one(Some(p.0), n).is_ok();
                let tried = match &act {
                    Act::Attack { attacker, .. } => {
                        step == Step::DeclareAttackers && self.g.turn.active == p && there(attacker)
                    }
                    Act::Block { blocker, attacker } => {
                        step == Step::DeclareBlockers && there(blocker) && {
                            // (Whichever of them "name:N" is.)
                            let of = attacker.rsplit_once(':');
                            let base = of.filter(|(_, i)| i.parse::<usize>().is_ok());
                            let base = base.map_or(attacker.clone(), |(b, _)| b.to_string());
                            self.permanents(None, Some(&base))
                                .iter()
                                .any(|a| self.g.is_attacking(*a))
                        }
                    }
                    _ => false,
                };
                let mut s = self.script();
                let what = describe(&act);
                let known =
                    |r: &(PlayerId, u32, Act)| r.0 == p && r.1 == turn && describe(&r.2) == what;
                if tried && !s.refused.iter().any(known) {
                    s.refused.push((p, turn, act));
                }
            }
        }
    }

    pub fn at(&self) -> String {
        format!("T{} {:?}", self.g.turn.number, self.g.turn.step)
    }

    fn fail(&mut self, what: String) {
        let at = self.at();
        self.failures.push(format!("{at} {what}"));
    }

    /// The game doesn't allow `p` the action they're taking (`there`: see [`Refusal`]).
    fn refuse(&mut self, p: PlayerId, what: String, there: bool) {
        self.fail(what);
        self.refusals.push(Refusal {
            seat: p.0,
            what: Forbidden::Act(self.doing.clone()),
            record: self.failures.last().cloned().unwrap_or_default(),
            there,
            with: self.with.clone(),
        });
    }

    /// A target that had nothing to choose from isn't asked for ("up to one", of a trigger):
    /// what its player would have chosen next, if that's there, can't be the target.
    fn passed_over(&mut self) {
        for id in self.g.stack.clone() {
            if !self.on_stack_before.insert(id) {
                continue;
            }
            let (body, o) = (self.g.stack_body(id), self.g.obj(id));
            let p = o.controller;
            let chosen = o.stack.iter().flat_map(|s| &s.chosen);
            let mut s = self.script.lock().unwrap_or_else(|e| e.into_inner());
            let passed = chosen.into_iter().any(|m| {
                let specs = match (m.mode, &body.modal) {
                    (Some(i), Some(modal)) => modal.modes.get(i).map(|x| &x.targets),
                    _ => Some(&body.targets),
                };
                specs.into_iter().flatten().enumerate().any(|(i, spec)| {
                    let asked =
                        |(of, t): &(ObjectId, String)| *of == id && t.starts_with(&spec.text);
                    m.targets.get(i).is_none_or(Vec::is_empty) && !s.targets_asked.iter().any(asked)
                })
            });
            let next = s.players[p.idx()].targets.first().cloned();
            if let Some(next) = next.filter(|_| passed) {
                if names(&next).is_some_and(|n| s.are_there(&self.g, &n, false)) {
                    s.turned_away.push((p, next));
                }
            }
        }
    }

    /// Whether there is what `p` tries to do, whether or not the rules let them: a card where one
    /// can be cast or played from (not one in play, or in a library unless they see it there), or
    /// an ability (of `source`) of a permanent of theirs, or of a card of theirs elsewhere if it
    /// works there.
    fn there_to_do(&self, p: PlayerId, source: Option<&str>) -> bool {
        let g = &self.g;
        if self.doing.starts_with("Cast ") || self.doing.starts_with("Play ") {
            let there = |o: &GameObject| match o.zone {
                Zone::Hand(_) | Zone::Graveyard(_) | Zone::Exile | Zone::Command => true,
                Zone::Library(_) => mtg_engine::zones::can_see_in_library(g, p, o.id),
                _ => false,
            };
            return self.names_a_deed(&self.doing, |o| there(o) && g.is_live(o.id));
        }
        let of = |o: &GameObject| g.is_live(o.id) && source.is_none_or(|n| self.named(o.id, n));
        let any = |o: &GameObject| self.printed(o.id).contains("player may activate");
        let in_play = |o: &GameObject| o.zone == Zone::Battlefield;
        self.names_a_deed(&self.doing, |o| {
            in_play(o) && (o.controller == p || any(o)) && of(o)
        }) || g.objects.iter().any(|o| {
            let works = |a: &mtg_engine::ability::Ability| match &a.kind {
                AbilityKind::Activated(x) => {
                    g.ability_functions(o, x.zone, false)
                        && text::ability_fit(&self.doing, a, &o.chars.name) > 0
                }
                _ => false,
            };
            !in_play(o) && o.owner == p && of(o) && o.chars.abilities.iter().any(works)
        })
    }

    /// `p` has priority: what they do in this step next.
    fn priority(&mut self, p: PlayerId) {
        if self.tries {
            self.passed_over();
        }
        let (turn, step) = (self.g.turn.number, self.g.turn.step);
        let mut i = 0;
        loop {
            let q = match self.script().players[p.idx()].acts.get(i) {
                None => break,
                Some(q) => q.clone(),
            };
            if q.turn != turn || q.step != step {
                i += 1;
                continue;
            }
            let with = q.with.iter();
            self.with = with.map(|(k, x)| never_asked(p.idx(), *k, x)).collect();
            match &q.act {
                Act::WaitStack { one } => {
                    let empty = self.g.stack.is_empty();
                    if empty || *one {
                        self.script().players[p.idx()].acts.remove(i);
                    }
                    if empty {
                        continue;
                    }
                    self.g.take_action(p, Action::Pass);
                    return;
                }
                Act::Check(c) => {
                    self.script().players[p.idx()].acts.remove(i);
                    if let Err(e) = self.check(c) {
                        self.fail(e);
                    }
                    continue;
                }
                Act::Code(c) => {
                    self.script().players[p.idx()].acts.remove(i);
                    if let Err(e) = self.code(c) {
                        self.fail(e);
                    }
                    continue;
                }
                Act::AddCounters { name, kind, n } => {
                    // (Without the permanent it waits: it may be there later in the step.)
                    let Some(id) = self.permanents(None, Some(name)).first().copied() else {
                        i += 1;
                        continue;
                    };
                    self.script().players[p.idx()].acts.remove(i);
                    self.g.add_counters(Entity::Object(id), kind, *n, None);
                    self.g.flush_events();
                    self.g.settle();
                    if self.g.result.is_some() {
                        return;
                    }
                    continue;
                }
                Act::Concede => {
                    self.script().players[p.idx()].acts.remove(i);
                    self.g.take_action(p, Action::Concede);
                    return;
                }
                Act::Rollback { turns, then } => {
                    self.script().players[p.idx()].acts.remove(i);
                    self.back(*turns);
                    for Later {
                        seat,
                        turn,
                        step,
                        act,
                    } in then.iter().rev()
                    {
                        let q = Queued {
                            turn: *turn,
                            step: *step,
                            act: act.clone(),
                            with: vec![],
                        };
                        self.script().players[*seat as usize].acts.insert(0, q);
                    }
                    return;
                }
                Act::Attack { .. } | Act::NoAttack | Act::Block { .. } | Act::NoBlock => {
                    i += 1;
                    continue;
                }
                Act::PlayLand { card } => {
                    self.script().players[p.idx()].acts.remove(i);
                    let acts = self.g.legal_actions(p);
                    let a = self.land(p, card, &acts);
                    self.script().players[p.idx()].doing = Some(card.clone());
                    self.doing = format!("Play {card}");
                    self.take(p, a, format!("play {card}"), vec![], None);
                    self.script().players[p.idx()].doing = None;
                    return;
                }
                Act::Cast {
                    card,
                    how,
                    targets,
                    when,
                } => {
                    if !self.when(p, when) {
                        break;
                    }
                    self.script().players[p.idx()].acts.remove(i);
                    let acts = self.g.legal_actions(p);
                    let a = self.cast(p, card, how.as_deref(), &acts, false);
                    self.script().players[p.idx()].casting = Some(card.clone());
                    self.doing = match how {
                        Some(h) => format!("Cast {card} with {h}"),
                        None => format!("Cast {card}"),
                    };
                    let how = how
                        .as_deref()
                        .map(|h| format!(" ({h})"))
                        .unwrap_or_default();
                    self.take(p, a, format!("cast {card}{how}"), targets.clone(), None);
                    return;
                }
                Act::Activate {
                    source,
                    ability,
                    mana,
                    targets,
                    when,
                } => {
                    if !self.when(p, when) {
                        break;
                    }
                    let a = self.ability(p, source.as_deref(), ability, *mana);
                    if a.is_none() && *mana {
                        // It waits for its source; if that never comes, it was never done.
                        i += 1;
                        continue;
                    }
                    self.script().players[p.idx()].acts.remove(i);
                    self.script().players[p.idx()].doing = Some(ability.clone());
                    self.doing = ability.clone();
                    let what = match source {
                        Some(s) => format!("activate {s}: {ability}"),
                        None => format!("activate {ability}"),
                    };
                    self.take(p, a, what, targets.clone(), source.as_deref());
                    self.script().players[p.idx()].doing = None;
                    return;
                }
            }
        }
        self.g.take_action(p, Action::Pass);
    }

    /// Takes an action (of `source`, if it's said) with its targets, or records that it can't be
    /// taken.
    fn take(
        &mut self,
        p: PlayerId,
        a: Option<Action>,
        what: String,
        targets: Vec<Target>,
        source: Option<&str>,
    ) {
        let Some(a) = a else {
            let at = self.at();
            let there = self.there_to_do(p, source);
            self.refuse(p, format!("{p} can't {what}"), there);
            let mut could: Vec<String> = self
                .g
                .activatable_abilities(p)
                .iter()
                .map(|(s, a)| format!("{}: {}", self.g.obj(*s).chars.name, text::ability(a)))
                .collect();
            let acts = self.g.legal_actions(p);
            could.extend(
                acts.iter()
                    .filter(|a| !matches!(a, Action::Activate { .. }))
                    .map(|a| match a {
                        Action::Cast { card, method } => format!(
                            "{:?} {method:?} {:?}",
                            self.g.obj(*card).chars.name,
                            self.cast_names(p, *card, method)
                        ),
                        a => format!("{a:?}"),
                    }),
            );
            could.dedup();
            self.script()
                .notes
                .push(format!("{at} {p} could: {could:?}"));
            return;
        };
        let at_player = targets.iter().any(|t| matches!(t, Target::Player(_)));
        {
            let mut s = self.script();
            s.trace.push(format!("{} {p}: {what}", self.at()));
            s.protected.clear();
            let q = &mut s.players[p.idx()];
            let mut modes = Vec::new();
            for t in targets {
                match t {
                    Target::Mode(m) => modes.push(Say::Number(m as i64)),
                    t => q.given.push(t),
                }
            }
            // "Mode 2: this target" also picks the mode, unless the player's answers do.
            if q.modes.is_empty() {
                q.modes = modes;
            }
        }
        let before = (self.tries || at_player).then(|| self.g.clone());
        self.script().paid(&self.g);
        let done = self.g.perform_action(p, a.clone());
        self.script().paid(&self.g);
        match done {
            Ok(()) => {
                self.g.turn.passes = 0;
                self.g.turn.priority = Some(p);
            }
            // (What the answer that doesn't fit makes of it, below.)
            Err(_) if self.tries && !self.script().misfits.is_empty() => {}
            Err(e) => self.refuse(p, format!("{p} can't {what}: {}", e.0), true),
        }
        if self.tries && self.misfits_of_action(p, &before) {
            self.script().players[p.idx()].given.clear();
            return;
        }
        let left = std::mem::take(&mut self.script().players[p.idx()].given);
        let protected = |r: &Self| left.iter().all(|t| r.script().protected.contains(t));
        if !left.is_empty() {
            let what = format!("{p} {what}: can't target {left:?}");
            let only_players = left.iter().all(|t| matches!(t, Target::Player(_)));
            if !self.tries && only_players && protected(self) {
                // (As an attack the rules don't allow: the checks say what comes of it.)
                let record = format!("{} {what}", self.at());
                self.loose.push((Loose::Declaration, record));
            } else {
                let there = left.iter().all(|t| match t {
                    Target::Name(n) | Target::Amount(n, _) => {
                        let n = std::slice::from_ref(n);
                        self.script().are_there(&self.g, n, false)
                    }
                    Target::Player(_) | Target::Mode(_) => true,
                });
                self.refuse(p, what, there);
            }
            if let Some(g) = before {
                self.g.roll_back(g);
            }
        }
    }

    /// An answer the game can't take makes what it was about illegal, where the scenario says
    /// that something is: it's as if the player had never begun (CR 734.1). Whether there was one.
    fn misfits_of_action(&mut self, p: PlayerId, before: &Option<Game>) -> bool {
        let mut misfits = std::mem::take(&mut self.script().misfits).into_iter();
        let Some((who, name, record)) = misfits.next() else {
            return false;
        };
        for (_, _, later) in misfits {
            self.script().failures.retain(|f| *f != later);
        }
        let doing = Forbidden::Act(self.doing.clone());
        for (seat, what) in [(who.0, Forbidden::Choice(Some(name))), (p.0, doing)] {
            self.refusals.push(Refusal {
                seat,
                what,
                record: record.clone(),
                there: true,
                with: self.with.clone(),
            });
        }
        if let Some(g) = before {
            self.g.roll_back(g.clone());
        }
        true
    }

    fn when(&self, p: PlayerId, when: &Option<When>) -> bool {
        let on = |t: &str| {
            self.g
                .stack
                .iter()
                .filter(|id| self.on_stack(**id, t))
                .copied()
                .collect::<Vec<_>>()
        };
        match when {
            None => true,
            Some(When::OnStack(t)) => !on(t).is_empty(),
            // (The name alone is the spell's, not its abilities'.)
            Some(When::NotOnStack(t)) => on(t).iter().all(|id| {
                let (_, src) = text::stack_object(&self.g, *id);
                let ability = self.g.obj(*id).kind == ObjKind::StackAbility;
                ability && src.eq_ignore_ascii_case(t)
            }),
            Some(When::CopyOnStack(t)) => on(t)
                .iter()
                .any(|id| self.g.obj(*id).kind == ObjKind::SpellCopy),
            Some(When::OnTopOfStack(t)) => {
                self.g.stack.last().is_some_and(|id| self.on_stack(*id, t))
            }
            Some(When::ManaInPool(n)) => self.g.player(p).mana_pool.total() >= *n as usize,
        }
    }

    fn on_stack(&self, id: ObjectId, want: &str) -> bool {
        let (t, src) = text::stack_object(&self.g, id);
        let unfused = want.replacen("Cast fused ", "Cast ", 1);
        let want = unfused.as_str();
        // The card of a face-down spell names it: its caster knows it.
        if let Some(c) = &self.g.obj(id).card {
            let n = want.strip_prefix("Cast ").unwrap_or(want);
            if self.g.obj(id).face_down && c.name.eq_ignore_ascii_case(n) {
                return true;
            }
        }
        if t.to_lowercase().starts_with(&want.to_lowercase()) {
            return true;
        }
        // A keyword's ability by what its reminder text says it does.
        let reminder = self.reminder(id, &t);
        let (w, t) = (text::plain(want, &[&src]), text::plain(&t, &[&src]));
        t.contains(&w)
            || text::fit(&w, &t) >= 20
            || reminder.is_some_and(|r| r.contains(&want.to_lowercase()))
            || text::printed_for(&self.g, id, want)
    }

    /// The reminder text of the keyword whose ability on the stack has the text `t`.
    fn reminder(&self, id: ObjectId, t: &str) -> Option<String> {
        let (mtg_engine::object::StackKind::Activated { source, .. }
        | mtg_engine::object::StackKind::Triggered { source, .. }) =
            &self.g.obj(id).stack.as_ref()?.kind
        else {
            return None;
        };
        let word = t.split_whitespace().next()?.to_lowercase();
        let printed = self.printed(*source).to_lowercase();
        let line = printed.lines().find(|l| l.starts_with(&word))?;
        line.split_once('(').map(|(_, r)| r.to_string())
    }

    fn named(&self, id: ObjectId, name: &str) -> bool {
        is_named(&self.g, &self.script().labels, id, name)
    }

    fn land(&self, _p: PlayerId, card: &str, acts: &[Action]) -> Option<Action> {
        // (A face-down card too: its player knows it.)
        let is = |c: ObjectId| self.named(c, card) || self.is_face_down(c, card);
        acts.iter()
            .find(|a| matches!(a, Action::PlayLand { card: c } if is(*c)))
            .cloned()
    }

    /// Whether the object is a face-down card with a face of that name.
    pub(super) fn is_face_down(&self, id: ObjectId, name: &str) -> bool {
        let o = self.g.obj(id);
        let mut faces = o.card.iter().flat_map(|c| c.faces.iter());
        o.face_down && faces.any(|f| f.chars.name.eq_ignore_ascii_case(name))
    }

    /// The faces casting a card with this method can cast.
    fn cast_names(
        &self,
        p: PlayerId,
        card: ObjectId,
        method: &CastMethod,
    ) -> Vec<(String, Option<&'static str>)> {
        let o = self.g.obj(card);
        let Some(def) = &o.card else {
            return vec![(o.chars.name.to_string(), None)];
        };
        self.g
            .cast_options(p, card)
            .iter()
            .filter(|x| x.method == *method)
            .map(|x| {
                let n = match x.face {
                    FaceState::Back => def.faces.get(1).map(|f| f.chars.name.to_string()),
                    FaceState::Half(i) => {
                        def.faces.get(i as usize).map(|f| f.chars.name.to_string())
                    }
                    FaceState::Fused => Some(format!("fused {}", def.name)),
                    _ => Some(def.faces[0].chars.name.to_string()),
                };
                (n.unwrap_or_default(), x.tag)
            })
            .collect()
    }

    fn cast(
        &mut self,
        p: PlayerId,
        card: &str,
        how: Option<&str>,
        acts: &[Action],
        any_way: bool,
    ) -> Option<Action> {
        // An alternative cost the player's next answer names.
        // (First what gives the permission to cast it, if that's what it names.)
        let giver = match self.script().players[p.idx()].choices.first() {
            Some(Say::Pick(v)) if v.len() == 1 && v[0].len() >= 4 => Some(v[0].to_lowercase()),
            _ => None,
        };
        let gives = |n: &String| {
            let of = |id: ObjectId| {
                let o = self.g.obj(id);
                o.chars.name.eq_ignore_ascii_case(card) && matches!(o.zone, Zone::Exile)
            };
            let sources = self.g.play_grants.iter().filter(|x| of(x.object));
            let mut names = sources
                .filter_map(|x| x.source)
                .map(|s| self.g.obj(s).chars.name.to_lowercase());
            names.any(|name| name.starts_with(n.as_str()))
        };
        if !any_way && giver.as_ref().is_some_and(gives) {
            self.script().players[p.idx()].choices.remove(0);
        }
        let named = match self.script().players[p.idx()].choices.first() {
            Some(Say::Pick(v)) => v.first().and_then(|t| {
                let free = t.to_lowercase().starts_with("without paying mana");
                let t = t
                    .strip_prefix("Cast with ")
                    .or_else(|| t.strip_prefix("Cast "))
                    .or(free.then_some("free"))?;
                Some(t.to_string())
            }),
            _ => None,
        };
        // "You may sacrifice a creature as you cast this spell": offering, a way of its own.
        let offers = |a: &Action| matches!(a, Action::Cast { method, .. } if method_name(method) == Some("Offering"));
        let offering = how
            .is_none()
            .then(|| self.script().players[p.idx()].choices.first().cloned())
            .flatten();
        let mut offered = false;
        let mut found: Vec<(u32, Action)> = Vec::new();
        for a in acts {
            let Action::Cast { card: c, method } = a else {
                continue;
            };
            let names = self.cast_names(p, *c, method);
            let by_label = card.starts_with('@');
            let o = self.g.obj(*c);
            let face = if by_label {
                self.named(*c, card)
            } else {
                // (A creature card this way casts only the Adventure of isn't cast so.)
                let faces = || o.card.iter().flat_map(|d| d.faces.iter());
                let a_face = faces().any(|f| f.chars.name.eq_ignore_ascii_case(card));
                names.iter().any(|(n, _)| n.eq_ignore_ascii_case(card))
                    || o.chars.name.eq_ignore_ascii_case(card) && (names.is_empty() || !a_face)
            };
            if !face {
                continue;
            }
            let way = method_name(method).or_else(|| names.iter().find_map(|(_, t)| *t));
            // (As another spell than the card: only if the scenario says so.)
            let other = match method {
                CastMethod::FaceDown(_) => true,
                CastMethod::Keyword(k) => matches!(
                    k,
                    KeywordKind::Bestow | KeywordKind::Prototype | KeywordKind::Mutate
                ),
                _ => false,
            };
            if other && how.is_none() && !by_label && !any_way {
                continue;
            }
            let score = match (how, &named) {
                (Some(h), _) => match &way {
                    Some(w) if same_way(w, h) => 10,
                    _ => continue,
                },
                (None, Some(t)) if t.starts_with("no alternative cost") => match method {
                    CastMethod::Normal | CastMethod::Half(_) => 10,
                    _ => continue,
                },
                (None, Some(t)) => {
                    let by_name =
                        way.is_some_and(|w| t.to_lowercase().starts_with(&w.to_lowercase()));
                    match method {
                        CastMethod::Free if t == "free" => 10,
                        _ if by_name => 10,
                        CastMethod::Alternative(_) => 8,
                        CastMethod::Free => 7,
                        CastMethod::Normal | CastMethod::Half(_) => 5,
                        _ => 1,
                    }
                }
                (None, None) => match method {
                    CastMethod::Normal | CastMethod::Half(_) => 10,
                    CastMethod::Free => 8,
                    CastMethod::Alternative(_) => 7,
                    CastMethod::FaceDown(_) => 1,
                    CastMethod::Keyword(_) => 5,
                },
            };
            let score = match &offering {
                Some(Say::Yes) if offers(a) => 12,
                _ => score,
            };
            offered |= offers(a);
            found.push((score, a.clone()));
        }
        let best = found.iter().map(|(s, _)| *s).max()?;
        let a = found
            .into_iter()
            .find(|(s, _)| *s == best)
            .map(|(_, a)| a)?;
        if offered && matches!(offering, Some(Say::Yes | Say::No)) {
            self.script().players[p.idx()].choices.remove(0);
        }
        // Used up unless the engine will ask between ways of one method.
        if let (Some(t), Action::Cast { card: c, method }) = (&named, &a) {
            let ways = self
                .g
                .cast_options(p, *c)
                .iter()
                .filter(|x| x.method == *method)
                .count();
            if how.is_none() && ways == 1 && (best >= 7 || t.starts_with("no alternative cost")) {
                self.script().players[p.idx()].choices.remove(0);
            }
        }
        Some(a)
    }

    /// The ability (or special action) whose text begins so.
    fn ability(
        &mut self,
        p: PlayerId,
        source: Option<&str>,
        want: &str,
        mana: bool,
    ) -> Option<Action> {
        let word = want
            .split(['{', ':', '\u{2014}', '-'])
            .next()
            .unwrap_or("")
            .trim()
            .to_lowercase();
        // Ways to cast a card that other sources write as abilities ("Flashback {1}{U}").
        let acts = if mana {
            vec![]
        } else {
            self.g.legal_actions(p)
        };
        if let Some(c) = want.strip_prefix("Cast ") {
            let (c, how) = split_how(c);
            let a = self.cast(p, c, how, &acts, false);
            if a.is_some() {
                return a;
            }
        }
        if let Some(c) = want.strip_prefix("Play ") {
            return self.land(p, c, &acts);
        }
        let mut best: Option<(u32, Action)> = None;
        let mut offer = |f: u32, a: Action| {
            // "{5}:" is the ability written out rather than the keyword listed before it
            // (reconfigure's attaching and unattaching).
            let last = want.ends_with(':');
            if f > 0 && best.as_ref().is_none_or(|(b, _)| f > *b || last && f == *b) {
                best = Some((f, a));
            }
        };
        let mut abilities = self.g.activatable_abilities(p);
        if mana {
            // Of several lands with the same one, first those that can do nothing else.
            let others = |id: ObjectId| {
                let all = self.g.obj(id).chars.abilities.iter();
                all.filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
                    .count()
            };
            abilities.sort_by_key(|(src, _)| others(*src));
        }
        for (src, a) in &abilities {
            if mana != a.is_mana_ability() && mana {
                continue;
            }
            if source.is_some_and(|n| !self.named(*src, n)) {
                continue;
            }
            let f = self.ability_fit(want, *src, a, mana);
            offer(
                f,
                Action::Activate {
                    source: *src,
                    ability: a.uid,
                },
            );
        }
        for a in &acts {
            match a {
                Action::Cast { card, method } => {
                    if source.is_some_and(|n| !self.named(*card, n)) {
                        continue;
                    }
                    let tag = self
                        .cast_names(p, *card, method)
                        .into_iter()
                        .find_map(|(_, t)| t);
                    if method_name(method)
                        .or(tag)
                        .is_some_and(|w| begins(w, &word))
                    {
                        // With its cost, if the text gives it.
                        let o = self.g.obj(*card);
                        let full = o.chars.abilities.iter().any(|x| {
                            text::plain(&text::ability(x), &[]).starts_with(&text::plain(want, &[]))
                        });
                        offer(if full { 90 } else { 60 }, a.clone());
                    }
                }
                Action::Special(sp) => {
                    let w = match sp {
                        SpecialAction::Suspend { .. } => "suspend".to_string(),
                        SpecialAction::Foretell { .. } => "foretell".to_string(),
                        SpecialAction::Plot { .. } => "plot".to_string(),
                        SpecialAction::TurnFaceUp { .. } => "turn".to_string(),
                        SpecialAction::CompanionToHand { .. } => "companion".to_string(),
                        SpecialAction::Other { name, .. } => name.to_lowercase(),
                        _ => String::new(),
                    };
                    let src_ok = match (source, sp.object()) {
                        (Some(n), Some(o)) => self.named(o, n),
                        (Some(_), None) => false,
                        _ => true,
                    };
                    // "Suspend 5", of a card with that.
                    let n = word.strip_prefix("suspend ").filter(|_| w == "suspend");
                    let suspends = n.is_some_and(|n| {
                        let own = sp.object().map(|o| self.printed(o).to_lowercase());
                        own.is_some_and(|t| {
                            t.split("suspend ").skip(1).any(|t| {
                                t.strip_prefix(n)
                                    .is_some_and(|r| !r.starts_with(|c: char| c.is_ascii_digit()))
                            })
                        })
                    });
                    // "{4}{U}: Unlock the right half.", of a Room whose right half costs that.
                    let halves = ["unlock the left half", "unlock the right half"];
                    let door = halves.iter().position(|h| want.to_lowercase().contains(h));
                    let opens = door.is_some_and(|h| {
                        let cost = want.split(':').next().unwrap_or("").trim();
                        let room = sp
                            .object()
                            .and_then(|o| mtg_engine::rooms::room_card(&self.g, o));
                        let half = room.and_then(|c| c.faces.get(h)?.chars.mana_cost.clone());
                        w == format!("{}{h}", mtg_engine::rooms::UNLOCK_ACTION)
                            && half.is_some_and(|m| m.to_string() == cost)
                    });
                    // "{0}: Roll the planar die", whatever it costs by now.
                    let low = want.to_lowercase();
                    let rolls = w == mtg_engine::planechase::PLANAR_DIE_ACTION
                        && low.starts_with("{0}: roll the planar");
                    let is = begins(&w, &word) || suspends || opens || rolls;
                    // "{2}{U}: Turn this face-down permanent face up."
                    let up = matches!(sp, SpecialAction::TurnFaceUp { .. })
                        && (low.contains(": turn") || low.ends_with("}:"));
                    if src_ok && (is || up) {
                        // The one whose morph (or the like) costs that.
                        let cost = low.split_once(':').map(|(c, _)| c.trim().to_string());
                        let own = cost.is_some_and(|c| {
                            let printed = sp.object().map(|o| self.printed(o)).unwrap_or_default();
                            up && printed.to_lowercase().contains(&c)
                        });
                        let f = if is || low.contains(": turn") { 70 } else { 10 };
                        offer(f + u32::from(own), a.clone());
                    } else if let SpecialAction::Static { source: s, ability } = sp {
                        let o = self.g.obj(*s);
                        let name = o.chars.name.to_string();
                        if let Some(x) = o.chars.abilities.iter().find(|x| x.uid == *ability) {
                            let f = text::ability_fit(want, x, &name);
                            // ("{2}: Any player may", where the text is "Any player may pay
                            // {2} for that player to ignore this effect".)
                            let t = text::ability(x).to_lowercase();
                            let any = "any player may";
                            let paid =
                                want.to_lowercase().split_once(": ").is_some_and(|(c, w)| {
                                    w == any && t.contains(&format!("{any} pay {c} "))
                                });
                            let f = if paid { f.max(90) } else { f };
                            if src_ok {
                                offer(f, a.clone());
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        let (f, a) = best?;
        // Another ability fits better, one that can't be activated: that one is meant, and
        // what it can't do isn't done with this one ("{T}: Draw a card" with a land). (One
        // that begins as said is as good as one that says no more.)
        let begins_so = 89;
        if matches!(a, Action::Activate { .. }) && f < begins_so {
            let better = self.g.live_objects().into_iter().any(|id| {
                let o = self.g.obj(id);
                !matches!(o.zone, Zone::Library(_))
                    && source.is_none_or(|n| self.named(id, n))
                    && o.chars.abilities.iter().any(|x| {
                        matches!(x.kind, AbilityKind::Activated(_))
                            && !abilities.iter().any(|(s, y)| *s == id && y.uid == x.uid)
                            && self.ability_fit(want, id, x, mana) > f
                    })
            });
            if better {
                return None;
            }
        }
        Some(a)
    }

    /// How well `want` fits an ability of `src`: as [`text::ability_fit`], or by the keyword
    /// it comes from or what follows its ability word (`mana`: a mana ability is wanted).
    fn ability_fit(&self, want: &str, src: ObjectId, a: &AbilityDef, mana: bool) -> u32 {
        let o = self.g.obj(src);
        let name = o.chars.name.to_string();
        let mut f = text::ability_fit(want, a, &name);
        // The keyword it comes from: "Equip legendary creature {3}", "Slivercycling {3}".
        if f == 0 {
            let cost = |c: Option<&mtg_engine::ability::Cost>| c.and_then(|c| c.mana.clone());
            let own = match &a.kind {
                AbilityKind::Activated(x) => cost(Some(&x.cost)),
                _ => None,
            };
            let from = o.chars.abilities.iter().map(|x| match &x.kind {
                AbilityKind::Keyword(k)
                    if a.text.starts_with(k.kind.name()) && cost(k.cost.as_ref()) == own =>
                {
                    text::ability_fit(want, x, &name)
                }
                _ => 0,
            });
            f = from.max().unwrap_or(0);
        }
        if f == 0 {
            let printed = self.printed(src);
            f = text::after_ability_word(want, &printed)
                .map_or(0, |w| text::ability_fit(&w, a, &name));
        }
        // (A mana ability that fits as well is another one than what's meant.)
        f.saturating_sub(u32::from(!mana && f > 1 && a.is_mana_ability()))
    }

    /// What is still queued, removed: actions, attacks and blocks that never happened, and
    /// answers nobody asked for.
    fn left(&mut self) -> (Vec<String>, Vec<(Loose, String)>) {
        let mut refusals = Vec::new();
        let mut s = self.script();
        s.paid(&self.g);
        let (mut left, mut unused) = (Vec::new(), Vec::new());
        let refused = std::mem::take(&mut s.refused);
        let turned_away = std::mem::take(&mut s.turned_away);
        for (i, p) in s.players.iter_mut().enumerate() {
            let gone = !self.g.players[i].in_game();
            for q in p.acts.drain(..) {
                // (Who has left the game waits for nothing.)
                if gone && matches!(q.act, Act::WaitStack { .. }) {
                    continue;
                }
                let what = describe(&q.act);
                let tried = refused.iter().any(|(who, turn, act)| {
                    who.idx() == i && *turn == q.turn && describe(act) == what
                });
                let what = format!("(T{} {:?}): {what}", q.turn, q.step);
                match tried {
                    true => {
                        let record = format!("P{i} couldn't {what}");
                        unused.push((Loose::Declaration, record.clone()));
                        let what = match &q.act {
                            Act::Attack { attacker, .. } => Forbidden::Attack(attacker.clone()),
                            Act::Block { attacker, .. } => Forbidden::Block(attacker.clone()),
                            _ => continue,
                        };
                        refusals.push(Refusal {
                            seat: i as Seat,
                            what,
                            record,
                            there: true,
                            with: vec![],
                        });
                    }
                    false => left.push(format!("P{i} never did {what}")),
                }
            }
            // (Mana named by who pays by hand was to be spent: another type was, or none.)
            if p.by_hand.is_some() {
                let named = p.choices.iter().filter(|x| ask::color_said(x).is_some());
                left.extend(named.map(|x| format!("P{i} never paid with {x:?}")));
                p.choices.retain(|x| ask::color_said(x).is_none());
            }
            if std::mem::take(&mut p.swapped) {
                let what = format!("P{i} named other mana to pay with than what was spent");
                unused.push((Loose::Answer, what));
            }
            let queues = [
                (Queue::Target, &mut p.targets),
                (Queue::Mode, &mut p.modes),
                (Queue::Choice, &mut p.choices),
            ];
            for (queue, q) in queues {
                let mut asked = |x: Say| {
                    let what = never_asked(i, queue, &x);
                    let away = (PlayerId(i as u8), x);
                    let there = turned_away.contains(&away);
                    let name = names(&away.1).map(|v| v.join("^"));
                    refusals.push(Refusal {
                        seat: i as Seat,
                        what: Forbidden::Choice(name),
                        record: what.clone(),
                        there,
                        with: vec![],
                    });
                    (Loose::Answer, what)
                };
                unused.extend(q.drain(..).map(&mut asked));
            }
        }
        drop(s);
        self.refusals.extend(refusals);
        (left, unused)
    }

    // ------------------------------------------------------------------
    // Checks
    // ------------------------------------------------------------------

    /// Phased-in permanents of a player (or anyone) with a name (or any).
    pub(super) fn permanents(&self, who: Option<Seat>, name: Option<&Name>) -> Vec<ObjectId> {
        self.g
            .battlefield
            .iter()
            .copied()
            .filter(|id| {
                let o = self.g.obj(*id);
                !o.phased_out
                    && who.is_none_or(|s| o.controller == seat(s))
                    && name.is_none_or(|n| self.named(*id, n))
            })
            .collect()
    }

    fn cards(&self, ids: &[ObjectId], name: Option<&Name>) -> u32 {
        ids.iter()
            .filter(|id| {
                let o = self.g.obj(**id);
                // A face-down card in exile too: the check knows the card.
                let is = |n: &Name| {
                    has_name(&self.g, &self.script().labels, **id, n) || self.is_face_down(**id, n)
                };
                // (The copy of a prepare spell too.)
                matches!(o.kind, ObjKind::Card | ObjKind::CardCopy) && name.is_none_or(is)
            })
            .count() as u32
    }

    /// The permanent a check is about: `name:N` is the Nth.
    fn one(&self, who: Option<Seat>, name: &Name) -> Result<ObjectId, String> {
        let (base, i) = match name.rsplit_once(':') {
            Some((b, i)) => match i.parse::<usize>() {
                Ok(i) => (b.to_string(), i),
                Err(_) => (name.clone(), 0),
            },
            None => (name.clone(), 0),
        };
        self.permanents(who, Some(&base))
            .get(i)
            .copied()
            .ok_or_else(|| format!("no permanent {name:?}"))
    }

    /// Whether a card in this game has that name, or a face of one.
    fn is_card(&self, name: &str) -> bool {
        let mut cards = self.g.objects.iter().filter_map(|o| o.card.as_ref());
        cards.any(|c| is_face(c, name))
    }

    /// Whether the name is of something in this game: a card there is, an object there was, a
    /// token, a name a card there gives. That nothing with a name is somewhere says nothing
    /// if the name is of nothing.
    pub(super) fn known(&self, name: &str) -> bool {
        let name = name
            .strip_suffix("[no copy]")
            .or_else(|| name.strip_suffix("[only copy]"))
            .unwrap_or(name)
            .trim();
        if let Some(l) = name.strip_prefix('@') {
            return self.script().labels.contains_key(l);
        }
        let token = name.strip_suffix(" Token").unwrap_or(name);
        let low = name.to_lowercase();
        name.is_empty()
            || CardDb::global().token(token).is_some()
            || self.is_card(name)
            || self
                .g
                .objects
                .iter()
                .any(|o| o.chars.has_name(name) || self.printed(o.id).to_lowercase().contains(&low))
    }

    /// Whether a text names something a player could do in this game, whether they can now
    /// or not: casting or playing a card there is, or an ability a card there has.
    fn recognised(&self, want: &str) -> bool {
        self.names_a_deed(want, |_| true)
    }

    /// [`Runner::recognised`], with one of these objects.
    fn names_a_deed(&self, want: &str, of: impl Fn(&GameObject) -> bool) -> bool {
        let of = || self.g.objects.iter().filter(|o| of(o));
        let begins = |c: &str| {
            let low = c.to_lowercase();
            !low.is_empty()
                && of().any(|o| {
                    let names = o.card.iter().flat_map(|d| {
                        let faces = d.faces.iter().map(|f| f.chars.name.to_string());
                        faces.chain([d.name.to_string()])
                    });
                    let begin = names
                        .into_iter()
                        .any(|n| n.to_lowercase().starts_with(&low));
                    begin || c.starts_with('@') && self.named(o.id, c)
                })
        };
        if let Some(c) = want.strip_prefix("Cast ") {
            let (c, how) = split_how(c.strip_prefix("fused ").unwrap_or(c));
            let way = |h: &str| KeywordKind::ALL.iter().any(|k| same_way(k.name(), h));
            return how.is_none_or(way) && begins(c);
        }
        if let Some(c) = want.strip_prefix("Play ") {
            return begins(c);
        }
        if of().any(|o| o.card.as_ref().is_some_and(|c| is_face(c, want))) {
            return true;
        }
        let (label, want) = match want.strip_prefix('@').and_then(|w| w.split_once(' ')) {
            Some((l, w)) => (self.script().labels.get(l).copied().map(Some), w),
            None => (Some(None), want),
        };
        let Some(label) = label else {
            return false;
        };
        let low = want.to_lowercase();
        of().any(|o| {
            if label.is_some_and(|l| self.g.current(l) != self.g.current(o.id)) {
                return false;
            }
            let name = o.chars.name.to_string();
            let printed = self.printed(o.id);
            let w = text::plain(want, &[&name]);
            let own = |a: &mtg_engine::ability::Ability| {
                let is = |a: &mtg_engine::ability::Ability| text::ability_fit(want, a, &name) > 0;
                let kw = match &a.kind {
                    AbilityKind::Keyword(k) => mtg_engine::kw::derived(k),
                    _ => vec![],
                };
                is(a) || kw.iter().any(is)
            };
            let faces = o.card.iter().flat_map(|c| c.faces.iter());
            // "{2}{U}: Turn this face-down permanent face up", for the cost of its morph.
            let up = low
                .split_once(": turn")
                .is_some_and(|(c, _)| printed.to_lowercase().contains(c.trim()));
            // ("8+ | {T}: ..." has the ability after its station symbol.)
            let lines = printed
                .lines()
                .flat_map(|l| [l].into_iter().chain(l.split(" | ").skip(1)));
            up || o.chars.abilities.iter().any(own)
                || faces.flat_map(|f| f.chars.abilities.iter()).any(own)
                || lines
                    .into_iter()
                    .any(|l| text::fit(&w, &text::plain(l, &[&name])) > 0)
                || text::after_ability_word(want, &printed).is_some()
        })
    }

    /// What makes a check that something isn't so an empty one: it's about nothing there
    /// is, so that it would hold whatever the game did.
    fn empty(&self, c: &Check) -> Option<String> {
        let nothing = |n: &str| (!self.known(n)).then(|| format!("nothing is named {n:?}"));
        match c {
            Check::Permanents {
                name: Some(n),
                n: 0,
                ..
            }
            | Check::Hand {
                name: Some(n),
                n: 0,
                ..
            }
            | Check::Graveyard {
                name: Some(n),
                n: 0,
                ..
            }
            | Check::Library {
                name: Some(n),
                n: 0,
                ..
            }
            | Check::Exile {
                name: Some(n),
                n: 0,
                ..
            }
            | Check::CommandZone {
                name: Some(n),
                n: 0,
                ..
            }
            | Check::Tokens { name: n, n: 0, .. }
            | Check::Tapped {
                seat: Some(_),
                name: n,
                n: 0,
                ..
            } => nothing(n),
            // (Of permanents of either player: one with the name has to be there.)
            Check::Tapped {
                seat: None,
                name,
                n: 0,
                ..
            } => self
                .permanents(None, Some(name))
                .is_empty()
                .then(|| format!("no permanent {name:?}")),
            Check::Attached {
                attachment,
                to,
                is: false,
                ..
            } => nothing(attachment).or_else(|| nothing(to)),
            Check::ZoneOf {
                label, is: false, ..
            } => nothing(&format!("@{label}")),
            Check::Subtype {
                subtype,
                has: false,
                ..
            } => mtg_engine::types::subtype_kind(subtype)
                .is_none()
                .then(|| format!("unknown subtype {subtype:?}")),
            Check::OnStack { text: t, n: 0 }
            | Check::Playable {
                text: t, is: false, ..
            } => (!self.recognised(t)).then(|| format!("nothing to do is {t:?}")),
            _ => None,
        }
    }

    pub(super) fn check(&mut self, c: &Check) -> Checked {
        if self.g.dirty {
            self.g.recompute();
        }
        if let Some(why) = self.empty(c) {
            self.loose.push((Loose::Nothing, why));
            return Ok(());
        }
        self.checked = true;
        let g = &self.g;
        let pl = |s: Seat| g.player(seat(s));
        let of = |n: &Option<Name>| n.as_deref().map(|n| format!(" {n:?}")).unwrap_or_default();
        match c {
            Check::Life(s, n) => same(format!("P{s} life"), *n, pl(*s).life),
            Check::ManaToHave {
                seat: s,
                options,
                size,
            } => super::mana::check(g, seat(*s), options, *size),
            Check::PlayerCounters { seat: s, kind, n } => {
                let got = pl(*s).counters.get(kind.as_str()).copied().unwrap_or(0);
                same(format!("P{s} {kind} counters"), *n, got)
            }
            Check::Permanents { seat: s, name, n } => {
                let got = self.permanents(Some(*s), name.as_ref()).len() as u32;
                same(format!("P{s} permanents{}", of(name)), *n, got)
            }
            Check::Tokens { seat: s, name, n } => {
                let got = self
                    .permanents(Some(*s), Some(name))
                    .iter()
                    .filter(|id| g.obj(**id).kind == ObjKind::Token)
                    .count() as u32;
                same(format!("P{s} tokens {name:?}"), *n, got)
            }
            Check::Tapped {
                seat: s,
                name,
                tapped,
                n,
            } => {
                let got = self
                    .permanents(*s, Some(name))
                    .iter()
                    .filter(|id| g.obj(**id).tapped == *tapped)
                    .count() as u32;
                let t = if *tapped { "tapped" } else { "untapped" };
                same(format!("{t} {name:?}"), *n, got)
            }
            Check::AllTapped { name, tapped } => {
                let v = self.permanents(None, Some(name));
                if v.is_empty() {
                    return Err(format!("no permanent {name:?}"));
                }
                let all = v.iter().all(|id| g.obj(*id).tapped == *tapped);
                same(format!("every {name:?} tapped is {tapped}"), true, all)
            }
            Check::Hand { seat: s, name, n } => {
                let got = self.cards(&pl(*s).hand, name.as_ref());
                same(format!("P{s} hand{}", of(name)), *n, got)
            }
            Check::Graveyard { seat: s, name, n } => {
                let got = self.cards(&pl(*s).graveyard, name.as_ref());
                same(format!("P{s} graveyard{}", of(name)), *n, got)
            }
            Check::Library { seat: s, name, n } => {
                let got = self.cards(&pl(*s).library, name.as_ref());
                same(format!("P{s} library{}", of(name)), *n, got)
            }
            Check::Exile { owner, name, n } => {
                let ids: Vec<ObjectId> = g
                    .exile
                    .iter()
                    .copied()
                    .filter(|id| owner.is_none_or(|s| g.obj(*id).owner == seat(s)))
                    .collect();
                same(
                    format!("exile{}", of(name)),
                    *n,
                    self.cards(&ids, name.as_ref()),
                )
            }
            Check::CommandZone { seat: s, name, n } => {
                let got = g
                    .command
                    .iter()
                    .filter(|id| {
                        g.obj(**id).controller == seat(*s)
                            && name.as_ref().is_none_or(|n| self.named(**id, n))
                    })
                    .count() as u32;
                same(format!("P{s} command zone{}", of(name)), *n, got)
            }
            Check::Emblems { seat: s, n } => {
                let got = g
                    .command
                    .iter()
                    .filter(|id| {
                        let o = g.obj(**id);
                        o.controller == seat(*s) && o.kind == ObjKind::Emblem
                    })
                    .count() as u32;
                same(format!("P{s} emblems"), *n, got)
            }
            Check::PowerToughness {
                seat: s,
                name,
                power,
                toughness,
                among,
                base,
            } => {
                let v = self.permanents(Some(*s), Some(name));
                // (None of a permanent that isn't a creature, CR 208.3.)
                let got: Vec<Option<(i32, i32)>> = v
                    .iter()
                    .map(|id| {
                        let o = g.obj(*id);
                        o.is_creature().then(|| {
                            if *base {
                                (
                                    o.base_pt.0.unwrap_or_else(|| o.power()),
                                    o.base_pt.1.unwrap_or_else(|| o.toughness()),
                                )
                            } else {
                                (o.power(), o.toughness())
                            }
                        })
                    })
                    .collect();
                let want = Some((*power, *toughness));
                // ("0/0", of something that isn't animated any more: it has none.)
                let is = |x: &Option<(i32, i32)>| *x == want || x.is_none() && want == Some((0, 0));
                let ok = match among {
                    Among::Any => got.iter().any(is),
                    Among::Every => !got.is_empty() && got.iter().all(is),
                    Among::First => got.first().is_some_and(is),
                };
                if ok {
                    return Ok(());
                }
                let show = |x: &Option<(i32, i32)>| match x {
                    Some((p, t)) => format!("{p}/{t}"),
                    None => "none (not a creature)".to_string(),
                };
                let got: Vec<String> = got.iter().map(show).collect();
                Err(format!(
                    "P{s} {name:?} power/toughness: expected {power}/{toughness}, got [{}]",
                    got.join(", ")
                ))
            }
            Check::Damage { seat: s, name, n } => {
                let id = self.one(Some(*s), name)?;
                same(format!("damage on {name:?}"), *n, g.obj(id).damage)
            }
            Check::Counters {
                seat: s,
                name,
                kind,
                n,
            } => {
                let id = self.one(*s, name)?;
                same(
                    format!("{kind} counters on {name:?}"),
                    *n,
                    g.obj(id).counter(kind),
                )
            }
            Check::ExiledCounters { name, kind, n } => {
                let id = g
                    .exile
                    .iter()
                    .copied()
                    .find(|id| self.named(*id, name))
                    .ok_or_else(|| format!("no {name:?} in exile"))?;
                same(
                    format!("{kind} counters on exiled {name:?}"),
                    *n,
                    g.obj(id).counter(kind),
                )
            }
            Check::Keyword {
                seat: s,
                name,
                keyword,
                has,
                of,
            } => {
                let v = self.permanents(Some(*s), Some(name));
                if let Some(n) = of {
                    same(format!("P{s} permanents {name:?}"), *n, v.len() as u32)?;
                }
                let id = if of.is_some() { v.last() } else { v.first() };
                let id = *id.ok_or_else(|| format!("no permanent {name:?}"))?;
                same(
                    format!("{name:?} has {keyword:?}"),
                    *has,
                    has_keyword(g, id, keyword)?,
                )
            }
            Check::Abilities {
                seat: s,
                name,
                ability,
                n,
            } => {
                let id = self.one(Some(*s), name)?;
                let got = count_abilities(g, id, ability)?;
                same(format!("{ability:?} of {name:?}"), *n, got)
            }
            Check::Type {
                seat: s,
                name,
                ty,
                has,
            } => {
                let o = g.obj(self.one(*s, name)?);
                let got = match CardType::from_word(ty) {
                    Some(t) => o.chars.is(t),
                    None => return Err(format!("unknown card type {ty:?}")),
                };
                same(format!("{name:?} is {ty}"), *has, got)
            }
            Check::Subtype {
                seat: s,
                name,
                subtype,
                has,
            } => {
                // (Of permanents of either player, the last one.)
                let last = || self.permanents(None, Some(name)).last().copied();
                let id = match (s, name.contains(':')) {
                    (None, false) => last().ok_or_else(|| format!("no permanent {name:?}"))?,
                    _ => self.one(*s, name)?,
                };
                let o = g.obj(id);
                same(
                    format!("{name:?} is {subtype}"),
                    *has,
                    o.chars.has_subtype(subtype),
                )
            }
            Check::Color {
                seat: s,
                name,
                colors,
                has,
            } => {
                let o = g.obj(self.one(Some(*s), name)?);
                let got =
                    |c: char| Color::from_letter(c).is_some_and(|c| o.chars.colors.contains(c));
                // ("C": of no color.)
                let none = colors == "C" && o.chars.colors.is_colorless() == *has;
                let letters = || colors.chars().filter(|c| c.is_alphabetic());
                let ok = none || colors != "C" && letters().all(|c| got(c) == *has);
                same(format!("{name:?} colors {colors} is {has}"), true, ok)
            }
            Check::Attached {
                seat: s,
                attachment,
                to,
                is,
            } => {
                let got = self.permanents(Some(*s), Some(to)).iter().any(|h| {
                    g.battlefield.iter().any(|a| {
                        g.obj(*a).attached_to == Some(Entity::Object(*h))
                            && self.named(*a, attachment)
                    })
                });
                same(format!("{attachment:?} attached to {to:?}"), *is, got)
            }
            Check::Attacking { name, is } => {
                let id = self.one(None, name)?;
                let got = g.is_attacking(id);
                same(format!("{name:?} attacking"), *is, got)
            }
            Check::Attackers { seat: s, names } | Check::Blockers { seat: s, names } => {
                let blockers = matches!(c, Check::Blockers { .. });
                let mut left: Vec<ObjectId> = self
                    .permanents(Some(*s), None)
                    .into_iter()
                    .filter(|id| {
                        if blockers {
                            g.is_blocking(*id)
                        } else {
                            g.is_attacking(*id)
                        }
                    })
                    .collect();
                let mut missing = Vec::new();
                for n in names {
                    match left.iter().position(|id| self.named(*id, n)) {
                        Some(i) => {
                            left.remove(i);
                        }
                        None => missing.push(n),
                    }
                }
                if missing.is_empty() && left.is_empty() {
                    return Ok(());
                }
                let left: Vec<_> = left
                    .iter()
                    .map(|id| g.obj(*id).chars.name.to_string())
                    .collect();
                Err(format!(
                    "P{s} in combat: missing {missing:?}, also there {left:?}"
                ))
            }
            Check::Stack(n) => same("stack size".into(), *n, g.stack.len() as u32),
            Check::OnStack { text, n } => {
                let got = g
                    .stack
                    .iter()
                    .filter(|id| self.on_stack(**id, text))
                    .count() as u32;
                same(format!("on the stack {text:?}"), *n, got)
            }
            Check::Mana { seat: s, ty, n } => {
                let t = ManaType::from_letter(*ty).ok_or_else(|| format!("unknown mana {ty}"))?;
                same(
                    format!("P{s} {ty} mana"),
                    *n,
                    pl(*s).mana_pool.count(t) as u32,
                )
            }
            Check::Playable { seat: s, text, is } => {
                let got = self.playable(seat(*s), text);
                same(format!("P{s} can play {text:?}"), *is, got)
            }
            Check::MayAttack {
                seat: s,
                name,
                defender,
                is,
            } => {
                let id = self.one(Some(*s), name)?;
                let g = &self.g;
                let whom = seat(*defender);
                let by = g.obj(id).controller;
                let got = g.can_attack(id)
                    && g.are_opponents(by, whom)
                    && mtg_engine::combat::within_range(g, by, whom)
                    && g.can_attack_target(id, Entity::Player(whom));
                same(format!("{name:?} may attack P{defender}"), *is, got)
            }
            Check::InGame { seat: s, is } => {
                same(format!("P{s} in the game"), *is, pl(*s).in_game())
            }
            Check::Won { seat: s, is } => {
                let got = match &g.result {
                    Some(GameResult::Win(v)) => v.contains(&seat(*s)),
                    _ => false,
                };
                same(format!("P{s} won"), *is, got)
            }
            Check::Lost { seat: s, is } => same(format!("P{s} lost"), *is, pl(*s).has_lost),
            Check::Active(s) => same("active player".into(), seat(*s), g.turn.active),
            Check::Turn(n) => same("turn".into(), *n, g.turn.number),
            Check::Monarch(s) => same("monarch".into(), s.map(seat), g.monarch),
            Check::ZoneOf { label, zone, is } => {
                let id = self.script().labels.get(label).copied();
                let got = id.is_some_and(|id| {
                    let z = g.obj(g.current(id)).zone;
                    match zone {
                        Where::Battlefield => z == Zone::Battlefield,
                        Where::Hand => matches!(z, Zone::Hand(_)),
                        Where::Graveyard => matches!(z, Zone::Graveyard(_)),
                        Where::Library => matches!(z, Zone::Library(_)),
                        Where::Exile => z == Zone::Exile,
                        Where::Command | Where::Plane => z == Zone::Command,
                        Where::Sideboard => matches!(z, Zone::Outside(_)),
                    }
                });
                same(format!("@{label} in {zone:?}"), *is, got)
            }
        }
    }

    fn printed(&self, id: ObjectId) -> String {
        text::printed(&self.g, id)
    }

    fn playable(&mut self, p: PlayerId, want: &str) -> bool {
        if let Some(c) = want.strip_prefix("Cast ") {
            let (c, how) = split_how(c);
            let mut acts = self.g.legal_actions(p);
            // (A foretold card's own action, for other engines: "Foretell {W}".)
            acts.retain(|a| match a {
                Action::Cast { method, .. } => {
                    how.is_some() || method_name(method) != Some("Foretell")
                }
                _ => true,
            });
            let saved = std::mem::take(&mut self.script().players[p.idx()].choices);
            let mut a = self.cast(p, c, how, &acts, true);
            if a.is_none() && how.is_none() {
                // By the beginning of the name.
                let full = acts.iter().find_map(|x| match x {
                    Action::Cast { card, method } => self
                        .cast_names(p, *card, method)
                        .into_iter()
                        .map(|(n, _)| n)
                        .find(|n| !c.is_empty() && n.starts_with(c)),
                    _ => None,
                });
                a = full.and_then(|n| self.cast(p, &n, None, &acts, true));
            }
            self.script().players[p.idx()].choices = saved;
            // (The engine's own list is optimistic: what can't be completed isn't playable.)
            return a.is_some_and(|a| mtg_api::legal::can_take(&self.g, p, &a));
        }
        if want.starts_with("Play ") {
            return self.ability(p, None, want, false).is_some();
        }
        // A card's name alone: whether it can be cast or played.
        if self.is_card(want) {
            return self.playable(p, &format!("Cast {want}"))
                || self.playable(p, &format!("Play {want}"));
        }
        let (source, want) = match want.strip_prefix('@').and_then(|w| w.split_once(' ')) {
            Some((l, w)) => (Some(format!("@{l}")), w),
            None => (None, want),
        };
        // (Here too, what can't be completed isn't playable.)
        [false, true].into_iter().any(|mana| {
            let a = self.ability(p, source.as_deref(), want, mana);
            a.is_some_and(|a| mtg_api::legal::can_take(&self.g, p, &a))
        })
    }
}

/// "Foo with Bar", "Foo using Bar": the card and the way of casting it.
pub fn split_how(card: &str) -> (&str, Option<&str>) {
    let known = CardDb::global().get(card).is_some();
    if known {
        return (card, None);
    }
    for sep in [" with ", " using "] {
        if let Some((c, h)) = card.rsplit_once(sep) {
            return (c, Some(h));
        }
    }
    (card, None)
}

fn method_name(m: &CastMethod) -> Option<&'static str> {
    match m {
        CastMethod::Keyword(k) | CastMethod::FaceDown(k) => Some(k.name()),
        _ => None,
    }
}

fn same_way(a: &str, b: &str) -> bool {
    let k = |s: &str| {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>()
            .to_lowercase()
    };
    k(a) == k(b)
}

/// Whether the permanent has a keyword ability, named as the rules do: "flying", "protection
/// from red", "islandwalk", "ward {2}".
pub(super) fn has_keyword(g: &Game, id: ObjectId, keyword: &str) -> Result<bool, String> {
    if keyword.starts_with('"') {
        return Ok(count_abilities(g, id, keyword)? > 0);
    }
    let o = g.obj(id);
    let want = keyword.to_lowercase();
    if let Some(k) = KeywordKind::from_name(&want) {
        return Ok(o.chars.has_keyword(k));
    }
    let kind = KeywordKind::ALL
        .iter()
        .find(|k| want.starts_with(&format!("{} ", k.name().to_lowercase())))
        .ok_or_else(|| format!("unknown keyword {keyword:?}"));
    if want.ends_with("walk") {
        return Ok(mtg_engine::kw::landwalk::has_landwalk(g, id, &want));
    }
    let kind = kind?;
    // "Protection from red", "hexproof from white".
    if let Some((_, q)) = want.split_once(" from ") {
        if let Some(f) = mtg_engine::oracle::keywords::protection_filter(q) {
            return Ok(o.chars.abilities.iter().any(|a| {
                matches!(&a.kind, AbilityKind::Keyword(k) if k.kind == *kind
                    && mtg_engine::keywords::has_quality(k, Some(&f)))
            }));
        }
    }
    Ok(o.chars.abilities.iter().any(|a| {
        matches!(&a.kind, AbilityKind::Keyword(k) if k.kind == *kind)
            && text::plain(&text::ability(a), &[]).contains(&want)
    }))
}

/// How many abilities of that kind the permanent has (see [`abilities_of`]).
fn count_abilities(g: &Game, id: ObjectId, what: &str) -> Result<u32, String> {
    Ok(abilities_of(g, id, what)?.len() as u32)
}

/// The object's abilities of a kind: a keyword, `activated` (but for mana abilities),
/// `chapter`, or with a quotation mark, those whose text begins with the rest (or is the rest,
/// if that ends with a period).
pub(super) fn abilities_of(
    g: &Game,
    id: ObjectId,
    what: &str,
) -> Result<Vec<mtg_engine::ability::Ability>, String> {
    let o = g.obj(id);
    let name = o.chars.name.to_string();
    let those = |is: &dyn Fn(&mtg_engine::ability::Ability) -> bool| {
        let all = o.chars.abilities.iter().filter(|a| is(a));
        all.cloned().collect::<Vec<_>>()
    };
    if let Some(t) = what.strip_prefix('"') {
        let t = text::plain(t, &[&name]);
        return Ok(those(&|a| {
            let have = text::plain(&text::ability(a), &[&name]);
            match t.strip_suffix('.') {
                // (A quoted ability within a sentence has no period of its own.)
                Some(all) => have.trim_end_matches(['.', ',']) == all,
                None => have.starts_with(&t),
            }
        }));
    }
    if what.is_empty() {
        return Ok(those(&|_| true));
    }
    if what == "activated" {
        return Ok(those(&|a| {
            matches!(a.kind, AbilityKind::Activated(_)) && !a.is_mana_ability()
        }));
    }
    if what == "mana" {
        return Ok(those(&|a| a.is_mana_ability()));
    }
    if what == "chapter" {
        return Ok(those(&mtg_engine::saga::is_chapter));
    }
    let kind = KeywordKind::from_name(what).ok_or_else(|| format!("unknown ability {what:?}"))?;
    Ok(those(
        &|a| matches!(&a.kind, AbilityKind::Keyword(k) if k.kind == kind),
    ))
}

/// Whether a keyword's name is `word`, or begins so (sources shorten "Foretell").
fn begins(name: &str, word: &str) -> bool {
    word.len() >= 3 && name.to_lowercase().starts_with(word)
}

fn describe(a: &Act) -> String {
    match a {
        Act::Attack { attacker, .. } => format!("attack with {attacker}"),
        Act::Block { blocker, attacker } => format!("block {attacker} with {blocker}"),
        Act::Cast { card, .. } => format!("cast {card}"),
        Act::Activate { ability, .. } => format!("activate {ability}"),
        a => format!("{a:?}"),
    }
}

//! Plays a [`Scenario`] with the engine and compares its checks.

use super::ask::{is_named, seat, Queued, Script, ScriptedPlayer};
use super::{
    text, Act, Check, Name, Op, Placement, Queue, Say, Scenario, Seat, Step, Target, When, Where,
};
use crate::game_guard::Progress;
use mtg_engine::ability::AbilityKind;
use mtg_engine::card::{CardDb, CardDef, Layout};
use mtg_engine::decision::{Action, Agent, SpecialAction};
use mtg_engine::game::{Game, GameConfig, GameResult};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, FaceState, ObjKind, Zone};
use mtg_engine::turn::Stage;
use mtg_engine::types::*;
use std::sync::{Arc, Mutex};

/// How a scenario went.
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    /// Checks that differ, and actions that couldn't be taken. None: it passed.
    pub failures: Vec<String>,
    /// Where the script and the game may have parted (see `ask.rs`).
    pub notes: Vec<String>,
    /// Every question with its answer, and every action.
    pub trace: Vec<String>,
    /// The game's log.
    pub log: Vec<String>,
}

/// Priority actions after which a scenario is stuck.
const MAX_STEPS: u32 = 20_000;

/// Plays `s`. `Err` if it can't be set up (a card the data doesn't have).
pub fn play(s: &Scenario, progress: Arc<Progress>) -> Result<Outcome, String> {
    let script = Arc::new(Mutex::new(Script {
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
        .map(|_| vec![filler.clone(); s.library.count as usize])
        .collect();
    let config = GameConfig {
        starting_life: s.seats.first().map_or(20, |x| x.life),
        starting_hand_size: 0,
        starting_player: Some(PlayerId(0)),
        skip_mulligans: true,
        max_turns: 1000,
        max_actions: 1_000_000,
        seed: 1,
        ..GameConfig::default()
    };
    let mut g = Game::new(config, decks, agents);
    g.logging = true;
    for (i, x) in s.seats.iter().enumerate() {
        g.players[i].life = x.life;
    }
    let mut r = Runner {
        g,
        script,
        failures: vec![],
        started: false,
    };
    let mut i = 0;
    while i < s.ops.len() {
        // Everything up to the next `Run` is queued before it, whatever its order.
        let run = (i..s.ops.len()).find(|k| matches!(s.ops[*k], Op::Run { .. } | Op::Check(_)));
        let end = run.unwrap_or(s.ops.len());
        r.queue(&s.ops[i..end]);
        if !r.started && matches!(s.ops.get(end), Some(Op::Run { .. })) {
            r.set_up(s, &s.ops[..end])?;
        }
        match s.ops.get(end) {
            Some(Op::Run { turn, step }) => {
                r.run_until(*turn, *step);
                r.all_used();
            }
            Some(Op::Check(c)) => {
                if let Err(e) = r.check(c) {
                    r.failures.push(e);
                }
            }
            _ => {}
        }
        i = end + 1;
    }
    let mut sc = r.script.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = std::mem::take(&mut sc.failures);
    failures.append(&mut r.failures);
    Ok(Outcome {
        failures,
        notes: std::mem::take(&mut sc.notes),
        trace: std::mem::take(&mut sc.trace),
        log: r
            .g
            .log
            .iter()
            .map(|l| format!("T{} {}", l.turn, l.text))
            .collect(),
    })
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

struct Runner {
    g: Game,
    script: Arc<Mutex<Script>>,
    failures: Vec<String>,
    started: bool,
}

type Checked = Result<(), String>;

fn same<T: PartialEq + std::fmt::Debug>(what: String, want: T, got: T) -> Checked {
    if want == got {
        Ok(())
    } else {
        Err(format!("{what}: expected {want:?}, got {got:?}"))
    }
}

impl Runner {
    fn script(&self) -> std::sync::MutexGuard<'_, Script> {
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
                    });
                }
                Op::Answer {
                    say: Say::Coin(b), ..
                } => self.g.dice.loaded_coins.push_back(*b),
                Op::Answer {
                    say: Say::Die(n), ..
                } => self.g.dice.loaded.push_back(*n),
                Op::Answer { seat, queue, say } => {
                    let mut s = self.script();
                    let p = &mut s.players[*seat as usize];
                    match queue {
                        Queue::Target => p.targets.push(say.clone()),
                        Queue::Mode => p.modes.push(say.clone()),
                        Queue::Choice => p.choices.push(say.clone()),
                    }
                }
                _ => {}
            }
        }
    }

    /// Builds the starting position and begins the first turn.
    fn set_up(&mut self, s: &Scenario, ops: &[Op]) -> Result<(), String> {
        self.started = true;
        for op in ops {
            if let Op::ClearLibrary { seat } = op {
                for id in std::mem::take(&mut self.g.players[*seat as usize].library) {
                    self.g.objects[id.0 as usize].zone = Zone::Nowhere;
                }
            }
        }
        self.g.turn.starting_player = PlayerId(0);
        self.g.turn.active = PlayerId(0);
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
        }
        // None of this happened in the game.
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
        self.g.turn.number = 0;
        self.g.begin_turn(PlayerId(0), false);
        Ok(())
    }

    fn place(&mut self, p: &Placement) -> Result<(), String> {
        let (def, face) = find_card(&p.card)?;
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
            Where::Command => Zone::Command,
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
            self.g.events.clear();
            self.g.pending_triggers.clear();
            self.g.recompute();
            id
        } else {
            mtg_engine::testing::place_card(&mut self.g, owner, def, zone)
        };
        if let Some(l) = &p.label {
            self.script().labels.insert(l.clone(), id);
        }
        Ok(())
    }

    /// Plays until `step` of turn `turn` has ended (`Untap`: until the turn would begin).
    fn run_until(&mut self, turn: u32, step: Step) {
        for _ in 0..MAX_STEPS {
            if self.g.result.is_some() {
                return;
            }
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
                return;
            } else if t.number == turn && t.step == step && t.stage == Stage::End {
                if step != Step::Cleanup {
                    self.g.advance();
                }
                return;
            }
            if self.g.turn.stage == Stage::Priority {
                self.g.settle();
                if self.g.result.is_some() {
                    return;
                }
                if let Some(p) = self.g.turn.priority {
                    self.priority(p);
                    continue;
                }
            }
            self.g.advance();
        }
        self.failures.push("the game is stuck".into());
    }

    fn at(&self) -> String {
        format!("T{} {:?}", self.g.turn.number, self.g.turn.step)
    }

    fn fail(&mut self, what: String) {
        let at = self.at();
        self.failures.push(format!("{at} {what}"));
    }

    /// `p` has priority: what they do in this step next.
    fn priority(&mut self, p: PlayerId) {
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
                Act::AddCounters { name, kind, n } => {
                    self.script().players[p.idx()].acts.remove(i);
                    match self.permanents(None, Some(name)).first() {
                        Some(id) => {
                            let id = *id;
                            self.g.add_counters(Entity::Object(id), kind, *n, None);
                            self.g.flush_events();
                            self.g.settle();
                        }
                        None => self.fail(format!("no {name} to put counters on")),
                    }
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
                Act::Attack { .. } | Act::NoAttack | Act::Block { .. } | Act::NoBlock => {
                    i += 1;
                    continue;
                }
                Act::PlayLand { card } => {
                    self.script().players[p.idx()].acts.remove(i);
                    let acts = self.g.legal_actions(p);
                    let a = self.land(p, card, &acts);
                    self.take(p, a, format!("play {card}"), vec![]);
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
                    let a = self.cast(p, card, how.as_deref(), &acts);
                    self.script().players[p.idx()].casting = Some(card.clone());
                    let how = how
                        .as_deref()
                        .map(|h| format!(" ({h})"))
                        .unwrap_or_default();
                    self.take(p, a, format!("cast {card}{how}"), targets.clone());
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
                    self.script().players[p.idx()].acts.remove(i);
                    let a = self.ability(p, source.as_deref(), ability, *mana);
                    let what = match source {
                        Some(s) => format!("activate {s}: {ability}"),
                        None => format!("activate {ability}"),
                    };
                    if a.is_none() && *mana {
                        // Sources try mana abilities they may not have.
                        let at = self.at();
                        self.script().notes.push(format!("{at} {p}: can't {what}"));
                        continue;
                    }
                    self.take(p, a, what, targets.clone());
                    return;
                }
            }
        }
        self.g.take_action(p, Action::Pass);
    }

    /// Takes an action with its targets, or records that it can't be taken.
    fn take(&mut self, p: PlayerId, a: Option<Action>, what: String, targets: Vec<Target>) {
        let at = self.at();
        let Some(a) = a else {
            self.fail(format!("{p} can't {what}"));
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
        {
            let mut s = self.script();
            s.trace.push(format!("{at} {p}: {what}"));
            let q = &mut s.players[p.idx()];
            let mut modes = Vec::new();
            for t in targets {
                match t {
                    Target::Mode(m) => modes.push(Say::Number(m as i64)),
                    t => q.given.push(t),
                }
            }
            q.modes.splice(0..0, modes);
        }
        let before = self.g.actions_taken;
        let done = self.g.perform_action(p, a.clone());
        match done {
            Ok(()) => {
                self.g.turn.passes = 0;
                self.g.turn.priority = Some(p);
            }
            Err(e) => self.fail(format!("{p} can't {what}: {}", e.0)),
        }
        let _ = before;
        let mut s = self.script();
        let left = std::mem::take(&mut s.players[p.idx()].given);
        if !left.is_empty() {
            s.notes
                .push(format!("{at} {p}: {what}: targets not asked for: {left:?}"));
        }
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
            Some(When::NotOnStack(t)) => on(t).is_empty(),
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
        acts.iter()
            .find(|a| matches!(a, Action::PlayLand { card: c } if self.named(*c, card)))
            .cloned()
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
    ) -> Option<Action> {
        // An alternative cost the player's next answer names.
        let named = match self.script().players[p.idx()].choices.first() {
            Some(Say::Pick(v)) => v.first().and_then(|t| {
                let t = t
                    .strip_prefix("Cast with ")
                    .or_else(|| t.strip_prefix("Cast "))?;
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
            let face = if by_label {
                self.named(*c, card)
            } else {
                names.iter().any(|(n, _)| n.eq_ignore_ascii_case(card))
                    || self.g.obj(*c).chars.name.eq_ignore_ascii_case(card)
            };
            if !face {
                continue;
            }
            let way = method_name(method).or_else(|| names.iter().find_map(|(_, t)| *t));
            let score = match (how, &named) {
                (Some(h), _) => match &way {
                    Some(w) if same_way(w, h) => 10,
                    _ => continue,
                },
                (None, Some(t)) if t.starts_with("no alternative cost") => match method {
                    CastMethod::Normal | CastMethod::Half(_) => 10,
                    _ => 1,
                },
                (None, Some(t)) => {
                    let by_name =
                        way.is_some_and(|w| t.to_lowercase().starts_with(&w.to_lowercase()));
                    match method {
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
            let a = self.cast(p, c, how, &acts);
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
        let abilities = self.g.activatable_abilities(p);
        for (src, a) in &abilities {
            if mana != a.is_mana_ability() && mana {
                continue;
            }
            if source.is_some_and(|n| !self.named(*src, n)) {
                continue;
            }
            let name = self.g.obj(*src).chars.name.to_string();
            let mut f = text::ability_fit(want, a, &name);
            // The keyword it comes from: "Equip legendary creature {3}", "Slivercycling {3}".
            if f == 0 {
                let mana = |c: Option<&mtg_engine::ability::Cost>| c.and_then(|c| c.mana.clone());
                let own = match &a.kind {
                    AbilityKind::Activated(x) => mana(Some(&x.cost)),
                    _ => None,
                };
                let o = self.g.obj(*src);
                f = o
                    .chars
                    .abilities
                    .iter()
                    .map(|x| match &x.kind {
                        AbilityKind::Keyword(k)
                            if a.text.starts_with(k.kind.name())
                                && mana(k.cost.as_ref()) == own =>
                        {
                            text::ability_fit(want, x, &name)
                        }
                        _ => 0,
                    })
                    .max()
                    .unwrap_or(0);
            }
            if f == 0 {
                let printed = self.printed(*src);
                f = text::after_ability_word(want, &printed)
                    .map_or(0, |w| text::ability_fit(&w, a, &name));
            }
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
                        SpecialAction::Other { name, .. } => name.to_lowercase(),
                        _ => String::new(),
                    };
                    let src_ok = match (source, sp.object()) {
                        (Some(n), Some(o)) => self.named(o, n),
                        (Some(_), None) => false,
                        _ => true,
                    };
                    let is = begins(&w, &word);
                    // "{2}{U}: Turn this face-down permanent face up."
                    let low = want.to_lowercase();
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
                            if src_ok {
                                offer(f, a.clone());
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        best.map(|(_, a)| a)
    }

    /// Actions, attacks and blocks that never happened, and answers nobody asked for.
    fn all_used(&mut self) {
        let (left, unused) = {
            let s = self.script();
            let left: Vec<String> = s
                .players
                .iter()
                .enumerate()
                .flat_map(|(i, p)| {
                    p.acts.iter().map(move |q| {
                        format!(
                            "P{i} never did (T{} {:?}): {}",
                            q.turn,
                            q.step,
                            describe(&q.act)
                        )
                    })
                })
                .collect();
            let unused: Vec<String> = s
                .players
                .iter()
                .enumerate()
                .flat_map(|(i, p)| {
                    p.targets
                        .iter()
                        .map(move |x| format!("P{i} was never asked for target {x:?}"))
                        .chain(
                            p.modes
                                .iter()
                                .map(move |x| format!("P{i} was never asked for mode {x:?}")),
                        )
                        .chain(
                            p.choices
                                .iter()
                                .map(move |x| format!("P{i} was never asked for {x:?}")),
                        )
                })
                .collect();
            (left, unused)
        };
        self.failures.extend(left);
        let mut s = self.script();
        s.notes.extend(unused);
        for p in s.players.iter_mut() {
            p.acts.clear();
            p.targets.clear();
            p.modes.clear();
            p.choices.clear();
        }
    }

    // ------------------------------------------------------------------
    // Checks
    // ------------------------------------------------------------------

    /// Phased-in permanents of a player (or anyone) with a name (or any).
    fn permanents(&self, who: Option<Seat>, name: Option<&Name>) -> Vec<ObjectId> {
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
                    self.named(**id, n)
                        || (o.face_down
                            && o.card.as_ref().is_some_and(|c| {
                                c.faces.iter().any(|f| f.chars.name.eq_ignore_ascii_case(n))
                            }))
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

    fn check(&mut self, c: &Check) -> Checked {
        if self.g.dirty {
            self.g.recompute();
        }
        let g = &self.g;
        let pl = |s: Seat| g.player(seat(s));
        let of = |n: &Option<Name>| n.as_deref().map(|n| format!(" {n:?}")).unwrap_or_default();
        match c {
            Check::Life(s, n) => same(format!("P{s} life"), *n, pl(*s).life),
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
                all,
                base,
            } => {
                let v = self.permanents(Some(*s), Some(name));
                let got: Vec<(i32, i32)> = v
                    .iter()
                    .map(|id| {
                        let o = g.obj(*id);
                        if *base {
                            (
                                o.base_pt.0.unwrap_or_else(|| o.power()),
                                o.base_pt.1.unwrap_or_else(|| o.toughness()),
                            )
                        } else {
                            (o.power(), o.toughness())
                        }
                    })
                    .collect();
                let want = (*power, *toughness);
                let ok = if *all {
                    !got.is_empty() && got.iter().all(|x| *x == want)
                } else {
                    got.contains(&want)
                };
                if ok {
                    return Ok(());
                }
                Err(format!(
                    "P{s} {name:?} power/toughness: expected {want:?}, got {got:?}"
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
                let id = *v.last().ok_or_else(|| format!("no permanent {name:?}"))?;
                same(
                    format!("{name:?} has {keyword:?}"),
                    *has,
                    has_keyword(g, id, keyword)?,
                )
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
                let o = g.obj(self.one(*s, name)?);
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
                let ok = colors.chars().all(|c| got(c) == *has);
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
                let got =
                    g.can_attack(id) && g.can_attack_target(id, Entity::Player(seat(*defender)));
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
                        Where::Command => z == Zone::Command,
                    }
                });
                same(format!("@{label} in {zone:?}"), *is, got)
            }
        }
    }

    /// The Oracle text of an object's card.
    fn printed(&self, id: ObjectId) -> String {
        match &self.g.obj(id).card {
            Some(c) => c
                .faces
                .iter()
                .map(|f| f.chars.rules_text.to_string())
                .collect::<Vec<_>>()
                .join("\n"),
            None => String::new(),
        }
    }

    fn playable(&mut self, p: PlayerId, want: &str) -> bool {
        if let Some(c) = want.strip_prefix("Cast ") {
            let (c, how) = split_how(c);
            let acts = self.g.legal_actions(p);
            let saved = std::mem::take(&mut self.script().players[p.idx()].choices);
            let mut a = self.cast(p, c, how, &acts);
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
                a = full.and_then(|n| self.cast(p, &n, None, &acts));
            }
            self.script().players[p.idx()].choices = saved;
            // (The engine's own list is optimistic: what can't be completed isn't playable.)
            return a.is_some_and(|a| mtg_api::legal::can_take(&self.g, p, &a));
        }
        if want.starts_with("Play ") {
            return self.ability(p, None, want, false).is_some();
        }
        let (source, want) = match want.strip_prefix('@').and_then(|w| w.split_once(' ')) {
            Some((l, w)) => (Some(format!("@{l}")), w),
            None => (None, want),
        };
        self.ability(p, source.as_deref(), want, false).is_some()
            || self.ability(p, source.as_deref(), want, true).is_some()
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
fn has_keyword(g: &Game, id: ObjectId, keyword: &str) -> Result<bool, String> {
    let o = g.obj(id);
    let want = keyword.to_lowercase();
    if let Some(k) = KeywordKind::from_name(&want) {
        return Ok(o.chars.has_keyword(k));
    }
    let kind = KeywordKind::ALL
        .iter()
        .find(|k| want.starts_with(&format!("{} ", k.name().to_lowercase())))
        .or_else(|| want.ends_with("walk").then_some(&KeywordKind::Landwalk))
        .ok_or_else(|| format!("unknown keyword {keyword:?}"))?;
    if let Some(q) = want.strip_prefix("protection from ") {
        if let Some(f) = mtg_engine::oracle::keywords::protection_filter(q) {
            return Ok(o.chars.abilities.iter().any(|a| {
                matches!(&a.kind, AbilityKind::Keyword(k) if k.kind == KeywordKind::Protection
                    && mtg_engine::keywords::has_quality(k, Some(&f)))
            }));
        }
    }
    Ok(o.chars.abilities.iter().any(|a| {
        matches!(&a.kind, AbilityKind::Keyword(k) if k.kind == *kind)
            && text::plain(&text::ability(a), &[]).contains(&want)
    }))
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

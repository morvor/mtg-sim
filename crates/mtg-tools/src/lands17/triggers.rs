//! Check (b): triggered abilities that went on the stack in Arena and not here, or here and
//! not in Arena.
//!
//! What a half-turn's columns tell happened is played in our engine, one event at a time: the
//! upkeep, each land played and spell cast, the beginning of combat, the attack, the deaths,
//! the end step. The order within a turn isn't told, so each is played on two boards, the
//! earliest and the latest it may have been: what triggers on both *should have been listed*
//! among the abilities the player had on the stack; what triggers on one *may have been*. An
//! ability listed that no event could have put there, and that only one card there has, is one
//! our engine would have missed.

use super::board::{self, place, Board, Card, World, FACE_DOWN};
use super::combat::{before_combat, fights, find};
use super::explore::explore;
use super::texts;
use super::{Seen, Spot};
use mtg_engine::ability::{AbilityKind, LibraryPosition};
use mtg_engine::card::{card, CardDef};
use mtg_engine::decision::Action;
use mtg_engine::events::MoveCause;
use mtg_engine::game::Game;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kw::crew::CrewRecord;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Characteristics, StackKind, Zone};
use mtg_engine::replacement::{EtbInfo, MoveEv};
use mtg_engine::turn::{Stage, Step};
use mtg_engine::types::*;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::Arc;

/// What happened when an ability of ours triggered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum When {
    Upkeep,
    FirstMain,
    Land,
    Cast,
    BeginCombat,
    Attack,
    Death,
    EndStep,
}

/// An ability of a card: the card's id and the ability's key.
type Which = (u32, String);

/// What is counted for an ability of ours.
#[derive(Clone, Debug, Default)]
pub struct Ours {
    /// Half-turns in which it should have triggered.
    pub due: usize,
    /// Those in which it's listed.
    pub listed: usize,
    /// Those in which it isn't, but an ability without a text is.
    pub perhaps: usize,
    pub missing: Seen,
    /// How often it was due when nothing else of the player's could have triggered, and was
    /// missing then. Triggers that go on the stack together are left out of older files.
    pub alone: (usize, usize),
    /// By file, how often it was due.
    pub files: BTreeMap<String, usize>,
    pub at: BTreeSet<When>,
}

/// What is counted for a listed ability that a card there has.
#[derive(Clone, Debug, Default)]
pub struct Theirs {
    pub listed: usize,
    /// Nothing that happened would have triggered it here.
    pub unexplained: Seen,
}

#[derive(Clone, Debug, Default)]
pub struct Triggers {
    pub ours: BTreeMap<Which, Ours>,
    /// By card, our ability and Arena's id.
    pub theirs: BTreeMap<(u32, String, u32), Theirs>,
    /// Triggered abilities of ours for which Arena's list has no id: how often due.
    pub no_id: BTreeMap<Which, usize>,
    pub half_turns: usize,
    /// What this check says nothing about, by why: abilities listed, and how many of them
    /// triggered here too; abilities due, and how many of them were listed.
    pub not_judged: BTreeMap<&'static str, (usize, usize)>,
    /// By file: how often an ability of a permanent that only says it enters was due, and
    /// not listed (no ability without a text being listed). What the data leaves out by itself.
    pub plain: BTreeMap<String, (usize, usize)>,
    /// By file: how often an ability was due alone and missing then, and how often with
    /// others and missing then.
    pub company: BTreeMap<String, [usize; 4]>,
    /// How many half-turns each card was looked at in.
    looked: BTreeMap<u32, usize>,
}

impl Ours {
    /// How often it would be missing if the data left it out as often as abilities of
    /// permanents that enter.
    pub fn expected(&self, plain: &BTreeMap<String, (usize, usize)>) -> f64 {
        let share = |f: &String| {
            let (due, not) = plain.get(f).copied().unwrap_or_default();
            not as f64 / due.max(1) as f64
        };
        self.files.iter().map(|(f, n)| share(f) * *n as f64).sum()
    }
}

impl Triggers {
    pub fn merge(&mut self, o: Triggers) {
        for (k, v) in o.ours {
            let e = self.ours.entry(k).or_default();
            e.due += v.due;
            e.listed += v.listed;
            e.perhaps += v.perhaps;
            e.missing.merge(v.missing);
            e.alone = (e.alone.0 + v.alone.0, e.alone.1 + v.alone.1);
            e.at.extend(v.at);
            for (f, n) in v.files {
                *e.files.entry(f).or_default() += n;
            }
        }
        for (k, v) in o.theirs {
            let e = self.theirs.entry(k).or_default();
            e.listed += v.listed;
            e.unexplained.merge(v.unexplained);
        }
        for (k, n) in o.no_id {
            *self.no_id.entry(k).or_default() += n;
        }
        for (k, v) in o.company {
            let e = self.company.entry(k).or_default();
            (0..4).for_each(|i| e[i] += v[i]);
        }
        for (k, (n, here)) in o.not_judged {
            let e = self.not_judged.entry(k).or_default();
            (e.0, e.1) = (e.0 + n, e.1 + here);
        }
        for (k, (due, not)) in o.plain {
            let e = self.plain.entry(k).or_default();
            (e.0, e.1) = (e.0 + due, e.1 + not);
        }
        self.half_turns += o.half_turns;
    }
}

/// The triggered abilities of a card, by key.
pub fn triggered(c: &Card) -> Vec<String> {
    let Some(ch) = c.chars() else { return vec![] };
    (ch.abilities.iter())
        .filter(|a| matches!(a.kind, AbilityKind::Triggered(_)))
        .map(|a| texts::fold(&a.text))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// The kinds of events played, by how a triggered ability of the permanent itself begins: for
/// the others, that nothing here triggered it says nothing.
fn played(key: &str) -> bool {
    [
        "when ~ enters",
        "when you cast ~",
        "when you cast this spell",
        "whenever you cast a",
        "whenever ~ attacks",
        "when ~ dies",
        "whenever ~ enters or attacks",
        "when ~ enters or dies",
        "whenever you attack",
        "at the beginning of your upkeep",
        "at the beginning of each upkeep",
        "at the beginning of your first main phase",
        "at the beginning of your end step",
        "at the beginning of each end step",
        "at the beginning of combat on your turn",
        "whenever a land you control enters",
    ]
    .iter()
    .any(|p| key.starts_with(p))
}

/// A trigger seen: whose ability, which.
type Fired = (usize, Which);

/// Follows the abilities that go on the stack.
#[derive(Clone)]
struct Watch<'a> {
    world: &'a World,
    placed: BTreeMap<ObjectId, u32>,
    seen: HashSet<ObjectId>,
    fired: Vec<Fired>,
}

impl<'a> Watch<'a> {
    fn new(world: &'a World, b: &Board) -> Self {
        Watch {
            world,
            placed: b.placed.iter().map(|(_, id, o)| (*o, *id)).collect(),
            seen: b.t.g.stack.iter().copied().collect(),
            fired: vec![],
        }
    }
    /// Notes the triggered abilities put on the stack since the last time.
    fn look(&mut self, g: &Game) {
        for x in &g.stack {
            if !self.seen.insert(*x) {
                continue;
            }
            let o = g.obj(*x);
            let Some(StackKind::Triggered { source, ability }) =
                o.stack.as_ref().map(|i| i.kind.clone())
            else {
                continue;
            };
            let mut src = Some(source);
            for _ in 0..8 {
                let Some(s) = src else { break };
                if let Some(id) = self.placed.get(&s) {
                    // Not one it was given.
                    let key = texts::fold(&ability.text);
                    if triggered(&self.world.card(*id)).contains(&key) {
                        self.fired.push((o.controller.idx(), (*id, key)));
                    }
                    break;
                }
                src = g.obj(s).prev;
            }
        }
    }
}

/// What triggered on the earliest and on the latest board.
#[derive(Default)]
struct Findings {
    /// The Rooms there: nothing of theirs is firm.
    rooms: BTreeSet<u32>,
    firm: Vec<(Fired, When)>,
    may: BTreeSet<Fired>,
    /// Whether a turn with what no column tells was played too.
    eventful: bool,
}

/// Whether a card is a whole Room: which of its doors were unlocked isn't told.
fn whole_room(c: &Card) -> bool {
    c.chars().is_some_and(|ch| ch.has_subtype("Room")) && c.name == c.full_name()
}

impl Findings {
    /// `runs`: what triggered in each way the event may have gone.
    fn add(&mut self, runs: Vec<Vec<Fired>>, when: When) {
        let Some(first) = runs.first() else { return };
        for f in first.iter().collect::<BTreeSet<_>>() {
            if runs.iter().all(|r| r.contains(f)) && !self.rooms.contains(&f.1 .0) {
                self.firm.push((f.clone(), when));
            }
        }
        self.may.extend(runs.into_iter().flatten());
    }
}

/// Runs to the named step from the one the board is at.
fn step_to(world: &World, b: &Board, step: Step) -> Vec<Fired> {
    let mut w = Watch::new(world, b);
    explore(
        &b.t.g,
        1,
        |g| {
            g.run_until(60, |g| {
                g.turn.step == step && g.turn.stage == Stage::Priority
            });
            g.settle();
        },
        |g, _| {
            w.look(g);
            false
        },
    );
    w.fired
}

/// Casts a card in hand, and lets it resolve: what triggered each way it may have gone.
/// `mana`: what was paid, when that's known. `from`: the board's game, or a later one.
fn cast(
    world: &World,
    b: &Board,
    from: &Game,
    p: usize,
    card: &Card,
    mana: Option<u32>,
) -> Vec<Vec<Fired>> {
    let Some(def) = &card.def else { return vec![] };
    let me = PlayerId(p as u8);
    let mut g = from.clone();
    let x = place(&mut g, me, def.clone(), Zone::Hand(me));
    for t in ManaType::ALL {
        g.players[p].mana_pool.add_type(t, 4);
    }
    g.turn.priority = Some(me);
    g.recompute();
    let several = def.faces.len() > 1;
    let choices = mana.is_some();
    let mut runs: Vec<(u32, Vec<Fired>)> = Vec::new();
    let ways: Vec<CastMethod> = (g.legal_actions(me).into_iter())
        .filter_map(|a| match a {
            Action::Cast { card, method } if card == x => Some(method),
            _ => None,
        })
        .collect();
    for method in ways.into_iter().take(4) {
        let act = |g: &mut Game| {
            let mut w = Watch::new(world, b);
            w.placed.insert(x, card.id);
            let spell = g.cast_spell(me, x, method.clone()).ok()?;
            if several && g.obj(spell).chars.name != card.name {
                return None;
            }
            let paid = g.players[p].mana_spent_this_turn;
            g.settle();
            w.look(g);
            for _ in 0..12 {
                if !g.stack.contains(&spell) {
                    break;
                }
                g.resolve_top();
                g.settle();
                w.look(g);
            }
            Some((paid, w.fired))
        };
        let budget = if choices { 16 } else { 6 };
        explore(&g, budget, act, |_, r| {
            runs.extend(r);
            true
        });
    }
    if let Some(m) = mana {
        if runs.iter().any(|(n, _)| *n == m) {
            runs.retain(|(n, _)| *n == m);
        }
    }
    runs.into_iter().map(|(_, f)| f).collect()
}

fn deaths(world: &World, b: &Board, dead: &[Vec<ObjectId>]) -> Vec<Vec<Fired>> {
    let mut out = Vec::new();
    for group in dead {
        let mut w = Watch::new(world, b);
        explore(
            &b.t.g,
            1,
            |g| {
                g.destroy_all(group.clone(), None, true);
                g.settle();
            },
            |g, _| {
                w.look(g);
                false
            },
        );
        out.push(w.fired);
    }
    out
}

/// Puts the cards known to be there into the graveyards, and one of each type.
fn fill_graveyards(world: &World, s: &Spot, b: &mut Board) {
    for p in 0..2 {
        let pl = PlayerId(p as u8);
        let known = s.graveyards[p]
            .iter()
            .filter_map(|x| world.card(*x).def.clone());
        let types = ["Ornithopter", "Pacifism", "Shock", "Divination", "Forest"].map(card);
        for d in known.chain(types) {
            place(&mut b.t.g, pl, d, Zone::Graveyard(pl));
        }
    }
    b.t.g.recompute();
}

/// Keeps what nothing says left the battlefield from leaving it here: attaches each Aura to
/// something it can enchant (a permanent put there for that, or the first there is), and
/// gives counters to a creature that lives by them.
pub fn steady(b: &mut Board) {
    let g = &mut b.t.g;
    g.recompute();
    let there: Vec<ObjectId> = g.battlefield.to_vec();
    let mut dummy: [Option<ObjectId>; 2] = [None, None];
    for x in &there {
        let o = g.obj(*x);
        let p = o.controller;
        if o.is_creature() && o.chars.toughness.unwrap_or(0) <= 0 {
            let o = &mut g.objects[x.0 as usize];
            *o.counters.entry(counters::PLUS1.into()).or_insert(0) += 2;
            g.dirty = true;
        } else if o.chars.has_subtype("Aura") && o.attached_to.is_none() {
            let d = *dummy[p.idx()].get_or_insert_with(|| {
                place(g, p, Arc::new(CardDef::custom(tree())), Zone::Battlefield)
            });
            g.recompute();
            let first = (std::iter::once(d)
                .chain(there.iter().copied())
                .map(Entity::Object))
            .chain([Entity::Player(PlayerId(1 - p.0)), Entity::Player(p)])
            .find(|e| mtg_engine::attach::can_attach(g, *x, *e));
            if let Some(e) = first {
                g.attach(*x, e);
            }
        }
    }
    g.recompute();
    g.events.clear();
}

/// The name of a permanent that is only there for Auras.
pub const STAND_IN: &str = "a stand-in";

/// A land and artifact that is a creature, for Auras.
fn tree() -> Characteristics {
    let mut ch = Characteristics {
        name: STAND_IN.into(),
        rules_text: Arc::from(""),
        power: Some(0),
        toughness: Some(20),
        ..Default::default()
    };
    for t in [CardType::Creature, CardType::Land, CardType::Artifact] {
        ch.card_types.insert(t);
    }
    ch
}

/// Whether an ability asks for something no column tells: what happened in the turn, what
/// is tapped or saddled, whether a Case is solved.
pub fn untold(key: &str) -> bool {
    [
        " if ",
        " while ",
        " unless ",
        " this turn",
        " tapped ",
        " crewed ",
        "enchanted",
    ]
    .iter()
    .any(|w| key.contains(w))
        || key.starts_with("to solve")
}

/// Whether an ability asks for what happened in the turn ("if you attacked this turn"). One
/// that only does something for it ("target creature can't block this turn") doesn't.
fn of_the_turn(key: &str) -> bool {
    let before = key.split_once(" this turn").map(|(before, _)| before);
    before.is_some_and(|b| b.contains(" if ")) || key.starts_with("to solve")
}

/// Whether nothing played here can trigger an ability, whatever our engine does: one about
/// a spell on the stack, a battle attacked, the turn before, or a choice as it entered.
pub fn unplayed(key: &str) -> bool {
    [
        "target spell",
        "target instant or sorcery spell",
        "attacks a battle",
        "last turn",
        "return ~ from your graveyard",
    ]
    .iter()
    .any(|w| key.contains(w))
}

/// The same ability worded differently: most words the same, and no number another.
fn reworded(key: &str, text: &str) -> bool {
    let other = texts::key(text, "CARDNAME", &texts::creature());
    let numbers = |k: &str| {
        let mut v: Vec<String> = (k.split(' '))
            .filter(|w| w.contains(|c: char| c.is_ascii_digit() || c == '{'))
            .map(str::to_string)
            .collect();
        v.sort();
        v
    };
    texts::likeness(key, &other) >= 0.7 && numbers(key) == numbers(&other)
}

/// Plays a turn in which a lot happens, for abilities that ask for what did: life gained and
/// lost, cards drawn and discarded, spells cast, permanents that came and left, creatures
/// tapped and with counters, Mounts saddled, and the attack. What may trigger then, at the
/// end step too; and the cards cast after all that.
fn eventful(world: &World, s: &Spot, b: &Board) -> Vec<Fired> {
    let t = s.now;
    let a = PlayerId(t.active as u8);
    let you = PlayerId(1 - a.0);
    let start = Watch::new(world, b);
    let mut g = b.t.g.clone();
    let mut extra = Vec::new();
    for p in [a, you] {
        for _ in 0..12 {
            place(&mut g, p, card("Forest"), Zone::Library(p));
        }
        for _ in 0..6 {
            extra.push((
                p,
                place(&mut g, p, card("Grizzly Bears"), Zone::Battlefield),
            ));
        }
        for t in ManaType::ALL {
            g.players[p.idx()].mana_pool.add_type(t, 8);
        }
    }
    for id in &t.attacked {
        // A Vehicle that attacked was crewed, a land animated.
        for (_, _, o) in b
            .placed
            .iter()
            .filter(|(p, x, _)| *p == t.active && x == id)
        {
            fights(&mut g, *o);
            g.objects[o.0 as usize].saddled = true;
            for keyword in [KeywordKind::Saddle, KeywordKind::Crew] {
                g.history.crewed.push(CrewRecord {
                    vehicle: *o,
                    creature: extra[4].1,
                    chars: Box::new(g.obj(extra[4].1).chars.clone()),
                    keyword,
                });
            }
        }
    }
    g.recompute();
    let of = |p: PlayerId| -> Vec<ObjectId> {
        (extra.iter().filter(|(q, _)| *q == p).map(|(_, x)| *x)).collect()
    };
    let mut out = Vec::new();
    explore(
        &g,
        1,
        |g| {
            let mut w = start.clone();
            for p in [a, you] {
                let mine = of(p);
                g.gain_life(p, 1);
                g.lose_life(p, 1);
                g.draw_cards(p, 2);
                let c = place(g, p, card("Shock"), Zone::Hand(p));
                g.discard(p, c, None);
                g.sacrifice(mine[0], p);
                g.destroy(mine[1], None);
                g.move_object(mine[2], Zone::Hand(p), MoveCause::Effect, Some(p));
                for name in ["Forest", "Grizzly Bears", "Ornithopter", "Grizzly Bears"] {
                    let c = place(g, p, card(name), Zone::Exile);
                    g.move_object(c, Zone::Battlefield, MoveCause::Effect, Some(p));
                }
                g.add_counters(mine[3].into(), counters::PLUS1, 1, None);
                g.tap(mine[3]);
                g.tap(mine[4]);
                g.settle();
                w.look(g);
                for name in ["Shock", "Divination", "Serra Angel"] {
                    let c = place(g, p, card(name), Zone::Hand(p));
                    g.turn.priority = Some(p);
                    g.recompute();
                    let active = std::mem::replace(&mut g.turn.active, p);
                    let _ = g.cast_spell(p, c, CastMethod::Normal);
                    g.turn.active = active;
                    g.settle();
                    w.look(g);
                    for _ in 0..40 {
                        if g.stack.is_empty() {
                            break;
                        }
                        g.resolve_top();
                        g.settle();
                        w.look(g);
                    }
                }
            }
            w
        },
        |before, mut w| {
            // The cards cast, after all that.
            for p in 0..2 {
                for id in t.cast(p) {
                    let card = world.card(id);
                    if triggered(&card).iter().any(|k| untold(k)) {
                        let runs = cast(world, b, before, p, &card, None);
                        w.fired.extend(runs.into_iter().flatten());
                    }
                }
            }
            let mut turn = before.clone();
            for p in turn.players.iter_mut() {
                p.mana_pool.empty();
            }
            let attackers: Vec<ObjectId> = (find(b, t.active, &t.attacked).into_iter().flatten())
                .chain([extra[5].1])
                .filter(|x| turn.is_live(*x) && turn.obj(*x).zone == Zone::Battlefield)
                .collect();
            let decl = attackers.iter().map(|x| (*x, Entity::Player(you)));
            let decl: Vec<_> = decl.collect();
            super::explore::through_turn(&turn, decl, |g| w.look(g));
            out = w.fired;
            false
        },
    );
    out
}

/// Plays a half-turn's events: those some ability there could be waiting for.
/// `looked_at`: the cards it is played for.
fn play(world: &World, s: &Spot, looked_at: &BTreeSet<u32>) -> Findings {
    let t = s.now;
    let a = t.active;
    let keys: BTreeSet<String> = (0..2)
        .flat_map(|p| around(s, p))
        .flat_map(|x| triggered(&world.card(x)))
        .collect();
    let waits = |words: &[&str]| keys.iter().any(|k| words.iter().any(|w| k.contains(w)));
    let others = keys.iter().any(|k| !k.starts_with("at the beginning"));
    let mut f = Findings::default();
    f.rooms = (0..2)
        .flat_map(|p| around(s, p))
        .filter(|x| whole_room(&world.card(*x)))
        .collect();
    let earlier = [0, 1].map(|p| s.before.board(p).collect::<Vec<u32>>());
    let later = [0, 1].map(|p| t.board(p).collect::<Vec<u32>>());
    // Everything there before or after, for what may have triggered.
    let union = [0, 1].map(|p| {
        let mut v = earlier[p].clone();
        for (x, n) in board::counts(later[p].iter().copied()) {
            let had = v.iter().filter(|y| **y == x).count();
            v.extend(std::iter::repeat_n(x, n.saturating_sub(had)));
        }
        v
    });
    // The graveyards are empty on the earlier board and full on the others.
    let on = |of: &[Vec<u32>; 2], step| {
        let mut b = board::build(world, [&of[0], &of[1]], s.before.life, a, step);
        if !std::ptr::eq(of, &earlier) {
            fill_graveyards(world, s, &mut b);
        }
        steady(&mut b);
        b
    };
    let fight = |step| {
        let mut b = before_combat(world, s, step);
        steady(&mut b);
        b
    };
    if waits(&["upkeep"]) {
        let early = on(&earlier, Step::Untap);
        f.add(vec![step_to(world, &early, Step::Upkeep)], When::Upkeep);
    }
    if waits(&["first main phase"]) {
        let early = on(&earlier, Step::Draw);
        f.add(
            vec![step_to(world, &early, Step::PrecombatMain)],
            When::FirstMain,
        );
    }

    // A board without one of a card.
    let without = |id: u32| {
        let mut v = later.clone();
        if let Some(i) = v[a].iter().position(|x| *x == id) {
            v[a].remove(i);
        }
        v
    };
    for id in t.lands_played.iter().filter(|_| others) {
        let card = world.card(*id);
        let Some(def) = &card.def else { continue };
        let mut runs = Vec::new();
        for of in [&earlier, &without(*id)] {
            let b = on(of, Step::PrecombatMain);
            let me = PlayerId(a as u8);
            let mut g = b.t.g.clone();
            let x = place(&mut g, me, def.clone(), Zone::Hand(me));
            g.recompute();
            let mut w = Watch::new(world, &b);
            w.placed.insert(x, *id);
            explore(
                &g,
                1,
                |g| {
                    let _ = g.perform_action(me, Action::PlayLand { card: x });
                    g.settle();
                },
                |g, _| {
                    w.look(g);
                    false
                },
            );
            runs.push(w.fired);
        }
        f.add(runs, When::Land);
    }
    for p in 0..2 {
        let spells = t.cast(p);
        for id in spells.iter().filter(|_| others) {
            let card = world.card(*id);
            let mana = super::costs::sample(world, s, p).map(|x| x.1);
            let mut runs = Vec::new();
            for of in [&earlier, &without(*id)] {
                let b = on(of, Step::PrecombatMain);
                runs.extend(cast(world, &b, &b.t.g, p, &card, mana));
            }
            // One that didn't stay may have been countered.
            let gone = t.killed_combat[p].iter().chain(&t.killed_other[p]);
            let whole = card.full_name();
            let seen = (t.board(p).chain(gone.copied()))
                .any(|x| x == *id || world.card(x).full_name() == whole);
            match seen || card.chars().is_some_and(|c| !c.is_permanent_type()) {
                true => f.add(runs, When::Cast),
                false => f.may.extend(runs.into_iter().flatten()),
            }
        }
    }
    // A card that came without being played or cast, so far as the columns tell.
    for p in 0..2 {
        let had = board::counts(
            (s.before.board(p))
                .chain(t.cast(p))
                .chain(t.lands_played.clone()),
        );
        let there = (t.board(p).chain(t.killed_combat[p].iter().copied()))
            .chain(t.killed_other[p].iter().copied());
        for (id, n) in board::counts(there) {
            let card = world.card(id);
            let Some(def) = card.def.as_ref().filter(|_| id != FACE_DOWN) else {
                continue;
            };
            if n <= had.get(&id).copied().unwrap_or(0) {
                continue;
            }
            let b = on(&earlier, Step::PrecombatMain);
            let me = PlayerId(p as u8);
            let mut g = b.t.g.clone();
            let x = place(&mut g, me, def.clone(), Zone::Exile);
            g.recompute();
            let mut w = Watch::new(world, &b);
            w.placed.insert(x, id);
            let back = card.face == 1 && def.layout.is_double_faced();
            let act = |g: &mut Game| {
                g.move_object_ev(MoveEv {
                    obj: x,
                    to: Zone::Battlefield,
                    pos: LibraryPosition::Top,
                    cause: MoveCause::Effect,
                    by: Some(me),
                    etb: EtbInfo {
                        transformed: back,
                        ..Default::default()
                    },
                    source: None,
                });
                g.settle();
            };
            explore(&g, 1, act, |g, _| {
                w.look(g);
                false
            });
            // (It may have been turned face up instead.)
            f.may.extend(w.fired);
        }
    }
    f.eventful = (looked_at.iter())
        .flat_map(|x| triggered(&world.card(*x)))
        .any(|k| untold(&k));
    if f.eventful {
        let b = on(&union, Step::PrecombatMain);
        f.may.extend(eventful(world, s, &b));
    }
    if waits(&["combat"]) {
        f.add(
            vec![
                step_to(world, &fight(Step::PrecombatMain), Step::BeginningOfCombat),
                step_to(
                    world,
                    &on(&earlier, Step::PrecombatMain),
                    Step::BeginningOfCombat,
                ),
                step_to(
                    world,
                    &on(&later, Step::PrecombatMain),
                    Step::BeginningOfCombat,
                ),
            ],
            When::BeginCombat,
        );
    }
    if !t.attacked.is_empty() && waits(&["attack"]) {
        let mut runs = Vec::new();
        let b = fight(Step::BeginningOfCombat);
        let attackers: Vec<ObjectId> = find(&b, a, &t.attacked).into_iter().flatten().collect();
        for full in [true, false] {
            let mut b = match full {
                true => fight(Step::BeginningOfCombat),
                false => on(&union, Step::BeginningOfCombat),
            };
            let attackers = match full {
                true => attackers.clone(),
                false => {
                    for (id, o) in t.attacked.iter().zip(find(&b, a, &t.attacked)) {
                        if o.is_none() {
                            b.put(a, &world.card(*id));
                        }
                    }
                    b.t.g.recompute();
                    find(&b, a, &t.attacked).into_iter().flatten().collect()
                }
            };
            attackers.iter().for_each(|x| fights(&mut b.t.g, *x));
            b.t.g.recompute();
            b.to_step(a, Step::BeginningOfCombat);
            runs.push(attack(world, &b, &attackers));
        }
        f.add(runs, When::Attack);
        // What combat does is not played: blocks and damage may trigger what was listed.
    }
    let mut b = fight(Step::PostcombatMain);
    // Each, and whether it died in combat.
    let mut dead: Vec<(ObjectId, bool)> = Vec::new();
    for p in 0..2 {
        let ids: Vec<u32> = (t.killed_combat[p].iter().chain(&t.killed_other[p]))
            .copied()
            .collect();
        let in_combat = t.killed_combat[p].len();
        for (i, (id, o)) in ids.iter().zip(find(&b, p, &ids)).enumerate() {
            let o = o.or_else(|| b.put(p, &world.card(*id)));
            dead.extend(o.map(|o| (o, i < in_combat)));
        }
    }
    if !dead.is_empty() && others {
        steady(&mut b);
        for (x, in_combat) in &dead {
            let mut groups = vec![vec![*x]];
            if dead.len() > 1 {
                groups.push(dead.iter().map(|d| d.0).collect());
            }
            let runs = deaths(world, &b, &groups);
            match in_combat {
                true => f.add(runs, When::Death),
                // It may have been exiled or returned instead.
                false => f.may.extend(runs.into_iter().flatten()),
            }
        }
    }
    if waits(&["end step"]) {
        let mut runs = Vec::new();
        for b in [
            &on(&later, Step::PostcombatMain),
            &fight(Step::PostcombatMain),
        ] {
            runs.push(step_to(world, b, Step::End));
        }
        f.add(runs, When::EndStep);
    }
    f
}

fn attack(world: &World, b: &Board, attackers: &[ObjectId]) -> Vec<Fired> {
    let mut w = Watch::new(world, b);
    let defender = Entity::Player(PlayerId(1 - b.t.g.turn.active.0));
    let decl: Vec<(ObjectId, Entity)> = attackers.iter().map(|x| (*x, defender)).collect();
    super::explore::with_attack(&b.t.g, decl, |g| w.look(g));
    w.fired
}

/// The cards of a player that were there at some time in the half-turn.
fn around(s: &Spot, p: usize) -> BTreeSet<u32> {
    let t = s.now;
    (s.before.board(p).chain(t.board(p)))
        .chain(t.cast(p))
        .chain(t.killed_combat[p].iter().copied())
        .chain(t.killed_other[p].iter().copied())
        .chain(t.attacked.iter().filter(|_| p == t.active).copied())
        .chain(t.blocking.iter().filter(|_| p != t.active).copied())
        .collect()
}

/// Whether an ability that was due is the only one of the player's that could have triggered:
/// one card with it, no other ability that fired here or is listed, and no two deaths.
#[allow(clippy::too_many_arguments)]
fn is_alone(
    world: &World,
    f: &Findings,
    p: usize,
    which: &Which,
    at: &BTreeSet<When>,
    t: &super::HalfTurn,
    there: &BTreeSet<u32>,
    listed: &BTreeSet<u32>,
) -> bool {
    let fired = (f.firm.iter().map(|(x, _)| x)).chain(&f.may);
    let others = fired.filter(|(q, x)| *q == p && x != which).count();
    let copies = (t.board(p).chain(t.killed_combat[p].iter().copied()))
        .filter(|x| *x == which.0)
        .count();
    let ids = world.ability_ids(&which.1);
    let heard = listed.iter().filter(|x| !ids.contains(x)).any(|x| {
        let text = world.map.abilities.get(x);
        text.is_none_or(|t| t.contains("When") || t.contains("At the beginning"))
    });
    let deaths: usize = (t.killed_combat.iter().chain(&t.killed_other))
        .map(Vec::len)
        .sum();
    others == 0
        && copies <= 1
        && !heard
        && !(at.contains(&When::Death) && deaths > 1)
        && there.contains(&which.0)
}

/// Checks a half-turn, unless every card there with a triggered ability has been looked at
/// `enough` times.
pub fn check(world: &World, s: &Spot, out: &mut Triggers, enough: usize) {
    let there = [0, 1].map(|p| around(s, p));
    let fresh: BTreeSet<u32> = (there.iter().flatten().copied())
        .filter(|id| !triggered(&world.card(*id)).is_empty())
        .filter(|id| out.looked.get(id).copied().unwrap_or(0) < enough)
        .collect();
    // A card that has been on the battlefield since before tells less than one that came,
    // fought or died: so only those count as looked at.
    let t = s.now;
    let busy: BTreeSet<u32> = (0..2)
        .flat_map(|p| t.cast(p))
        .chain(t.attacked.iter().copied())
        .chain(t.killed_combat.iter().flatten().copied())
        .chain(t.killed_other.iter().flatten().copied())
        .filter(|id| fresh.contains(id))
        .collect();
    let idle = fresh.iter().filter(|id| {
        (triggered(&world.card(**id)).iter()).any(|k| k.starts_with("at the beginning"))
    });
    let counted: BTreeSet<u32> = busy.iter().copied().chain(idle.copied()).collect();
    if counted.is_empty() {
        return;
    }
    for id in &counted {
        *out.looked.entry(*id).or_default() += 1;
    }
    out.half_turns += 1;
    let f = play(world, s, &counted);
    for p in 0..2 {
        let listed: BTreeSet<u32> = t.abilities[p].iter().copied().collect();
        let no_text = listed.iter().any(|x| !world.map.abilities.contains_key(x));
        let firm: BTreeMap<&Which, BTreeSet<When>> = (f.firm.iter().filter(|((q, _), _)| *q == p))
            .fold(BTreeMap::new(), |mut m, (x, w)| {
                m.entry(&x.1).or_insert_with(BTreeSet::new).insert(*w);
                m
            });
        for (which, at) in firm {
            let ids = world.ability_ids(&which.1);
            let mut not_judged = |why| {
                let e = out.not_judged.entry(why).or_default();
                let found = ids.iter().any(|x| listed.contains(x));
                (e.0, e.1) = (e.0 + 1, e.1 + usize::from(found));
            };
            // (One about how things are, not how they came to be, still counts.)
            if of_the_turn(&which.1) {
                not_judged("due for what happened in the turn");
                continue;
            }
            // Whom or what an Aura enchants isn't told, nor whether a creature is prepared
            // or an artifact was made one; and a permanent that came or went in the turn may
            // not have been there as others attacked.
            let steady =
                |c: &u32| s.before.board(p).any(|x| x == *c) && t.board(p).any(|x| x == *c);
            let enters = which.1.starts_with("when ~ enters");
            if (which.1.contains("enchanted") && !enters)
                || [" if ~ isn't ", " if ~ is "]
                    .iter()
                    .any(|w| which.1.contains(w))
            {
                not_judged("due for what is enchanted, prepared or an artifact");
                continue;
            }
            if at.contains(&When::Attack) && !which.1.contains("~ attacks") && !steady(&which.0) {
                not_judged("due for the attack of others, its permanent not there all the turn");
                continue;
            }
            if ids.is_empty() {
                *out.no_id.entry(which.clone()).or_default() += 1;
                continue;
            }
            let e = out.ours.entry(which.clone()).or_default();
            e.due += 1;
            let alone = is_alone(world, &f, p, which, &at, t, &there[p], &listed);
            e.at.extend(at);
            let file = s.at.split(' ').next().unwrap_or_default();
            *e.files.entry(file.to_string()).or_default() += 1;
            let as_ours = |x: &u32| {
                let text = world.map.abilities.get(x);
                text.is_some_and(|t| reworded(&which.1, t))
            };
            let found = ids.iter().any(|x| listed.contains(x)) || listed.iter().any(as_ours);
            if found {
                e.listed += 1;
            } else if no_text {
                e.perhaps += 1;
            } else {
                e.missing.add(s);
            }
            // (Not one that asks for what isn't told: that may have been the reason.)
            if !no_text && !untold(&which.1) {
                e.alone.0 += usize::from(alone);
                e.alone.1 += usize::from(alone && !found);
                let c = out.company.entry(file.to_string()).or_default();
                let i = if alone { 0 } else { 2 };
                c[i] += 1;
                c[i + 1] += usize::from(!found);
            }
            if which.1.starts_with("when ~ enters") && !no_text && !untold(&which.1) {
                let e = out.plain.entry(file.to_string()).or_default();
                (e.0, e.1) = (e.0 + 1, e.1 + usize::from(!found));
            }
        }
        for id in listed {
            let Some(text) = world.map.abilities.get(&id) else {
                continue;
            };
            if !text.starts_with("When")
                && !text.contains("At the beginning")
                && !text.contains("— When")
            {
                continue;
            }
            let have: Vec<Which> = (there[p].iter())
                .flat_map(|c| triggered(&world.card(*c)).into_iter().map(|k| (*c, k)))
                .filter(|(_, k)| world.ability_ids(k).contains(&id))
                .collect();
            let here = |w: &Which| f.may.contains(&(p, w.clone()));
            // Any of several cards with it may be the one.
            let one = have.iter().find(|w| here(w)).or(have.first());
            let why = match one {
                None => Some("listed that no card there has printed"),
                Some((_, key)) if !played(key) => Some("listed about events that aren't played"),
                Some((_, key)) if unplayed(key) => Some("listed about what can't be played"),
                Some((_, key)) if untold(key) && !f.eventful => {
                    Some("listed with a condition, in a half-turn played for other cards")
                }
                _ => None,
            };
            if let Some(why) = why {
                let e = out.not_judged.entry(why).or_default();
                (e.0, e.1) = (e.0 + 1, e.1 + usize::from(one.is_some_and(here)));
                continue;
            }
            let Some((card, key)) = one else { continue };
            let e = out.theirs.entry((*card, key.clone(), id)).or_default();
            e.listed += 1;
            if !here(&(*card, key.clone())) {
                e.unexplained.add(s);
            }
        }
    }
}

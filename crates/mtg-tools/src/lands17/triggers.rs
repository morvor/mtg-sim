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
use super::combat::{before_combat, find};
use super::explore::explore;
use super::texts;
use super::{Seen, Spot};
use mtg_engine::ability::AbilityKind;
use mtg_engine::card::card;
use mtg_engine::decision::Action;
use mtg_engine::events::MoveCause;
use mtg_engine::game::Game;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, StackKind, Zone};
use mtg_engine::turn::{Stage, Step};
use mtg_engine::types::*;
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// What happened when an ability of ours triggered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum When {
    Upkeep,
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
    pub at: BTreeSet<When>,
}

/// What is counted for a listed ability that only one card there has.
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
    /// How many half-turns each card was looked at in.
    looked: BTreeMap<u32, usize>,
}

impl Triggers {
    pub fn merge(&mut self, o: Triggers) {
        for (k, v) in o.ours {
            let e = self.ours.entry(k).or_default();
            e.due += v.due;
            e.listed += v.listed;
            e.perhaps += v.perhaps;
            e.missing.merge(v.missing);
            e.at.extend(v.at);
        }
        for (k, v) in o.theirs {
            let e = self.theirs.entry(k).or_default();
            e.listed += v.listed;
            e.unexplained.merge(v.unexplained);
        }
        for (k, n) in o.no_id {
            *self.no_id.entry(k).or_default() += n;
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
        "whenever ~ attacks",
        "when ~ dies",
        "whenever ~ enters or attacks",
        "when ~ enters or dies",
        "whenever you attack",
        "at the beginning of your upkeep",
        "at the beginning of each upkeep",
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
/// `mana`: what was paid, when that's known.
fn cast(world: &World, b: &Board, p: usize, card: &Card, mana: Option<u32>) -> Vec<Vec<Fired>> {
    let Some(def) = &card.def else { return vec![] };
    let me = PlayerId(p as u8);
    let mut g = b.t.g.clone();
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
        let budget = if choices { 24 } else { 8 };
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

/// Plays a half-turn's events.
fn play(world: &World, s: &Spot) -> Findings {
    let t = s.now;
    let a = t.active;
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
        b
    };
    let early = on(&earlier, Step::Untap);
    f.add(vec![step_to(world, &early, Step::Upkeep)], When::Upkeep);

    // A board without one of a card.
    let without = |id: u32| {
        let mut v = later.clone();
        if let Some(i) = v[a].iter().position(|x| *x == id) {
            v[a].remove(i);
        }
        v
    };
    for id in &t.lands_played {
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
        for id in &spells {
            let card = world.card(*id);
            let mana = super::costs::sample(world, s, p).map(|x| x.1);
            let mut runs = Vec::new();
            for of in [&earlier, &without(*id)] {
                let b = on(of, Step::PrecombatMain);
                runs.extend(cast(world, &b, p, &card, mana));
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
            let act = |g: &mut Game| {
                g.move_object(x, Zone::Battlefield, MoveCause::Effect, Some(me));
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
    let fight = before_combat(world, s, Step::PrecombatMain);
    f.add(
        vec![
            step_to(world, &fight, Step::BeginningOfCombat),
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
    if !t.attacked.is_empty() {
        let mut runs = Vec::new();
        let b = before_combat(world, s, Step::BeginningOfCombat);
        let attackers: Vec<ObjectId> = find(&b, a, &t.attacked).into_iter().flatten().collect();
        for full in [true, false] {
            let mut b = match full {
                true => before_combat(world, s, Step::BeginningOfCombat),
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
            b.to_step(a, Step::BeginningOfCombat);
            runs.push(attack(world, &b, &attackers));
        }
        f.add(runs, When::Attack);
        // What combat does is not played: blocks and damage may trigger what was listed.
    }
    let mut b = before_combat(world, s, Step::PostcombatMain);
    let mut dead: Vec<ObjectId> = Vec::new();
    for p in 0..2 {
        let ids: Vec<u32> = (t.killed_combat[p].iter().chain(&t.killed_other[p]))
            .copied()
            .collect();
        for (id, o) in ids.iter().zip(find(&b, p, &ids)) {
            dead.extend(o.or_else(|| b.put(p, &world.card(*id))));
        }
    }
    if !dead.is_empty() {
        b.t.g.recompute();
        for x in &dead {
            let mut groups = vec![vec![*x]];
            if dead.len() > 1 {
                groups.push(dead.clone());
            }
            f.add(deaths(world, &b, &groups), When::Death);
        }
    }
    let mut runs = Vec::new();
    for b in [
        &on(&later, Step::PostcombatMain),
        &before_combat(world, s, Step::PostcombatMain),
    ] {
        runs.push(step_to(world, b, Step::End));
    }
    f.add(runs, When::EndStep);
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
    for id in counted {
        *out.looked.entry(id).or_default() += 1;
    }
    out.half_turns += 1;
    let f = play(world, s);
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
            if ids.is_empty() {
                *out.no_id.entry(which.clone()).or_default() += 1;
                continue;
            }
            let e = out.ours.entry(which.clone()).or_default();
            e.due += 1;
            e.at.extend(at);
            if ids.iter().any(|x| listed.contains(x)) {
                e.listed += 1;
            } else if no_text {
                e.perhaps += 1;
            } else {
                e.missing.add(s);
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
            let [(card, key)] = &have[..] else { continue };
            if !played(key) {
                continue;
            }
            let e = out.theirs.entry((*card, key.clone(), id)).or_default();
            e.listed += 1;
            let fired: Fired = (p, (*card, key.clone()));
            if !f.may.contains(&fired) {
                e.unexplained.add(s);
            }
        }
    }
}

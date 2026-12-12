//! The comparisons: (A) static characteristics at the start of a turn, (B) a combat damage
//! step.

use super::build::{self, arena_chars, our_chars, seat_player, Built, Placed};
use super::cards::CardMap;
use super::state::{obj, Annotation, ArenaState};
use mtg_engine::decision::{Action, Agent, Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::game::Game;
use mtg_engine::object::{StackKind, Zone};
use mtg_engine::turn::{Stage, Step};
use mtg_engine::types::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// The outcome of one check.
#[derive(Clone, Debug)]
pub enum Outcome {
    Passed { compared: usize },
    Skipped(String),
    Diverged { compared: usize, diffs: Vec<String> },
}

/// (A): build our game from Arena's state and compare every real permanent's
/// characteristics (power/toughness, card types, supertypes, subtypes, colors).
pub fn static_check(s: &ArenaState, cards: &CardMap) -> Outcome {
    let b = match build::build(s, cards) {
        Ok(b) => b,
        Err(e) => return Outcome::Skipped(e),
    };
    let mut compared = 0;
    let mut diffs = Vec::new();
    for (id, p) in &b.placed {
        let Placed::Real { name, .. } = p else {
            continue;
        };
        if p.derived() {
            continue;
        }
        let o = &s.objects[id];
        let ours = our_chars(&b.t, b.ours[id]);
        let mut theirs = arena_chars(o);
        let mut mine = ours.clone();
        // Our "every creature type" (changeling) isn't a list of subtypes.
        if b.t.g.obj(b.ours[id]).chars.all_creature_types {
            theirs.subtypes.clear();
            mine.subtypes.clear();
        }
        if let Some(r) = b.uncertain_pt.get(id) {
            let _ = r;
            theirs.power = None;
            theirs.toughness = None;
            mine.power = None;
            mine.toughness = None;
        }
        // Arena sends power/toughness for noncreatures too (a Vehicle's printed P/T).
        if !theirs.types.contains("Creature") && !mine.types.contains("Creature") {
            theirs.power = None;
            theirs.toughness = None;
            mine.power = None;
            mine.toughness = None;
        }
        compared += 1;
        let mut d = Vec::new();
        if theirs.power != mine.power || theirs.toughness != mine.toughness {
            d.push(format!(
                "P/T Arena {}/{} ours {}/{}",
                opt(theirs.power),
                opt(theirs.toughness),
                opt(mine.power),
                opt(mine.toughness)
            ));
        }
        for (what, a, m) in [
            ("types", &theirs.types, &mine.types),
            ("supertypes", &theirs.supertypes, &mine.supertypes),
            ("subtypes", &theirs.subtypes, &mine.subtypes),
            ("colors", &theirs.colors, &mine.colors),
        ] {
            if a != m {
                d.push(format!("{what} Arena {a:?} ours {m:?}"));
            }
        }
        if !d.is_empty() {
            diffs.push(format!("{name}: {}", d.join("; ")));
        }
    }
    if compared == 0 {
        return Outcome::Skipped("no real permanents".into());
    }
    if diffs.is_empty() {
        Outcome::Passed { compared }
    } else {
        Outcome::Diverged { compared, diffs }
    }
}

fn opt(x: Option<i64>) -> String {
    x.map_or("-".into(), |v| v.to_string())
}

/// Answers combat damage assignment with Arena's, passes priority, defaults otherwise.
struct ArenaAgent {
    /// Our creature → (recipient, damage) as Arena dealt it.
    plan: HashMap<ObjectId, Vec<(Entity, u32)>>,
}

impl Agent for ArenaAgent {
    fn name(&self) -> &str {
        "arena-replay"
    }
    fn decide(&mut self, _g: &Game, _p: PlayerId, d: &Decision) -> Answer {
        match d {
            Decision::Priority { .. } => Answer::Action(Action::Pass),
            Decision::DeclareAttackers { .. } => Answer::Attackers(vec![]),
            Decision::DeclareBlockers { .. } => Answer::Blockers(vec![]),
            Decision::Mulligan { .. } => Answer::Bool(false),
            Decision::AssignCombatDamage {
                creature,
                amount,
                recipients,
                ..
            } => {
                let Some(plan) = self.plan.get(creature) else {
                    return Answer::Default;
                };
                let mut v: Vec<i64> = recipients
                    .iter()
                    .map(|r| {
                        plan.iter()
                            .filter(|(e, _)| e == r)
                            .map(|(_, n)| *n as i64)
                            .sum()
                    })
                    .collect();
                // Damage to creatures known from what they have marked: the rest goes to
                // the one recipient (a trampler's player or planeswalker) left.
                let rest = *amount as i64 - v.iter().sum::<i64>();
                let open: Vec<usize> = (0..recipients.len())
                    .filter(|i| !plan.iter().any(|(e, _)| *e == recipients[*i]))
                    .collect();
                if rest > 0 && open.len() == 1 {
                    v[open[0]] += rest;
                }
                if v.iter().sum::<i64>() == *amount as i64 {
                    Answer::Numbers(v)
                } else {
                    Answer::Default
                }
            }
            _ => Answer::Default,
        }
    }
}

/// What Arena did in a combat damage step: the message entering the step and the ones
/// after it in the same step before anyone acts or anything resolves (the window: the
/// damage, state-based actions and triggers; a 17lands export puts the damage in the
/// message after the one entering the step). The comparison is with the state at the
/// window's end.
pub struct DamageStep<'a> {
    pub pre: &'a ArenaState,
    /// State after the entering message.
    pub post: &'a ArenaState,
    /// Annotations of the entering message and the rest of the window.
    pub window: Vec<&'a Annotation>,
    /// State at the end of the window.
    pub end: &'a ArenaState,
    /// Life each seat gained and lost earlier this turn (from Arena's life totals), for
    /// "the first time you gain life each turn" and the like.
    pub life_history: BTreeMap<u32, (u32, u32)>,
}

fn is_damage_step(name: &str) -> bool {
    matches!(name, "CombatDamage" | "FirstStrikeDamage")
}

/// (B): rebuild the battlefield and combat before Arena's combat damage step, run our step
/// (with Arena's damage assignment where there's a choice), compare life totals, damage
/// dealt to creatures, creatures that died, and triggered abilities put on the stack.
#[cfg(test)]
pub fn combat_check(d: &DamageStep, cards: &CardMap) -> Outcome {
    combat_check_with(d, cards, &mut Vec::new())
}

/// [`combat_check`], also listing what the combat involved (blocks, deaths, triggers,
/// keywords, ...) in `features`.
pub fn combat_check_with(
    d: &DamageStep,
    cards: &CardMap,
    features: &mut Vec<&'static str>,
) -> Outcome {
    let pre = d.pre;
    let target_step = d.post.turn.step_name();
    let start = if target_step == "CombatDamage" && pre.turn.step_name() == "FirstStrikeDamage" {
        Step::FirstStrikeDamage
    } else {
        Step::DeclareBlockers
    };
    let mut pre_for_build = pre.clone();
    pre_for_build.turn.step = Some(
        match start {
            Step::FirstStrikeDamage => "FirstStrikeDamage",
            _ => "DeclareBlock",
        }
        .into(),
    );
    pre_for_build.turn.phase = Some("Combat".into());
    let mut b: Built = match build::build(&pre_for_build, cards) {
        Ok(b) => b,
        Err(e) => return Outcome::Skipped(e),
    };
    // Combat as Arena has it.
    let mut attackers: Vec<(u32, u32)> = Vec::new(); // (attacker, target id/seat)
    let mut blockers: Vec<(u32, Vec<u32>)> = Vec::new();
    for id in pre.battlefield() {
        let o = &pre.objects[&id];
        let a = o.get("attackState").and_then(|v| v.as_str()).unwrap_or("");
        if a == "AttackState_Attacking" {
            let tgt = o
                .get("attackInfo")
                .and_then(|i| i.get("targetId"))
                .and_then(|v| v.as_u64())
                .unwrap_or(0) as u32;
            attackers.push((id, tgt));
        }
        let bl = o.get("blockState").and_then(|v| v.as_str()).unwrap_or("");
        if bl == "BlockState_Blocking" {
            let ats: Vec<u32> = o
                .get("blockInfo")
                .and_then(|i| i.get("attackerIds"))
                .and_then(|v| v.as_array())
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_u64())
                .map(|x| x as u32)
                .collect();
            blockers.push((id, ats));
        }
    }
    if attackers.is_empty() {
        return Outcome::Skipped("no attackers in Arena's state".into());
    }
    for id in attackers
        .iter()
        .map(|(a, _)| *a)
        .chain(blockers.iter().map(|(b, _)| *b))
    {
        if !b.is_real(id) {
            return Outcome::Skipped(format!(
                "combatant not reproduced ({})",
                reason_kind(&reason(&b, id))
            ));
        }
        if let Some(r) = b.uncertain_pt.get(&id) {
            return Outcome::Skipped(format!("combatant's P/T uncertain ({})", reason_kind(r)));
        }
    }
    for (id, p) in &b.placed {
        if let Placed::Proxy { reason } = p {
            let land = pre.objects[id]
                .get("cardTypes")
                .and_then(|v| v.as_array())
                .is_some_and(|v| v.len() == 1 && v[0].as_str() == Some("CardType_Land"));
            if !land {
                return Outcome::Skipped(format!(
                    "nonland permanent not reproduced ({})",
                    reason_kind(reason)
                ));
            }
        }
    }
    let to_entity = |b: &Built, x: u32| -> Option<Entity> {
        if let Some(o) = b.ours.get(&x) {
            Some(Entity::Object(*o))
        } else if !pre.objects.contains_key(&x) {
            seat_player(x).map(Entity::Player)
        } else {
            None
        }
    };
    {
        let g = &mut b.t.g;
        let ap = g.turn.active;
        let combat = g.combat.get_or_insert_with(Default::default);
        combat.attacking_player = Some(ap);
        combat.attacking_players = vec![ap];
        combat.defending_players = vec![PlayerId(1 - ap.0)];
        combat.attackers_declared = true;
        combat.blockers_declared = true;
        combat.any_attackers = true;
    }
    for (a, tgt) in &attackers {
        let Some(target) = to_entity(&b, *tgt) else {
            return Outcome::Skipped("attack target not reproduced".into());
        };
        let our = b.ours[a];
        let bl: Vec<ObjectId> = blockers
            .iter()
            .filter(|(_, ats)| ats.contains(a))
            .map(|(x, _)| b.ours[x])
            .collect();
        let blocked = !bl.is_empty()
            || pre.objects[a].get("blockState").and_then(|v| v.as_str())
                == Some("BlockState_Blocked");
        let defending = match target {
            Entity::Player(p) => p,
            Entity::Object(o) => b.t.g.obj(o).controller,
        };
        let g = &mut b.t.g;
        let combat = g.combat.as_mut().unwrap();
        combat.attackers.push(mtg_engine::combat::AttackerInfo {
            id: our,
            target: Some(target),
            original_target: Some(target),
            declared: true,
            blocked,
            blockers: bl,
            band: None,
            defending_player: Some(defending),
        });
        combat.declared_attackers.push((our, target));
    }
    for (x, ats) in &blockers {
        let our = b.ours[x];
        let blocking: Vec<ObjectId> = ats.iter().filter_map(|a| b.ours.get(a).copied()).collect();
        let g = &mut b.t.g;
        let combat = g.combat.as_mut().unwrap();
        for a in &blocking {
            combat.block_history.push((our, *a));
        }
        combat.blockers.push(mtg_engine::combat::BlockerInfo {
            id: our,
            blocking,
            declared: true,
        });
        combat.declared_blockers.push(our);
    }
    if start == Step::FirstStrikeDamage {
        let g = &mut b.t.g;
        g.recompute();
        let had: Vec<ObjectId> = g
            .battlefield
            .iter()
            .copied()
            .filter(|id| {
                let o = g.obj(*id);
                o.has_keyword(mtg_engine::keywords::KeywordKind::FirstStrike)
                    || o.has_keyword(mtg_engine::keywords::KeywordKind::DoubleStrike)
            })
            .collect();
        let c = g.combat.as_mut().unwrap();
        c.first_strike_step = true;
        c.first_strikers = had;
        c.damage_step_began = true;
    }
    // Arena's damage, by source and recipient.
    let mut plan: HashMap<ObjectId, Vec<(Entity, u32)>> = HashMap::new();
    for a in d.window.iter().filter(|a| a.is("DamageDealt")) {
        let n = a.int("damage").unwrap_or(0);
        for r in &a.affected {
            if let (Some(src), Some(e)) =
                (a.affector.and_then(|s| b.ours.get(&s)), to_entity(&b, *r))
            {
                plan.entry(*src).or_default().push((e, obj::count(n)));
            }
        }
    }
    // Without damage annotations (17lands exports): the damage a creature has marked after
    // the step came from the one creature in combat with it, if only one is.
    if plan.is_empty() {
        let mut foes: HashMap<u32, Vec<u32>> = HashMap::new();
        for (a, _) in &attackers {
            for (x, ats) in &blockers {
                if ats.contains(a) {
                    foes.entry(*a).or_default().push(*x);
                    foes.entry(*x).or_default().push(*a);
                }
            }
        }
        for (x, srcs) in &foes {
            let [src] = srcs.as_slice() else {
                continue;
            };
            let before = pre.objects[x]
                .get("damage")
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            let Some(after) = d.end.objects.get(x) else {
                continue;
            };
            let after = after.get("damage").and_then(|v| v.as_i64()).unwrap_or(0);
            if let (Some(s), Some(e)) = (b.ours.get(src), to_entity(&b, *x)) {
                plan.entry(*s)
                    .or_default()
                    .push((e, obj::count(after.saturating_sub(before))));
            }
        }
    }
    for (seat, (gained, lost)) in &d.life_history {
        let Some(p) = seat_player(*seat) else {
            continue;
        };
        let g = &mut b.t.g;
        if *gained > 0 {
            g.history.life_gained.insert(p, *gained);
            g.turn_events.push(Event::LifeGained {
                player: p,
                amount: *gained,
            });
        }
        if *lost > 0 {
            g.history.life_lost.insert(p, *lost);
            g.turn_events.push(Event::LifeLost {
                player: p,
                amount: *lost,
            });
        }
    }
    b.t.g.set_agents(vec![
        Box::new(ArenaAgent { plan: plan.clone() }),
        Box::new(ArenaAgent { plan }),
    ]);
    b.t.g.recompute();
    let reached = b.t.g.run_until(500, |g| {
        matches!(g.turn.step, Step::FirstStrikeDamage | Step::CombatDamage)
            && g.turn.step != start
            && g.turn.stage == Stage::Priority
    });
    if !reached {
        return Outcome::Skipped("our game didn't reach a combat damage step".into());
    }
    {
        use mtg_engine::keywords::KeywordKind as K;
        let g = &b.t.g;
        let ids: Vec<ObjectId> = attackers
            .iter()
            .map(|(a, _)| *a)
            .chain(blockers.iter().map(|(x, _)| *x))
            .map(|x| g.current(b.ours[&x]))
            .collect();
        for (k, name) in [
            (K::Trample, "trample"),
            (K::Deathtouch, "deathtouch"),
            (K::Lifelink, "lifelink"),
            (K::FirstStrike, "first strike"),
            (K::DoubleStrike, "double strike"),
        ] {
            if ids.iter().any(|x| g.obj(*x).has_keyword(k)) {
                features.push(name);
            }
        }
        if !blockers.is_empty() {
            features.push("blocked");
        }
        if attackers
            .iter()
            .any(|(a, _)| blockers.iter().filter(|(_, ats)| ats.contains(a)).count() > 1)
        {
            features.push("several blockers");
        }
        if target_step == "FirstStrikeDamage" || start == Step::FirstStrikeDamage {
            features.push("first-strike damage step");
        }
    }
    let mut diffs = Vec::new();
    let our_step = match b.t.g.turn.step {
        Step::FirstStrikeDamage => "FirstStrikeDamage",
        _ => "CombatDamage",
    };
    if our_step != target_step {
        diffs.push(format!("step: Arena {target_step}, ours {our_step}"));
    }
    let mut compared = 0;
    for seat in [1u32, 2] {
        let p = seat_player(seat).unwrap();
        let ours = b.t.g.players[p.idx()].life as i64;
        if let Some(theirs) = d.end.life(seat) {
            compared += 1;
            if ours != theirs {
                diffs.push(format!("life of seat {seat}: Arena {theirs}, ours {ours}"));
            }
        }
    }
    // Damage marked on each real creature, as Arena's objects have it after the step (an
    // object that left the battlefield keeps its last record under its old id).
    for (id, p) in &b.placed {
        if !matches!(p, Placed::Real { .. }) {
            continue;
        }
        let our = b.ours[id];
        if !b.t.g.obj(our).is_creature() {
            continue;
        }
        let Some(rec) = d.end.objects.get(id) else {
            continue;
        };
        let theirs = rec.get("damage").and_then(|v| v.as_i64()).unwrap_or(0);
        let ours = b.t.g.obj(b.t.g.current(our)).damage as i64;
        compared += 1;
        if ours != theirs {
            diffs.push(format!(
                "damage marked on {}: Arena {theirs}, ours {ours}",
                b.name(*id)
            ));
        }
    }
    // State-based actions and triggered abilities.
    b.t.g.settle();
    let end_bf: BTreeSet<u32> = d.end.battlefield().into_iter().collect();
    let arena_left: BTreeSet<u32> = b
        .placed
        .keys()
        .copied()
        .filter(|id| b.is_real(*id) && !end_bf.contains(id))
        .collect();
    let our_left: BTreeSet<u32> = b
        .placed
        .keys()
        .copied()
        .filter(|id| b.is_real(*id))
        .filter(|id| {
            let o = b.ours[id];
            b.t.g.obj(b.t.g.current(o)).zone != Zone::Battlefield
        })
        .collect();
    compared += 1;
    if arena_left != our_left {
        diffs.push(format!(
            "left the battlefield: Arena {:?}, ours {:?}",
            names(&b, &arena_left),
            names(&b, &our_left)
        ));
    }
    // Triggered abilities Arena put on the stack: abilities on the stack at the end of the
    // window that weren't before the step (one with no legal targets is created and
    // removed at once, CR 603.3d), by source.
    let mut arena_trig: Vec<String> = arena_new_abilities(d)
        .into_iter()
        .filter(|x| b.is_real(*x))
        .map(|x| b.name(x))
        .collect();
    let mut our_trig: Vec<String> =
        b.t.g
            .stack
            .iter()
            .filter_map(|s| match b.t.g.obj(*s).stack.as_ref().map(|i| &i.kind) {
                Some(StackKind::Triggered { source, .. }) => Some(*source),
                _ => None,
            })
            .filter_map(|src| find_arena(&b, src))
            .filter(|x| b.is_real(*x))
            .map(|x| b.name(x))
            .collect();
    arena_trig.sort();
    our_trig.sort();
    if !arena_left.is_empty() {
        features.push("creature left the battlefield");
    }
    if !arena_trig.is_empty() {
        features.push("triggered ability");
    }
    if d.end
        .objects
        .iter()
        .any(|(id, o)| b.is_real(*id) && o.get("damage").and_then(|v| v.as_i64()).unwrap_or(0) > 0)
    {
        features.push("damage marked on a creature");
    }
    compared += 1;
    if arena_trig != our_trig {
        diffs.push(format!(
            "triggered abilities: Arena {arena_trig:?}, ours {our_trig:?}"
        ));
    }
    if diffs.is_empty() {
        Outcome::Passed { compared }
    } else {
        Outcome::Diverged { compared, diffs }
    }
}

/// A proxy reason without the card name it starts with ("Name: layout Split").
pub fn reason_kind(r: &str) -> &str {
    r.rsplit_once(": ").map_or(r, |x| x.1)
}

fn reason(b: &Built, id: u32) -> String {
    match b.placed.get(&id) {
        Some(Placed::Proxy { reason }) => reason.clone(),
        _ => "not on the battlefield".into(),
    }
}

/// The Arena object an object of ours stands for, following it back through zone changes.
fn find_arena(b: &Built, mut id: ObjectId) -> Option<u32> {
    for _ in 0..16 {
        if let Some(a) = b.arena_of.get(&id) {
            return Some(*a);
        }
        id = b.t.g.obj(id).prev?;
    }
    None
}

fn names(b: &Built, ids: &BTreeSet<u32>) -> Vec<String> {
    ids.iter().map(|x| b.name(*x)).collect()
}

/// The sources (ids before any zone change in the window) of the abilities on Arena's
/// stack at the end of the window that weren't on it before the step.
pub fn arena_new_abilities(d: &DamageStep) -> Vec<u32> {
    let before: BTreeSet<u32> = d.pre.ids_in("Stack").into_iter().collect();
    let mut new_to_orig: HashMap<u32, u32> = HashMap::new();
    let mut created_by: HashMap<u32, u32> = HashMap::new();
    for a in &d.window {
        if a.is("ObjectIdChanged") {
            if let (Some(o), Some(n)) = (a.int("orig_id"), a.int("new_id")) {
                new_to_orig.insert(n as u32, o as u32);
            }
        }
        if a.is("AbilityInstanceCreated") {
            if let Some(src) = a.affector {
                for x in &a.affected {
                    created_by.insert(*x, src);
                }
            }
        }
    }
    let mut out = Vec::new();
    for id in d.end.ids_in("Stack") {
        if before.contains(&id) {
            continue;
        }
        let Some(o) = d.end.objects.get(&id) else {
            continue;
        };
        if super::state::obj::kind(o) != "Ability" {
            continue;
        }
        let src = created_by
            .get(&id)
            .copied()
            .or_else(|| super::state::obj::u(o, "parentId"));
        if let Some(mut src) = src {
            for _ in 0..8 {
                match new_to_orig.get(&src) {
                    Some(o) => src = *o,
                    None => break,
                }
            }
            out.push(src);
        }
    }
    out
}

/// Whether a message enters a combat damage step (its state's step is a damage step and
/// the previous state's isn't the same step).
pub fn enters_damage_step(pre: &ArenaState, post: &ArenaState) -> bool {
    let to = post.turn.step_name();
    is_damage_step(&to)
        && (pre.turn.step_name() != to || pre.turn.turn_number != post.turn.turn_number)
}

/// Whether the seats of a state's players are the two we model.
pub fn two_player(s: &ArenaState) -> bool {
    s.players.len() == 2 && s.players.keys().all(|k| seat_player(*k).is_some())
}

//! The comparisons: (A) static characteristics at the start of a turn, (B) a combat damage
//! step.

use super::build::{self, arena_chars, our_chars, seat_player, Built, Placed};
use super::cards::CardMap;
use super::state::{obj, Annotation, ArenaState};
use crate::lands17::texts;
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

/// What the checks count besides what differs.
#[derive(Clone, Debug, Default)]
pub struct Notes {
    /// Permanents whose creature types were brought up to date first
    /// ([`build::update_subtypes`]).
    pub outdated: usize,
    /// Abilities of permanents compared by their texts (17lands' `abilities.csv`).
    pub abilities: usize,
    /// Those whose ids have no text there.
    pub untexted: usize,
    /// Those worded differently: permanent, Arena's text, ours.
    pub reworded: BTreeMap<(String, String, String), usize>,
}

/// (A): build our game from Arena's state and compare every real permanent's
/// characteristics (power/toughness, card types, supertypes, subtypes, colors, keywords)
/// and controller.
#[cfg(test)]
pub fn static_check(s: &ArenaState, cards: &CardMap) -> Outcome {
    static_check_with(s, cards, &mut Notes::default())
}

/// [`static_check`], also counting in `notes`.
pub fn static_check_with(s: &ArenaState, cards: &CardMap, notes: &mut Notes) -> Outcome {
    let mut b = match build::build(s, cards) {
        Ok(b) => b,
        Err(e) => return Outcome::Skipped(e),
    };
    let combat = arena_combat(s);
    if !combat.attackers.is_empty() {
        set_combat(&mut b, s, &combat);
    }
    let (compared, diffs) = compare_permanents(&b, s, cards, notes);
    if compared == 0 {
        return Outcome::Skipped("no real permanents".into());
    }
    if diffs.is_empty() {
        Outcome::Passed { compared }
    } else {
        Outcome::Diverged { compared, diffs }
    }
}

/// Compares the characteristics of every real permanent, as Arena has them in `s` and as
/// our game `b` built from it computes them: the number of permanents compared, and what
/// differs.
fn compare_permanents(
    b: &Built,
    s: &ArenaState,
    cards: &CardMap,
    notes: &mut Notes,
) -> (usize, Vec<String>) {
    let mut compared = 0;
    let mut diffs = Vec::new();
    for (id, p) in &b.placed {
        if !matches!(p, Placed::Real { .. }) || p.derived() {
            continue;
        }
        compared += 1;
        let (mut d, old) = differences(b, s, *id);
        notes.outdated += old as usize;
        d.extend(ability_differences(b, s, cards, *id, notes));
        if !d.is_empty() {
            diffs.push(format!("{}: {}", b.name(*id), d.join("; ")));
        }
    }
    (compared, diffs)
}

/// What differs between Arena's characteristics of a permanent and ours, and whether its
/// creature types had to be brought up to date first ([`build::update_subtypes`]).
fn differences(b: &Built, s: &ArenaState, id: u32) -> (Vec<String>, bool) {
    let mut theirs = arena_chars(&s.objects[&id]);
    let mut mine = our_chars(&b.t, b.ours[&id]);
    let (subtypes, old) = build::update_subtypes(&theirs.subtypes, &mine.subtypes, s.older);
    theirs.subtypes = subtypes;
    // Arena sends power/toughness for noncreatures too (a Vehicle's printed P/T).
    let creature = theirs.types.contains("Creature") || mine.types.contains("Creature");
    if b.uncertain_pt.contains_key(&id) || !creature {
        for c in [&mut theirs, &mut mine] {
            c.power = None;
            c.toughness = None;
        }
    }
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
        ("keywords", &theirs.keywords, &mine.keywords),
    ] {
        if a != m {
            d.push(format!("{what} Arena {a:?} ours {m:?}"));
        }
    }
    let controller = obj::u(&s.objects[&id], "controllerSeatId").and_then(seat_player);
    let ours = Some(b.t.g.obj(b.ours[&id]).controller);
    if controller != ours {
        d.push(format!("controller Arena {controller:?} ours {ours:?}"));
    }
    (d, old)
}

/// The abilities of a permanent that only Arena's has or only ours, by their texts. An
/// ability worded differently is one ability; one of ours may be one of Arena's whose text
/// isn't known.
fn ability_differences(
    b: &Built,
    s: &ArenaState,
    cards: &CardMap,
    id: u32,
    notes: &mut Notes,
) -> Vec<String> {
    if cards.abilities.is_empty() {
        return vec![];
    }
    let chars = &b.t.g.obj(b.ours[&id]).chars;
    let types = texts::type_line(chars);
    let mut untexted = 0;
    let mut theirs = BTreeSet::new();
    for n in build::ability_numbers(&s.objects[&id]) {
        match cards.abilities.get(&n) {
            // A mark of planeswalkers, no ability.
            Some(t) if t == "Loyalty" => {}
            Some(t) => {
                theirs.insert(texts::key(t, &chars.name, &types));
            }
            None => untexted += 1,
        }
    }
    let ours = texts::our_keys(&chars.abilities);
    notes.abilities += theirs.len();
    notes.untexted += untexted;
    let (pairs, only_theirs, mut only_ours) = texts::pair_up(&theirs, &ours);
    for (t, o) in pairs {
        *notes.reworded.entry((b.name(id), t, o)).or_default() += 1;
    }
    if only_ours.len() <= untexted {
        only_ours.clear();
    }
    let all = [("Arena", only_theirs), ("ours", only_ours)];
    (all.into_iter().filter(|(_, v)| !v.is_empty()))
        .map(|(who, v)| format!("abilities only {who}: {v:?}"))
        .collect()
}

/// Combat as Arena's objects have it.
#[derive(Default)]
struct ArenaCombat {
    /// The attacker, and the player (by seat) or permanent it attacks.
    attackers: Vec<(u32, u32)>,
    /// The blocker, and the attackers it blocks.
    blockers: Vec<(u32, Vec<u32>)>,
}

fn arena_combat(s: &ArenaState) -> ArenaCombat {
    let mut c = ArenaCombat::default();
    for id in s.battlefield() {
        let o = &s.objects[&id];
        let is = |k: &str, v: &str| o.get(k).and_then(|x| x.as_str()) == Some(v);
        if is("attackState", "AttackState_Attacking") {
            let tgt = o
                .get("attackInfo")
                .and_then(|i| i.get("targetId"))
                .and_then(|v| v.as_u64())
                .unwrap_or(0) as u32;
            c.attackers.push((id, tgt));
        }
        if is("blockState", "BlockState_Blocking") {
            let ats: Vec<u32> = o
                .get("blockInfo")
                .and_then(|i| i.get("attackerIds"))
                .and_then(|v| v.as_array())
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_u64())
                .map(|x| x as u32)
                .collect();
            c.blockers.push((id, ats));
        }
    }
    c
}

/// Our object or player for one of Arena's ids or seats.
fn to_entity(b: &Built, s: &ArenaState, x: u32) -> Option<Entity> {
    if let Some(o) = b.ours.get(&x) {
        Some(Entity::Object(*o))
    } else if !s.objects.contains_key(&x) {
        seat_player(x).map(Entity::Player)
    } else {
        None
    }
}

/// Puts our game in Arena's combat.
fn set_combat(b: &mut Built, s: &ArenaState, c: &ArenaCombat) {
    {
        let g = &mut b.t.g;
        let ap = g.turn.active;
        let combat = g.combat.get_or_insert_with(Default::default);
        combat.attacking_player = Some(ap);
        combat.attacking_players = vec![ap];
        combat.defending_players = vec![PlayerId(1 - ap.0)];
        combat.attackers_declared = true;
        combat.blockers_declared = !matches!(s.turn.step_name().as_str(), "DeclareAttack");
        combat.any_attackers = true;
    }
    for (a, tgt) in &c.attackers {
        let Some(our) = b.ours.get(a).copied() else {
            continue;
        };
        // A planeswalker or battle that left the battlefield is no longer attacked
        // (CR 506.4c).
        let target = to_entity(b, s, *tgt);
        let bl: Vec<ObjectId> = (c.blockers.iter().filter(|(_, ats)| ats.contains(a)))
            .filter_map(|(x, _)| b.ours.get(x).copied())
            .collect();
        let blocked = !bl.is_empty()
            || s.objects[a].get("blockState").and_then(|v| v.as_str())
                == Some("BlockState_Blocked");
        let defending = match target {
            Some(Entity::Player(p)) => p,
            _ => PlayerId(1 - b.t.g.turn.active.0),
        };
        let attacker = b.t.g.obj(our);
        let declared_by = (attacker.controller, attacker.chars.power.unwrap_or(0));
        let combat = b.t.g.combat.as_mut().unwrap();
        combat.attackers.push(mtg_engine::combat::AttackerInfo {
            id: our,
            target,
            original_target: target,
            declared: true,
            blocked,
            blockers: bl,
            band: None,
            defending_player: Some(defending),
        });
        if let Some(t) = target {
            combat.declared_attackers.push((our, t));
            combat.declared_by.push(declared_by);
        }
    }
    for (x, ats) in &c.blockers {
        let Some(our) = b.ours.get(x).copied() else {
            continue;
        };
        let blocking: Vec<ObjectId> = ats.iter().filter_map(|a| b.ours.get(a).copied()).collect();
        let combat = b.t.g.combat.as_mut().unwrap();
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
    // Characteristics that depend on attacking or blocking are right from here on.
    b.t.g.dirty = true;
    b.t.g.recompute();
    b.take_arena_pt(s);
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
    let combat = arena_combat(pre);
    let ArenaCombat {
        attackers,
        blockers,
    } = &combat;
    if attackers.is_empty() {
        return Outcome::Skipped("no attackers in Arena's state".into());
    }
    let fighting: Vec<u32> = (attackers.iter().map(|(a, _)| *a))
        .chain(blockers.iter().map(|(b, _)| *b))
        .collect();
    for &id in &fighting {
        if !b.is_real(id) {
            return Outcome::Skipped(format!(
                "combatant not reproduced ({})",
                reason_kind(&reason(&b, id))
            ));
        }
    }
    let foreign_replacement = pre
        .persistent
        .values()
        .any(|a| a.is("ReplacementEffect") && !a.affector.is_some_and(|x| b.is_real(x)));
    if foreign_replacement {
        return Outcome::Skipped("a replacement effect we don't have".into());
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
    set_combat(&mut b, &pre_for_build, &combat);
    // A token with a card's id may be a copy with exceptions (CR 707.9): it can be itself
    // only if its characteristics are the card's.
    let odd_copy = b.placed.iter().any(|(id, p)| {
        matches!(p, Placed::Real { copy: true, .. }) && !differences(&b, pre, *id).0.is_empty()
    });
    if odd_copy {
        return Outcome::Skipped("a token copy with exceptions".into());
    }
    let (mut compared, mut diffs) = compare_permanents(&b, pre, cards, &mut Notes::default());
    for d in &mut diffs {
        d.insert_str(0, "before damage: ");
    }
    if fighting.iter().any(|x| b.uncertain_pt.contains_key(x)) {
        features.push("P/T taken from Arena");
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
            if let (Some(src), Some(e)) = (
                a.affector.and_then(|s| b.ours.get(&s)),
                to_entity(&b, pre, *r),
            ) {
                plan.entry(*src).or_default().push((e, obj::count(n)));
            }
        }
    }
    // Without damage annotations (17lands exports): the damage a creature has marked after
    // the step came from the one creature in combat with it, if only one is.
    if plan.is_empty() {
        let mut foes: HashMap<u32, Vec<u32>> = HashMap::new();
        for (a, _) in attackers {
            for (x, ats) in blockers {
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
            if let (Some(s), Some(e)) = (b.ours.get(src), to_entity(&b, pre, *x)) {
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
        diffs.push("our game didn't reach a combat damage step".into());
        return Outcome::Diverged { compared, diffs };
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
    let our_step = match b.t.g.turn.step {
        Step::FirstStrikeDamage => "FirstStrikeDamage",
        _ => "CombatDamage",
    };
    if our_step != target_step {
        diffs.push(format!("step: Arena {target_step}, ours {our_step}"));
    }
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
    let end_bf: BTreeSet<u32> = d.end.battlefield().into_iter().collect();
    // Damage marked on each real creature, as Arena's objects have it after the step (an
    // object that left the battlefield keeps its last record under its old id).
    for (id, p) in &b.placed {
        if !matches!(p, Placed::Real { .. }) {
            continue;
        }
        let our = b.ours[id];
        let Some(rec) = d.end.objects.get(id) else {
            continue;
        };
        // Damage to a planeswalker or battle takes counters off it (CR 120.3c, 120.3h). One
        // that left the battlefield has its last record from before the damage.
        for (k, counter) in [
            ("loyalty", counters::LOYALTY),
            ("defense", counters::DEFENSE),
        ] {
            if let Some(theirs) = obj::stat(rec, k).filter(|_| end_bf.contains(id)) {
                let ours = b.t.g.obj(b.t.g.current(our)).counter(counter) as i64;
                compared += 1;
                if ours != theirs {
                    diffs.push(format!(
                        "{k} of {}: Arena {theirs}, ours {ours}",
                        b.name(*id)
                    ));
                }
            }
        }
        if !b.t.g.obj(our).is_creature() {
            continue;
        }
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
    let arena_new: Vec<(u32, u32)> = (arena_new_abilities(d).into_iter())
        .filter(|(x, _)| b.is_real(*x))
        .collect();
    let mut arena_trig: Vec<String> = arena_new.iter().map(|(x, _)| b.name(*x)).collect();
    let our_new: Vec<(u32, String)> =
        b.t.g
            .stack
            .iter()
            .filter_map(|s| match b.t.g.obj(*s).stack.as_ref().map(|i| &i.kind) {
                Some(StackKind::Triggered { source, ability }) => Some((*source, ability)),
                _ => None,
            })
            .filter_map(|(src, a)| Some((find_arena(&b, src)?, texts::fold(&a.text))))
            .filter(|(x, _)| b.is_real(*x))
            .collect();
    let mut our_trig: Vec<String> = our_new.iter().map(|(x, _)| b.name(*x)).collect();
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
    } else {
        // The same objects' abilities: the same ones, where the texts are known.
        let sources: BTreeSet<u32> = arena_new.iter().map(|(x, _)| *x).collect();
        for x in sources {
            let types = texts::type_line(&b.t.g.obj(b.ours[&x]).chars);
            let theirs: Option<BTreeSet<String>> = (arena_new.iter().filter(|(y, _)| *y == x))
                .map(|(_, n)| Some(texts::key(cards.abilities.get(n)?, &b.name(x), &types)))
                .collect();
            let Some(theirs) = theirs else { continue };
            let ours = (our_new.iter().filter(|(y, _)| *y == x))
                .map(|(_, k)| k.clone())
                .collect();
            let (_, only_theirs, only_ours) = texts::pair_up(&theirs, &ours);
            features.push("which ability triggered compared");
            compared += 1;
            if !only_theirs.is_empty() || !only_ours.is_empty() {
                diffs.push(format!(
                    "{} triggered: Arena {only_theirs:?}, ours {only_ours:?}",
                    b.name(x)
                ));
            }
        }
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
/// stack at the end of the window that weren't on it before the step, with the abilities'
/// ids.
pub fn arena_new_abilities(d: &DamageStep) -> Vec<(u32, u32)> {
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
            out.push((src, super::state::obj::grp(o).unwrap_or(0)));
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

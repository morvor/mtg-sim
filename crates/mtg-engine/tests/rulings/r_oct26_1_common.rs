//! Shared helpers for the rulings item `rulings-oct26-1` (`r_oct26_1_*.rs`): the rulings of
//! Reality Fracture and its Commander decks. (The helpers of earlier batches are used too.)

#![allow(dead_code)]

use mtg_engine::ability::*;
use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

pub fn e(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// The Jace planeswalker tokens `p` controls (CR 701.71a).
pub fn jaces(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    t.g.permanents()
        .filter(|o| {
            o.controller == p
                && o.is_token()
                && o.is(CardType::Planeswalker)
                && o.chars.has_subtype("Jace")
        })
        .map(|o| o.id)
        .collect()
}

pub fn loyalty(t: &TestGame, id: ObjectId) -> u32 {
    t.counters(id, "loyalty")
}

pub fn plus1(t: &TestGame, id: ObjectId) -> u32 {
    t.counters(id, counters::PLUS1)
}

/// Sets the loyalty counters of a planeswalker, with nothing adding or removing them.
pub fn set_loyalty(t: &mut TestGame, id: ObjectId, n: u32) {
    let id = t.g.current(id);
    t.g.objects[id.0 as usize]
        .counters
        .insert(counters::LOYALTY.into(), n);
    t.g.recompute();
}

/// The permanents `p` controls named `name` (tokens and cards).
pub fn named(t: &TestGame, p: PlayerId, name: &str) -> Vec<ObjectId> {
    t.g.permanents()
        .filter(|o| o.controller == p && o.chars.name == name)
        .map(|o| o.id)
        .collect()
}

/// `p` casts the real card `name` with the mana for it and the given targets (one per
/// target slot), and it and everything it caused resolve.
pub fn cast_resolve(t: &mut TestGame, p: PlayerId, name: &str, targets: &[Entity]) {
    crate::r_s25_common::cast_new(t, p, name, targets);
    t.resolve_all();
}

/// The loyalty costs of the object's loyalty abilities, in order.
pub fn loyalty_costs(t: &TestGame, id: ObjectId) -> Vec<i32> {
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .filter_map(|a| match &a.kind {
            AbilityKind::Activated(act) if act.is_loyalty => {
                act.cost.parts.iter().find_map(|p| match p {
                    CostPart::Loyalty(n) => Some(*n),
                    _ => None,
                })
            }
            _ => None,
        })
        .collect()
}

/// Whether `p` could activate, right now, the loyalty ability of `id` whose cost is `cost`.
pub fn can_loyalty(t: &mut TestGame, p: PlayerId, id: ObjectId, cost: i32) -> bool {
    t.g.recompute();
    let Some(uid) = loyalty_uid(t, id, cost) else {
        return false;
    };
    let saved = t.g.turn.priority;
    t.g.turn.priority = Some(p);
    let ok = t.g.legal_actions(p).iter().any(|a| {
        matches!(a, mtg_engine::decision::Action::Activate { source, ability }
            if *source == id && *ability == uid)
    });
    t.g.turn.priority = saved;
    ok
}

fn loyalty_uid(t: &TestGame, id: ObjectId, cost: i32) -> Option<u64> {
    t.g.obj(id)
        .chars
        .abilities
        .iter()
        .find_map(|a| match &a.kind {
            AbilityKind::Activated(act)
                if act.is_loyalty
                    && act
                        .cost
                        .parts
                        .iter()
                        .any(|p| matches!(p, CostPart::Loyalty(n) if *n == cost)) =>
            {
                Some(a.uid)
            }
            _ => None,
        })
}

/// `p` activates the loyalty ability of `id` whose cost is `cost`, with the given targets.
pub fn use_loyalty(t: &mut TestGame, p: PlayerId, id: ObjectId, cost: i32, targets: &[Entity]) {
    assert!(can_loyalty(t, p, id, cost), "can't activate [{cost}]");
    let uid = loyalty_uid(t, id, cost).unwrap();
    for e in targets {
        t.answer_targets(p, &[*e]);
    }
    t.g.turn.priority = Some(p);
    t.g.activate_ability(p, id, uid).expect("loyalty ability");
    t.g.flush_events();
}

/// The number of priority decisions asked (of anyone) since decision `from`.
pub fn priorities_since(t: &TestGame, from: usize) -> usize {
    t.asked()[from..]
        .iter()
        .filter(|(_, d)| matches!(d, Decision::Priority { .. }))
        .count()
}

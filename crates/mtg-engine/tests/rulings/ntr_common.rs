//! Helpers for the tests of the "Name the Rule" quizzes (docs/question-sets/README.md).

use crate::r_s07_common::cast_methods;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::*;

pub fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

pub fn counters(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    t.g.add_counters(o(id), kind, n, None);
    t.settle();
}

pub fn tap(t: &mut TestGame, id: ObjectId) -> ObjectId {
    t.g.objects[id.0 as usize].tapped = true;
    t.g.recompute();
    id
}

/// Whether `p` could begin casting the card with the keyword's cost now.
pub fn offered(t: &mut TestGame, p: PlayerId, card: ObjectId, kw: KeywordKind) -> bool {
    cast_methods(t, p, card).contains(&CastMethod::Keyword(kw))
}

/// Runs the game to the active player's next main phase of the given kind, up to when its
/// turn-based actions are done and what triggered is on the stack.
pub fn main_step(t: &mut TestGame, p: PlayerId, step: Step) {
    t.advance_to(p, step);
    t.settle();
}

/// Declares `blocks` for `p` and runs the game to the next damage step in which the active
/// player would get priority: the damage is dealt, and nothing settled since.
pub fn block_to_damage(t: &mut TestGame, p: PlayerId, blocks: &[(ObjectId, ObjectId)]) {
    t.answer(p, DecisionKind::Blockers, Answer::Blockers(blocks.to_vec()));
    let ap = t.g.turn.active;
    t.advance_to(ap, Step::DeclareBlockers);
    t.settle();
    let ok = t.g.run_until(10_000, |g| {
        matches!(g.turn.step, Step::FirstStrikeDamage | Step::CombatDamage)
            && g.turn.stage == Stage::Priority
    });
    assert!(ok, "no combat damage step");
}

/// The modes offered for the last modal ability since decision `from`.
pub fn modes_offered(t: &TestGame, from: usize) -> Vec<usize> {
    let mut found = t
        .offered_since(from)
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseModes { available, .. } => Some(available),
            _ => None,
        });
    found.next_back().expect("modes to choose")
}

/// The candidates of every choice of targets offered to `p` since decision `from`.
pub fn target_choices(t: &TestGame, p: PlayerId, from: usize) -> Vec<Vec<Entity>> {
    (t.offered_since(from).into_iter())
        .filter_map(|(q, d)| match d {
            Decision::ChooseTargets { candidates, .. } if q == p => Some(candidates),
            _ => None,
        })
        .collect()
}

/// Whether the object (followed across zone changes) is legendary now.
pub fn legendary(t: &mut TestGame, id: ObjectId) -> bool {
    t.g.recompute();
    let supertypes = &t.obj_now(id).chars.supertypes;
    supertypes.contains(mtg_engine::types::Supertype::Legendary)
}

/// `p` pays `mana` and taps `crew` to crew the Vehicle; the ability resolves.
pub fn crew(t: &mut TestGame, p: PlayerId, vehicle: ObjectId, crew: ObjectId) {
    t.answer_choose(p, &[o(crew)]);
    crate::r_s06_common::activate_containing(t, p, vehicle, "Crew").unwrap();
    assert!(t.obj_now(crew).tapped);
    t.resolve();
}

/// Each combat damage event since the turn began: source, target, amount.
pub fn combat_damage(t: &TestGame) -> Vec<(ObjectId, Entity, u32)> {
    (t.g.turn_events.iter())
        .filter_map(|e| match e {
            mtg_engine::events::Event::Damage {
                source,
                target,
                amount,
                combat: true,
                ..
            } => Some((*source, *target, *amount)),
            _ => None,
        })
        .collect()
}

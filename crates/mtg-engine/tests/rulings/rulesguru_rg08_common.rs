//! Shared helpers for the tests of RulesGuru's batch rg-08 (`rulesguru_rg08_*.rs`,
//! docs/rulesguru/README.md): the order of simultaneous triggers, and combat up to blocks.

#![allow(dead_code)]

use crate::r_s01_common::attack_with;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// `p` will put the abilities that trigger next on the stack in `order` (the first one at
/// the bottom, so it resolves last).
pub fn order(t: &mut TestGame, p: PlayerId, order: &[usize]) {
    t.answer(p, DecisionKind::Order, Answer::Indices(order.to_vec()));
}

/// The source of the ability on top of the stack.
pub fn top_source(t: &TestGame) -> ObjectId {
    t.g.ability_source_of(*t.g.stack.last().expect("something on the stack"))
}

/// Attacks with `attackers`, blocked as given, up to the first priority of the combat
/// damage step: the damage is dealt, and what triggered on it waits to be put on the stack.
pub fn fight(
    t: &mut TestGame,
    attackers: &[(ObjectId, Entity)],
    blocker_side: PlayerId,
    blocks: &[(ObjectId, ObjectId)],
) {
    let ap = t.g.turn.active;
    attack_with(t, attackers);
    t.resolve_all();
    t.answer(
        blocker_side,
        DecisionKind::Blockers,
        Answer::Blockers(blocks.to_vec()),
    );
    t.advance_to(ap, Step::CombatDamage);
}

/// The prompts `p` has been asked yes or no since decision `from`.
pub fn yes_no_since(t: &TestGame, p: PlayerId, from: usize) -> usize {
    t.asked()[from..]
        .iter()
        .filter(|(q, d)| *q == p && matches!(d, Decision::YesNo { .. }))
        .count()
}

/// The first main phase of P0's turn in a game with `n` players; every card is supported.
pub fn game_of(n: usize, cards: &[&str]) -> TestGame {
    for c in cards {
        crate::r_s01_common::supported(c);
    }
    crate::rulesguru_common::main_phase(n)
}

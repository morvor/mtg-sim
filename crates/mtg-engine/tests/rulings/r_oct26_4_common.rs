//! Shared helpers for the rulings item `rulings-oct26-4` (`r_oct26_4_*.rs`): the rulings of
//! Star Trek Commander's cards. (The helpers of earlier batches are used too.)

#![allow(dead_code)]

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Whether the active player's `id` could be declared as an attacker if combat began now.
/// (The game stays in the main phase it is in.)
pub fn could_attack(t: &mut TestGame, id: ObjectId) -> bool {
    let (active, step) = (t.g.turn.active, t.g.turn.step);
    assert!(step.is_main());
    t.set_step(active, Step::BeginningOfCombat);
    let could = crate::r_s02_common::can_attack(t, id);
    t.set_step(active, step);
    could
}

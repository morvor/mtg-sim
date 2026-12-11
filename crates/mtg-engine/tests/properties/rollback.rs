//! Rollback identity: an action the engine reversed leaves the game as it was (see
//! `mtg_engine::properties::rollback_identity`).

use super::common::*;
use mtg_engine::properties::*;
use mtg_engine::*;

#[test]
fn reversed_actions_leave_the_game_as_it_was() {
    cr!("733.1", "733.2");
    let mut checked = 0;
    for s in fixed_set() {
        let r = rollback_identity(&s).unwrap_or_else(|e| panic!("seed {}: {e}", s.seed));
        checked += r.rollbacks;
    }
    // The agents attempt actions that can't be completed often enough to test this.
    assert!(checked > 50, "only {checked} reversed actions");
}

/// Malformed answers (`choices::malformed`) may be actions given to decisions other than
/// priority (the target of an ability being activated), which the engine replaces with its
/// default; what a reversal undoes is the action the player began at priority, so the
/// check compares the game with the one at that priority decision, not with the game in
/// the middle of the action. Found by fuzzing (`crates/mtg-fuzz/seeds/game/
/// crash-rollback-malformed-action-answer`): Stitcher's Graft's equip ability, its target
/// answered with a land play, then the activation reversed as its cost couldn't be paid
/// (with a starting board of Pillar of Origins, whose mana only casts creature spells of
/// its type). These seeds give such a reversal on the first turn.
#[test]
fn reversals_are_checked_from_the_priority_decision_despite_malformed_answers() {
    cr!("733.1");
    let mut checked = 0;
    for (seed, rate) in [(25, 0.3), (27, 0.3), (27, 0.5)] {
        let mut s = setup(
            vec![
                deck("16 Forest, 4 Grizzly Bears"),
                deck("16 Plains, 4 Savannah Lions"),
            ],
            seed,
        );
        s.boards = vec![
            deck("Pillar of Origins, Grizzly Bears, Stitcher's Graft"),
            vec![],
        ];
        s.max_turns = 4;
        s.invalid_rate = rate;
        let r = rollback_identity(&s).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        checked += r.rollbacks;
    }
    assert!(checked > 30, "only {checked} reversed actions");
}

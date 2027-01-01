//! With the limited range of influence option, an effect of a player who has left the game
//! goes on affecting what was within their range as they left: they have no seat any more to
//! measure from (CR 800.4i, 800.4m, 801.2c, 801.10). Found with a test of another engine
//! (docs/xmage-tests): the effect ended with them.

use super::r800_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// Whether P1's land, tapped for P0's Frost Titan, stays tapped through P1's untap step.
fn stays_tapped(mut t: TestGame, leaves: bool) -> bool {
    let land = t.battlefield(P1, "Plains");
    t.answer_targets(P0, &[Entity::Object(land)]);
    t.enter(P0, "Frost Titan");
    t.resolve_all();
    assert!(t.obj_now(land).tapped);
    if leaves {
        concede(&mut t, P0);
    }
    to_step(&mut t, P1, Step::Upkeep);
    let tapped = t.obj_now(land).tapped;
    // It was for one untap step only.
    to_turn_of(&mut t, P2);
    to_step(&mut t, P1, Step::Upkeep);
    assert!(!t.obj_now(land).tapped);
    tapped
}

#[test]
fn an_effect_outlasts_its_controller_at_a_table_with_limited_range() {
    cr!("800.4a", "800.4m", "801.2c", "801.10");
    interp!("range-of-a-player-who-left");
    ruling!(
        "Frost Titan",
        "will prevent it from being untapped during its new controller’s next untap step"
    );
    for leaves in [false, true] {
        assert!(
            stays_tapped(ranged(4, 1), leaves),
            "range 1, leaves: {leaves}"
        );
        assert!(stays_tapped(TestGame::new(4), leaves), "leaves: {leaves}");
    }
}

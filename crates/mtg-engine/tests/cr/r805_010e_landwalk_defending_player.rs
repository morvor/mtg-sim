//! CR 702.14c with shared team turns (805.10d–e): landwalk looks at the lands of the
//! attacker's defending player, the player it's attacking (508.5), not those of the
//! blocking creature's controller, who may be that player's teammate. Found by the
//! differential comparison with the clean-room reference (nversion-combat-3, random
//! Two-Headed Giant games): the engine read the blocker's controller's lands.

use crate::r506_audit_common::*;
use crate::r506_common::{block, declare, go_to};
use mtg_engine::game::{GameConfig, Variant};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn two_headed_giant() -> TestGame {
    TestGame::with_config(
        4,
        GameConfig {
            variant: Variant::TwoHeadedGiant,
            teams: Some(vec![0, 0, 1, 1]),
            ..Default::default()
        },
    )
}

#[test]
fn a_teammate_with_a_swamp_can_block_a_swampwalker_attacking_a_player_without_one() {
    cr!("702.14c", "805.10d", "805.10e", "810.7");
    // Marsh Threader: "Swampwalk (This creature can't be blocked as long as defending
    // player controls a Swamp.)" It attacks P2, who controls no Swamp; P2's teammate P3
    // controls one and blocks with Grizzly Bears.
    let mut t = two_headed_giant();
    let threader = t.battlefield(P0, "Marsh Threader");
    t.battlefield(P3, "Swamp");
    let bears = t.battlefield(P3, "Grizzly Bears");
    t.set_step(P0, Step::BeginningOfCombat);
    declare(&mut t, &[(threader, Entity::Player(P2))]);
    go_to(&mut t, Step::DeclareAttackers);
    assert!(t.g.is_attacking(threader));
    assert!(t.g.can_block(bears, threader));
    let decider = t.g.primary_player(P2);
    block(&mut t, decider, &[(bears, threader)]);
    go_to(&mut t, Step::DeclareBlockers);
    assert_eq!(blocking(&t, bears), vec![threader]);
    assert!(blocked(&t, threader));
}

#[test]
fn a_swampwalker_attacking_a_player_with_a_swamp_cant_be_blocked_by_their_teammate() {
    cr!("702.14c", "805.10d", "805.10e");
    // The other way round: P2 controls a Swamp, P3 doesn't. The Threader attacking P2
    // can't be blocked, by P2's creatures or P3's.
    let mut t = two_headed_giant();
    let threader = t.battlefield(P0, "Marsh Threader");
    t.battlefield(P2, "Swamp");
    let bears = t.battlefield(P3, "Grizzly Bears");
    let other = t.battlefield(P2, "Grizzly Bears");
    t.set_step(P0, Step::BeginningOfCombat);
    declare(&mut t, &[(threader, Entity::Player(P2))]);
    go_to(&mut t, Step::DeclareAttackers);
    assert!(!t.g.can_block(bears, threader));
    assert!(!t.g.can_block(other, threader));
    let decider = t.g.primary_player(P2);
    block(&mut t, decider, &[(bears, threader)]);
    go_to(&mut t, Step::DeclareBlockers);
    assert!(blocking(&t, bears).is_empty());
    assert!(!blocked(&t, threader));
}

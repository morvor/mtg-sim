//! CR 702.14c with shared team turns (805.10d–e): landwalk looks at the lands of the
//! attacker's defending player, the player it's attacking (508.5), not those of the
//! blocking creature's controller, who may be that player's teammate. Found by the
//! differential comparison with the clean-room reference (nversion-combat-3, random
//! Two-Headed Giant games): the engine read the blocker's controller's lands.

use crate::r506_audit_common::*;
use crate::r506_common::{block, declare, go_to, set_protector};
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

#[test]
fn a_swampwalker_attacking_a_planeswalker_or_battle_looks_at_its_controller_or_protector() {
    cr!("702.14c", "508.5", "310.9d", "805.10d", "805.10e");
    // The battle case: P3's teammate blocks a creature attacking a battle P3 protects, as
    // 805.10d allows under shared team turns (over 310.9c; decided by the user, Dec 24).
    interp!("battle-attackers-blockable-by-the-protectors-team");
    // The Threader attacks Jace Beleren, a planeswalker P3 controls, or P0's Invasion of
    // Azgol, a battle P3 protects: its defending player is P3 (508.5, 805.10e; 310.9d), whose
    // teammate P2 may block it (805.10d). Only P3's lands count: P2's Bears can block it
    // when P2 controls the Swamp, and can't when P3 does.
    for battle in [false, true] {
        for swamp_of in [P2, P3] {
            let mut t = two_headed_giant();
            let threader = t.battlefield(P0, "Marsh Threader");
            let target = if battle {
                let b = t.battlefield(P0, "Invasion of Azgol");
                set_protector(&mut t, b, P3);
                b
            } else {
                t.battlefield(P3, "Jace Beleren")
            };
            t.battlefield(swamp_of, "Swamp");
            let bears = t.battlefield(P2, "Grizzly Bears");
            t.set_step(P0, Step::BeginningOfCombat);
            declare(&mut t, &[(threader, Entity::Object(target))]);
            go_to(&mut t, Step::DeclareAttackers);
            let case = format!("battle {battle}, Swamp of {swamp_of:?}");
            assert_eq!(
                attacks(&t, threader),
                Some(Entity::Object(target)),
                "{case}"
            );
            let combat = t.g.combat.as_ref().unwrap();
            assert_eq!(
                combat.defending_player_of(&t.g, threader),
                Some(P3),
                "{case}"
            );
            assert_eq!(t.g.can_block(bears, threader), swamp_of == P2, "{case}");
            let decider = t.g.primary_player(P2);
            block(&mut t, decider, &[(bears, threader)]);
            go_to(&mut t, Step::DeclareBlockers);
            assert_eq!(blocked(&t, threader), swamp_of == P2, "{case}");
            assert_eq!(blocking(&t, bears).is_empty(), swamp_of == P3, "{case}");
        }
    }
}

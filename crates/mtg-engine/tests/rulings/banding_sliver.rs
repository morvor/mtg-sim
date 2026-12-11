//! Banding Sliver's rulings on a blocking creature with banding (CR 702.22j): the
//! defending player, who controls the creature with banding, divides the attacking
//! creature's combat damage among the creatures blocking it as they choose. The ruling's
//! "damage assignment order" is outdated (CR 510.1c since the CR effective 2024-11-08;
//! docs/RULING_DISCREPANCIES.md); what still holds is tested here.

use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn a_blocking_banding_sliver_lets_its_controller_divide_the_attackers_damage() {
    cr!("702.22j", "510.1c");
    ruling!(
        "Banding Sliver",
        "While blocking, a creature with banding can block along with any number of creatures"
    );
    ruling!(
        "Banding Sliver",
        "the player who controls the creature with banding can assign the other creature’s damage"
    );
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P0, "Craw Wurm");
    let sliver = t.battlefield(P1, "Banding Sliver");
    let bears = t.battlefield(P1, "Grizzly Bears");
    // The defending player divides Craw Wurm's 6 damage: 2 to the Sliver (less than lethal
    // damage) and 4 to the Bears.
    t.answer(P1, DecisionKind::Damage, Answer::Numbers(vec![2, 4]));
    t.attack(
        &[(wurm, Entity::Player(P1))],
        &[(sliver, wurm), (bears, wurm)],
    );
    let asked = t.asked();
    assert!(
        asked.iter().any(|(p, d)| *p == P1
            && matches!(d, mtg_engine::decision::Decision::AssignCombatDamage { creature, .. } if *creature == wurm)),
        "the defending player assigns Craw Wurm's damage"
    );
    t.settle();
    assert!(t.on_battlefield(sliver));
    assert_eq!(t.obj_now(sliver).damage, 2);
    assert!(!t.on_battlefield(bears));
    assert_eq!(t.g.turn.step, Step::EndOfCombat);
}

//! CR 118.3, 601.2h, 602.2b: a permanent sacrificed for one part of a cost can't be sacrificed
//! for another. A cost that could be paid isn't left unpayable by what's chosen for the
//! first of two parts that could take the same permanent: only a choice that leaves the
//! others payable is offered (found by the review of leftovers-dec23-1).

use crate::r601_audit_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::Action;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Whether P0 is offered the `index`th activated ability of `source`.
fn offered(t: &mut TestGame, source: ObjectId, index: usize) -> bool {
    t.g.recompute();
    t.g.turn.priority = Some(P0);
    let activated = |a: &&ability::Ability| matches!(a.kind, AbilityKind::Activated(_));
    let mut abilities = t.g.obj(source).chars.abilities.iter().filter(activated);
    let ability = abilities.nth(index).unwrap().uid;
    t.g.legal_actions(P0)
        .contains(&Action::Activate { source, ability })
}

/// Jarad, Golgari Lich Lord: "Sacrifice a Swamp and a Forest: Return Jarad from your
/// graveyard to your hand." With an Overgrown Tomb and a Swamp, the Tomb is the Forest.
#[test]
fn the_land_that_is_both_types_is_sacrificed_for_the_part_nothing_else_pays() {
    cr!("118.3", "601.2h", "602.2b");
    interp!("default-cost-helpers");
    ruling!(
        "Jarad, Golgari Lich Lord",
        "Even if one of the lands you sacrifice is both a Swamp and a Forest, you have to sacrifice another land that is a Swamp or a Forest."
    );
    supported("Jarad, Golgari Lich Lord");
    for (lands, payable) in [
        (vec!["Overgrown Tomb", "Swamp"], true),
        (vec!["Swamp", "Overgrown Tomb"], true),
        (vec!["Overgrown Tomb", "Forest"], true),
        (vec!["Overgrown Tomb", "Mountain"], false),
    ] {
        // The player tries to sacrifice the Tomb as the Swamp, or doesn't say.
        for asks in [true, false] {
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::PrecombatMain);
            let jarad = t.graveyard(P0, "Jarad, Golgari Lich Lord");
            let ids: Vec<ObjectId> = lands.iter().map(|l| t.battlefield(P0, l)).collect();
            if asks {
                let tomb = lands.iter().position(|l| *l == "Overgrown Tomb").unwrap();
                t.answer_choose(P0, &[ids[tomb].into()]);
            }
            assert_eq!(offered(&mut t, jarad, 1), payable, "{lands:?}");
            assert_eq!(t.activate(P0, jarad, 1, &[]).is_ok(), payable, "{lands:?}");
            assert!(ids.iter().all(|l| t.on_battlefield(*l) != payable));
            t.resolve_all();
            assert_eq!(t.in_hand(P0, "Jarad, Golgari Lich Lord"), payable);
        }
    }
}

/// Where either land leaves the other part payable, the player's choice stands.
#[test]
fn a_choice_that_leaves_the_rest_payable_stands() {
    cr!("601.2h", "602.2b");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let jarad = t.graveyard(P0, "Jarad, Golgari Lich Lord");
    let swamp = t.battlefield(P0, "Swamp");
    let tomb = t.battlefield(P0, "Overgrown Tomb");
    let forest = t.battlefield(P0, "Forest");
    t.answer_choose(P0, &[tomb.into()]);
    t.activate(P0, jarad, 1, &[]).unwrap();
    assert!(t.on_battlefield(swamp));
    assert!(!t.on_battlefield(tomb) && !t.on_battlefield(forest));
}

/// Viscerid Drone: "{T}, Sacrifice a creature and a Swamp: Destroy target nonartifact
/// creature. It can't be regenerated." With Kormus Bell ("All Swamps are 1/1 black creatures
/// that are still lands.") the only Swamp isn't the creature, the Drone is.
#[test]
fn a_swamp_that_is_a_creature_is_sacrificed_as_the_swamp() {
    cr!("118.3", "601.2h", "602.2b");
    supported("Viscerid Drone");
    supported("Kormus Bell");
    for swamps in [1, 2] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Kormus Bell");
        let lands = t.lands(P0, "Swamp", swamps);
        let drone = t.battlefield(P0, "Viscerid Drone");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.set_step(P0, Step::PrecombatMain);
        assert!(offered(&mut t, drone, 0));
        t.answer_choose(P0, &[lands[0].into()]);
        t.activate(P0, drone, 0, &[bears.into()]).unwrap();
        // With two Swamps, one is the creature, as chosen.
        assert_eq!(t.on_battlefield(drone), swamps == 2);
        assert!(lands.iter().all(|l| !t.on_battlefield(*l)));
        t.resolve_all();
        assert!(!t.on_battlefield(bears));
    }
}

//! Heirloom Epic (compiled; was hand-written): the activated ability's
//! `CostRule::TapRatherThanPayMana` (CR 602.1e).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn creatures_may_be_tapped_rather_than_paying_mana() {
    cr!("602.2b", "601.2h");
    ruling!(
        "Heirloom Epic",
        "even one you haven't controlled continuously since the beginning of your most recent turn"
    );
    let mut t = TestGame::new(2);
    let epic = t.battlefield(P0, "Heirloom Epic");
    let bears: Vec<ObjectId> = (0..3)
        .map(|_| t.battlefield_sick(P0, "Grizzly Bears"))
        .collect();
    t.lands(P0, "Forest", 1);
    let es: Vec<Entity> = bears.iter().map(|b| Entity::Object(*b)).collect();
    t.answer_choose(P0, &es);
    t.activate(P0, epic, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1);
    for b in bears {
        assert!(t.obj_now(b).tapped);
    }
}

#[test]
fn not_without_enough_mana_and_creatures() {
    cr!("602.2b");
    let mut t = TestGame::new(2);
    let epic = t.battlefield(P0, "Heirloom Epic");
    t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 2);
    assert!(t.activate(P0, epic, 0, &[]).is_err());
}

#[test]
fn by_default_only_the_creatures_the_mana_cant_pay_for_are_tapped() {
    cr!("602.2b", "601.2h");
    interp!("default-cost-helpers");
    // No answer queued: with two Wastes, two of the three Grizzly Bears are tapped; with
    // four Wastes, none.
    for (wastes, n) in [(2, 2), (4, 0)] {
        let mut t = TestGame::new(2);
        let epic = t.battlefield(P0, "Heirloom Epic");
        let bears: Vec<ObjectId> = (0..3).map(|_| t.battlefield(P0, "Grizzly Bears")).collect();
        let lands = t.lands(P0, "Wastes", wastes);
        t.activate(P0, epic, 0, &[]).unwrap();
        assert_eq!(bears.iter().filter(|b| t.obj_now(**b).tapped).count(), n);
        assert!(lands.iter().all(|l| t.obj_now(*l).tapped));
        t.resolve_all();
        assert_eq!(t.hand_size(P0), 1);
    }
}

#[test]
fn by_default_the_creature_whose_mana_isnt_needed_is_tapped() {
    cr!("302.6", "601.2g", "601.2h", "602.2b");
    interp!("default-cost-helpers");
    // Two Forests, Llanowar Elves, and another that came this turn and can't make mana: the
    // {4} takes the first's mana, and only the second may be tapped rather than pay the rest.
    for sick_first in [false, true] {
        let mut t = TestGame::new(2);
        let epic = t.battlefield(P0, "Heirloom Epic");
        if sick_first {
            t.battlefield_sick(P0, "Llanowar Elves");
        }
        t.battlefield(P0, "Llanowar Elves");
        if !sick_first {
            t.battlefield_sick(P0, "Llanowar Elves");
        }
        t.lands(P0, "Forest", 2);
        t.activate(P0, epic, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.hand_size(P0), 1, "sick first: {sick_first}");
    }
}

/// Beastcaller Savant's mana can be spent only to cast a creature spell, so with three Wastes the
/// Savant itself is tapped rather than pay the fourth mana. By default nothing was, as if its mana
/// could pay, and the activation was reversed. With Llanowar Elves twice and nothing else, only two
/// of the four mana can be paid, whether an Elf makes one or is tapped rather than pay it: the
/// ability isn't offered (it was, each Elf counted for both).
#[test]
fn a_creature_is_tapped_whose_mana_cant_pay_for_the_ability() {
    cr!("106.6", "118.3", "601.2g", "601.2h", "602.2b");
    interp!("default-cost-helpers");
    ruling!(
        "Beastcaller Savant",
        "It can't be spent to pay the costs of abilities of creatures you control"
    );
    ruling!(
        "Heirloom Epic",
        "You won't be able to tap it again rather than pay one of the mana in Heirloom Epic's activation cost"
    );
    let offered = |t: &mut TestGame, epic: ObjectId| {
        t.set_step(P0, turn::Step::PrecombatMain);
        t.g.turn.priority = Some(P0);
        let of = |a: &decision::Action| matches!(a, decision::Action::Activate { source, .. } if *source == epic);
        t.g.legal_actions(P0).iter().any(of)
    };
    for (creatures, lands, pays) in [
        (&["Beastcaller Savant"][..], 3, true),
        (&["Beastcaller Savant"], 2, false),
        (&["Llanowar Elves", "Llanowar Elves"], 2, true),
        (&["Llanowar Elves", "Llanowar Elves"], 1, false),
        (&["Llanowar Elves", "Llanowar Elves"], 0, false),
    ] {
        let mut t = TestGame::new(2);
        let epic = t.battlefield(P0, "Heirloom Epic");
        for c in creatures {
            t.battlefield(P0, c);
        }
        t.lands(P0, "Wastes", lands);
        assert_eq!(offered(&mut t, epic), pays, "{creatures:?}, {lands} Wastes");
        let activated = t.activate(P0, epic, 0, &[]);
        assert_eq!(activated.is_ok(), pays, "{creatures:?}, {lands} Wastes");
        t.resolve_all();
        assert_eq!(t.hand_size(P0), usize::from(pays));
    }
}

#[test]
fn a_creature_too_new_to_make_mana_is_tapped_first() {
    cr!("302.6", "602.2b", "601.2g", "601.2h");
    interp!("default-cost-helpers");
    // With two Wastes and two Llanowar Elves, one of them new, the other one makes mana.
    for new_first in [true, false] {
        let mut t = TestGame::new(2);
        let epic = t.battlefield(P0, "Heirloom Epic");
        t.lands(P0, "Wastes", 2);
        for new in [new_first, !new_first] {
            match new {
                true => t.battlefield_sick(P0, "Llanowar Elves"),
                false => t.battlefield(P0, "Llanowar Elves"),
            };
        }
        assert!(t.activate(P0, epic, 0, &[]).is_ok(), "{new_first}");
    }
}

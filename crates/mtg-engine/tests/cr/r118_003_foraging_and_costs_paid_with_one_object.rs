//! CR 118.3, 601.2h: what foraging (CR 701.61a) may be paid with, as a cost and for mana, and
//! one creature tapped for one part of a cost and then sacrificed for another.

use crate::r601_audit_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// A Food that makes no mana, and is a creature.
const FOOD: &str = "Gingerbrute";

/// `n` cards in P0's graveyard.
fn graveyard(t: &mut TestGame, n: usize) {
    for _ in 0..n {
        t.graveyard(P0, "Wastes");
    }
}

/// Yasharn, Implacable Earth: "Players can't pay life or sacrifice nonland permanents to cast
/// spells or activate abilities." Feed the Cycle ({1}{B}, "forage or pay {B}") with two Swamps.
#[test]
fn a_food_isnt_sacrificed_to_forage_where_it_cant_be_for_a_cost() {
    cr!("701.61a", "118.3", "601.2b");
    ruling!(
        "Yasharn, Implacable Earth",
        "that spell or ability can’t be cast or activated"
    );
    ruling!(
        "Feed the Cycle",
        "If you don't have enough cards in your graveyard or a Food on the battlefield, you can't choose to forage."
    );
    for (yasharn, food, cards, castable) in [
        (false, true, 0, true),
        (true, true, 0, false),
        (true, true, 2, false),
        (true, true, 3, true),
        (true, false, 3, true),
        (false, false, 2, false),
    ] {
        let mut t = main_phase();
        if yasharn {
            t.battlefield(P1, "Yasharn, Implacable Earth");
        }
        let food = food.then(|| t.battlefield(P0, FOOD));
        graveyard(&mut t, cards);
        t.lands(P0, "Swamp", 2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let feed = t.hand(P0, "Feed the Cycle");
        let case = format!("{yasharn} {food:?} {cards}");
        let can = can_cast(&mut t, P0, feed, CastMethod::Normal);
        assert_eq!(can, castable, "{case}");
        if can {
            t.cast(P0, feed).target(bears).go();
            if let (true, Some(f)) = (yasharn, food) {
                assert!(t.on_battlefield(f), "{case}");
                assert_eq!(t.graveyard_size(P0), 0, "{case}");
            }
        }
    }
    // An ability's cost: Camellia, the Seedmiser's "{2}, Forage: ...".
    for (yasharn, activatable) in [(false, true), (true, false)] {
        let mut t = main_phase();
        if yasharn {
            t.battlefield(P1, "Yasharn, Implacable Earth");
        }
        let camellia = t.battlefield(P0, "Camellia, the Seedmiser");
        let food = t.battlefield(P0, FOOD);
        t.lands(P0, "Swamp", 2);
        let done = t.activate(P0, camellia, 0, &[]).is_ok();
        assert_eq!(done, activatable);
        assert_eq!(t.on_battlefield(food), yasharn);
    }
}

/// Thornvault Forager: "{T}, Forage: Add two mana in any combination of colors." pays for
/// Grizzly Bears ({1}{G}) with three cards or a Food, and isn't used where lands do.
#[test]
fn foraging_for_mana_pays_for_a_spell() {
    cr!("701.61a", "605.3a", "601.2g");
    ruling!(
        "Thornvault Forager",
        "If you don't have enough cards in your graveyard or a Food on the battlefield, you can't choose to forage."
    );
    interp!("automatic-mana-payment");
    for (food, cards, yasharn, castable) in [
        (false, 0, false, false),
        (false, 2, false, false),
        (false, 3, false, true),
        (true, 0, false, true),
        (true, 0, true, false),
        (true, 3, true, true),
    ] {
        let mut t = main_phase();
        t.battlefield(P0, "Thornvault Forager");
        if yasharn {
            t.battlefield(P1, "Yasharn, Implacable Earth");
        }
        let food = food.then(|| t.battlefield(P0, FOOD));
        graveyard(&mut t, cards);
        let bears = t.hand(P0, "Grizzly Bears");
        let case = format!("{food:?} {cards} {yasharn}");
        let can = can_cast(&mut t, P0, bears, CastMethod::Normal);
        assert_eq!(can, castable, "{case}");
        if can {
            t.cast(P0, bears).go();
            let foraged = (cards == 3 && t.graveyard_size(P0) == 0)
                ^ food.is_some_and(|f| !t.on_battlefield(f));
            assert!(foraged, "{case}");
        }
    }
    let mut t = main_phase();
    let forager = t.battlefield(P0, "Thornvault Forager");
    let food = t.battlefield(P0, FOOD);
    graveyard(&mut t, 3);
    t.lands(P0, "Forest", 2);
    let bears = t.hand(P0, "Grizzly Bears");
    t.cast(P0, bears).go();
    assert!(!is_tapped(&t, forager) && t.on_battlefield(food));
    assert_eq!(t.graveyard_size(P0), 3);
}

/// Feed the Cycle ({1}{B}, "forage or pay {B}") paid with Thornvault Forager: what is foraged
/// for mana isn't there to forage again.
#[test]
fn what_is_foraged_for_mana_isnt_foraged_for_the_spell_too() {
    cr!("701.61a", "118.3", "601.2g", "601.2h");
    ruling!(
        "Feed the Cycle",
        "You can't sacrifice a Food to pay multiple costs."
    );
    for (food, cards, swamps, castable) in [
        // The mana takes one, the spell the other.
        (true, 3, 0, true),
        (false, 6, 0, true),
        (false, 3, 0, false),
        (true, 0, 0, false),
        (true, 2, 0, false),
        // The Forager's {G} and {B}, and foraging; or its two mana and {B}, for "pay {B}".
        (false, 3, 1, true),
        (true, 0, 1, true),
        (false, 2, 1, false),
    ] {
        let mut t = main_phase();
        t.battlefield(P0, "Thornvault Forager");
        if food {
            t.battlefield(P0, FOOD);
        }
        graveyard(&mut t, cards);
        t.lands(P0, "Swamp", swamps);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let feed = t.hand(P0, "Feed the Cycle");
        let case = format!("{food} {cards} {swamps}");
        let can = can_cast(&mut t, P0, feed, CastMethod::Normal);
        assert_eq!(can, castable, "{case}");
        if can {
            t.cast(P0, feed).target(bears).go();
            assert!(matches!(t.zone(feed), Zone::Stack), "{case}");
        }
    }
}

/// Springleaf Drum ("{T}, Tap an untapped creature you control: Add one mana of any color.")
/// and Village Rites ({B}, "sacrifice a creature"): one creature, tapped for the mana before
/// it's sacrificed for the spell.
#[test]
fn a_creature_tapped_for_mana_is_sacrificed_for_the_spell() {
    cr!("118.3", "601.2g", "601.2h");
    ruling!(
        "Springleaf Drum",
        "You can tap a creature that hasn't been under your control since your most recent turn began to activate Springleaf Drum's ability."
    );
    for (creatures, tapped, castable) in [(1, false, true), (1, true, false), (2, true, false)] {
        let mut t = main_phase();
        t.battlefield(P0, "Springleaf Drum");
        for _ in 0..creatures {
            let c = t.battlefield_sick(P0, "Grizzly Bears");
            t.g.obj_mut(c).tapped = tapped;
        }
        let rites = t.hand(P0, "Village Rites");
        let can = can_cast(&mut t, P0, rites, CastMethod::Normal);
        assert_eq!(can, castable, "{creatures} {tapped}");
        if can {
            t.cast(P0, rites).go();
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
        }
    }
}

/// The same between two mana abilities: Birchlore Rangers ("Tap two untapped Elves you
/// control: Add one mana of any color.") and Phyrexian Altar ("Sacrifice a creature: Add one
/// mana of any color.") make three mana with two Elves, for Blood Vassal ({2}{B}).
#[test]
fn creatures_tapped_for_mana_are_sacrificed_for_mana() {
    cr!("118.3", "601.2g", "605.3a");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    ruling!(
        "Birchlore Rangers",
        "You may tap any untapped permanents you control with the appropriate creature type (including this creature)"
    );
    for (elves, tapped, castable) in [(2, false, true), (2, true, false), (1, false, false)] {
        let mut t = main_phase();
        t.battlefield(P0, "Phyrexian Altar");
        let rangers = t.battlefield(P0, "Birchlore Rangers");
        t.g.obj_mut(rangers).tapped = tapped;
        for _ in 1..elves {
            t.battlefield(P0, "Elvish Visionary");
        }
        let vassal = t.hand(P0, "Blood Vassal");
        let can = can_cast(&mut t, P0, vassal, CastMethod::Normal);
        assert_eq!(can, castable, "{elves} {tapped}");
        if can {
            t.cast(P0, vassal).go();
            assert_eq!(t.graveyard_size(P0), 2);
        }
    }
}

/// What sacrifices it may be its own mana ability: Blood Pet ("Sacrifice this creature: Add
/// {B}.") and Blood Vassal ("... Add {B}{B}."), tapped for Springleaf Drum first, make two and
/// three mana with it.
#[test]
fn a_creature_tapped_for_mana_is_sacrificed_for_its_own_mana() {
    cr!("118.3", "601.2g", "605.3a");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    for (creature, spell, tapped, castable) in [
        ("Blood Pet", "Night's Whisper", false, true),
        ("Blood Pet", "Night's Whisper", true, false),
        ("Blood Vassal", "Mindstab Thrull", false, true),
        ("Blood Vassal", "Sengir Autocrat", false, false),
    ] {
        let mut t = main_phase();
        let drum = t.battlefield(P0, "Springleaf Drum");
        let creature = t.battlefield(P0, creature);
        t.g.obj_mut(creature).tapped = tapped;
        let card = t.hand(P0, spell);
        let can = can_cast(&mut t, P0, card, CastMethod::Normal);
        assert_eq!(can, castable, "{spell} {tapped}");
        if can {
            t.cast(P0, card).go();
            assert!(is_tapped(&t, drum), "{spell}");
            assert_eq!(t.zone(creature), Zone::Graveyard(P0), "{spell}");
        }
    }
}

/// Two parts of one spell's cost: Fling ({1}{R}, "sacrifice a creature") with the conspire
/// Wort, the Raidmother gives it, two creatures to tap and one of them to sacrifice.
#[test]
fn a_creature_tapped_to_conspire_is_sacrificed_for_the_spell() {
    cr!("118.3", "601.2h", "702.78a");
    ruling!(
        "Fling",
        "Use the sacrificed creature's power as it last existed on the battlefield"
    );
    let mut t = main_phase();
    let wort = t.battlefield(P0, "Wort, the Raidmother");
    let piker = t.battlefield(P0, "Goblin Piker");
    t.lands(P0, "Mountain", 2);
    let fling = t.hand(P0, "Fling");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    t.answer_choose(P0, &[Entity::Object(wort), Entity::Object(piker)]);
    t.answer_choose(P0, &[Entity::Object(piker)]);
    t.cast(P0, fling).target(P1).go();
    assert!(is_tapped(&t, wort));
    assert_eq!(t.zone(piker), Zone::Graveyard(P0));
    t.resolve_all();
    // Goblin Piker's 2 power, twice.
    assert_eq!(t.life(P1), 16);
}

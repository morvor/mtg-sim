//! Bludgeon Brawl (formerly hand-written; compiled by `src/oracle/patterns/becomes_type_with_x.rs`).

use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn noncreature_artifacts_are_equipment_with_their_mana_value() {
    cr!("301.5", "702.6a");
    ruling!("Bludgeon Brawl", "types and abilities");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bludgeon Brawl");
    // Mind Stone has mana value 2.
    let stone = t.battlefield(P0, "Mind Stone");
    let bear = t.battlefield(P0, "Grizzly Bears");
    assert!(t.obj_now(stone).chars.has_subtype("Equipment"));
    t.lands(P0, "Plains", 2);
    let equip =
        t.g.obj(stone)
            .chars
            .abilities
            .iter()
            .filter(|a| matches!(a.kind, mtg_engine::ability::AbilityKind::Activated(_)))
            .position(|a| a.text.starts_with("Equip"))
            .expect("an equip ability");
    t.activate(P0, stone, equip, &[Entity::Object(bear)])
        .unwrap();
    t.resolve_all();
    assert_eq!(t.obj_now(stone).attached_to, Some(Entity::Object(bear)));
    assert_eq!(t.pt(bear), (4, 2));
    // It still has its mana ability.
    assert!(t
        .g
        .obj(stone)
        .chars
        .abilities
        .iter()
        .any(|a| a.text.contains("Add {C}")));
}

#[test]
fn artifact_creatures_and_equipment_are_unaffected() {
    cr!("301.5");
    ruling!(
        "Bludgeon Brawl",
        "An Equipment that’s also a creature can’t be equipped to anything"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bludgeon Brawl");
    let thopter = t.battlefield(P0, "Ornithopter");
    assert!(!t.obj_now(thopter).chars.has_subtype("Equipment"));
}

/// Five Treasures, a Food and Magda, Brazen Outlaw for P0.
fn treasures(t: &mut TestGame) -> (ObjectId, ObjectId, ObjectId) {
    for _ in 0..5 {
        t.enter(P0, "Prosperous Innkeeper");
    }
    let goose = t.enter(P0, "Gilded Goose");
    t.resolve_all();
    let magda = t.battlefield(P0, "Magda, Brazen Outlaw");
    let treasure = t.named_on_battlefield("Treasure Token")[0];
    assert_eq!(t.named_on_battlefield("Treasure Token").len(), 5);
    (magda, goose, treasure)
}

fn has_text(t: &TestGame, id: ObjectId, text: &str) -> bool {
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .any(|a| a.text.contains(text))
}

/// "Is an Equipment", without "in addition to its other types": Equipment replaces the
/// artifact's other artifact types. Its card types, its subtypes of other sets and its
/// abilities stay.
#[test]
fn equipment_replaces_the_other_artifact_types() {
    cr!("205.1a", "205.3g");
    interp!("equipment-replaces-other-artifact-types");
    ruling!("Bludgeon Brawl", "types and abilities");
    let mut t = TestGame::new(2);
    let (magda, goose, treasure) = treasures(&mut t);
    let food = t.named_on_battlefield("Food Token")[0];
    let copter = t.battlefield(P0, "Smuggler's Copter");
    let furnace = t.battlefield(P0, "Great Furnace");
    let brawl = t.battlefield(P0, "Bludgeon Brawl");
    t.settle();
    for (id, old) in [(treasure, "Treasure"), (food, "Food"), (copter, "Vehicle")] {
        let c = &t.obj_now(id).chars;
        assert!(c.has_subtype("Equipment"), "{old}");
        assert!(!c.has_subtype(old), "{old}");
        assert!(c.is(CardType::Artifact), "{old}");
    }
    assert!(has_text(&t, treasure, "Add one mana of any color"));
    assert!(has_text(&t, food, "You gain 3 life"));
    // An artifact land is still a land.
    assert!(t.obj_now(furnace).chars.is(CardType::Land));
    assert!(t.obj_now(furnace).chars.has_subtype("Equipment"));
    // "Sacrifice five Treasures" and "Sacrifice a Food" have nothing to sacrifice.
    assert!(t.activate(P0, magda, 0, &[]).is_err());
    let food_ability = 1;
    assert!(t.activate(P0, goose, food_ability, &[]).is_err());
    // A Vehicle that becomes a creature isn't an Equipment any more, and is a Vehicle.
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.answer_choose(P0, &[Entity::Object(bear)]);
    let crew =
        t.g.obj(copter)
            .chars
            .abilities
            .iter()
            .filter(|a| matches!(a.kind, mtg_engine::ability::AbilityKind::Activated(_)))
            .position(|a| a.text.starts_with("Crew"))
            .expect("a crew ability");
    t.activate(P0, copter, crew, &[]).unwrap();
    t.resolve_all();
    let c = &t.obj_now(copter).chars;
    assert!(c.is(CardType::Creature));
    assert!(c.has_subtype("Vehicle") && !c.has_subtype("Equipment"));
    // Without Bludgeon Brawl they're Treasures again.
    t.g.destroy(brawl, None);
    t.settle();
    assert!(t.obj_now(treasure).chars.has_subtype("Treasure"));
    assert!(t.activate(P0, magda, 0, &[]).is_ok());
}

/// Only subtypes of the artifact types' set are replaced: with everything an artifact, a
/// Forest is still a Forest, a Shrine a Shrine and a kindred enchantment a Faerie; so is the
/// Forest that Yedora, Grave Gardener returns a creature as, face down.
#[test]
fn subtypes_of_other_sets_stay() {
    cr!("205.1a", "205.3i", "205.3h", "205.3m");
    interp!("equipment-replaces-other-artifact-types");
    let mut t = TestGame::new(2);
    let yedora = t.battlefield(P0, "Yedora, Grave Gardener");
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.g.destroy(bear, None);
    t.resolve_all();
    t.g.destroy(yedora, None);
    t.settle();
    assert!(t.on_battlefield(bear));
    let kept = [
        (t.g.current(bear), "Forest"),
        (t.battlefield(P0, "Forest"), "Forest"),
        (t.battlefield(P0, "Bitterblossom"), "Faerie"),
        (t.battlefield(P0, "Honden of Seeing Winds"), "Shrine"),
    ];
    t.battlefield(P0, "Mycosynth Lattice");
    t.battlefield(P0, "Bludgeon Brawl");
    t.g.recompute();
    for (id, subtype) in kept {
        let c = &t.obj_now(id).chars;
        assert!(c.is(CardType::Artifact), "{subtype}");
        assert!(c.has_subtype("Equipment"), "{subtype}");
        assert!(c.has_subtype(subtype), "{subtype}");
    }
}

/// Dan Lewis has the words Bludgeon Brawl lacks, "in addition to their other types", so his
/// Treasures stay Treasures.
#[test]
fn dan_lewis_adds_equipment_to_the_other_types() {
    cr!("205.1b");
    ruling!(
        "Dan Lewis",
        "The affected artifacts retain their other types and abilities"
    );
    let mut t = TestGame::new(2);
    let (magda, _, treasure) = treasures(&mut t);
    t.battlefield(P0, "Dan Lewis");
    t.g.recompute();
    let c = &t.obj_now(treasure).chars;
    assert!(c.has_subtype("Equipment") && c.has_subtype("Treasure"));
    assert!(t.activate(P0, magda, 0, &[]).is_ok());
}

fn subtypes(t: &mut TestGame, id: ObjectId) -> Vec<String> {
    t.g.recompute();
    let c = &t.obj_now(id).chars;
    let mut v: Vec<String> = c.subtypes.iter().map(|s| s.to_string()).collect();
    v.sort();
    v
}

/// How many equip abilities a permanent has.
fn equip_abilities(t: &mut TestGame, id: ObjectId) -> usize {
    t.g.recompute();
    let abilities = &t.obj_now(id).chars.abilities;
    let equip = abilities.iter().filter(|a| {
        matches!(a.kind, mtg_engine::ability::AbilityKind::Activated(_))
            && a.text.starts_with("Equip")
    });
    equip.count()
}

/// What Bludgeon Brawl applies to depends on the effects that change card types, so it waits
/// for them, whichever is older: a Vehicle that Song of the Dryads makes a Forest land isn't
/// an artifact, and one that March of the Machines makes a creature stays a Vehicle.
#[test]
fn effects_that_change_card_types_apply_first() {
    cr!("205.1a", "613.8a", "613.8b");
    interp!("equipment-replaces-other-artifact-types");
    for brawl_first in [true, false] {
        for (changer, expected) in [
            ("Song of the Dryads", "Forest"),
            ("March of the Machines", "Vehicle"),
        ] {
            let mut t = TestGame::new(2);
            let copter = t.battlefield(P0, "Smuggler's Copter");
            if brawl_first {
                t.battlefield(P0, "Bludgeon Brawl");
            }
            let changer = t.battlefield(P0, changer);
            if expected == "Forest" {
                assert!(t.g.attach(changer, Entity::Object(copter)));
            }
            if !brawl_first {
                t.battlefield(P0, "Bludgeon Brawl");
            }
            t.settle();
            assert_eq!(subtypes(&mut t, copter), [expected], "{brawl_first}");
            assert_eq!(equip_abilities(&mut t, copter), 0, "{brawl_first}");
            t.g.destroy(changer, None);
            t.settle();
            assert_eq!(subtypes(&mut t, copter), ["Equipment"], "{brawl_first}");
        }
    }
}

/// A creature that Swift Reconfiguration ("Enchant creature or Vehicle") makes a noncreature
/// Vehicle is an Equipment and no longer a Vehicle under Bludgeon Brawl: the Aura enchants an
/// illegal permanent, and without it the creature is one again.
#[test]
fn swift_reconfiguration_enchants_neither_a_creature_nor_a_vehicle_then() {
    cr!("205.1a", "303.4c", "704.5m");
    interp!("equipment-replaces-other-artifact-types");
    for brawl_first in [true, false] {
        let mut t = TestGame::new(2);
        if brawl_first {
            t.battlefield(P0, "Bludgeon Brawl");
        }
        let bear = t.battlefield(P0, "Grizzly Bears");
        let swift = t.battlefield(P0, "Swift Reconfiguration");
        assert!(t.g.attach(swift, Entity::Object(bear)));
        if !brawl_first {
            t.settle();
            assert_eq!(subtypes(&mut t, bear), ["Vehicle"]);
            t.battlefield(P0, "Bludgeon Brawl");
        }
        assert_eq!(subtypes(&mut t, bear), ["Equipment"]);
        t.settle();
        assert!(t.in_graveyard(P0, "Swift Reconfiguration"));
        assert!(t.obj_now(bear).chars.is(CardType::Creature));
        assert_eq!(subtypes(&mut t, bear), ["Bear"]);
    }
}

/// Of two effects that each make "non-Equipment" artifacts Equipment, applying either stops
/// the other: a dependency loop, so the older one applies. A second Bludgeon Brawl adds
/// nothing until the first is gone; Dan Lewis adds Equipment to a Vehicle only if he's older.
#[test]
fn the_older_of_two_effects_that_make_equipment_applies() {
    cr!("613.7", "613.8b", "205.1a", "205.1b");
    interp!("equipment-replaces-other-artifact-types");
    let mut t = TestGame::new(2);
    let stone = t.battlefield(P0, "Mind Stone");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let first = t.battlefield(P0, "Bludgeon Brawl");
    t.battlefield(P0, "Bludgeon Brawl");
    assert_eq!(equip_abilities(&mut t, stone), 1);
    assert!(t.g.attach(stone, Entity::Object(bear)));
    t.settle();
    assert_eq!(t.pt(bear), (4, 2));
    t.g.destroy(first, None);
    t.settle();
    assert_eq!(t.obj_now(stone).attached_to, Some(Entity::Object(bear)));
    assert_eq!(t.pt(bear), (4, 2));
    for brawl_first in [true, false] {
        let mut t = TestGame::new(2);
        let copter = t.battlefield(P0, "Smuggler's Copter");
        let bear = t.battlefield(P0, "Grizzly Bears");
        // The Copter's mana value is 2; Dan Lewis's Equipment gives +1/+0.
        let (order, types, power): (_, &[&str], _) = if brawl_first {
            (["Bludgeon Brawl", "Dan Lewis"], &["Equipment"], 4)
        } else {
            (
                ["Dan Lewis", "Bludgeon Brawl"],
                &["Equipment", "Vehicle"],
                3,
            )
        };
        for name in order {
            t.battlefield(P0, name);
        }
        assert_eq!(subtypes(&mut t, copter), types);
        assert_eq!(equip_abilities(&mut t, copter), 1);
        assert!(t.g.attach(copter, Entity::Object(bear)));
        t.settle();
        assert_eq!(t.pt(bear), (power, 2));
    }
}

/// The Equipment type isn't copiable: Masterwork of Ingenuity ("a copy of any Equipment on the
/// battlefield") can copy a Treasure that Bludgeon Brawl makes one, and is a Treasure too.
#[test]
fn a_copy_of_a_treasure_it_makes_an_equipment_is_a_treasure() {
    cr!("707.2", "205.1a");
    interp!("equipment-replaces-other-artifact-types");
    let mut t = TestGame::new(2);
    let brawl = t.battlefield(P0, "Bludgeon Brawl");
    t.enter(P0, "Prosperous Innkeeper");
    t.resolve_all();
    let treasure = t.named_on_battlefield("Treasure Token")[0];
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(treasure)]);
    let copy = t.enter(P0, "Masterwork of Ingenuity");
    assert_eq!(t.obj_now(copy).chars.name, "Treasure Token");
    assert_eq!(subtypes(&mut t, copy), ["Equipment"]);
    t.g.destroy(brawl, None);
    t.settle();
    for id in [copy, treasure] {
        assert_eq!(subtypes(&mut t, id), ["Treasure"]);
    }
}

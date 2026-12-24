//! A subtype a resolving spell or ability gives an object "in addition to its other types"
//! is gained only if it corresponds to one of the object's types as the effect begins
//! (CR 205.3d, 611.2c; register
//! `subtype-gained-only-if-it-corresponds-as-the-effect-begins`, decided by the user Nov 19).
//! One the object could gain then follows 205.3d continuously (Terror of Towashi's ruling).
//! What a spell or ability says a permanent it puts onto the battlefield "is" (CR 611.2e)
//! follows it continuously from the start (register
//! `returned-permanent-is-the-type-whenever-it-can-be`, decided by the user Dec 23).
//! See also `r_residue_type_change_layers.rs`
//! (`shadow_puppeteers_on_a_creature_that_stopped_being_a_creature`) and `r_p129_misc.rs`
//! (`terror_of_towashi_makes_a_lasting_phyrexian_only_while_a_creature`).

use crate::r_residue_type_change_common::{
    attack_with, cast_new, creature_types, has_color, is_type, obj, pt_now, puppeteers_attack,
    subtype, supported,
};
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// Shadow Puppeteers' Dragon on a creature that is one as the ability resolves: the effect
/// gives it the Dragon type, which it loses (with its other creature types) while Swift
/// Reconfiguration makes it a noncreature Vehicle (CR 205.3d, 205.1a); the color stays.
/// (Whether crewing it brings its creature types back is a separate question of 205.1a's
/// "for the entire time the object's card type is removed": `docs/agents/items/
/// rulings-residue.md`. Terror of Towashi's ruling, a creature type coming back once the
/// object is a creature again, is tested in `r_p129_misc.rs`.)
#[test]
fn shadow_puppeteers_dragon_of_a_creature_goes_away_when_it_stops_being_one() {
    cr!("205.3d", "611.2c", "613.1d");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    supported("Shadow Puppeteers");
    supported("Swift Reconfiguration");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Shadow Puppeteers");
    let crow = t.battlefield(P0, "Storm Crow");
    puppeteers_attack(&mut t, crow);
    t.resolve_all();
    assert!(subtype(&mut t, crow, "Dragon"));
    assert_eq!(pt_now(&mut t, crow), (4, 4));
    // Swift Reconfiguration (flash): a Vehicle artifact, not a creature, so not a Dragon.
    cast_new(&mut t, P0, "Swift Reconfiguration", &[obj(crow)]);
    t.resolve();
    assert!(!is_type(&mut t, crow, CardType::Creature));
    assert!(!subtype(&mut t, crow, "Dragon"));
    assert!(subtype(&mut t, crow, "Vehicle"));
    assert!(has_color(&mut t, crow, Color::Red));
    assert!(has_color(&mut t, crow, Color::Blue));
}

/// P0's God just put onto the battlefield with too little devotion to be a creature: it isn't
/// a `ty` then, it is one once four more permanents (`devotee`, one mana symbol each) bring
/// devotion to five, it isn't when devotion falls again, and it is again when it rises.
fn is_the_type_whenever_a_creature(t: &mut TestGame, god: ObjectId, ty: &str, devotee: &str) {
    assert!(t.on_battlefield(god));
    assert!(!is_type(t, god, CardType::Creature));
    assert!(!subtype(t, god, ty), "not a {ty} while it isn't a creature");
    for _ in 0..2 {
        let knights: Vec<_> = (0..4).map(|_| t.battlefield(P0, devotee)).collect();
        assert!(is_type(t, god, CardType::Creature));
        assert!(subtype(t, god, ty), "a {ty} while it's a creature");
        assert!(subtype(t, god, "God"));
        for k in knights {
            t.g.destroy(k, None);
        }
        t.settle();
        assert!(!is_type(t, god, CardType::Creature));
        assert!(!subtype(t, god, ty));
    }
}

/// Terror of Towashi ("return target creature card ... It's a Phyrexian in addition to its
/// other types") returning Heliod while P0's devotion to white is below five.
#[test]
fn terror_of_towashi_makes_a_returned_god_a_phyrexian_whenever_its_a_creature() {
    cr!("205.3d", "611.2e");
    interp!("returned-permanent-is-the-type-whenever-it-can-be");
    ruling!(
        "Heliod, God of the Sun",
        "always a creature card in other zones"
    );
    supported("Terror of Towashi");
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 4);
    let terror = t.battlefield(P0, "Terror of Towashi");
    let god = t.graveyard(P0, "Heliod, God of the Sun");
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[obj(god)]);
    attack_with(&mut t, &[(terror, Entity::Player(P1))]);
    t.resolve_all();
    let god = t.g.current(god);
    is_the_type_whenever_a_creature(&mut t, god, "Phyrexian", "Benalish Knight");
}

/// "That creature is a black Zombie in addition to its other colors and types" (Rise from
/// the Grave), an effect that applies as the permanent enters (CR 611.2e): Heliod is black
/// at once, and a Zombie whenever he's a creature. His own "isn't a creature" applies first
/// (CR 613.7n), so with enough devotion nothing stops "is a Zombie".
#[test]
fn rise_from_the_grave_makes_a_god_a_zombie_whenever_its_a_creature() {
    cr!("205.3d", "611.2e", "613.7n", "205.1b");
    interp!("returned-permanent-is-the-type-whenever-it-can-be");
    supported("Rise from the Grave");
    let mut t = TestGame::new(2);
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    let god = t.graveyard(P0, "Heliod, God of the Sun");
    cast_new(&mut t, P0, "Rise from the Grave", &[obj(god)]);
    t.resolve();
    let god = t.g.current(god);
    assert!(has_color(&mut t, god, Color::Black) && has_color(&mut t, god, Color::White));
    is_the_type_whenever_a_creature(&mut t, god, "Zombie", "Benalish Knight");
    assert!(has_color(&mut t, god, Color::Black) && has_color(&mut t, god, Color::White));
}

/// The same with an instruction between the return and what the permanent is (Call a
/// Surprise Witness: "Return target creature card ... Put a flying counter on it. It's a
/// Spirit in addition to its other types."), and for a delayed return (Grave Betrayal).
#[test]
fn a_god_returned_with_an_instruction_between_or_by_a_delayed_trigger() {
    cr!("205.3d", "611.2e");
    interp!("returned-permanent-is-the-type-whenever-it-can-be");
    supported("Call a Surprise Witness");
    supported("Grave Betrayal");
    let mut t = TestGame::new(2);
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    let god = t.graveyard(P0, "Thassa, God of the Sea");
    cast_new(&mut t, P0, "Call a Surprise Witness", &[obj(god)]);
    t.resolve_all();
    let god = t.g.current(god);
    is_the_type_whenever_a_creature(&mut t, god, "Spirit", "Silvergill Adept");
    // P1's Heliod is put into the graveyard as a creature; P0's Grave Betrayal returns it at
    // the beginning of the next end step.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Grave Betrayal");
    let god = t.battlefield(P1, "Heliod, God of the Sun");
    for _ in 0..4 {
        t.battlefield(P1, "Benalish Knight");
    }
    assert!(is_type(&mut t, god, CardType::Creature));
    t.g.sacrifice(god, P1);
    t.settle();
    t.resolve_all();
    t.advance_to(P0, mtg_engine::turn::Step::End);
    t.resolve_all();
    let god = t.g.current(god);
    assert_eq!(t.obj_now(god).controller, P0);
    is_the_type_whenever_a_creature(&mut t, god, "Zombie", "Benalish Knight");
}

/// An effect that makes a noncreature a creature and gives it a creature type at once gives
/// it the type: the card types the effect itself adds count as it begins. (Mishra's Factory
/// grants no keyword, so nothing else has computed its characteristics with the new effect.)
#[test]
fn an_effect_making_a_noncreature_a_creature_of_a_type_gives_it_the_type() {
    cr!("205.3d", "205.1b");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    supported("Elemental Uprising");
    supported("Mishra's Factory");
    let mut t = TestGame::new(2);
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    let land = t.battlefield(P0, "Wastes");
    // "Target land you control becomes a 4/4 Elemental creature with haste until end of
    // turn. It's still a land."
    cast_new(&mut t, P0, "Elemental Uprising", &[obj(land)]);
    t.resolve();
    assert!(is_type(&mut t, land, CardType::Creature));
    assert!(is_type(&mut t, land, CardType::Land));
    assert_eq!(creature_types(&mut t, land), vec!["Elemental".to_string()]);
    assert_eq!(pt_now(&mut t, land), (4, 4));
    // "{1}: Mishra's Factory becomes a 2/2 Assembly-Worker artifact creature until end of
    // turn. It's still a land."
    let factory = t.battlefield(P0, "Mishra's Factory");
    t.lands(P0, "Wastes", 1);
    crate::r_s06_common::activate_containing(&mut t, P0, factory, "becomes").unwrap();
    t.resolve_all();
    assert!(is_type(&mut t, factory, CardType::Creature));
    assert!(is_type(&mut t, factory, CardType::Artifact));
    assert!(is_type(&mut t, factory, CardType::Land));
    assert_eq!(
        creature_types(&mut t, factory),
        vec!["Assembly-Worker".to_string()]
    );
    assert_eq!(pt_now(&mut t, factory), (2, 2));
}

/// Crews `vehicle` with two new Hill Giants (power 6, enough for crew 1 and crew 5).
fn crew_with_giants(t: &mut TestGame, p: PlayerId, vehicle: ObjectId) {
    let giants = [
        t.battlefield(p, "Hill Giant"),
        t.battlefield(p, "Hill Giant"),
    ];
    assert!(crate::r_s04_common::crew(t, p, vehicle, &giants));
    t.resolve_all();
    assert!(is_type(t, vehicle, CardType::Creature));
}

/// P1's Smuggler's Copter, which died while crewed, returned to the battlefield under P0's
/// control by Grave Betrayal.
fn copter_grave_betrayal_returned(t: &mut TestGame) -> ObjectId {
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    t.battlefield(P0, "Grave Betrayal");
    let copter = t.battlefield(P1, "Smuggler's Copter");
    crew_with_giants(t, P1, copter);
    t.g.destroy(copter, None);
    t.resolve_all();
    t.advance_to(P0, mtg_engine::turn::Step::End);
    t.resolve_all();
    t.g.current(copter)
}

/// The rule is about the permanent, not only about Gods: a Vehicle that died while crewed is
/// returned by Grave Betrayal as a noncreature artifact, black at once, and a Zombie whenever
/// it's crewed.
#[test]
fn grave_betrayal_makes_a_returned_vehicle_a_zombie_whenever_its_crewed() {
    cr!("205.3d", "611.2e", "702.122a");
    interp!("returned-permanent-is-the-type-whenever-it-can-be");
    let mut t = TestGame::new(2);
    let copter = copter_grave_betrayal_returned(&mut t);
    assert_eq!(t.obj_now(copter).controller, P0);
    assert!(!is_type(&mut t, copter, CardType::Creature));
    assert!(has_color(&mut t, copter, Color::Black));
    assert!(!subtype(&mut t, copter, "Zombie"));
    crew_with_giants(&mut t, P0, copter);
    assert!(subtype(&mut t, copter, "Zombie") && subtype(&mut t, copter, "Vehicle"));
    // A 3/3 with a +1/+1 counter; only until end of turn.
    assert_eq!(pt_now(&mut t, copter), (4, 4));
    t.advance_to(P1, mtg_engine::turn::Step::Upkeep);
    assert!(!subtype(&mut t, copter, "Zombie"));
}

/// What a returned permanent "is" applies simultaneously with its entering (CR 611.2e), also
/// for a delayed return: Noxious Ghoul ("Whenever this creature or another Zombie enters, all
/// non-Zombie creatures get -1/-1 until end of turn") sees Grizzly Bears enter as a Zombie.
#[test]
fn a_creature_returned_as_a_zombie_enters_as_one() {
    cr!("611.2e", "603.6a");
    supported("Noxious Ghoul");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Grave Betrayal");
    t.battlefield(P0, "Noxious Ghoul");
    let giant = t.battlefield(P0, "Hill Giant");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.g.destroy(bear, None);
    t.resolve_all();
    t.advance_to(P0, mtg_engine::turn::Step::End);
    t.resolve_all();
    assert_eq!(creature_types(&mut t, bear), ["Bear", "Zombie"]);
    assert_eq!(pt_now(&mut t, bear), (3, 3));
    assert_eq!(pt_now(&mut t, giant), (2, 2));
}

/// An effect that sets an object's card types takes the subtypes that go with the card types
/// it removes (CR 205.1a), not others. Minimus Containment ("Enchanted permanent is a Treasure
/// artifact ...") takes the Vehicle type of an uncrewed Copter, but not the creature type
/// another effect gave it: the Copter is a Zombie (Grave Betrayal) or an Angel (Archangel
/// Elspeth) once Ensoul Artifact makes it a creature.
#[test]
fn setting_card_types_removes_only_the_subtypes_of_the_types_it_removes() {
    cr!("205.1a", "205.3d", "611.2e");
    interp!("type-given-on-returning-goes-with-the-creature-type");
    supported("Minimus Containment");
    supported("Ensoul Artifact");
    let types_once_ensouled = |t: &mut TestGame, copter: ObjectId| {
        t.advance_to(P1, mtg_engine::turn::Step::PrecombatMain);
        t.advance_to(P0, mtg_engine::turn::Step::PrecombatMain);
        cast_new(t, P0, "Minimus Containment", &[obj(copter)]);
        t.resolve_all();
        assert!(subtype(t, copter, "Treasure") && !subtype(t, copter, "Vehicle"));
        assert!(creature_types(t, copter).is_empty());
        cast_new(t, P0, "Ensoul Artifact", &[obj(copter)]);
        t.resolve_all();
        assert!(is_type(t, copter, CardType::Creature));
        assert!(subtype(t, copter, "Treasure"));
        creature_types(t, copter)
    };
    let mut t = TestGame::new(2);
    let copter = copter_grave_betrayal_returned(&mut t);
    assert_eq!(types_once_ensouled(&mut t, copter), ["Zombie"]);

    ruling!(
        "Archangel Elspeth",
        "If the target of the second ability stops being a creature after the ability has resolved, it will also stop being an Angel until it becomes a creature again, if applicable."
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    let copter = t.battlefield(P0, "Smuggler's Copter");
    let elspeth = t.battlefield(P0, "Archangel Elspeth");
    crew_with_giants(&mut t, P0, copter);
    let angel = 1;
    t.activate(P0, elspeth, angel, &[obj(copter)]).unwrap();
    t.resolve_all();
    assert_eq!(creature_types(&mut t, copter), ["Angel"]);
    assert_eq!(types_once_ensouled(&mut t, copter), ["Angel"]);
}

/// Where that meets `subtypes-removed-with-a-card-type-stay-removed-once-it-returns`: Swift
/// Reconfiguration removes the creature card type of Grizzly Bears returned as a Zombie, and its
/// creature types with it, Zombie included: crewed, it has none. The Copter had no creature card
/// type to lose and, "a Vehicle artifact" as before, is a Zombie once crewed.
#[test]
fn swift_reconfiguration_on_a_permanent_returned_as_a_zombie() {
    cr!("205.1a", "205.3d", "611.2e", "702.122a");
    interp!("type-given-on-returning-goes-with-the-creature-type");
    interp!("subtypes-removed-with-a-card-type-stay-removed-once-it-returns");
    supported("Swift Reconfiguration");
    let types_once_crewed = |t: &mut TestGame, id: ObjectId| {
        cast_new(t, P0, "Swift Reconfiguration", &[obj(id)]);
        t.resolve_all();
        assert!(!is_type(t, id, CardType::Creature));
        assert!(creature_types(t, id).is_empty());
        crew_with_giants(t, P0, id);
        creature_types(t, id)
    };
    let mut t = TestGame::new(2);
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    let bears = t.graveyard(P0, "Grizzly Bears");
    cast_new(&mut t, P0, "Rise from the Grave", &[obj(bears)]);
    t.resolve_all();
    let bears = t.g.current(bears);
    assert_eq!(creature_types(&mut t, bears), ["Bear", "Zombie"]);
    assert!(types_once_crewed(&mut t, bears).is_empty());

    let mut t = TestGame::new(2);
    let copter = copter_grave_betrayal_returned(&mut t);
    assert_eq!(types_once_crewed(&mut t, copter), ["Zombie"]);
}

/// The other creature cards that enter as something else: Grist, the Hunger Tide is a creature
/// card everywhere but on the battlefield, Arixmethes, Slumbering Isle a land while it has
/// slumber counters. Each is a Zombie once it's a creature.
#[test]
fn a_planeswalker_or_land_returned_as_a_zombie_is_one_once_its_a_creature() {
    cr!("205.3d", "611.2e", "613.7n");
    interp!("returned-permanent-is-the-type-whenever-it-can-be");
    ruling!(
        "Grist, the Hunger Tide",
        "Once it enters the battlefield, it is no longer a creature and is just a planeswalker."
    );
    supported("Grist, the Hunger Tide");
    supported("Arixmethes, Slumbering Isle");
    supported("Luxior, Giada's Gift");
    let mut t = TestGame::new(2);
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    let grist = t.graveyard(P0, "Grist, the Hunger Tide");
    cast_new(&mut t, P0, "Rise from the Grave", &[obj(grist)]);
    t.resolve_all();
    let grist = t.g.current(grist);
    assert!(is_type(&mut t, grist, CardType::Planeswalker));
    assert!(!subtype(&mut t, grist, "Zombie"));
    // "Equipped permanent isn't a planeswalker and is a creature in addition to its other
    // types."
    let luxior = t.battlefield(P0, "Luxior, Giada's Gift");
    t.lands(P0, "Swamp", 1);
    let equip_planeswalker = 0;
    t.activate(P0, luxior, equip_planeswalker, &[obj(grist)])
        .unwrap();
    t.resolve_all();
    assert!(is_type(&mut t, grist, CardType::Creature));
    assert_eq!(creature_types(&mut t, grist), ["Zombie"]);
    // Arixmethes: "As long as Arixmethes has a slumber counter on it, it's a land."
    let isle = t.graveyard(P0, "Arixmethes, Slumbering Isle");
    cast_new(&mut t, P0, "Rise from the Grave", &[obj(isle)]);
    t.resolve_all();
    let isle = t.g.current(isle);
    assert!(is_type(&mut t, isle, CardType::Land));
    assert!(!is_type(&mut t, isle, CardType::Creature));
    assert!(!subtype(&mut t, isle, "Zombie"));
    assert_eq!(t.g.remove_counters(obj(isle), "slumber", 5), 5);
    assert!(is_type(&mut t, isle, CardType::Creature));
    assert_eq!(creature_types(&mut t, isle), ["Kraken", "Zombie"]);
}

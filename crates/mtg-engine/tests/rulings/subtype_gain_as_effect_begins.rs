//! A subtype a resolving spell or ability gives an object "in addition to its other types"
//! is gained only if it corresponds to one of the object's types as the effect begins
//! (CR 205.3d, 611.2c; register
//! `subtype-gained-only-if-it-corresponds-as-the-effect-begins`, decided by the user Nov 19).
//! One the object could gain then follows 205.3d continuously (Terror of Towashi's ruling).
//! The same for what a spell or ability says a permanent it puts onto the battlefield "is"
//! (CR 611.2e): the types it has as it enters count (decided by the user Dec 24).
//! See also `r_residue_type_change_layers.rs`
//! (`shadow_puppeteers_on_a_creature_that_stopped_being_a_creature`) and `r_p129_misc.rs`
//! (`terror_of_towashi_makes_a_lasting_phyrexian_only_while_a_creature`).

use crate::r_residue_type_change_common::{
    attack_with, cast_new, creature_types, has_color, is_type, obj, pt_now, puppeteers_attack,
    subtype, supported,
};
use mtg_engine::keywords::KeywordKind;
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
/// a `ty`, nor is it once four more permanents (`devotee`, one mana symbol each) bring devotion
/// to five and make it a creature.
fn is_never_the_type(t: &mut TestGame, god: ObjectId, ty: &str, devotee: &str) {
    assert!(t.on_battlefield(god));
    assert!(!is_type(t, god, CardType::Creature));
    assert!(!subtype(t, god, ty), "not a {ty} while it isn't a creature");
    for _ in 0..4 {
        t.battlefield(P0, devotee);
    }
    assert!(is_type(t, god, CardType::Creature));
    assert!(subtype(t, god, "God"));
    assert!(!subtype(t, god, ty), "never a {ty}");
}

/// Terror of Towashi ("return target creature card ... It's a Phyrexian in addition to its
/// other types") returning Heliod while P0's devotion to white is below five.
#[test]
fn terror_of_towashi_never_makes_a_god_returned_without_devotion_a_phyrexian() {
    cr!("205.3d", "611.2e");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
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
    is_never_the_type(&mut t, god, "Phyrexian", "Benalish Knight");
}

/// "That creature is a black Zombie in addition to its other colors and types" (Rise from
/// the Grave), an effect that applies as the permanent enters (CR 611.2e): Heliod is black
/// at once, and never a Zombie, since he isn't a creature then.
#[test]
fn rise_from_the_grave_never_makes_a_god_without_devotion_a_zombie() {
    cr!("205.3d", "611.2e", "205.1b");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    supported("Rise from the Grave");
    let mut t = TestGame::new(2);
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    let god = t.graveyard(P0, "Heliod, God of the Sun");
    cast_new(&mut t, P0, "Rise from the Grave", &[obj(god)]);
    t.resolve();
    let god = t.g.current(god);
    assert!(has_color(&mut t, god, Color::Black) && has_color(&mut t, god, Color::White));
    is_never_the_type(&mut t, god, "Zombie", "Benalish Knight");
    assert!(has_color(&mut t, god, Color::Black) && has_color(&mut t, god, Color::White));
}

/// With enough devotion as he enters (his own mana symbol counted), nothing about Heliod stops
/// "is a Zombie" (his own "isn't a creature" has the earlier timestamp, CR 613.7n), and the
/// type goes and comes back with his being a creature (Terror of Towashi's ruling).
#[test]
fn a_god_returned_with_enough_devotion_is_a_zombie_whenever_its_a_creature() {
    cr!("205.3d", "611.2e", "613.7n");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    ruling!(
        "Terror of Towashi",
        "it will also stop being a Phyrexian until it becomes a creature again, if applicable"
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    let knights: Vec<_> = (0..4)
        .map(|_| t.battlefield(P0, "Benalish Knight"))
        .collect();
    let god = t.graveyard(P0, "Heliod, God of the Sun");
    cast_new(&mut t, P0, "Rise from the Grave", &[obj(god)]);
    t.resolve();
    let god = t.g.current(god);
    assert_eq!(creature_types(&mut t, god), ["God", "Zombie"]);
    t.g.destroy(knights[0], None);
    t.settle();
    assert!(!is_type(&mut t, god, CardType::Creature));
    assert!(creature_types(&mut t, god).is_empty());
    t.battlefield(P0, "Benalish Knight");
    assert_eq!(creature_types(&mut t, god), ["God", "Zombie"]);
}

/// Ghouls' Night Out puts a creature card from each player's graveyard onto the battlefield:
/// "They're black Zombies in addition to their other colors and types and they gain decayed."
/// Heliod without the devotion isn't a Zombie but has decayed. The cards enter simultaneously,
/// so another one's mana symbols count, whichever of them the game puts there first.
#[test]
fn ghouls_night_out_returning_a_god() {
    cr!("205.3d", "608.2f", "611.2e");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    ruling!(
        "Ghouls' Night Out",
        "those permanents won't be Zombies, but they will gain decayed"
    );
    ruling!(
        "Ghouls' Night Out",
        "The creatures will enter the battlefield simultaneously."
    );
    supported("Ghouls' Night Out");
    for god_owner in [P0, P1] {
        for knights in [2, 3] {
            let mut t = TestGame::new(2);
            t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
            for _ in 0..knights {
                t.battlefield(P0, "Benalish Knight");
            }
            let god = t.graveyard(god_owner, "Heliod, God of the Sun");
            let lion = t.graveyard(if god_owner == P0 { P1 } else { P0 }, "Savannah Lions");
            cast_new(&mut t, P0, "Ghouls' Night Out", &[]);
            t.resolve_all();
            let (god, lion) = (t.g.current(god), t.g.current(lion));
            assert_eq!(t.obj_now(god).controller, P0);
            assert_eq!(creature_types(&mut t, lion), ["Cat", "Zombie"]);
            assert!(t.obj_now(god).has_keyword(KeywordKind::Decayed));
            assert!(has_color(&mut t, god, Color::Black));
            // Heliod's {W}, the Lions' and the Knights'.
            let creature = knights == 3;
            assert_eq!(is_type(&mut t, god, CardType::Creature), creature);
            t.battlefield(P0, "Benalish Knight");
            t.battlefield(P0, "Benalish Knight");
            assert!(is_type(&mut t, god, CardType::Creature));
            assert_eq!(subtype(&mut t, god, "Zombie"), creature);
        }
    }
}

/// The same with an instruction between the return and what the permanent is (Call a
/// Surprise Witness: "Return target creature card ... Put a flying counter on it. It's a
/// Spirit in addition to its other types."), and for a delayed return (Grave Betrayal).
#[test]
fn a_god_returned_with_an_instruction_between_or_by_a_delayed_trigger() {
    cr!("205.3d", "611.2e");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    supported("Call a Surprise Witness");
    supported("Grave Betrayal");
    let mut t = TestGame::new(2);
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    let god = t.graveyard(P0, "Thassa, God of the Sea");
    cast_new(&mut t, P0, "Call a Surprise Witness", &[obj(god)]);
    t.resolve_all();
    let god = t.g.current(god);
    is_never_the_type(&mut t, god, "Spirit", "Silvergill Adept");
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
    is_never_the_type(&mut t, god, "Zombie", "Benalish Knight");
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
/// returned by Grave Betrayal as a noncreature artifact, black at once, and no Zombie when it's
/// crewed.
#[test]
fn grave_betrayal_never_makes_a_returned_vehicle_a_zombie() {
    cr!("205.3d", "611.2e", "702.122a");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    let mut t = TestGame::new(2);
    let copter = copter_grave_betrayal_returned(&mut t);
    assert_eq!(t.obj_now(copter).controller, P0);
    assert!(!is_type(&mut t, copter, CardType::Creature));
    assert!(has_color(&mut t, copter, Color::Black));
    crew_with_giants(&mut t, P0, copter);
    assert!(subtype(&mut t, copter, "Vehicle"));
    assert!(creature_types(&mut t, copter).is_empty());
    // A 3/3 with a +1/+1 counter.
    assert_eq!(pt_now(&mut t, copter), (4, 4));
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
/// another effect gave it while it was crewed: the Copter is an Angel (Archangel Elspeth) again
/// once Ensoul Artifact makes it a creature. One that Grave Betrayal returned never was a Zombie.
#[test]
fn setting_card_types_removes_only_the_subtypes_of_the_types_it_removes() {
    cr!("205.1a", "205.3d", "611.2e");
    interp!("subtypes-removed-with-a-card-type-stay-removed-once-it-returns");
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
    assert!(types_once_ensouled(&mut t, copter).is_empty());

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
/// creature types with it, Zombie included: crewed, it has none. The Copter never was a Zombie.
#[test]
fn swift_reconfiguration_on_a_permanent_returned_as_a_zombie() {
    cr!("205.1a", "205.3d", "611.2e", "702.122a");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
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
    assert!(types_once_crewed(&mut t, copter).is_empty());
}

/// The other creature cards that enter as something else: Grist, the Hunger Tide is a creature
/// card everywhere but on the battlefield, Arixmethes, Slumbering Isle a land while it has
/// slumber counters, which it enters with. Neither is a Zombie, even once it's a creature.
#[test]
fn a_planeswalker_or_land_returned_as_a_zombie_never_is_one() {
    cr!("205.3d", "611.2e", "614.1c");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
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
    assert!(creature_types(&mut t, grist).is_empty());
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
    assert_eq!(creature_types(&mut t, isle), ["Kraken"]);
}

/// Kaito, Bane of Nightmares ("During your turn, as long as Kaito has one or more loyalty
/// counters on him, he's a 3/4 Ninja creature and has hexproof.") put onto the battlefield by
/// Valkyrie's Call ("It has flying and is an Angel in addition to its other types."). During his
/// controller's turn he enters as a creature, the loyalty counters he enters with counted (Matt
/// Tabak, Dec 23, 2024, https://bsky.app/profile/wotcmatt.bsky.social/post/3ldynz5cpsk2s), so he's
/// an Angel too; his own effect, which makes him a Ninja and nothing else, has the earlier
/// timestamp (CR 613.7n), so he's both.
#[test]
fn kaito_returned_during_your_turn_is_a_ninja_angel() {
    cr!("205.3d", "611.2e", "613.7n");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    supported("Kaito, Bane of Nightmares");
    supported("Valkyrie's Call");
    let mut t = TestGame::new(2);
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    t.battlefield(P0, "Valkyrie's Call");
    let kaito = t.battlefield(P0, "Kaito, Bane of Nightmares");
    assert_eq!(creature_types(&mut t, kaito), ["Ninja"]);
    t.g.destroy(kaito, None);
    t.resolve_all();
    let kaito = t.g.current(kaito);
    assert!(t.on_battlefield(kaito));
    assert_eq!(t.counters(kaito, "+1/+1"), 1);
    assert!(is_type(&mut t, kaito, CardType::Creature));
    assert_eq!(creature_types(&mut t, kaito), ["Angel", "Ninja"]);
    assert_eq!(pt_now(&mut t, kaito), (4, 5));
    assert!(t.obj_now(kaito).has_keyword(KeywordKind::Flying));
    // During P1's turn he's a planeswalker, not a creature, and has no creature type; during
    // P0's next turn he's a Ninja Angel again (Terror of Towashi's ruling).
    t.set_step(P1, mtg_engine::turn::Step::PrecombatMain);
    assert!(!is_type(&mut t, kaito, CardType::Creature));
    assert!(creature_types(&mut t, kaito).is_empty());
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    assert_eq!(creature_types(&mut t, kaito), ["Angel", "Ninja"]);
}

/// The same during another player's turn, where Kaito was a creature only because Luxior was
/// attached to him: he enters as a planeswalker that isn't a creature, so he never becomes an
/// Angel, though he has flying.
#[test]
fn kaito_returned_during_another_players_turn_is_never_an_angel() {
    cr!("205.3d", "611.2e");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    supported("Luxior, Giada's Gift");
    let mut t = TestGame::new(2);
    t.set_step(P1, mtg_engine::turn::Step::PrecombatMain);
    t.battlefield(P0, "Valkyrie's Call");
    let kaito = t.battlefield(P0, "Kaito, Bane of Nightmares");
    let luxior = t.battlefield(P0, "Luxior, Giada's Gift");
    t.g.attach_as_creature(luxior, obj(kaito));
    t.settle();
    assert!(is_type(&mut t, kaito, CardType::Creature));
    t.g.destroy(kaito, None);
    t.resolve_all();
    let kaito = t.g.current(kaito);
    assert!(t.on_battlefield(kaito));
    assert!(!is_type(&mut t, kaito, CardType::Creature));
    assert!(creature_types(&mut t, kaito).is_empty());
    assert!(t.obj_now(kaito).has_keyword(KeywordKind::Flying));
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    assert_eq!(creature_types(&mut t, kaito), ["Ninja"]);
}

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
        let knights: Vec<_> = (0..4)
            .map(|_| t.battlefield(P0, devotee))
            .collect();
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

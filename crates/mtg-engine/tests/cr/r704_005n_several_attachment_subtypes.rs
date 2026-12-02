//! CR 701.3a, 704.5m, 704.5n: a permanent with several attachment subtypes (an Aura or a
//! Fortification that Bludgeon Brawl makes an Equipment) can be attached only to what it
//! could enchant, equip and fortify alike. An Aura Equipment on a land or a player is an
//! Equipment attached to an illegal permanent or a player: it becomes unattached, then the
//! unattached Aura goes to its owner's graveyard.

use crate::r603_audit_common::supported;
use mtg_engine::events::Event;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// The position of `id`'s first `Unattached` event and of its move to a graveyard, in the
/// turn's events from `from` on.
fn unattached_then_graveyard(t: &TestGame, from: usize, id: ObjectId) -> bool {
    let events = &t.turn_events[from..];
    let unattached = events
        .iter()
        .position(|e| matches!(e, Event::Unattached { obj, .. } if *obj == id));
    let to_gy = events.iter().position(
        |e| matches!(e, Event::ZoneChange { old, to: Zone::Graveyard(_), .. } if *old == id),
    );
    unattached.is_some() && to_gy.is_some() && unattached < to_gy
}

/// Activates `source`'s activated ability whose text starts with `prefix`, targeting `to`,
/// and resolves it.
fn activate_named(t: &mut TestGame, source: ObjectId, prefix: &str, to: ObjectId) {
    let index =
        t.g.obj(source)
            .chars
            .abilities
            .iter()
            .filter(|a| matches!(a.kind, mtg_engine::ability::AbilityKind::Activated(_)))
            .position(|a| a.text.starts_with(prefix))
            .unwrap_or_else(|| panic!("no {prefix} ability"));
    t.activate(P0, source, index, &[obj(to)]).unwrap();
    t.resolve_all();
}

#[test]
fn an_aura_equipment_on_a_land_or_a_player_becomes_unattached_then_goes_to_the_graveyard() {
    cr!("704.5n", "704.5m", "701.3a", "301.5");
    ruling!(
        "Bludgeon Brawl",
        "an Aura enchantment that somehow becomes an artifact in addition to its other types will also become an Equipment"
    );
    supported("Bludgeon Brawl");
    supported("Mycosynth Lattice");
    supported("Wild Growth");
    supported("Curse of the Pierced Heart");
    supported("Holy Strength");
    let mut t = TestGame::new(2);
    let forest = t.battlefield(P0, "Forest");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let growth = t.battlefield(P0, "Wild Growth");
    let curse = t.battlefield(P0, "Curse of the Pierced Heart");
    let strength = t.battlefield(P0, "Holy Strength");
    assert!(t.g.attach(growth, obj(forest)));
    assert!(t.g.attach(curse, Entity::Player(P1)));
    assert!(t.g.attach(strength, obj(bears)));
    t.settle();
    let before = t.turn_events.len();
    // Every permanent is an artifact; every noncreature, non-Equipment artifact an
    // Equipment. The Auras are Aura Equipment: Wild Growth equips a land and the Curse a
    // player, neither of which an Equipment can be attached to.
    t.battlefield(P1, "Mycosynth Lattice");
    t.battlefield(P1, "Bludgeon Brawl");
    t.settle();
    for (id, name) in [
        (growth, "Wild Growth"),
        (curse, "Curse of the Pierced Heart"),
    ] {
        assert!(t.in_graveyard(P0, name), "{name}: {}", t.dump_log());
        assert!(
            unattached_then_graveyard(&t, before, id),
            "{name}: unattached first (704.5n), then put into the graveyard (704.5m)"
        );
    }
    // On a creature it is legal as both: it stays, with both bonuses (+1/+2 and +1/+0).
    assert!(t.obj_now(strength).chars.has_subtype("Equipment"));
    assert_eq!(t.obj_now(strength).attached_to, Some(obj(bears)));
    assert_eq!(t.pt(bears), (4, 4));
    assert!(t.on_battlefield(forest));
}

#[test]
fn a_fortification_that_is_also_an_equipment_attaches_only_to_a_land_creature() {
    cr!("701.3a", "701.3b", "704.5n", "301.5", "301.6");
    ruling!(
        "Darksteel Garrison",
        "Fortification is to lands what Equipment is to creatures. Except for the difference regarding what kind of permanent it can affect, Fortifications and Equipment follow the same rules."
    );
    ruling!(
        "Bludgeon Brawl",
        "The affected artifacts retain their other types and abilities"
    );
    supported("Darksteel Garrison");
    supported("Bludgeon Brawl");
    supported("Dryad Arbor");
    let mut t = TestGame::new(2);
    let forest = t.battlefield(P0, "Forest");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let arbor = t.battlefield(P0, "Dryad Arbor");
    let garrison = t.battlefield(P0, "Darksteel Garrison");
    assert!(t.g.attach(garrison, obj(forest)));
    t.settle();
    // Bludgeon Brawl makes the Fortification an Equipment with equip {2} (its mana value):
    // fortifying a land that isn't a creature, it's an Equipment attached to an illegal
    // permanent and becomes unattached.
    t.battlefield(P0, "Bludgeon Brawl");
    t.settle();
    let c = &t.obj_now(garrison).chars;
    assert!(c.has_subtype("Fortification") && c.has_subtype("Equipment"));
    assert_eq!(t.obj_now(garrison).attached_to, None);
    // Equipping a creature that isn't a land: it couldn't fortify it, so it doesn't move.
    t.lands(P0, "Wastes", 7);
    activate_named(&mut t, garrison, "Equip", bears);
    assert_eq!(t.obj_now(garrison).attached_to, None, "{}", t.dump_log());
    assert_eq!(t.pt(bears), (2, 2));
    // Fortifying a land that isn't a creature: it couldn't equip it.
    activate_named(&mut t, garrison, "Fortify", forest);
    assert_eq!(t.obj_now(garrison).attached_to, None, "{}", t.dump_log());
    // A land creature can be both equipped and fortified: it gets +2/+0 and indestructible.
    activate_named(&mut t, garrison, "Equip", arbor);
    assert_eq!(t.obj_now(garrison).attached_to, Some(obj(arbor)));
    assert_eq!(t.pt(arbor), (3, 1));
    assert!(t
        .obj_now(arbor)
        .chars
        .has_keyword(mtg_engine::keywords::KeywordKind::Indestructible));
}

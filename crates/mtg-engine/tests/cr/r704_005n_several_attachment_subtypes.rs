//! CR 701.3a, 704.5m, 704.5n: a permanent with several attachment subtypes (an Aura or a
//! Fortification that Bludgeon Brawl makes an Equipment) can be attached only to what it
//! could enchant, equip and fortify alike. An Aura Equipment on a land or a player is an
//! Equipment attached to an illegal permanent or a player: it becomes unattached, then the
//! unattached Aura goes to its owner's graveyard. It enters the battlefield by the Aura
//! rules (CR 303.4f, 303.4i, 301.5e), and 704.5n leaves one attached to a card in a
//! graveyard alone (register `aura-equipment-legal-as-each-subtype`).

use crate::r300_common::{mana_for, run_effect_slots};
use crate::r603_audit_common::supported;
use mtg_engine::ability::*;
use mtg_engine::events::Event;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// Whether `id` became unattached before it was put into a graveyard, in the turn's events
/// from `from` on.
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
    interp!("aura-equipment-legal-as-each-subtype");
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

/// The object `card` became on the battlefield, if it entered from `from` on.
fn entered_as(t: &TestGame, from: usize, card: ObjectId) -> Option<ObjectId> {
    t.turn_events[from..].iter().find_map(|e| match e {
        Event::ZoneChange {
            old,
            new,
            to: Zone::Battlefield,
            ..
        } if *old == card => Some(*new),
        _ => None,
    })
}

fn lattice_and_brawl(t: &mut TestGame) {
    t.battlefield(P1, "Mycosynth Lattice");
    t.battlefield(P1, "Bludgeon Brawl");
    t.settle();
}

#[test]
fn an_aura_equipment_enters_by_the_aura_rules_then_becomes_unattached() {
    cr!("303.4f", "303.4i", "301.5e", "704.5n", "704.5m");
    interp!("aura-equipment-legal-as-each-subtype");
    supported("Replenish");
    supported("Darksteel Garrison");
    // Wild Growth and Curse of the Pierced Heart would enter as Aura Equipment. With no land
    // creature and no player an Equipment can equip, each enters enchanting what it could
    // enchant as an Aura (CR 303.4f), then falls off (704.5n) and goes to the graveyard
    // (704.5m).
    let mut t = TestGame::new(2);
    let forest = t.battlefield(P0, "Forest");
    lattice_and_brawl(&mut t);
    let growth = t.graveyard(P0, "Wild Growth");
    let curse = t.graveyard(P0, "Curse of the Pierced Heart");
    mana_for(&mut t, P0, "{3}{W}");
    let before = t.turn_events.len();
    let replenish = t.hand(P0, "Replenish");
    t.cast(P0, replenish).go();
    t.resolve();
    t.settle();
    for (card, name) in [
        (growth, "Wild Growth"),
        (curse, "Curse of the Pierced Heart"),
    ] {
        let id = entered_as(&t, before, card)
            .unwrap_or_else(|| panic!("{name} entered: {}", t.dump_log()));
        assert!(unattached_then_graveyard(&t, before, id), "{name}");
        assert!(t.in_graveyard(P0, name));
    }
    // Put onto the battlefield attached to the Forest (CR 303.4i): it can legally enchant it,
    // so it enters attached, then the same.
    let growth = t.hand(P0, "Wild Growth");
    // An Equipment that isn't also an Aura, attached to a land it can fortify but not
    // equip, enters unattached instead (CR 301.5e).
    let garrison = t.hand(P0, "Darksteel Garrison");
    let before = t.turn_events.len();
    for card in [growth, garrison] {
        run_effect_slots(
            &mut t,
            P0,
            None,
            Effect::Move {
                what: Sel::Target(0),
                to: Destination {
                    attached_to: Some(Sel::Target(1)),
                    ..Destination::battlefield()
                },
            },
            vec![vec![obj(card)], vec![obj(forest)]],
        );
    }
    let entered_growth = entered_as(&t, before, growth).expect("Wild Growth entered");
    assert_eq!(t.obj(entered_growth).attached_to, Some(obj(forest)));
    let garrison = entered_as(&t, before, garrison).expect("Darksteel Garrison entered");
    assert!(t.on_battlefield(garrison));
    assert_eq!(t.obj_now(garrison).attached_to, None);
    t.settle();
    assert!(unattached_then_graveyard(&t, before, entered_growth));
    assert!(t.in_graveyard(P0, "Wild Growth"));
    assert!(t.on_battlefield(garrison));
}

#[test]
fn an_aura_equipment_attached_to_a_card_in_a_graveyard_stays_attached() {
    cr!("704.5n", "701.3a");
    interp!("aura-equipment-legal-as-each-subtype");
    ruling!(
        "Animate Dead",
        "You target a creature card in a graveyard when you cast it. It enters the battlefield attached to that card. Then it returns that card to the battlefield, and attaches itself to the card again"
    );
    supported("Animate Dead");
    // Animate Dead is an Aura Equipment on the battlefield. Attached to a creature card in a
    // graveyard, it isn't attached to a permanent or a player, so 704.5n doesn't unattach it.
    let mut t = TestGame::new(2);
    lattice_and_brawl(&mut t);
    let bears = t.graveyard(P1, "Grizzly Bears");
    t.lands(P0, "Swamp", 2);
    let card = t.hand(P0, "Animate Dead");
    t.cast(P0, card).target(bears).go();
    t.resolve();
    let animate = t.g.current(card);
    t.settle();
    assert!(t.on_battlefield(animate), "{}", t.dump_log());
    assert!(t.obj_now(animate).chars.has_subtype("Equipment"));
    assert_eq!(t.obj_now(animate).attached_to, Some(obj(bears)));
    // Its enters ability returns the Bears and attaches Animate Dead to them, legal as an
    // Aura and as an Equipment: -1/-0 and +2/+0 (equip {2}, its mana value).
    t.resolve_all();
    let returned = t.g.current(bears);
    assert!(t.on_battlefield(returned), "{}", t.dump_log());
    assert_eq!(t.obj_now(returned).controller, P0);
    assert_eq!(t.obj_now(animate).attached_to, Some(obj(returned)));
    assert_eq!(t.pt(returned), (3, 2));
}

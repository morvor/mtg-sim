//! CR 702.103f (an exception to 704.5m): a bestowed Aura whose enchanted creature leaves or
//! becomes illegal becomes unattached and stays on the battlefield as an enchantment
//! creature; 702.103b, 400.7 (a bestowed Aura that changes zones isn't bestowed).
mod common;
use common::*;
use mtg_data::{cr, ruling};

/// Boon Satyr bestowed: an Aura ("Enchanted creature gets +4/+2"), its creature form a 4/2
/// enchantment creature — Satyr.
fn boon_satyr(id: ObjId, c: PlayerId, on: ObjId) -> Object {
    let mut o = aura(
        id,
        "Boon Satyr",
        c,
        Enchant::Permanent(creatures()),
        Attachment::Object(on),
    );
    o.bestowed = true;
    o.colors = vec![Color::Green];
    o.bestow_creature = Some(Box::new(Face {
        name: "Boon Satyr".into(),
        card_types: vec![CardType::Enchantment, CardType::Creature],
        subtypes: vec!["Satyr".into()],
        colors: vec![Color::Green],
        power: 4,
        toughness: 2,
        keywords: vec!["flash".into()],
        ..Face::default()
    }));
    o
}

#[test]
fn boon_satyr_enchanted_creature_dies_it_stays_as_a_creature() {
    cr!("702.103f", "701.3d", "704.5m", "704.5g", "704.3");
    ruling!(
        "Boon Satyr",
        "isn't put into its owner's graveyard if the enchanted creature leaves the battlefield"
    );
    ruling!(
        "Gnarled Scarhide",
        "If the enchanted creature leaves the battlefield, the Aura stops being an Aura and remains on the battlefield."
    );
    ruling!(
        "Nyxborn Rollicker",
        "an Aura with bestow isn't put into its owner's graveyard if it becomes unattached"
    );
    // The Bear leaving makes the Satyr unattached (701.3d), so it ceases to be bestowed at
    // once (702.103f): in the same check that put the Bear into the graveyard.
    ruling!(
        "Boon Satyr",
        "an Aura with bestow remains untapped when it becomes unattached and becomes a creature"
    );
    let mut s = game(2);
    let mut bear = creature(1, "Bear", P2, 2, 2);
    bear.damage = 2;
    s.objects.push(bear);
    s.objects.push(boon_satyr(2, P1, 1));
    let r = run(&mut s);
    let c = checks(&r);
    assert_eq!(c.len(), 1);
    assert_eq!(moved(&c[0]), vec!["Bear"]);
    assert_eq!(rules(&c[0]), vec!["704.5g", "701.3d", "702.103f"]);
    assert!(matches!(
        c[0][2].event,
        Event::CeasedToBeBestowed { object: 2 }
    ));
    let satyr = named(&s, "Boon Satyr");
    assert_eq!(satyr.zone, Zone::Battlefield);
    assert_eq!(satyr.id, 2, "the same object");
    assert!(!satyr.bestowed);
    assert_eq!(satyr.attached_to, None);
    assert!(satyr.card_types.contains(&CardType::Creature));
    assert!(!satyr.subtypes.contains(&"Aura".to_string()));
    assert_eq!((satyr.power, satyr.toughness, satyr.tapped), (4, 2, false));
    assert_eq!(satyr.controller, P1);
}

#[test]
fn bestowed_aura_on_an_illegal_creature() {
    cr!("702.103f", "702.16c", "303.4d");
    ruling!(
        "Boon Satyr",
        "becomes an illegal creature for the Aura to enchant"
    );
    // The enchanted creature has protection from green: Boon Satyr becomes unattached, the
    // same check, and stays.
    let mut s = game(2);
    let mut knight = creature(1, "Knight", P2, 2, 2);
    knight.protections.push(Protection::Color(Color::Green));
    s.objects.push(knight);
    s.objects.push(boon_satyr(2, P1, 1));
    let r = run(&mut s);
    assert_eq!(checks(&r).len(), 1);
    assert_eq!(zone(&s, "Boon Satyr"), Zone::Battlefield);
    assert!(named(&s, "Boon Satyr")
        .card_types
        .contains(&CardType::Creature));
    // A non-bestowed Aura in the same position goes to the graveyard (704.5m).
    let mut s = game(2);
    let mut knight = creature(1, "Knight", P2, 2, 2);
    knight.protections.push(Protection::Color(Color::Green));
    s.objects.push(knight);
    let mut plain = boon_satyr(2, P1, 1);
    plain.bestowed = false;
    s.objects.push(plain);
    run(&mut s);
    assert_eq!(zone(&s, "Boon Satyr"), Zone::Graveyard);
}

#[test]
fn nighthowler_zero_toughness_creature_form_then_704_5f() {
    cr!("702.103f", "701.3d", "704.5f");
    ruling!(
        "Nighthowler",
        "it loses enchant creature, and it remains on the battlefield as an enchantment creature"
    );
    // Nighthowler ("This creature and enchanted creature each get +X/+X, where X is the
    // number of creature cards in all graveyards") with no creature cards in graveyards: as
    // a creature it's 0/0 (the caller's value). Given attached to an object that is gone, it
    // has already become unattached (701.3d) and ceased to be bestowed: the first check
    // sees a 0/0 creature.
    let mut s = game(2);
    s.objects.push(creature(1, "Bear", P2, 2, 2));
    let mut n = aura(
        2,
        "Nighthowler",
        P1,
        Enchant::Permanent(creatures()),
        Attachment::Object(9),
    );
    n.bestowed = true;
    s.objects.push(n);
    let r = run(&mut s);
    let c = checks(&r);
    assert_eq!(c.len(), 1);
    assert_eq!(rules(&c[0]), vec!["701.3d", "702.103f", "704.5f"]);
    assert_eq!(zone(&s, "Nighthowler"), Zone::Graveyard);
    // Without `bestow_creature`: the Aura subtype and enchant go, the creature type comes.
    let n = named(&s, "Nighthowler");
    assert!(n.card_types.contains(&CardType::Creature));
    assert!(n.enchant.is_none());
}

#[test]
fn the_enchanted_creatures_controller_keeps_a_creature() {
    cr!("701.3d", "702.103f", "603.8", "704.5g");
    ruling!(
        "Gnarled Scarhide",
        "Control of that permanent doesn't change; you'll control the resulting enchantment creature."
    );
    // P2's 2/2 with lethal damage carries P2's bestowed Boon Satyr; P1 has "When an
    // opponent controls no creatures, ...". After the check P2 controls the Satyr, now a
    // creature: no state in which P2 controls no creatures, so it never triggers.
    let mut s = game(2);
    let mut bear = creature(1, "Bear", P2, 2, 2);
    bear.damage = 2;
    s.objects.push(bear);
    s.objects.push(boon_satyr(2, P2, 1));
    s.objects.push(trigger(
        permanent(3, "Watcher", P1, &[CardType::Enchantment]),
        "no creatures",
        TriggerEvent::State {
            condition: StateCondition::Player {
                players: Rel::Opponent,
                all: false,
                predicate: PlayerPredicate::Controls {
                    filter: creatures(),
                    at_least: None,
                    at_most: Some(0),
                },
            },
        },
    ));
    run(&mut s);
    assert!(s.stack.is_empty());
    assert_eq!(named(&s, "Boon Satyr").controller, P2);
}

#[test]
fn equipment_whose_creature_left_is_unattached_with_that_event() {
    cr!("701.3d", "603.10c", "704.5g");
    ruling!(
        "Grafted Wargear",
        "if the equipped creature leaves the battlefield"
    );
    // The equipped creature dies in a check: the Equipment becomes unattached in that same
    // check (701.3d; not by 704.5n in the next one) and its "becomes unattached" ability
    // triggers with it.
    let mut s = game(2);
    let mut bear = creature(1, "Bear", P1, 2, 2);
    bear.damage = 2;
    s.objects.push(bear);
    s.objects.push(trigger(
        equipment(2, "Grafted Wargear", P1, Some(Attachment::Object(1))),
        "Grafted Wargear",
        TriggerEvent::BecomesUnattached,
    ));
    let r = run(&mut s);
    let c = checks(&r);
    assert_eq!(c.len(), 1);
    assert_eq!(rules(&c[0]), vec!["704.5g", "701.3d"]);
    assert_eq!(named(&s, "Grafted Wargear").attached_to, None);
    assert_eq!(stack_labels(&s), vec!["Grafted Wargear"]);
}

#[test]
fn a_bestowed_aura_that_changes_zones_isnt_bestowed() {
    cr!("400.7", "702.103b");
    // A bestowed Boon Satyr put into a graveyard (a zone change done by the model's own
    // primitive): the card there is the enchantment creature card; the event's last known
    // information is the bestowed Aura.
    let mut s = game(2);
    s.objects.push(creature(1, "Bear", P2, 2, 2));
    s.objects.push(boon_satyr(2, P1, 1));
    let e = left_battlefield(&mut s, "Boon Satyr", Zone::Graveyard, false);
    let Event::ZoneChange { lki, new_id, .. } = e else {
        panic!()
    };
    assert!(lki.bestowed, "last known information: the bestowed Aura");
    let card = s.objects.iter().find(|o| o.id == new_id).unwrap();
    assert!(!card.bestowed);
    assert!(card.card_types.contains(&CardType::Creature));
}

#[test]
fn bestow_json() {
    cr!("702.103f");
    let input = r#"{ "state": { "players": [ { "id": 1 }, { "id": 2 } ], "active_player": 1,
      "objects": [ { "id": 2, "name": "Eidolon", "owner": 1, "controller": 1,
        "card_types": ["enchantment"], "subtypes": ["Aura"], "attached_to": { "object": 7 },
        "enchant": { "permanent": { "types": ["creature"] } }, "bestowed": true,
        "bestow_creature": { "name": "Eidolon", "card_types": ["enchantment", "creature"],
          "subtypes": ["Spirit"], "power": 2, "toughness": 2 } } ] } }"#;
    let out: Output = serde_json::from_str(&settle_json(input).unwrap()).unwrap();
    let o = &out.state.objects[0];
    assert_eq!(o.zone, Zone::Battlefield);
    assert_eq!(o.subtypes, vec!["Spirit".to_string()]);
}

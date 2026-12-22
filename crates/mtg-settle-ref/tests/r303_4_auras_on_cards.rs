//! Auras attached to cards outside the battlefield (Animate Dead, Dance of the Dead:
//! "Enchant creature card in a graveyard") and to one specific permanent ("enchant creature
//! put onto the battlefield with this Aura"): CR 303.4c, 704.5m, 400.7.
mod common;
use common::*;
use mtg_data::{cr, ruling};

fn in_graveyard(mut o: Object) -> Object {
    o.zone = Zone::Graveyard;
    o
}

/// Animate Dead on the battlefield attached to card `to`, its enters ability waiting.
fn animate_dead(id: ObjId, c: PlayerId, to: ObjId) -> Object {
    let a = aura(
        id,
        "Animate Dead",
        c,
        Enchant::CardInZone {
            zone: Zone::Graveyard,
            filter: creatures(),
        },
        Attachment::Object(to),
    );
    trigger(
        a,
        "sacrifice it",
        TriggerEvent::LeavesBattlefield { filter: this() },
    )
}

fn waiting(source: ObjId, controller: PlayerId, label: &str) -> PendingTrigger {
    PendingTrigger {
        source,
        controller,
        label: label.into(),
        ..PendingTrigger::default()
    }
}

#[test]
fn animate_dead_attached_to_a_creature_card_in_a_graveyard() {
    cr!("303.4c", "704.5m");
    ruling!(
        "Animate Dead",
        "It enters the battlefield attached to that card."
    );
    ruling!(
        "Animate Dead",
        "A creature card with shroud may be targeted by Animate Dead"
    );
    // P2's creature card with protection from black in P2's graveyard: protection doesn't
    // function there. Animate Dead's enters ability is waiting.
    let mut s = game(2);
    let mut card = in_graveyard(creature(1, "Dead Knight", P2, 2, 2));
    card.protections.push(Protection::Color(Color::Black));
    s.objects.push(card);
    let mut a = animate_dead(2, P1, 1);
    a.colors = vec![Color::Black];
    s.objects.push(a);
    s.pending_triggers.push(waiting(2, P1, "return it"));
    let r = run(&mut s);
    assert!(checks(&r).is_empty());
    assert_eq!(zone(&s, "Animate Dead"), Zone::Battlefield);
    assert_eq!(stack_labels(&s), vec!["return it"]);
}

#[test]
fn the_card_leaving_the_graveyard_is_a_new_object() {
    cr!("400.7", "701.3d", "303.4c", "704.5m", "603.6c");
    // The card is exiled in response (an input event): Animate Dead is attached to nothing,
    // goes to the graveyard, and its leaves-the-battlefield ability triggers.
    let mut s = game(2);
    s.objects
        .push(in_graveyard(creature(1, "Dead Knight", P2, 2, 2)));
    s.objects.push(animate_dead(2, P1, 1));
    let id = 1;
    let e = mtg_settle_ref::sba::move_object(&mut s, id, Zone::Exile, false).unwrap();
    s.events.push(e);
    let r = run(&mut s);
    // Unattached as the card left (701.3d), then 704.5m.
    assert_eq!(rules(&checks(&r)[0]), vec!["701.3d", "704.5m"]);
    assert_eq!(zone(&s, "Animate Dead"), Zone::Graveyard);
    assert_eq!(stack_labels(&s), vec!["sacrifice it"]);
    // A new object given a recycled id isn't the enchanted creature: fresh ids stay above
    // ids that enchant abilities name ("enchant creature put onto the battlefield with this
    // Aura", that creature gone).
    let mut s = game(2);
    s.objects.push(returned_with(2, P1, 40));
    s.objects.push(creature(3, "Bear", P1, 2, 0));
    run(&mut s);
    assert!(named(&s, "Bear").id > 40);
    assert_eq!(zone(&s, "Animate Dead"), Zone::Graveyard);
}

#[test]
fn not_a_creature_card_or_not_in_a_graveyard() {
    cr!("303.4c", "704.5m");
    for (o, why) in [
        (
            in_graveyard(permanent(1, "Dead Land", P2, &[CardType::Land])),
            "a land card",
        ),
        (
            creature(1, "Living Knight", P2, 2, 2),
            "a creature on the battlefield",
        ),
        (
            {
                let mut c = creature(1, "Exiled Knight", P2, 2, 2);
                c.zone = Zone::Exile;
                c
            },
            "a creature card in exile",
        ),
    ] {
        let mut s = game(2);
        s.objects.push(o);
        s.objects.push(animate_dead(2, P1, 1));
        run(&mut s);
        assert_eq!(zone(&s, "Animate Dead"), Zone::Graveyard, "{why}");
    }
}

fn returned_with(id: ObjId, c: PlayerId, creature_id: ObjId) -> Object {
    let mut a = animate_dead(id, c, creature_id);
    a.enchant = Some(Enchant::Specific {
        object: creature_id,
        filter: creatures(),
    });
    a.colors = vec![Color::Black];
    a
}

#[test]
fn enchant_creature_put_onto_the_battlefield_with_this_aura() {
    cr!("303.4c", "702.16c", "704.5m", "603.6c");
    ruling!(
        "Animate Dead",
        "If the creature put onto the battlefield has protection from black"
    );
    ruling!(
        "Dance of the Dead",
        "Dance of the Dead can't be attached to anything other than it"
    );
    // Returned: Animate Dead now enchants the creature put onto the battlefield with it.
    let mut s = game(2);
    let mut k = creature(5, "Returned Knight", P1, 2, 2);
    k.owner = P2;
    s.objects.push(k);
    s.objects.push(returned_with(2, P1, 5));
    let r = run(&mut s);
    assert!(checks(&r).is_empty());
    // It has protection from black: Animate Dead goes, its ability triggers.
    let mut s = game(2);
    let mut k = creature(5, "Returned Knight", P1, 2, 2);
    k.protections.push(Protection::Color(Color::Black));
    s.objects.push(k);
    s.objects.push(returned_with(2, P1, 5));
    run(&mut s);
    assert_eq!(zone(&s, "Animate Dead"), Zone::Graveyard);
    assert_eq!(stack_labels(&s), vec!["sacrifice it"]);
    // Attached to another creature: illegal.
    let mut s = game(2);
    s.objects.push(creature(5, "Returned Knight", P1, 2, 2));
    s.objects.push(creature(6, "Other Creature", P1, 2, 2));
    let mut a = returned_with(2, P1, 5);
    a.attached_to = Some(Attachment::Object(6));
    s.objects.push(a);
    run(&mut s);
    assert_eq!(zone(&s, "Animate Dead"), Zone::Graveyard);
}

#[test]
fn enchant_card_in_zone_json() {
    cr!("704.5m");
    let input = r#"{ "state": { "players": [ { "id": 1 }, { "id": 2 } ], "active_player": 1,
      "objects": [
        { "id": 1, "name": "Dead", "owner": 2, "controller": 2, "zone": "graveyard",
          "card_types": ["creature"], "power": 2, "toughness": 2 },
        { "id": 2, "name": "Animate Dead", "owner": 1, "controller": 1,
          "card_types": ["enchantment"], "subtypes": ["Aura"], "attached_to": { "object": 1 },
          "enchant": { "card_in_zone": { "zone": "graveyard", "filter": { "types": ["creature"] } } } },
        { "id": 3, "name": "Dance of the Dead", "owner": 1, "controller": 1,
          "card_types": ["enchantment"], "subtypes": ["Aura"], "attached_to": { "object": 1 },
          "enchant": { "specific": { "object": 1, "filter": { "types": ["creature"] } } } } ] } }"#;
    let out: Output = serde_json::from_str(&settle_json(input).unwrap()).unwrap();
    let z: Vec<Zone> = out.state.objects.iter().map(|o| o.zone).collect();
    assert_eq!(z, vec![Zone::Graveyard, Zone::Battlefield, Zone::Graveyard]);
}

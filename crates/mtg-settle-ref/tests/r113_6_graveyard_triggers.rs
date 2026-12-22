//! Triggered abilities that function from a graveyard (CR 113.6b, 113.6m): Bridge from
//! Below, Nether Traitor, Furious Forebear, Soul Shredder. Whether the source was in the
//! graveyard is looked back to (603.10a): a card put there by the same event doesn't see it.
//! A card's controller is its owner (108.4a).
mod common;
use common::*;
use mtg_data::{cr, ruling};

fn in_graveyard(mut o: Object) -> Object {
    o.zone = Zone::Graveyard;
    o
}

fn from_zones(mut o: Object, zones: &[Zone]) -> Object {
    for t in &mut o.triggers {
        t.zones = zones.to_vec();
    }
    o
}

fn dying(mut o: Object) -> Object {
    o.damage = 99;
    o
}

/// Bridge from Below — "Whenever a nontoken creature is put into your graveyard from the
/// battlefield, if this card is in your graveyard, create a 2/2 black Zombie creature
/// token." / "When a creature is put into an opponent's graveyard from the battlefield, if
/// this card is in your graveyard, exile this card."
fn bridge(id: ObjId, owner: PlayerId) -> Object {
    let o = permanent(id, "Bridge from Below", owner, &[CardType::Enchantment]);
    let o = trigger(
        o,
        "zombie",
        TriggerEvent::PutIntoGraveyardFromBattlefield {
            filter: Filter {
                types: vec![CardType::Creature],
                token: Some(false),
                owner: Rel::You,
                ..Filter::default()
            },
        },
    );
    let o = trigger(
        o,
        "exile bridge",
        TriggerEvent::PutIntoGraveyardFromBattlefield {
            filter: Filter {
                types: vec![CardType::Creature],
                owner: Rel::Opponent,
                ..Filter::default()
            },
        },
    );
    from_zones(o, &[Zone::Graveyard])
}

#[test]
fn bridge_from_below_in_the_graveyard_and_whose_graveyard() {
    cr!("113.6b", "603.10a", "108.4a");
    ruling!(
        "Bridge from Below",
        "Neither ability cares who controlled the creature that died, only which graveyard it was put into."
    );
    ruling!(
        "Bridge from Below",
        "you choose the order in which Bridge from Below's triggered abilities resolve"
    );
    let mut s = game(2);
    s.objects.push(in_graveyard(bridge(1, P1)));
    // P1's creature that P2 controls, P1's token, P2's creature: P1 chooses the order.
    let mut lent = dying(creature(2, "Lent", P1, 2, 2));
    lent.controller = P2;
    s.objects.push(lent);
    let mut tok = dying(creature(3, "Token", P1, 1, 1));
    tok.token = true;
    s.objects.push(tok);
    s.objects.push(dying(creature(4, "Theirs", P2, 2, 2)));
    let r = settle_with(&mut s, vec![Answer::Order { order: vec![1, 0] }]);
    assert_eq!(stack_labels(&s), vec!["exile bridge", "zombie"]);
    assert!(s.stack.iter().all(|t| t.controller == P1));
    assert_eq!(r.decisions.len(), 1);
    assert_eq!(r.decisions[0].decision.player(), P1);
}

#[test]
fn bridge_from_below_on_the_battlefield_does_nothing() {
    cr!("113.6b");
    ruling!(
        "Bridge from Below",
        "While Bridge from Below is on the battlefield, it has no effect."
    );
    let mut s = game(2);
    s.objects.push(bridge(1, P1));
    s.objects.push(dying(creature(2, "Mine", P1, 2, 2)));
    run(&mut s);
    assert!(s.stack.is_empty());
}

#[test]
fn bridge_from_below_put_into_the_graveyard_by_the_same_event() {
    cr!("603.10a", "400.7");
    ruling!(
        "Bridge from Below",
        "If Bridge from Below isn't in your graveyard immediately before a creature dies, its abilities won't trigger at all."
    );
    // Input events: Bridge from Below and a creature were put into P1's graveyard by one
    // event (a wrath): the Bridge wasn't in the graveyard before it.
    let mut s = game(2);
    s.objects.push(bridge(1, P1));
    s.objects.push(creature(2, "Mine", P1, 2, 2));
    let e1 = left_battlefield(&mut s, "Bridge from Below", Zone::Graveyard, false);
    let e2 = left_battlefield(&mut s, "Mine", Zone::Graveyard, false);
    s.events = vec![e1, e2];
    run(&mut s);
    assert!(s.stack.is_empty());
    // Already there before: it triggers.
    let mut s = game(2);
    s.objects.push(in_graveyard(bridge(1, P1)));
    s.objects.push(creature(2, "Mine", P1, 2, 2));
    let e = left_battlefield(&mut s, "Mine", Zone::Graveyard, false);
    s.events = vec![e];
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["zombie"]);
}

/// Nether Traitor — "Whenever another creature is put into your graveyard from the
/// battlefield, you may pay {B}. If you do, return this card from your graveyard to the
/// battlefield." (113.6m: functions only in the graveyard.)
fn nether_traitor(id: ObjId, owner: PlayerId) -> Object {
    from_zones(
        trigger(
            creature(id, "Nether Traitor", owner, 1, 1),
            "Nether Traitor",
            TriggerEvent::PutIntoGraveyardFromBattlefield {
                filter: Filter {
                    types: vec![CardType::Creature],
                    owner: Rel::You,
                    this: Some(false),
                    ..Filter::default()
                },
            },
        ),
        &[Zone::Graveyard],
    )
}

#[test]
fn nether_traitor_dying_at_the_same_time_doesnt_trigger() {
    cr!("113.6m", "603.10a", "704.5g");
    ruling!(
        "Nether Traitor",
        "If Nether Traitor and another creature are put into your graveyard at the same time, Nether Traitor's ability won't trigger."
    );
    ruling!(
        "Syrix, Carrier of the Flame",
        "It must be in the graveyard already at the time that the other Phoenix dies."
    );
    ruling!(
        "Furious Forebear",
        "If Furious Forebear dies at the same time as one or more creatures you control, its ability won’t trigger."
    );
    let mut s = game(2);
    s.objects.push(dying(nether_traitor(1, P1)));
    s.objects.push(dying(creature(2, "Mine", P1, 2, 2)));
    run(&mut s);
    assert!(s.stack.is_empty());
    assert_eq!(zone(&s, "Nether Traitor"), Zone::Graveyard);
    // Furious Forebear — "Whenever a creature you control dies while this card is in your
    // graveyard, ...": already in the graveyard, a creature dies later: it triggers.
    let forebear = |o| {
        from_zones(
            trigger(
                o,
                "Furious Forebear",
                TriggerEvent::Dies {
                    filter: creatures_you_control(),
                },
            ),
            &[Zone::Graveyard],
        )
    };
    let mut s = game(2);
    s.objects
        .push(dying(forebear(creature(1, "Furious Forebear", P1, 3, 1))));
    s.objects.push(dying(creature(2, "Mine", P1, 2, 2)));
    run(&mut s);
    assert!(s.stack.is_empty());
    let mut s = game(2);
    s.objects.push(in_graveyard(forebear(creature(
        1,
        "Furious Forebear",
        P1,
        3,
        1,
    ))));
    s.objects.push(dying(creature(2, "Mine", P1, 2, 2)));
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Furious Forebear"]);
}

#[test]
fn nether_traitor_tokens_and_several_creatures() {
    cr!("113.6m", "603.2c", "704.5d");
    ruling!(
        "Nether Traitor",
        "A token you own that dies is put into your graveyard before it ceases to exist."
    );
    ruling!(
        "Nether Traitor",
        "If multiple creatures are put into your graveyard at the same time, Nether Traitor's ability triggers for each of them."
    );
    let mut s = game(2);
    s.objects.push(in_graveyard(nether_traitor(1, P1)));
    let mut tok = dying(creature(2, "Token", P1, 1, 1));
    tok.token = true;
    s.objects.push(tok);
    s.objects.push(dying(creature(3, "Mine", P1, 2, 2)));
    s.objects.push(dying(creature(4, "Theirs", P2, 2, 2)));
    let r = run(&mut s);
    assert_eq!(stack_labels(&s), vec!["Nether Traitor", "Nether Traitor"]);
    assert!(!exists(&s, "Token"));
    assert_eq!(
        checks(&r).len(),
        2,
        "the token ceases to exist in the next check"
    );
}

#[test]
fn soul_shredder_from_the_battlefield_or_the_graveyard() {
    cr!("113.6b", "603.10a", "603.2c");
    // Soul Shredder — "Whenever one or more other creatures die, Soul Shredder perpetually
    // gets +1/+1. This ability also triggers if Soul Shredder is in your graveyard."
    let shredder = |o| {
        from_zones(
            trigger(
                o,
                "Soul Shredder",
                TriggerEvent::OneOrMore {
                    what: LeaveKind::Dies,
                    filter: Filter {
                        types: vec![CardType::Creature],
                        this: Some(false),
                        ..Filter::default()
                    },
                },
            ),
            &[Zone::Battlefield, Zone::Graveyard],
        )
    };
    for (o, why) in [
        (creature(1, "Soul Shredder", P1, 1, 1), "on the battlefield"),
        (
            dying(creature(1, "Soul Shredder", P1, 1, 1)),
            "dying at the same time (looking back, it was on the battlefield)",
        ),
        (
            in_graveyard(creature(1, "Soul Shredder", P1, 1, 1)),
            "in the graveyard",
        ),
    ] {
        let mut s = game(2);
        s.objects.push(shredder(o));
        s.objects.push(dying(creature(2, "A", P2, 2, 2)));
        s.objects.push(dying(creature(3, "B", P2, 2, 2)));
        run(&mut s);
        assert_eq!(stack_labels(&s), vec!["Soul Shredder"], "{why}");
    }
    // In exile: no.
    let mut o = creature(1, "Soul Shredder", P1, 1, 1);
    o.zone = Zone::Exile;
    let mut s = game(2);
    s.objects.push(shredder(o));
    s.objects.push(dying(creature(2, "A", P2, 2, 2)));
    run(&mut s);
    assert!(s.stack.is_empty());
}

#[test]
fn a_graveyard_cards_ability_is_its_owners_and_teysa_doesnt_apply() {
    cr!("108.4a", "603.3a", "603.2d");
    // The card's `controller` field says P2 (stale): a card in a graveyard has no
    // controller, so its ability is controlled by its owner, and "your graveyard" is P1's.
    // Teysa Karlov's "a triggered ability of a permanent you control": a card in a
    // graveyard isn't a permanent.
    let mut s = game(2);
    let mut b = in_graveyard(bridge(1, P1));
    b.controller = P2;
    s.objects.push(b);
    s.objects.push(legendary(statics(
        creature(5, "Teysa Karlov", P1, 2, 4),
        vec![StaticEffect::DyingTriggersAdditionalTime],
    )));
    s.objects.push(dying(creature(2, "Mine", P1, 2, 2)));
    run(&mut s);
    assert_eq!(stack_labels(&s), vec!["zombie"]);
    assert_eq!(s.stack[0].controller, P1);
}

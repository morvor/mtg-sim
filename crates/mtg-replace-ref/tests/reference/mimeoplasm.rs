//! The Mimeoplasm: "As The Mimeoplasm enters, you may exile two creature cards from graveyards.
//! If you do, it enters as a copy of one of those cards with a number of additional +1/+1
//! counters on it equal to the power of the other card." (README reading 29)

use crate::cards_zones::containment_priest;
use crate::common::*;
use crate::enter_choices::ghoul;

fn effect(eff: EffectId, id: ObjectId) -> Effect {
    Effect::self_ability(
        eff,
        id,
        P0,
        Pattern::enters(ObjFilter::this()),
        Action::EnterAsCopyOfOneExiled {
            of: ObjFilter::typed(Creature),
            optional: true,
            counter: "+1/+1".into(),
        },
    )
}

/// The Mimeoplasm (object 10, effect 1) resolving; creature cards 20 (3/2, P0's) and 21 (5/4,
/// P1's) and an instant 22 in graveyards.
pub fn mimeoplasm() -> S {
    let mut s = S::new(2);
    s.add(10, P0, Zone::Stack, creature_chars("The Mimeoplasm", 0, 0));
    s.eff(effect(1, 10));
    s.add(20, P0, Zone::Graveyard, creature_chars("Ogre", 3, 2));
    s.add(21, P1, Zone::Graveyard, creature_chars("Giant", 5, 4));
    s.add(22, P0, Zone::Graveyard, chars("Shock", &[Instant]));
    s.step(vec![Event::enter(10, Zone::Stack, P0)]);
    s
}

fn counters(out: &Outcome, id: ObjectId) -> u32 {
    let c = &out.state.obj(id).unwrap().counters;
    c.get("+1/+1").copied().unwrap_or(0)
}

fn name(out: &Outcome, id: ObjectId) -> String {
    out.state.obj(id).unwrap().chars.name.clone()
}

/// "As this creature enters, ..." / "This creature enters with ...", of the card `id`.
fn own(s: &mut S, eff: EffectId, id: ObjectId, action: Action) {
    let enters = Pattern::enters(ObjFilter::this());
    s.eff(Effect::self_ability(eff, id, P0, enters, action));
}

#[test]
fn it_copies_one_card_and_gets_counters_for_the_other() {
    cr!("614.1c", "614.12a", "616.1c");
    ruling!(
        "The Mimeoplasm",
        "You choose which one The Mimeoplasm is copying and which one determines how many +1/+1 counters are placed on The Mimeoplasm as The Mimeoplasm enters."
    );
    ruling!(
        "The Mimeoplasm",
        "The two creature cards may come from the same graveyard or different graveyards."
    );
    for (copied, copy, n) in [(20, "Ogre", 5), (21, "Giant", 3)] {
        let mut s = mimeoplasm();
        s.script(vec![yes(), pick_object(copied)]);
        let out = s.run();
        assert_eq!((name(&out, 10).as_str(), counters(&out, 10)), (copy, n));
        // Both are exiled before it enters.
        assert_eq!(out.groups.len(), 2);
        assert_eq!(out.groups[0].len(), 2);
        for id in [20, 21] {
            assert_eq!(zone_of(&out, id), Zone::Exile);
        }
        let kinds: Vec<_> = out.decisions.iter().map(|d| (d.kind, d.chooser)).collect();
        assert_eq!(
            kinds,
            vec![(DecisionKind::Optional, P0), (DecisionKind::CopyChoice, P0)]
        );
    }
    let mut s = mimeoplasm();
    s.script(vec![no()]);
    let out = s.run();
    assert_eq!(name(&out, 10), "The Mimeoplasm");
    assert_eq!(counters(&out, 10), 0);
    assert_eq!(zone_of(&out, 20), Zone::Graveyard);
}

#[test]
fn it_exiles_two_cards_or_none() {
    cr!("614.13a", "609.3");
    ruling!(
        "The Mimeoplasm",
        "You can't choose to exile just one creature card."
    );
    let mut s = mimeoplasm();
    s.obj(21).zone = Zone::Hand;
    let out = s.run();
    assert!(out.decisions.is_empty());
    assert_eq!(zone_of(&out, 20), Zone::Graveyard);
    // Of three, two are chosen.
    let mut s = mimeoplasm();
    s.add(23, P0, Zone::Graveyard, creature_chars("Wall", 0, 7));
    s.script(vec![yes(), Answer::Indices(vec![1, 2]), pick_object(21)]);
    let out = s.run();
    let d = &out.decisions[1];
    assert_eq!((d.kind, d.min, d.max), (DecisionKind::ChooseObjects, 2, 2));
    assert_eq!(d.options.len(), 3);
    assert_eq!((name(&out, 10).as_str(), counters(&out, 10)), ("Giant", 0));
    assert_eq!(zone_of(&out, 20), Zone::Graveyard);
}

#[test]
fn a_negative_power_gives_no_counters() {
    cr!("107.1b", "614.1c");
    let mut s = mimeoplasm();
    s.obj(20).chars.power = Some(-2);
    s.script(vec![yes(), pick_object(21)]);
    assert_eq!(counters(&s.run(), 10), 0);
}

#[test]
fn it_isnt_an_object_it_can_exile() {
    cr!("614.13a");
    // Put onto the battlefield from the graveyard, alone or with the Ogre card.
    for with_ogre in [false, true] {
        let mut s = mimeoplasm();
        s.obj(10).zone = Zone::Graveyard;
        s.input.steps[0] = vec![Event::enter(10, Zone::Graveyard, P0)];
        if with_ogre {
            s.input.steps[0].push(Event::enter(20, Zone::Graveyard, P0));
        }
        let out = s.run();
        // With the Ogre entering too, only one card is left to exile.
        assert_eq!(out.decisions.is_empty(), with_ogre);
        assert_eq!(counters(&out, 10) > 0, !with_ogre);
        for d in &out.decisions {
            assert!(!d.options.contains(&OptionValue::Object(10)));
        }
    }
}

#[test]
fn the_copied_cards_own_enters_with_counters_are_added() {
    cr!("614.1c", "616.1f", "616.1c", "707.5");
    ruling!(
        "The Mimeoplasm",
        "The Mimeoplasm will enter with those +1/+1 counters and +1/+1 counters equal to the power of the other exiled card."
    );
    ruling!(
        "The Mimeoplasm",
        "Treat The Mimeoplasm as though it were the creature card it's copying entering the battlefield."
    );
    // The Ogre card "enters with two +1/+1 counters on it".
    for (copied, n) in [(20, 5 + 2), (21, 3)] {
        let mut s = mimeoplasm();
        let two = Action::EnterWithCounters {
            counter: "+1/+1".into(),
            amount: 2,
        };
        own(&mut s, 2, 20, two);
        s.script(vec![yes(), pick_object(copied)]);
        assert_eq!(counters(&s.run(), 10), n);
    }
}

#[test]
fn copying_sutured_ghoul_it_exiles_other_cards() {
    cr!("614.13a", "616.1f");
    // Sutured Ghoul (30): "As this creature enters, exile any number of creature cards from
    // your graveyard." The two cards The Mimeoplasm exiles can't be among them.
    let mut s = mimeoplasm();
    ghoul(&mut s, 2, 30, Zone::Graveyard);
    s.add(24, P0, Zone::Graveyard, creature_chars("Bear", 2, 2));
    // Cards 20, 21, 24 and 30, in the order they were added: 20, 21, 30, 24.
    s.script(vec![
        yes(),
        Answer::Indices(vec![0, 2]),
        pick_object(30),
        pick(0),
    ]);
    let out = s.run();
    assert_eq!(
        (name(&out, 10).as_str(), counters(&out, 10)),
        ("Sutured Ghoul", 3)
    );
    let last = out.decisions.last().unwrap();
    // (The helper's Ghoul looks in every graveyard.)
    assert_eq!(last.options, [21, 24].map(OptionValue::Object).to_vec());
    // All of it is exiled at once, before The Mimeoplasm enters.
    assert_eq!(out.groups.len(), 2);
    assert_eq!(out.groups[0].len(), 3);
}

#[test]
fn two_entering_together_exile_different_cards() {
    cr!("614.13a", "101.4");
    let mut s = mimeoplasm();
    s.add(11, P0, Zone::Stack, creature_chars("The Mimeoplasm", 0, 0));
    s.eff(effect(2, 11));
    s.input.steps[0].push(Event::enter(11, Zone::Stack, P0));
    // Two cards: only the first can.
    let out = s.run();
    let copies = [10, 11].map(|id| counters(&out, id) > 0);
    assert_eq!(copies.iter().filter(|c| **c).count(), 1);
    // Four cards: two each.
    s.add(23, P0, Zone::Graveyard, creature_chars("Bear", 2, 2));
    s.add(24, P0, Zone::Graveyard, creature_chars("Wolf", 2, 2));
    let out = s.run();
    assert_eq!(out.groups.len(), 2);
    let mut exiled: Vec<ObjectId> = zone_changes(&out)
        .iter()
        .filter(|z| z.to == Zone::Exile)
        .map(|z| z.object)
        .collect();
    exiled.sort_unstable();
    assert_eq!(exiled, vec![20, 21, 23, 24]);
}

#[test]
fn nothing_is_exiled_if_it_doesnt_enter_after_all() {
    cr!("614.6", "616.1c", "616.1e", "614.12");
    // README reading 12. Put onto the battlefield without being cast, The Mimeoplasm would
    // enter as a creature, and Containment Priest has it exiled instead.
    let mut s = mimeoplasm();
    containment_priest(&mut s, 2, 40, P1, Zone::Battlefield);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Exile);
    for id in [20, 21] {
        assert_eq!(zone_of(&out, id), Zone::Graveyard);
    }
}

#[test]
fn copying_clone_it_keeps_its_counters() {
    cr!("616.1c", "616.1f", "707.5");
    ruling!(
        "The Mimeoplasm",
        "Any \"As [this card] enters,\" \"[This card] enters with,\" and \"When [this card] enters\" abilities of that creature card will work."
    );
    // Clone's card is 20; The Mimeoplasm copies it, and as a Clone copies the Bear (40).
    let mut s = mimeoplasm();
    s.obj(20).chars = creature_chars("Clone", 0, 0);
    s.creature(40, P1, "Bear", 2, 2);
    let clone = Action::EnterAsCopy {
        of: ObjFilter::typed(Creature),
        optional: true,
        add_types: vec![],
        tapped: false,
    };
    own(&mut s, 2, 20, clone);
    s.script(vec![yes(), pick_object(20), pick_object(40)]);
    let out = s.run();
    assert_eq!((name(&out, 10).as_str(), counters(&out, 10)), ("Bear", 5));
    assert_eq!(out.applied(), vec![1, 2]);
}

#[test]
fn json_form_of_enter_as_copy_of_one_exiled() {
    let a: Action = serde_json::from_str(
        r#"{"kind": "enter_as_copy_of_one_exiled", "of": {"types": ["creature"]},
            "optional": true}"#,
    )
    .unwrap();
    assert_eq!(a, effect(1, 10).action);
}

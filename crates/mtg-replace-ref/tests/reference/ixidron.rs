//! Ixidron: "As this creature enters, turn all other nontoken creatures face down. (They're
//! 2/2 creatures.)" (README reading 30)

use crate::cards_zones::containment_priest;
use crate::common::*;

fn effect(eff: EffectId, id: ObjectId) -> Effect {
    Effect::self_ability(
        eff,
        id,
        P0,
        Pattern::enters(ObjFilter::this()),
        Action::EnterTurnFaceDown {
            filter: ObjFilter::typed(Creature).token(false).other(),
        },
    )
}

/// Ixidron (object 10, effect 1) resolving. On the battlefield: P0's Bear 20 and P1's Horde
/// 21, a token 22 and an artifact 23.
fn ixidron() -> S {
    let mut s = S::new(2);
    s.add(10, P0, Zone::Stack, creature_chars("Ixidron", 0, 0));
    s.eff(effect(1, 10));
    s.creature(20, P0, "Bear", 2, 1);
    s.creature(21, P1, "Barbarian Horde", 3, 3);
    s.creature(22, P1, "Soldier", 1, 1);
    s.obj(22).token = true;
    s.bf(23, P1, chars("Relic", &[Artifact]));
    s.step(vec![Event::enter(10, Zone::Stack, P0)]);
    s
}

/// "[Creatures] your opponents control enter tapped" (Imposing Sovereign), P1's object.
fn sovereign(s: &mut S, eff: EffectId, id: ObjectId) {
    s.creature(id, P1, "Imposing Sovereign", 2, 1);
    s.eff(Effect::static_ability(
        eff,
        id,
        P1,
        Pattern::enters(ObjFilter::typed(Creature).controlled_by(PlayerRel::Opponent)),
        Action::EnterTapped { tapped: true },
    ));
}

/// Clone: "You may have this creature enter as a copy of any creature on the battlefield."
fn clone(s: &mut S, eff: EffectId, id: ObjectId, zone: Zone) {
    s.add(id, P0, zone, creature_chars("Clone", 0, 0));
    s.eff(Effect::self_ability(
        eff,
        id,
        P0,
        Pattern::enters(ObjFilter::this()),
        Action::EnterAsCopy {
            of: ObjFilter::typed(Creature),
            optional: true,
            add_types: vec![],
            tapped: false,
        },
    ));
}

fn object(out: &Outcome, id: ObjectId) -> &Object {
    out.state.obj(id).unwrap()
}

fn name(out: &Outcome, id: ObjectId) -> &str {
    &object(out, id).chars.name
}

#[test]
fn other_nontoken_creatures_are_face_down_before_it_enters() {
    cr!("708.2", "708.2a", "614.1c");
    ruling!(
        "Ixidron",
        "There is never a moment when Ixidron is on the battlefield and the creatures are face-up."
    );
    ruling!(
        "Ixidron",
        "Creatures turned face down by Ixidron are 2/2 creatures with no text, no name, no subtypes, no expansion symbol, and no mana cost."
    );
    let mut s = ixidron();
    s.obj(20).chars.subtypes = vec!["Bear".into()];
    s.obj(20).chars.colors = vec![Color::Green];
    let out = s.run();
    assert_eq!(
        out.groups[0],
        vec![
            Event::TurnFaceDown { object: 20 },
            Event::TurnFaceDown { object: 21 }
        ]
    );
    assert_eq!(out.groups.len(), 2);
    assert_eq!(zone_of(&out, 10), Zone::Battlefield);
    for id in [20, 21] {
        assert!(object(&out, id).face_down);
        assert_eq!(object(&out, id).chars, Chars::face_down());
    }
    for (id, n) in [(10, "Ixidron"), (22, "Soldier"), (23, "Relic")] {
        assert!(!object(&out, id).face_down);
        assert_eq!(name(&out, id), n);
    }
}

#[test]
fn a_face_down_creature_isnt_turned_face_down() {
    cr!("708.2b");
    ruling!(
        "Ixidron",
        "Turning a face-down creature face-down typically has no effect; the creature's status is unchanged."
    );
    // Creature 20 is face down with other characteristics than those of 708.2a.
    let mut s = ixidron();
    s.obj(20).face_down = true;
    s.obj(20).chars = creature_chars("", 3, 3);
    let out = s.run();
    assert_eq!(out.groups[0], vec![Event::TurnFaceDown { object: 21 }]);
    assert_eq!(object(&out, 20).chars.power, Some(3));
    // An instruction to turn it does nothing either.
    let mut s = ixidron();
    s.input.steps = vec![
        vec![Event::TurnFaceDown { object: 21 }],
        vec![Event::TurnFaceDown { object: 21 }],
    ];
    assert_eq!(s.run().groups.len(), 1);
}

#[test]
fn a_creature_entering_at_the_same_time_enters_face_up() {
    cr!("614.12");
    ruling!(
        "Ixidron",
        "If Ixidron and another creature are entering at the same time, the other creature enters face up."
    );
    for ixidron_first in [true, false] {
        let mut s = ixidron();
        s.add(30, P1, Zone::Graveyard, creature_chars("Wolf", 4, 4));
        s.input.steps[0].push(Event::enter(30, Zone::Graveyard, P1));
        if !ixidron_first {
            s.input.steps[0].reverse();
        }
        let out = s.run();
        assert!(!object(&out, 30).face_down);
        assert_eq!(name(&out, 30), "Wolf");
        assert!(object(&out, 21).face_down);
    }
}

#[test]
fn effects_of_creatures_it_turns_face_down_apply_to_what_enters_with_it() {
    cr!("614.4", "614.12", "708.2");
    // Imposing Sovereign: Ixidron and the Wolf enter tapped, but what enters after them
    // doesn't.
    let mut s = ixidron();
    sovereign(&mut s, 2, 40);
    for id in [30, 31] {
        s.add(id, P0, Zone::Graveyard, creature_chars("Wolf", 4, 4));
    }
    s.input.steps[0].push(Event::enter(30, Zone::Graveyard, P0));
    s.step(vec![Event::enter(31, Zone::Graveyard, P0)]);
    let out = s.run();
    assert!(object(&out, 40).face_down);
    assert!(object(&out, 10).tapped && object(&out, 30).tapped);
    assert!(!object(&out, 31).tapped);
}

#[test]
fn nothing_is_turned_face_down_if_it_doesnt_enter() {
    cr!("614.6", "614.4", "616.1");
    // Put onto the battlefield without being cast, with Containment Priest there: exiled,
    // whichever of the two effects comes first.
    for first in [1, 2] {
        let mut s = ixidron();
        s.obj(10).zone = Zone::Graveyard;
        s.input.steps[0] = vec![Event::enter(10, Zone::Graveyard, P0)];
        containment_priest(&mut s, 2, 40, P1, Zone::Battlefield);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(zone_of(&out, 10), Zone::Exile);
        assert!(out.state.objects.iter().all(|o| !o.face_down));
        assert_eq!(out.groups.len(), 1);
    }
}

#[test]
fn a_clone_entering_with_it_copies_the_face_up_creature() {
    cr!("614.12a", "707.2", "616.1c");
    ruling!(
        "Ixidron",
        "You turn the creatures face-down *as* Ixidron enters."
    );
    // Cranial Insertion's example: Clone and Ixidron returned to the battlefield together.
    for ixidron_first in [true, false] {
        let mut s = ixidron();
        clone(&mut s, 2, 30, Zone::Graveyard);
        s.input.steps[0].push(Event::enter(30, Zone::Graveyard, P0));
        if !ixidron_first {
            s.input.steps[0].reverse();
        }
        s.script(vec![pick_object(21)]);
        let out = s.run();
        assert!(!out.decisions[0].options.contains(&OptionValue::Object(10)));
        assert_eq!(name(&out, 30), "Barbarian Horde");
        assert!(!object(&out, 30).face_down && !object(&out, 30).no_abilities);
        assert!(object(&out, 21).face_down && !object(&out, 10).face_down);
    }
}

#[test]
fn a_copy_of_a_face_down_creature_is_a_face_up_2_2_without_abilities() {
    cr!("707.2", "708.2", "708.2a");
    ruling!(
        "Ixidron",
        "These values are copiable if an object becomes a copy of one of those creatures, and their normal values are not copiable."
    );
    // Creature 21 "enters with a +1/+1 counter on it", and its other ability has P1's
    // creatures enter tapped. Clone, copying it face up or down:
    for face_down in [false, true] {
        let mut s = ixidron();
        if !face_down {
            s.input.steps.clear();
        }
        s.eff(Effect::self_ability(
            3,
            21,
            P1,
            Pattern::enters(ObjFilter::this()),
            Action::EnterWithCounters {
                counter: "+1/+1".into(),
                amount: 1,
            },
        ));
        clone(&mut s, 2, 30, Zone::Stack);
        s.step(vec![Event::enter(30, Zone::Stack, P0)]);
        s.script(vec![pick_object(21)]);
        let out = s.run();
        let copy = object(&out, 30);
        assert!(!copy.face_down);
        assert_eq!(copy.no_abilities, face_down);
        assert_eq!(copy.counters.is_empty(), face_down);
        if face_down {
            assert_eq!(copy.chars, Chars::face_down());
            assert_eq!(copy.abilities_from, None);
        } else {
            assert_eq!(copy.abilities_from, Some(21));
        }
    }
}

#[test]
fn a_clone_of_ixidron_turns_ixidron_face_down() {
    cr!("707.5", "708.2a", "614.12a");
    let mut s = ixidron();
    clone(&mut s, 2, 30, Zone::Stack);
    s.step(vec![Event::enter(30, Zone::Stack, P0)]);
    s.script(vec![pick_object(10)]);
    let out = s.run();
    assert_eq!(name(&out, 30), "Ixidron");
    assert!(object(&out, 10).face_down);
    assert_eq!(object(&out, 30).abilities_from, Some(10));
    assert!(!object(&out, 30).no_abilities);
}

#[test]
fn a_face_down_creature_has_its_characteristics_again_elsewhere() {
    cr!("708.9", "708.2");
    // Creature 20: "If this creature would die, exile it instead." Face down it has no such
    // ability, and the card in the graveyard is the Bear again.
    let mut s = ixidron();
    s.eff(Effect::self_ability(
        3,
        20,
        P0,
        Pattern::dies(ObjFilter::this()),
        Action::ChangeDestination {
            to: Zone::Exile,
            counters: Default::default(),
        },
    ));
    s.step(vec![Event::destroy(20)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 20), Zone::Graveyard);
    assert_eq!(name(&out, 20), "Bear");
    assert!(!object(&out, 20).face_down);
    assert_eq!(object(&out, 20).face_up_chars, None);
}

#[test]
fn json_forms_of_face_down() {
    let a: Action = serde_json::from_str(
        r#"{"kind": "enter_turn_face_down",
            "filter": {"types": ["creature"], "token": false, "other": true}}"#,
    )
    .unwrap();
    assert_eq!(a, effect(1, 10).action);
    let e: Event = serde_json::from_str(r#"{"kind": "turn_face_down", "object": 12}"#).unwrap();
    assert_eq!(e, Event::TurnFaceDown { object: 12 });
    let o: Object = serde_json::from_str(r#"{"id": 1, "owner": 0}"#).unwrap();
    assert!(!o.face_down && !o.no_abilities && o.face_up_chars.is_none());
}

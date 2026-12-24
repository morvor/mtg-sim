//! CR 614.13a: the objects a player chooses to move while applying an effect that modifies
//! how a permanent enters can't be "the object that will become that permanent or any other
//! object entering or leaving any zone at the same time that object is entering".

use crate::cards_destroy_exile::umbra;
use crate::cards_enter::{forest, heart_of_yavimaya, mox_diamond};
use crate::common::*;
use crate::cr614::{devour, regen_shield};

pub fn elder(s: &mut S, eff: EffectId, id: ObjectId, zone: Zone) {
    s.add(id, P0, zone, creature_chars("Thunder-Thrash Elder", 1, 1));
    s.eff(devour(eff, id, 3));
}

/// Sutured Ghoul: "As this creature enters, exile any number of creature cards from your
/// graveyard."
pub fn ghoul(s: &mut S, eff: EffectId, id: ObjectId, zone: Zone) {
    s.add(id, P0, zone, creature_chars("Sutured Ghoul", 0, 0));
    s.eff(Effect::self_ability(
        eff,
        id,
        P0,
        Pattern::enters(ObjFilter::this()),
        Action::EnterMoveChosen {
            filter: ObjFilter::typed(Creature),
            from: Zone::Graveyard,
            to: Zone::Exile,
            cause: Cause::Effect,
            min: 0,
            max: None,
            counters_each: None,
        },
    ));
}

/// "As this land enters, you may [cost]. If you don't, it enters tapped."
fn land_with_cost(s: &mut S, eff: EffectId, id: ObjectId, zone: Zone, cost: Template) {
    s.add(id, P0, zone, chars("Costly Land", &[Land]));
    s.eff(Effect::self_ability(
        eff,
        id,
        P0,
        Pattern::enters(ObjFilter::this()),
        Action::EnterOptionalCost { cost: vec![cost] },
    ));
}

/// The objects offered by the only decision about objects.
fn offered(out: &Outcome) -> Vec<ObjectId> {
    let ds: Vec<_> = out
        .decisions
        .iter()
        .filter(|d| d.kind == DecisionKind::ChooseObjects)
        .collect();
    assert_eq!(ds.len(), 1, "{:?}", out.decisions);
    ds[0]
        .options
        .iter()
        .map(|o| match o {
            OptionValue::Object(o) => *o,
            x => panic!("{x:?}"),
        })
        .collect()
}

#[test]
fn r614_13a_a_creature_leaving_at_the_same_time_cant_be_devoured() {
    cr!("614.13a", "702.82a");
    // Creatures 11 (destroyed), 12 (returned to hand) and 14 (exiled) leave as the Elder
    // enters, whatever the order of the events; only 13 can be devoured.
    let leaving = vec![
        Event::destroy(11),
        Event::zone_change(12, Zone::Battlefield, Zone::Hand, Cause::Effect),
        Event::zone_change(14, Zone::Battlefield, Zone::Exile, Cause::Effect),
    ];
    for at in 0..=leaving.len() {
        let mut s = S::new(2);
        for id in [11, 12, 13, 14] {
            s.creature(id, P0, "Bear", 2, 2);
        }
        elder(&mut s, 1, 10, Zone::Graveyard);
        let mut step = leaving.clone();
        step.insert(at, Event::enter(10, Zone::Graveyard, P0));
        s.step(step);
        s.script(vec![Answer::Indices(vec![0])]);
        let out = s.run();
        assert_eq!(offered(&out), vec![13], "{at}");
        assert_eq!(zone_of(&out, 13), Zone::Graveyard);
        assert_eq!(out.state.obj(10).unwrap().counters["+1/+1"], 3);
        // The sacrifice first, then the rest of the step at once.
        assert_eq!(out.groups.len(), 2);
        assert_eq!(out.groups[1].len(), 4);
    }
}

#[test]
fn r614_13a_a_creature_whose_destruction_is_replaced_doesnt_leave() {
    cr!("614.13a", "614.8", "614.6");
    // 11 would be destroyed as the Elder enters but regenerates, 12 is saved by an umbra: they
    // stay, so they can be devoured, whichever event is listed first. The umbra (30) leaves.
    for elder_first in [true, false] {
        let mut s = S::new(2);
        for id in [11, 12, 13] {
            s.creature(id, P0, "Bear", 2, 2);
        }
        s.eff(regen_shield(1, P0, 11));
        umbra(&mut s, 2, 30, P0, 12);
        s.obj(30).chars.types.push(Creature);
        elder(&mut s, 3, 10, Zone::Graveyard);
        elder(&mut s, 4, 15, Zone::Graveyard);
        let mut step = vec![Event::destroy(11), Event::destroy(12), Event::destroy(13)];
        let at = if elder_first { 0 } else { 3 };
        step.insert(at, Event::enter(15, Zone::Graveyard, P0));
        step.insert(at, Event::enter(10, Zone::Graveyard, P0));
        s.step(step);
        s.script(vec![Answer::Indices(vec![0]), Answer::Indices(vec![0])]);
        let out = s.run();
        let options: Vec<Vec<OptionValue>> =
            out.decisions.iter().map(|d| d.options.clone()).collect();
        // The first Elder (10) devours 11, the second (15) is offered 12 alone.
        assert_eq!(
            options,
            vec![
                vec![OptionValue::Object(11), OptionValue::Object(12)],
                vec![OptionValue::Object(12)]
            ],
            "{elder_first}"
        );
        assert!(out.decisions[0].about.contains("\"object\":10"));
        for id in [11, 12, 13, 30] {
            assert_eq!(zone_of(&out, id), Zone::Graveyard);
        }
    }
}

#[test]
fn r614_13a_cards_leaving_or_arriving_in_another_zone_cant_be_chosen() {
    cr!("614.13a");
    // As Sutured Ghoul enters from the hand, creature card 11 is exiled from the graveyard,
    // 12 is put into it from the battlefield, 13 is milled and 14 discarded; 15 stays. (This
    // Ghoul exiles from any graveyard: 16, in the other player's, leaves it too.)
    let mut s = S::new(2);
    ghoul(&mut s, 1, 10, Zone::Hand);
    s.add(11, P0, Zone::Graveyard, creature_chars("Bear", 2, 2));
    s.creature(12, P0, "Bear", 2, 2);
    s.add(13, P0, Zone::Library, creature_chars("Bear", 2, 2));
    s.add(14, P0, Zone::Hand, creature_chars("Bear", 2, 2));
    s.add(15, P0, Zone::Graveyard, creature_chars("Bear", 2, 2));
    s.add(16, P1, Zone::Graveyard, creature_chars("Bear", 2, 2));
    s.step(vec![
        Event::enter(10, Zone::Hand, P0),
        Event::zone_change(11, Zone::Graveyard, Zone::Exile, Cause::Effect),
        Event::destroy(12),
        Event::Mill {
            player: P0,
            count: 1,
        },
        Event::discard(14),
        Event::zone_change(16, Zone::Graveyard, Zone::Hand, Cause::Effect),
    ]);
    s.script(vec![Answer::Indices(vec![0])]);
    let out = s.run();
    assert_eq!(offered(&out), vec![15]);
    assert_eq!(zone_of(&out, 15), Zone::Exile);
    assert_eq!([12, 13, 14].map(|o| zone_of(&out, o)), [Zone::Graveyard; 3]);
}

#[test]
fn r614_13a_costs_paid_as_a_permanent_enters() {
    cr!("614.13a", "614.12a", "608.2d");
    let you = PlayerExpr::You;
    let creature = || ObjFilter::typed(Creature);
    // For each kind of cost: the zone it takes a creature (card) from.
    for (cost, zone) in [
        (
            Template::Sacrifice {
                player: you,
                filter: creature(),
                count: Some(1),
            },
            Zone::Battlefield,
        ),
        (
            Template::Discard {
                player: you,
                filter: creature(),
                count: 1,
            },
            Zone::Hand,
        ),
        (
            Template::MoveChosen {
                player: you,
                zone: Zone::Graveyard,
                filter: creature(),
                count: 1,
                to: Zone::Exile,
            },
            Zone::Graveyard,
        ),
        (
            Template::MoveChosen {
                player: you,
                zone: Zone::Battlefield,
                filter: creature(),
                count: 1,
                to: Zone::Hand,
            },
            Zone::Battlefield,
        ),
    ] {
        for others in [0, 1, 2] {
            let mut s = S::new(2);
            land_with_cost(&mut s, 1, 10, Zone::Library, cost.clone());
            // 11 leaves for the library at the same time; 12 and 13 stay.
            for id in 11..=11 + others {
                s.add(id, P0, zone, creature_chars("Bear", 2, 2));
            }
            s.step(vec![
                Event::enter(10, Zone::Library, P0),
                Event::zone_change(11, zone, Zone::Library, Cause::Effect),
            ]);
            s.script(vec![yes(), pick(0)]);
            let out = s.run();
            assert_eq!(zone_of(&out, 11), Zone::Library, "{cost:?}");
            match others {
                // Nothing to pay with: the cost can't be chosen.
                0 => assert_eq!(out.decisions, vec![]),
                1 => assert_ne!(zone_of(&out, 12), zone),
                _ => assert_eq!(offered(&out), vec![12, 13]),
            }
            assert_eq!(out.state.obj(10).unwrap().tapped, others == 0);
        }
    }
}

#[test]
fn r614_13a_if_this_would_enter_costs() {
    cr!("614.13a", "614.12b", "113.6h", "118.3");
    ruling!(
        "Heart of Yavimaya",
        "You have to sacrifice a forest before this card is put onto the battlefield"
    );
    // Heart of Yavimaya with one Forest, which is destroyed as it enters: no Forest to
    // sacrifice, whatever the order of the events.
    for heart_first in [true, false] {
        let mut s = S::new(2);
        heart_of_yavimaya(&mut s, 1, 10, P0, Zone::Hand);
        forest(&mut s, 20, P0);
        let mut step = vec![Event::enter(10, Zone::Hand, P0), Event::destroy(20)];
        if !heart_first {
            step.reverse();
        }
        s.step(step);
        let out = s.run();
        assert_eq!(zone_of(&out, 10), Zone::Graveyard);
        let z = zone_changes(&out);
        assert_eq!(
            z.iter().find(|z| z.object == 20).unwrap().cause,
            Cause::Destroy
        );
        assert_eq!(z.len(), 2);
    }
    // Two of them and one Forest: it's sacrificed for the first only (614.12b).
    let mut s = S::new(2);
    heart_of_yavimaya(&mut s, 1, 10, P0, Zone::Hand);
    heart_of_yavimaya(&mut s, 2, 11, P0, Zone::Hand);
    forest(&mut s, 20, P0);
    s.step(vec![
        Event::enter(10, Zone::Hand, P0),
        Event::enter(11, Zone::Hand, P0),
    ]);
    let out = s.run();
    assert_eq!(
        (zone_of(&out, 10), zone_of(&out, 11)),
        (Zone::Battlefield, Zone::Graveyard)
    );
    // Mox Diamond as the only other land card in hand enters, or is discarded: no land
    // card to discard, so no choice.
    for other in [Event::enter(20, Zone::Hand, P0), Event::discard(20)] {
        let mut s = S::new(2);
        mox_diamond(&mut s, 1, 10, P0);
        s.add(20, P0, Zone::Hand, chars("Forest", &[Land]));
        s.step(vec![Event::resolve_permanent(10, P0), other]);
        s.script(vec![yes()]);
        let out = s.run();
        assert_eq!(out.decisions, vec![]);
        assert_eq!(zone_of(&out, 10), Zone::Graveyard);
    }
}

/// Two cards are discarded at once: Loxodon Smiter (10), "If a spell or ability an opponent
/// controls causes you to discard this card, put it onto the battlefield instead of putting
/// it into your graveyard.", and a land card (20). The Smiter enters as a copy of Mox
/// Diamond (30), so a land card has to be discarded for it. `others`: the land cards that
/// stay in hand.
fn smiter_entering_as_mox_diamond(others: &[ObjectId]) -> S {
    let mut s = S::new(2);
    s.add(10, P0, Zone::Hand, creature_chars("Loxodon Smiter", 4, 4));
    s.add(20, P0, Zone::Hand, chars("Forest", &[Land]));
    for id in others {
        s.add(*id, P0, Zone::Hand, chars("Island", &[Land]));
    }
    s.eff(Effect {
        origin: Origin::Static {
            self_only: true,
            zones: vec![Zone::Hand],
        },
        ..Effect::self_ability(
            1,
            10,
            P0,
            Pattern::ZoneChange {
                object: ObjFilter::this(),
                from: vec![Zone::Hand],
                to: vec![Zone::Graveyard],
                causes: vec![Cause::Discard],
                by: None,
                object_in_from_zone: false,
            },
            Action::ChangeDestination {
                to: Zone::Battlefield,
                counters: Default::default(),
            },
        )
    });
    mox_diamond(&mut s, 2, 30, P0);
    s.obj(30).zone = Zone::Battlefield;
    s.obj(30).controller = Some(P0);
    // "Creatures you control enter as a copy of [30]" (as an Essence of the Wild has it).
    s.bf(31, P0, chars("Copy Effect", &[Enchantment]));
    s.eff(Effect::static_ability(
        3,
        31,
        P0,
        Pattern::enters(ObjFilter::typed(Creature).controlled_by(PlayerRel::You)),
        Action::EnterAsCopy {
            of: ObjFilter::is(30),
            optional: false,
            add_types: vec![],
            tapped: false,
        },
    ));
    s
}

#[test]
fn r614_13a_a_card_discarded_at_the_same_time_cant_be_discarded_as_the_cost() {
    cr!("614.13a", "614.6", "616.1f", "707.2");
    ruling!(
        "Loxodon Smiter",
        "If you discard Loxodon Smiter and put it onto the battlefield, you've still discarded a card."
    );
    // README reading 22: the answer of the Rules NetRep on this case (August 4, 2015).
    // The two discards as events, in either order, and as Mind Rot's instruction.
    let steps = [
        vec![Event::discard(10), Event::discard(20)],
        vec![Event::discard(20), Event::discard(10)],
        vec![Event::Discard {
            player: P0,
            filter: ObjFilter::any(),
            count: 2,
        }],
    ];
    for step in &steps {
        let instruction = step.len() == 1;
        let mind_rot = Answer::Indices(vec![0, 1]);
        for others in [vec![], vec![21], vec![21, 22]] {
            let mut s = smiter_entering_as_mox_diamond(&others);
            s.step(step.clone());
            let mut answers = vec![yes(), pick(0)];
            if instruction && !others.is_empty() {
                answers.insert(0, mind_rot.clone());
            }
            s.script(answers);
            let out = s.run();
            let why = format!("{step:?} {others:?}");
            let choices: Vec<&Decision> = out
                .decisions
                .iter()
                .skip(usize::from(instruction && !others.is_empty()))
                .collect();
            assert_eq!(zone_of(&out, 20), Zone::Graveyard, "{why}");
            let smiter = out.state.obj(10).unwrap();
            if others.is_empty() {
                // Only the land being discarded: it can't be chosen, so no choice.
                assert!(choices.is_empty(), "{why}: {choices:?}");
                assert_eq!(smiter.zone, Zone::Graveyard, "{why}");
                continue;
            }
            assert_eq!(choices[0].kind, DecisionKind::Optional, "{why}");
            assert_eq!(smiter.zone, Zone::Battlefield, "{why}");
            assert_eq!(smiter.chars.name, "Mox Diamond", "{why}");
            assert_eq!(zone_of(&out, 21), Zone::Graveyard, "{why}");
            if others.len() == 2 {
                let both = vec![OptionValue::Object(21), OptionValue::Object(22)];
                assert_eq!(choices[1].options, both, "{why}");
                assert_eq!(zone_of(&out, 22), Zone::Hand, "{why}");
            }
            // The cost first, then what was discarded with the Smiter as it enters.
            let discards: Vec<Vec<ObjectId>> = out
                .groups
                .iter()
                .map(|g| {
                    g.iter()
                        .filter_map(|e| match e {
                            Event::ZoneChange(z) => Some(z.object),
                            _ => None,
                        })
                        .collect()
                })
                .collect();
            assert_eq!(discards[0], vec![21], "{why}");
            assert_eq!(discards.len(), 2, "{why}");
        }
    }
}

#[test]
fn r614_13a_choices_that_move_nothing_are_unrestricted() {
    cr!("614.13a", "614.12a", "701.20b", "707.2");
    ruling!(
        "Port Town",
        "If a Plains or Island is entering the battlefield from your hand at the same time as Port Town, you may reveal the other land to have Port Town enter untapped."
    );
    // Revealing: a card entering from the hand, or being discarded, at the same time.
    for other in [Event::enter(20, Zone::Hand, P0), Event::discard(20)] {
        let mut s = S::new(2);
        land_with_cost(
            &mut s,
            1,
            10,
            Zone::Hand,
            Template::Reveal {
                player: PlayerExpr::You,
                filter: ObjFilter::any().subtype("Island"),
                behold: false,
            },
        );
        s.add(20, P0, Zone::Hand, chars("Island", &[Land]));
        s.obj(20).chars.subtypes.push("Island".into());
        s.step(vec![Event::enter(10, Zone::Hand, P0), other]);
        s.script(vec![yes()]);
        let out = s.run();
        assert_eq!(out.decisions.len(), 1);
        assert!(!out.state.obj(10).unwrap().tapped);
    }
    // Copying: a creature that dies as the copy enters is still there to be copied.
    let mut s = S::new(2);
    s.creature(20, P0, "Bear", 2, 2);
    s.add(10, P0, Zone::Stack, creature_chars("Clone", 0, 0));
    s.eff(Effect::self_ability(
        1,
        10,
        P0,
        Pattern::enters(ObjFilter::this()),
        Action::EnterAsCopy {
            of: ObjFilter::typed(Creature),
            optional: true,
            add_types: vec![],
            tapped: false,
        },
    ));
    s.step(vec![Event::destroy(20), Event::resolve_permanent(10, P0)]);
    s.script(vec![pick_object(20)]);
    let out = s.run();
    assert_eq!(out.state.obj(10).unwrap().chars.name, "Bear");
}

#[test]
fn r614_13a_is_about_effects_that_modify_how_a_permanent_enters() {
    cr!("614.13a", "101.4");
    // "Each player sacrifices a creature" as another creature of theirs is destroyed isn't
    // such an effect: the player can choose either.
    let mut s = S::new(2);
    s.creature(11, P0, "Bear", 2, 2);
    s.creature(12, P0, "Bear", 2, 2);
    s.step(vec![
        Event::destroy(11),
        Event::Sacrifice {
            player: P0,
            filter: ObjFilter::typed(Creature),
            count: Some(1),
        },
    ]);
    let out = s.run();
    assert_eq!(offered(&out), vec![11, 12]);
}

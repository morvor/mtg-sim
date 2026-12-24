//! CR 615: prevention effects, with every example of the rule.

use crate::common::*;

/// Fog: "Prevent all combat damage that would be dealt this turn."
fn fog(eff: EffectId) -> Effect {
    Effect::resolved(
        eff,
        None,
        P0,
        Pattern::Damage {
            source: ObjFilter::any(),
            recipient: RecipientFilter::any(),
            combat: Some(true),
        },
        Action::Prevent {
            amount: PreventAmount::All,
            then: vec![],
        },
    )
}

#[test]
fn r615_1_prevented_damage_isnt_dealt() {
    cr!("615.1", "615.1a", "615.6", "615.3");
    let mut s = S::new(2);
    s.creature(10, P1, "Attacker", 3, 3);
    s.creature(11, P0, "Blocker", 2, 2);
    s.eff(fog(1));
    s.step(vec![
        Event::combat_damage(10, Target::Object(11), 3),
        Event::combat_damage(11, Target::Object(10), 2),
    ]);
    // Noncombat damage isn't prevented; the effect lasts (not used up).
    s.step(vec![Event::damage(10, Target::Player(P0), 3)]);
    s.step(vec![Event::combat_damage(10, Target::Player(P0), 3)]);
    let out = s.run();
    assert_eq!(damage_dealt(&out), vec![(10, Target::Player(P0), 3)]);
    assert_eq!(out.state.obj(11).unwrap().damage, 0);
    assert_eq!(life(&out, P0), 17);
}

#[test]
fn r615_4_effect_must_exist_before_the_damage() {
    cr!("615.4");
    cr_example!("615.4", "too late to prevent the damage");
    let mut s = S::new(2);
    s.creature(10, P1, "Shocker", 1, 1);
    s.step(vec![Event::damage(10, Target::Player(P0), 2)]);
    let out = s.run();
    assert_eq!(life(&out, P0), 18);
    let mut s = S::new(2);
    s.creature(10, P1, "Shocker", 1, 1);
    s.eff(prevent_next(1, P0, Target::Player(P0), 2));
    s.step(vec![Event::damage(10, Target::Player(P0), 2)]);
    assert_eq!(life(&s.run(), P0), 20);
}

#[test]
fn r615_5_additional_effect_happens_right_after() {
    cr!("615.5");
    // "Prevent the next 3 damage ... For each 1 damage prevented this way, put a +1/+1
    // counter on [creature 11]."
    let mut s = S::new(2);
    s.creature(10, P1, "Shocker", 1, 1);
    s.creature(11, P0, "Counted", 1, 1);
    let mut e = prevent_next(1, P0, Target::Player(P0), 3);
    e.action = Action::Prevent {
        amount: PreventAmount::Shield,
        then: vec![Template::PutCounters {
            on: RecipientExpr::Object(ObjExpr::Is(11)),
            counter: "+1/+1".into(),
            amount: AmountExpr::EventAmount,
        }],
    };
    s.eff(e);
    s.step(vec![Event::damage(10, Target::Player(P0), 5)]);
    let out = s.run();
    // 2 damage is dealt (with its result, the life loss: life 18), then the counters are
    // put.
    assert_eq!(out.groups.len(), 2);
    assert!(matches!(
        out.groups[0][..],
        [
            Event::Damage { amount: 2, .. },
            Event::LoseLife { amount: 2, .. }
        ]
    ));
    assert!(matches!(
        out.groups[1][..],
        [Event::PutCounters { amount: 3, .. }]
    ));
    assert_eq!(life(&out, P0), 18);
}

#[test]
fn r615_5_life_gained_for_the_damage_prevented_is_in_the_damage_event() {
    // "Prevent the next 3 damage ... You gain life equal to the damage prevented this
    // way." 120.4d's Worship example has such a gain in the damage event: "[5 damage is
    // dealt to the defending player, the defending player gains 5 life]" (README reading
    // 23; until replace-ref-update the reference put it in a group of its own after it).
    cr!("615.5", "120.4d");
    let mut s = S::new(2);
    s.creature(10, P1, "Shocker", 1, 1);
    let mut e = prevent_next(1, P0, Target::Player(P0), 3);
    e.action = Action::Prevent {
        amount: PreventAmount::Shield,
        then: vec![Template::GainLife {
            player: PlayerExpr::You,
            amount: AmountExpr::EventAmount,
        }],
    };
    s.eff(e);
    s.step(vec![Event::damage(10, Target::Player(P0), 5)]);
    let out = s.run();
    assert_eq!(out.groups.len(), 1);
    assert!(matches!(
        out.groups[0][..],
        [
            Event::Damage { amount: 2, .. },
            Event::LoseLife { amount: 2, .. },
            Event::GainLife { amount: 3, .. }
        ]
    ));
    assert_eq!(life(&out, P0), 21);
}

#[test]
fn r615_7_prevention_shield_counts_damage() {
    cr!("615.7");
    let mut s = S::new(2);
    s.creature(10, P1, "A", 2, 2);
    s.creature(11, P1, "B", 3, 3);
    s.creature(12, P0, "Defender", 5, 5);
    s.eff(prevent_next(1, P0, Target::Object(12), 4));
    // Two sources at once: the controller chooses which damage the shield prevents.
    // A's 2 is processed first: the shield must prevent at least 1 of it (B's 3 can
    // absorb only 3 of the 4); P0 chooses 1.
    s.step(vec![
        Event::combat_damage(10, Target::Object(12), 2),
        Event::combat_damage(11, Target::Object(12), 3),
    ]);
    s.script(vec![Answer::Value(OptionValue::Amount(1))]);
    s.step(vec![Event::damage(10, Target::Object(12), 2)]);
    let out = s.run();
    assert_eq!(out.decisions.len(), 1);
    assert_eq!(out.decisions[0].kind, DecisionKind::ShieldAmount);
    assert_eq!(
        out.decisions[0].options,
        vec![OptionValue::Amount(2), OptionValue::Amount(1)]
    );
    assert_eq!(out.decisions[0].chooser, P0);
    // 1 from A, 3 from B prevented; the shield is used up, so the later 2 is dealt.
    assert_eq!(
        damage_dealt(&out),
        vec![(10, Target::Object(12), 1), (10, Target::Object(12), 2)]
    );
    assert_eq!(out.effects[0].shield, Some(0));
}

#[test]
fn r615_8_next_instance_from_a_source() {
    cr!("615.8");
    // "The next time [source 10] would deal damage this turn, prevent that damage."
    let mut s = S::new(2);
    s.creature(10, P1, "Pyromancer", 1, 1);
    s.creature(11, P0, "A", 2, 2);
    s.creature(12, P0, "B", 2, 2);
    s.eff(
        Effect::resolved(
            1,
            None,
            P0,
            Pattern::damage(ObjFilter::is(10), RecipientFilter::any()),
            Action::Prevent {
                amount: PreventAmount::All,
                then: vec![],
            },
        )
        .once(),
    );
    // Damage it deals to two creatures at once is one instance (README).
    s.step(vec![
        Event::damage(10, Target::Object(11), 5),
        Event::damage(10, Target::Object(12), 5),
    ]);
    s.step(vec![Event::damage(10, Target::Player(P0), 1)]);
    let out = s.run();
    assert_eq!(damage_dealt(&out), vec![(10, Target::Player(P0), 1)]);
    assert_eq!(out.effects[0].uses, Some(0));
}

#[test]
fn r615_9_shield_rechecks_the_source() {
    cr!("615.9", "609.7b");
    // Circle of Protection: Red's effect, the chosen source being creature 10.
    let mut s = S::new(2);
    s.creature(10, P1, "Formerly Red", 2, 2);
    s.eff(
        Effect::resolved(
            1,
            None,
            P0,
            Pattern::damage(
                ObjFilter::is(10).color(Color::Red),
                RecipientFilter::player(PlayerRel::You),
            ),
            Action::Prevent {
                amount: PreventAmount::All,
                then: vec![],
            },
        )
        .once(),
    );
    s.step(vec![Event::damage(10, Target::Player(P0), 2)]);
    let out = s.run();
    // No longer red: not prevented, and the shield isn't used up.
    assert_eq!(life(&out, P0), 18);
    assert_eq!(out.effects[0].uses, Some(1));
}

#[test]
fn r615_10_static_prevent_n_per_event() {
    cr!("615.10");
    cr_example!("615.10", "Daunting Defender says");
    let mut s = S::new(2);
    s.bf(
        10,
        P0,
        Chars {
            subtypes: vec!["Cleric".into()],
            ..creature_chars("Daunting Defender", 3, 3)
        },
    );
    s.bf(
        11,
        P0,
        Chars {
            subtypes: vec!["Cleric".into()],
            ..creature_chars("Cleric", 1, 3)
        },
    );
    s.creature(12, P0, "Bear", 2, 2);
    s.creature(13, P1, "Opposing Cleric?", 2, 2);
    s.add(50, P1, Zone::Stack, chars("Pyroclasm", &[Sorcery]));
    s.eff(Effect::static_ability(
        1,
        10,
        P0,
        Pattern::damage(
            ObjFilter::any(),
            RecipientFilter::object(
                ObjFilter::typed(Creature)
                    .subtype("Cleric")
                    .controlled_by(PlayerRel::You),
            ),
        ),
        Action::Prevent {
            amount: PreventAmount::Up(1),
            then: vec![],
        },
    ));
    s.step(
        [10, 11, 12, 13]
            .iter()
            .map(|c| Event::damage(50, Target::Object(*c), 2))
            .collect(),
    );
    let out = s.run();
    let dmg: Vec<(ObjectId, u32)> = [10, 11, 12, 13]
        .iter()
        .map(|c| (*c, out.state.obj(*c).unwrap().damage))
        .collect();
    assert_eq!(dmg, vec![(10, 1), (11, 1), (12, 2), (13, 2)]);
}

/// "Prevent the next 1 damage that would be dealt to target creature and each other
/// creature that shares a color with it this turn": one shield per creature, made as it
/// resolves.
fn wojek(state: &GameState, first: EffectId, target: ObjectId) -> Vec<Effect> {
    let colors = state.obj(target).unwrap().chars.colors.clone();
    state
        .objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield && o.chars.has_type(Creature))
        .filter(|o| o.id == target || o.chars.colors.iter().any(|c| colors.contains(c)))
        .enumerate()
        .map(|(i, o)| prevent_next(first + i as u32, P0, Target::Object(o.id), 1))
        .collect()
}

#[test]
fn r615_11_shields_for_each_creature_when_it_resolves() {
    cr!("615.11");
    cr_example!("615.11", "Wojek Apothecary has");
    let mut s = S::new(2);
    let white = |n: &str| Chars {
        colors: vec![Color::White],
        ..creature_chars(n, 1, 3)
    };
    s.bf(10, P0, white("Target"));
    s.bf(11, P0, white("Shares"));
    s.bf(
        12,
        P0,
        Chars {
            colors: vec![Color::Green],
            ..creature_chars("Doesn't", 1, 3)
        },
    );
    for e in wojek(&s.input.state.clone(), 1, 10) {
        s.eff(e);
    }
    // Changing colors afterwards doesn't add or remove shields; a creature arriving
    // later has none.
    s.obj(12).chars.colors = vec![Color::White];
    s.obj(11).chars.colors = vec![Color::Black];
    s.bf(13, P0, white("Later"));
    s.add(50, P1, Zone::Stack, chars("Pyroclasm", &[Sorcery]));
    s.step(
        [10, 11, 12, 13]
            .iter()
            .map(|c| Event::damage(50, Target::Object(*c), 2))
            .collect(),
    );
    let out = s.run();
    let dmg: Vec<u32> = [10, 11, 12, 13]
        .iter()
        .map(|c| out.state.obj(*c).unwrap().damage)
        .collect();
    assert_eq!(dmg, vec![1, 1, 2, 2]);
}

#[test]
fn r615_12_damage_that_cant_be_prevented() {
    cr!("615.12", "615.12a", "615.5");
    let mut s = S::new(2);
    s.creature(10, P1, "Source", 1, 1);
    let mut e = prevent_next(1, P0, Target::Player(P0), 3);
    // "... When damage is prevented this way, you gain 1 life" style additional effect.
    e.action = Action::Prevent {
        amount: PreventAmount::Shield,
        then: vec![Template::GainLife {
            player: PlayerExpr::You,
            amount: AmountExpr::Fixed(1),
        }],
    };
    s.eff(e);
    s.step(vec![Event::Damage {
        source: 10,
        recipient: Target::Player(P0),
        amount: 4,
        combat: false,
        preventable: false,
        produced_by: None,
    }]);
    let out = s.run();
    // Applied once, prevented nothing, shield not reduced; the additional effect happened.
    assert_eq!(out.applications.len(), 1);
    assert_eq!(out.effects[0].shield, Some(3));
    assert_eq!(life(&out, P0), 20 - 4 + 1);
    assert!(out.prevented.is_empty());
}

#[test]
fn r615_12_a_next_time_shield_isnt_used_up_by_damage_it_cant_prevent() {
    cr!("615.12", "609.7b", "615.8");
    // Circle of Protection: Red's shield, the chosen source being creature 10: its
    // unpreventable damage is dealt and doesn't use the shield up ("If for any reason
    // the shield prevents no damage ..., the shield isn't used up"); its next
    // preventable damage is prevented, and the one after that is dealt.
    let mut s = S::new(2);
    s.bf(
        10,
        P1,
        Chars {
            colors: vec![Color::Red],
            ..creature_chars("Red Source", 3, 3)
        },
    );
    s.eff(
        Effect::resolved(
            1,
            None,
            P0,
            Pattern::damage(
                ObjFilter::is(10).color(Color::Red),
                RecipientFilter::player(PlayerRel::You),
            ),
            Action::Prevent {
                amount: PreventAmount::All,
                then: vec![],
            },
        )
        .once(),
    );
    s.step(vec![Event::Damage {
        source: 10,
        recipient: Target::Player(P0),
        amount: 2,
        combat: false,
        preventable: false,
        produced_by: None,
    }]);
    s.step(vec![Event::damage(10, Target::Player(P0), 3)]);
    s.step(vec![Event::damage(10, Target::Player(P0), 3)]);
    let out = s.run();
    let results: Vec<&str> = out.applications.iter().map(|a| a.result.as_str()).collect();
    assert_eq!(results, vec!["no effect", "prevented"]);
    assert_eq!(life(&out, P0), 20 - 2 - 3);
    assert_eq!(out.effects[0].uses, Some(0));
}

#[test]
fn r615_13_prevented_damage_is_reported_once_per_effect_per_step() {
    cr!("615.13", "615.12");
    let mut s = S::new(2);
    s.creature(10, P1, "A", 3, 3);
    s.creature(11, P1, "B", 3, 3);
    s.creature(12, P0, "Blocker", 3, 3);
    s.eff(fog(1));
    // (Damage that can't be prevented, dealt at the same time, isn't part of it.)
    s.step(vec![
        Event::combat_damage(10, Target::Player(P0), 3),
        Event::combat_damage(11, Target::Player(P0), 3),
        Event::Damage {
            source: 11,
            recipient: Target::Object(12),
            amount: 2,
            combat: true,
            preventable: false,
            produced_by: None,
        },
    ]);
    let out = s.run();
    assert_eq!(
        out.prevented,
        vec![Prevented {
            effect: 1,
            amount: 6,
            recipients: vec![Target::Player(P0)]
        }]
    );
}

#[test]
fn r615_5_a_prevention_effects_additional_effect_happens_once_for_damage_from_several_sources() {
    cr!("615.5", "615.12");
    ruling!(
        "Undergrowth Champion",
        "If Undergrowth Champion is dealt damage from multiple sources at the same time (for example, if it's blocked by multiple creatures), its prevention effect will apply once to all that damage. You'll remove only one +1/+1 counter."
    );
    ruling!(
        "Undergrowth Champion",
        "If damage that can't be prevented is dealt to Undergrowth Champion while it has a +1/+1 counter on it, you'll still remove a +1/+1 counter on it."
    );
    ruling!(
        "Oathsworn Knight",
        "If multiple sources would deal damage to Oathsworn Knight simultaneously (for example, multiple creatures blocking it), its last ability applies once. All of that damage is prevented, and only one counter is removed."
    );
    ruling!(
        "Phantom Tiger",
        "If this creature would be dealt damage from multiple sources at the same time (say, because it's blocked by multiple creatures), all of the damage is prevented and only one +1/+1 counter is removed."
    );
    ruling!(
        "Phantom Tiger",
        "If damage that would be dealt to this creature can't be prevented, the damage is dealt and a +1/+1 counter is removed from this creature."
    );
    // Phantom Tiger: "If damage would be dealt to this creature, prevent that damage.
    // Remove a +1/+1 counter from this creature." Undergrowth Champion: "If damage would be
    // dealt to this creature while it has a +1/+1 counter on it, prevent that damage and
    // remove a +1/+1 counter from this creature." (Oathsworn Knight's the same, "from
    // it".) The second wording only while it has a counter.
    for (name, while_countered) in [
        ("Phantom Tiger", false),
        ("Undergrowth Champion", true),
        ("Oathsworn Knight", true),
    ] {
        let setup = |s: &mut S| {
            s.creature(10, P0, name, 1, 0);
            s.obj(10).counters.insert("+1/+1".into(), 2);
            let this = if while_countered {
                ObjFilter {
                    has_counter: Some("+1/+1".into()),
                    ..ObjFilter::this()
                }
            } else {
                ObjFilter::this()
            };
            s.eff(Effect::self_ability(
                1,
                10,
                P0,
                Pattern::damage(ObjFilter::any(), RecipientFilter::object(this)),
                Action::Prevent {
                    amount: PreventAmount::All,
                    then: vec![Template::RemoveCounters {
                        on: RecipientExpr::Object(ObjExpr::Source),
                        counter: "+1/+1".into(),
                        amount: AmountExpr::Fixed(1),
                    }],
                },
            ));
            s.creature(20, P1, "Blocker A", 2, 2);
            s.creature(21, P1, "Blocker B", 3, 3);
        };
        // Two blockers' damage at once: all prevented, one counter removed.
        let mut s = S::new(2);
        setup(&mut s);
        s.step(vec![
            Event::combat_damage(20, Target::Object(10), 2),
            Event::combat_damage(21, Target::Object(10), 3),
        ]);
        let out = s.run();
        assert!(damage_dealt(&out).is_empty(), "{name}");
        assert_eq!(out.state.obj(10).unwrap().counters["+1/+1"], 1, "{name}");
        // One at a time: a counter each time.
        let mut s = S::new(2);
        setup(&mut s);
        s.step(vec![Event::combat_damage(20, Target::Object(10), 2)]);
        s.step(vec![Event::combat_damage(21, Target::Object(10), 3)]);
        let out = s.run();
        assert_eq!(out.state.obj(10).unwrap().counters["+1/+1"], 0, "{name}");
        // Unpreventable damage: dealt, and a counter is still removed.
        let mut s = S::new(2);
        setup(&mut s);
        s.step(vec![Event::Damage {
            source: 20,
            recipient: Target::Object(10),
            amount: 2,
            combat: false,
            preventable: false,
            produced_by: None,
        }]);
        let out = s.run();
        assert_eq!(
            damage_dealt(&out),
            vec![(20, Target::Object(10), 2)],
            "{name}"
        );
        assert_eq!(out.state.obj(10).unwrap().counters["+1/+1"], 1, "{name}");
    }
}

#[test]
fn r615_5_a_source_wording_prevention_puts_a_counter_for_each_source() {
    cr!("615.5");
    ruling!(
        "Nine Lives",
        "If more than one source deals damage to you at once, prevent the damage from each of them and put that many incarnation counters on Nine Lives"
    );
    ruling!(
        "Nine Lives",
        "If damage that a source would deal to you can't be prevented, you still put an incarnation counter on Nine Lives."
    );
    ruling!(
        "Ironscale Hydra",
        "You put only one +1/+1 counter on Ironscale Hydra per creature whose combat damage is prevented, no matter how much damage would have been dealt."
    );
    // Nine Lives: "If a source would deal damage to you, prevent that damage and put an
    // incarnation counter on this enchantment."
    let mut s = S::new(2);
    s.bf(10, P0, chars("Nine Lives", &[Enchantment]));
    s.eff(Effect::static_ability(
        1,
        10,
        P0,
        Pattern::damage(ObjFilter::any(), RecipientFilter::player(PlayerRel::You)),
        Action::PreventEach {
            amount: PreventAmount::All,
            then: vec![Template::PutCounters {
                on: RecipientExpr::Object(ObjExpr::Source),
                counter: "incarnation".into(),
                amount: AmountExpr::Fixed(1),
            }],
        },
    ));
    s.creature(20, P1, "Attacker A", 2, 2);
    s.creature(21, P1, "Attacker B", 5, 5);
    s.step(vec![
        Event::combat_damage(20, Target::Player(P0), 2),
        Event::combat_damage(21, Target::Player(P0), 5),
    ]);
    s.step(vec![Event::Damage {
        source: 20,
        recipient: Target::Player(P0),
        amount: 1,
        combat: false,
        preventable: false,
        produced_by: None,
    }]);
    let out = s.run();
    assert_eq!(life(&out, P0), 19);
    assert_eq!(out.state.obj(10).unwrap().counters["incarnation"], 3);

    // Ironscale Hydra: "If a creature would deal combat damage to this creature, prevent
    // that damage and put a +1/+1 counter on this creature." Blocked by two creatures: a
    // counter for each.
    let mut s = S::new(2);
    s.creature(10, P0, "Ironscale Hydra", 5, 5);
    s.eff(Effect::self_ability(
        1,
        10,
        P0,
        Pattern::Damage {
            source: ObjFilter::typed(Creature),
            recipient: RecipientFilter::object(ObjFilter::this()),
            combat: Some(true),
        },
        Action::PreventEach {
            amount: PreventAmount::All,
            then: vec![Template::PutCounters {
                on: RecipientExpr::Object(ObjExpr::Source),
                counter: "+1/+1".into(),
                amount: AmountExpr::Fixed(1),
            }],
        },
    ));
    s.creature(20, P1, "Blocker A", 2, 2);
    s.creature(21, P1, "Blocker B", 6, 6);
    s.step(vec![
        Event::combat_damage(20, Target::Object(10), 2),
        Event::combat_damage(21, Target::Object(10), 6),
    ]);
    let out = s.run();
    assert!(damage_dealt(&out).is_empty());
    assert_eq!(out.state.obj(10).unwrap().counters["+1/+1"], 2);
}

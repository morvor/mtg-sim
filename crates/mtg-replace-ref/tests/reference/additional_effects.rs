//! How often a prevention effect's additional effect (CR 615.5) happens for damage dealt at
//! the same time (README reading 26).

use crate::cards_damage::life_doubler;
use crate::common::*;
use crate::life_floor::awe_strike;

/// The life each life-gaining event has P0 gain.
fn gains(out: &Outcome) -> Vec<u32> {
    out.events()
        .into_iter()
        .filter_map(|e| match e {
            Event::GainLife {
                player: P0, amount, ..
            } => Some(*amount),
            _ => None,
        })
        .collect()
}

/// How many tokens each instruction creates.
fn created(out: &Outcome) -> Vec<u32> {
    out.events()
        .into_iter()
        .filter_map(|e| match e {
            Event::CreateTokens { count, .. } => Some(*count),
            _ => None,
        })
        .collect()
}

fn unpreventable(source: ObjectId, recipient: Target, amount: u32) -> Event {
    Event::Damage {
        source,
        recipient,
        amount,
        combat: false,
        preventable: false,
        produced_by: None,
    }
}

/// "You gain life equal to the damage prevented this way."
fn gain_that_much() -> Vec<Template> {
    vec![Template::GainLife {
        player: PlayerExpr::You,
        amount: AmountExpr::EventAmount,
    }]
}

/// "... to you and/or permanents you control".
fn you_and_yours() -> RecipientFilter {
    RecipientFilter::either(
        PlayerRel::You,
        ObjFilter::any().controlled_by(PlayerRel::You),
    )
}

#[test]
fn awe_strike_gains_life_once_for_all_the_creature_would_deal() {
    cr!("615.5", "615.8", "510.2", "615.13");
    ruling!(
        "Ajani's Pridemate",
        "If you gain an amount of life \"for each\" of something or \"equal to the number\" of something, that life is gained as one event"
    );
    // The creature would deal 2 to its blocker and 4 to P0 at the same time: one instance of
    // damage from it, all prevented, and one gain of 6. Its next damage is dealt. Boon
    // Reflection's effect applies to the one gain.
    for doubled in [false, true] {
        for player_first in [false, true] {
            let mut s = S::new(2);
            s.creature(10, P1, "Trampler", 6, 6);
            s.creature(11, P0, "Blocker", 2, 2);
            awe_strike(&mut s, 1, 10, P0);
            if doubled {
                life_doubler(&mut s, 2, 20, P0, "Boon Reflection");
            }
            let mut step = vec![
                Event::combat_damage(10, Target::Object(11), 2),
                Event::combat_damage(10, Target::Player(P0), 4),
            ];
            if player_first {
                step.reverse();
            }
            s.step(step);
            s.step(vec![Event::damage(10, Target::Player(P0), 1)]);
            let out = s.run();
            let n = if doubled { 12 } else { 6 };
            assert_eq!(gains(&out), vec![n]);
            assert_eq!(out.groups[0].len(), 1);
            assert_eq!(life(&out, P0), 20 + i64::from(n) - 1);
            assert_eq!(out.effects[0].uses, Some(0));
        }
    }
}

#[test]
fn awe_strike_gains_life_once_for_damage_to_each_player() {
    cr!("615.5", "615.8");
    // Heartless Hidetsugu: "deals damage to each player equal to half that player's life
    // total, rounded down."
    let mut s = S::new(2);
    s.player(P0).life = 15;
    s.creature(10, P1, "Heartless Hidetsugu", 4, 3);
    awe_strike(&mut s, 1, 10, P0);
    s.step(vec![
        Event::damage(10, Target::Player(P0), 7),
        Event::damage(10, Target::Player(P1), 10),
    ]);
    let out = s.run();
    assert_eq!(gains(&out), vec![17]);
    assert_eq!((life(&out, P0), life(&out, P1)), (32, 20));
}

#[test]
fn awe_strike_counts_only_the_damage_it_prevented() {
    cr!("615.5", "615.12", "609.7b");
    // Some of the creature's simultaneous damage can't be prevented: it's dealt, and the life
    // gained is for the rest.
    let mut s = S::new(2);
    s.creature(10, P1, "Source", 6, 6);
    awe_strike(&mut s, 1, 10, P0);
    s.step(vec![
        unpreventable(10, Target::Player(P1), 3),
        Event::damage(10, Target::Player(P0), 4),
    ]);
    let out = s.run();
    assert_eq!(gains(&out), vec![4]);
    assert_eq!(life(&out, P1), 17);
}

#[test]
fn tokens_for_a_next_time_effect_are_created_at_once() {
    cr!("615.5", "615.8");
    // Ria Ivor, Bane of Bladehold: "the next time target creature would deal combat damage to
    // one or more players this combat, prevent that damage. If damage is prevented this way,
    // create that many ... tokens". One instruction, after the damage.
    let mut s = S::new(3);
    s.creature(10, P1, "Attacker", 5, 5);
    s.eff(
        Effect::resolved(
            1,
            None,
            P0,
            Pattern::Damage {
                source: ObjFilter::is(10),
                recipient: RecipientFilter::player(PlayerRel::Any),
                combat: Some(true),
            },
            Action::Prevent {
                amount: PreventAmount::All,
                then: vec![Template::CreateTokens {
                    controller: PlayerExpr::You,
                    count: AmountExpr::EventAmount,
                    token: Default::default(),
                }],
            },
        )
        .once(),
    );
    s.step(vec![
        Event::combat_damage(10, Target::Player(P0), 2),
        Event::combat_damage(10, Target::Player(P2), 3),
    ]);
    let out = s.run();
    assert_eq!(created(&out), vec![5]);
}

#[test]
fn a_this_turn_effect_happens_once_each_time_it_prevents_damage() {
    cr!("615.5", "615.13", "510.2");
    ruling!(
        "Chant of Vitu-Ghazi",
        "you gain life each time that shield prevents 1 or more damage."
    );
    // Chant of Vitu-Ghazi: "Prevent all damage that would be dealt by creatures this turn. You
    // gain life equal to the damage prevented this way." Two creatures' damage to three
    // recipients at once, then one's.
    let mut s = S::new(2);
    for (id, p) in [(10, P1), (11, P1), (12, P0)] {
        s.creature(id, p, "Creature", 3, 3);
    }
    s.eff(Effect::resolved(
        1,
        None,
        P0,
        Pattern::damage(ObjFilter::typed(Creature), RecipientFilter::any()),
        Action::Prevent {
            amount: PreventAmount::All,
            then: gain_that_much(),
        },
    ));
    s.step(vec![
        Event::combat_damage(10, Target::Player(P0), 3),
        Event::combat_damage(11, Target::Object(12), 2),
        Event::combat_damage(12, Target::Object(11), 1),
    ]);
    s.step(vec![Event::damage(10, Target::Player(P1), 4)]);
    assert_eq!(gains(&s.run()), vec![6, 4]);
}

#[test]
fn a_shield_over_several_recipients_deals_its_damage_once() {
    cr!("615.5", "615.7");
    ruling!(
        "Refraction Trap",
        "Immediately afterward, as part of that same prevention effect, Refraction Trap deals its damage."
    );
    ruling!(
        "Refraction Trap",
        "you might choose to prevent the next 2 damage it would deal to you and the next 1 damage it would deal to a creature you control."
    );
    ruling!(
        "Divine Deflection",
        "Divine Deflection can prevent damage from multiple sources dealing damage simultaneously (such as during combat)."
    );
    // "Prevent the next 3 damage that [a source / sources] would deal to you and/or
    // permanents you control this turn. If damage is prevented this way, ~ deals that much
    // damage to any target" (here P1): 2 of the damage to P0 and 1 of that to P0's creature,
    // from one source or from two, are 3 damage at once.
    for second in [10, 11] {
        let mut s = S::new(2);
        s.creature(10, P1, "Source", 1, 1);
        s.creature(11, P1, "Other source", 1, 1);
        s.creature(12, P0, "Yours", 1, 5);
        s.add(30, P0, Zone::Graveyard, chars("The spell", &[Instant]));
        s.eff(
            Effect::resolved(
                1,
                Some(30),
                P0,
                Pattern::damage(ObjFilter::any(), you_and_yours()),
                Action::Prevent {
                    amount: PreventAmount::Shield,
                    then: vec![Template::Damage {
                        source: ObjExpr::Source,
                        to: RecipientExpr::Player(PlayerExpr::Is(P1)),
                        amount: AmountExpr::EventAmount,
                    }],
                },
            )
            .with_shield(3),
        );
        s.step(vec![
            Event::damage(10, Target::Player(P0), 2),
            Event::damage(second, Target::Object(12), 4),
        ]);
        let out = s.run();
        assert_eq!(out.prevented.iter().map(|p| p.amount).sum::<u32>(), 3);
        let by_spell: Vec<_> = damage_dealt(&out)
            .into_iter()
            .filter(|d| d.0 == 30)
            .collect();
        assert_eq!(by_spell, vec![(30, Target::Player(P1), 3)]);
    }
}

/// Static, or `resolved`: "If damage would be dealt to [creatures you control],
/// prevent that damage. Put a +1/+1 counter on that creature for each 1 damage prevented this
/// way."
fn counters_on_that_creature(s: &mut S, resolved: bool) {
    let mut e = Effect::static_ability(
        1,
        20,
        P0,
        Pattern::damage(ObjFilter::any(), RecipientFilter::object(you_creature())),
        Action::Prevent {
            amount: PreventAmount::All,
            then: vec![Template::PutCounters {
                on: RecipientExpr::EventRecipient,
                counter: "+1/+1".into(),
                amount: AmountExpr::EventAmount,
            }],
        },
    );
    if resolved {
        e.origin = Origin::Resolved;
    }
    s.eff(e);
}

#[test]
fn an_additional_effect_on_that_creature_happens_for_each_creature() {
    cr!("615.5");
    // Vigor's (static): each creature gets the counters for its own damage, from both
    // sources. The same from a resolved spell or ability.
    for resolved in [false, true] {
        let mut s = S::new(2);
        s.creature(20, P0, "Vigor", 6, 6);
        for id in [11, 12] {
            s.creature(id, P0, "Yours", 2, 2);
        }
        for id in [30, 31] {
            s.creature(id, P1, "Source", 2, 2);
        }
        counters_on_that_creature(&mut s, resolved);
        s.step(vec![
            Event::damage(30, Target::Object(11), 1),
            Event::damage(30, Target::Object(12), 4),
            Event::damage(31, Target::Object(11), 2),
        ]);
        let out = s.run();
        assert_eq!(out.state.obj(11).unwrap().counters["+1/+1"], 3);
        assert_eq!(out.state.obj(12).unwrap().counters["+1/+1"], 4);
        let puts = out
            .events()
            .into_iter()
            .filter(|e| matches!(e, Event::PutCounters { .. }))
            .count();
        assert_eq!(puts, 2, "{resolved}");
    }
}

#[test]
fn an_additional_effect_on_the_source_happens_for_each_source() {
    cr!("615.5");
    // Comeuppance: "Prevent all damage that would be dealt to you ... this turn by sources
    // you don't control. If damage from a creature source is prevented this way, Comeuppance
    // deals that much damage to that creature."
    let mut s = S::new(2);
    for id in [10, 11] {
        s.creature(id, P1, "Attacker", 5, 5);
    }
    s.add(30, P0, Zone::Graveyard, chars("Comeuppance", &[Instant]));
    s.eff(Effect::resolved(
        1,
        Some(30),
        P0,
        Pattern::damage(
            ObjFilter::typed(Creature).controlled_by(PlayerRel::Opponent),
            RecipientFilter::player(PlayerRel::You),
        ),
        Action::Prevent {
            amount: PreventAmount::All,
            then: vec![Template::Damage {
                source: ObjExpr::Source,
                to: RecipientExpr::Object(ObjExpr::EventObject),
                amount: AmountExpr::EventAmount,
            }],
        },
    ));
    s.step(vec![
        Event::combat_damage(10, Target::Player(P0), 2),
        Event::combat_damage(11, Target::Player(P0), 3),
    ]);
    assert_eq!(
        damage_dealt(&s.run()),
        vec![(30, Target::Object(10), 2), (30, Target::Object(11), 3)]
    );
}

#[test]
fn a_static_abilitys_happens_once_per_source_if_the_damage_cant_be_prevented() {
    cr!("615.5", "615.12", "615.12a");
    ruling!(
        "Leyline of Punishment",
        "If they have additional effects that don't depend on the amount of damage prevented, those additional effects will still work. Such effects are applied only once per source of damage."
    );
    ruling!(
        "Unstable Footing",
        "Such effects are applied only once per source of damage."
    );
    // Phantom Tiger: "If damage would be dealt to this creature, prevent that damage. Remove
    // a +1/+1 counter from this creature." Damage at once from `prevented` sources whose
    // damage can be prevented and `dealt` whose can't: one counter for all of the former
    // (Phantom Tiger's ruling), and one for each of the latter.
    ruling!(
        "Phantom Tiger",
        "all of the damage is prevented and only one +1/+1 counter is removed."
    );
    for (prevented, dealt, removed) in [(2, 0, 1), (0, 1, 1), (0, 2, 2), (2, 2, 3)] {
        let mut s = S::new(2);
        s.creature(10, P0, "Phantom Tiger", 1, 0);
        s.obj(10).counters.insert("+1/+1".into(), 9);
        s.eff(Effect::self_ability(
            1,
            10,
            P0,
            Pattern::damage(ObjFilter::any(), RecipientFilter::object(ObjFilter::this())),
            Action::Prevent {
                amount: PreventAmount::All,
                then: vec![Template::RemoveCounters {
                    on: RecipientExpr::Object(ObjExpr::Source),
                    counter: "+1/+1".into(),
                    amount: AmountExpr::Fixed(1),
                }],
            },
        ));
        let mut step = vec![];
        for i in 0..prevented + dealt {
            s.creature(20 + i, P1, "Source", 1, 1);
            step.push(if i < prevented {
                Event::damage(20 + i, Target::Object(10), 1)
            } else {
                unpreventable(20 + i, Target::Object(10), 1)
            });
        }
        s.step(step);
        let out = s.run();
        assert_eq!(
            out.state.obj(10).unwrap().counters["+1/+1"],
            9 - removed,
            "{prevented} {dealt}"
        );
        assert_eq!(damage_dealt(&out).len(), dealt as usize);
    }
}

#[test]
fn a_resolved_effects_happens_once_whether_or_not_the_damage_can_be_prevented() {
    cr!("615.5", "615.12", "615.12a");
    ruling!(
        "Leyline of Punishment",
        "Damage prevention shields don't have any effect. If a prevention effect has an additional effect, the additional effect will still work (if possible)."
    );
    // "Prevent the next 3 damage that would be dealt to [P0] this turn. You gain 1 life" as
    // the additional effect: once for two sources' unpreventable damage.
    let mut s = S::new(2);
    for id in [10, 11] {
        s.creature(id, P1, "Source", 1, 1);
    }
    let mut e = prevent_next(1, P0, Target::Player(P0), 3);
    e.action = Action::Prevent {
        amount: PreventAmount::Shield,
        then: vec![Template::GainLife {
            player: PlayerExpr::You,
            amount: AmountExpr::Fixed(1),
        }],
    };
    s.eff(e);
    s.step(vec![
        unpreventable(10, Target::Player(P0), 2),
        unpreventable(11, Target::Player(P0), 2),
    ]);
    let out = s.run();
    assert_eq!(gains(&out), vec![1]);
    assert_eq!(out.effects[0].shield, Some(3));
}

#[test]
fn a_static_abilitys_happens_for_each_recipient() {
    cr!("615.5");
    // Hostility: "If a spell you control would deal damage to an opponent, prevent that damage.
    // Create a 3/1 ... token ... for each 1 damage prevented this way." One spell's 2 and 3
    // damage to two opponents (a reading: README reading 26).
    let mut s = S::new(3);
    s.creature(20, P0, "Hostility", 6, 6);
    s.add(30, P0, Zone::Stack, chars("A spell", &[Sorcery]));
    s.eff(Effect::static_ability(
        1,
        20,
        P0,
        Pattern::damage(
            ObjFilter::is(30),
            RecipientFilter::player(PlayerRel::Opponent),
        ),
        Action::Prevent {
            amount: PreventAmount::All,
            then: vec![Template::CreateTokens {
                controller: PlayerExpr::You,
                count: AmountExpr::EventAmount,
                token: Default::default(),
            }],
        },
    ));
    s.step(vec![
        Event::damage(30, Target::Player(P1), 2),
        Event::damage(30, Target::Player(P2), 3),
    ]);
    assert_eq!(created(&s.run()), vec![2, 3]);
}

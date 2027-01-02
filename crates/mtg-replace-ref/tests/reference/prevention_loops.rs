//! The additional effects of prevention effects (CR 615.5) are new events, to which every
//! effect applies afresh, so they can form a loop (README reading 27).

use crate::common::*;

/// Channel Harm: "Prevent all damage that would be dealt to you and permanents you control
/// this turn by sources you don't control. If damage is prevented this way, you may have
/// Channel Harm deal that much damage to target creature." Its card is object `spell`.
fn channel_harm(s: &mut S, eff: EffectId, spell: ObjectId, you: PlayerId, target: ObjectId) {
    s.add(
        spell,
        you,
        Zone::Graveyard,
        chars("Channel Harm", &[Instant]),
    );
    s.eff(Effect::resolved(
        eff,
        Some(spell),
        you,
        Pattern::damage(
            ObjFilter::any().controlled_by(PlayerRel::Opponent),
            RecipientFilter::either(
                PlayerRel::You,
                ObjFilter::any().controlled_by(PlayerRel::You),
            ),
        ),
        Action::Prevent {
            amount: PreventAmount::All,
            then: vec![Template::May {
                template: Box::new(Template::Damage {
                    source: ObjExpr::Source,
                    to: RecipientExpr::Object(ObjExpr::Is(target)),
                    amount: AmountExpr::EventAmount,
                }),
            }],
        },
    ));
}

/// Comeuppance, for a noncreature source: "Prevent all damage that would be dealt to you and
/// planeswalkers you control this turn by sources you don't control. ... If damage from a
/// noncreature source is prevented this way, Comeuppance deals that much damage to the
/// source's controller" (`other`).
fn comeuppance(s: &mut S, eff: EffectId, spell: ObjectId, you: PlayerId, other: PlayerId) {
    s.add(
        spell,
        you,
        Zone::Graveyard,
        chars("Comeuppance", &[Instant]),
    );
    s.eff(Effect::resolved(
        eff,
        Some(spell),
        you,
        Pattern::damage(
            ObjFilter {
                not_types: vec![Creature],
                ..ObjFilter::any().controlled_by(PlayerRel::Opponent)
            },
            RecipientFilter::either(
                PlayerRel::You,
                ObjFilter::typed(Planeswalker).controlled_by(PlayerRel::You),
            ),
        ),
        Action::Prevent {
            amount: PreventAmount::All,
            then: vec![Template::Damage {
                source: ObjExpr::Source,
                to: RecipientExpr::Player(PlayerExpr::Is(other)),
                amount: AmountExpr::EventAmount,
            }],
        },
    ));
}

/// P0's Channel Harm (effect 1, object 30) targets P1's creature 10, and P1's (2, 31) P0's
/// creature 11.
fn two_channel_harms() -> S {
    let mut s = S::new(2);
    s.creature(10, P1, "P1's Bear", 2, 2);
    s.creature(11, P0, "P0's Bear", 2, 2);
    channel_harm(&mut s, 1, 30, P0, 10);
    channel_harm(&mut s, 2, 31, P1, 11);
    s
}

fn choosers(out: &Outcome) -> Vec<PlayerId> {
    out.decisions.iter().map(|d| d.chooser).collect()
}

#[test]
fn two_channel_harms_form_a_loop_either_player_can_break() {
    cr!("615.5", "614.5", "104.4b");
    ruling!(
        "Channel Harm",
        "This forms a loop that either player can break by choosing to not have Channel Harm try to deal damage. It doesn’t matter which player breaks the loop, as no damage will be dealt in either case."
    );
    // P1's creature deals 3 damage to P0. Whoever says no, and whenever (the last time, the
    // player who must), no damage is dealt.
    for active in [P0, P1] {
        for yeses in 0..4 {
            let mut s = two_channel_harms();
            s.input.state.active_player = active;
            s.step(vec![Event::damage(10, Target::Player(P0), 3)]);
            s.step(vec![Event::draw(P0, 1)]);
            let mut answers = vec![yes(); yeses];
            answers.push(no());
            s.script(answers);
            let out = s.run();
            assert!(damage_dealt(&out).is_empty(), "{:?}", out.groups);
            assert_eq!((life(&out, P0), life(&out, P1)), (20, 20));
            assert!(!out.draw);
            // The game goes on.
            assert_eq!(out.groups.len(), 1);
            // P0 is asked first, then they take turns.
            let turns: Vec<PlayerId> = [P0, P1, P0, P1][..out.decisions.len()].to_vec();
            assert_eq!(choosers(&out), turns);
            // The active player can't go round again.
            let most = if active == P0 { 2 } else { 3 };
            assert_eq!(out.decisions.len(), (yeses + 1).min(most));
        }
    }
}

#[test]
fn r733_3_the_active_player_must_end_a_loop_of_choices() {
    cr!("733.3", "104.4b");
    // Nobody ever says no: the first time a choice would only repeat the loop, the active
    // player has to make another. That isn't a decision, as there's one answer.
    for (active, asked) in [(P0, vec![P0, P1]), (P1, vec![P0, P1, P0])] {
        let mut s = two_channel_harms();
        s.input.state.active_player = active;
        s.step(vec![Event::damage(10, Target::Player(P0), 3)]);
        let out = s.run();
        assert_eq!(choosers(&out), asked);
        for d in &out.decisions {
            assert_eq!(d.kind, DecisionKind::Optional);
            assert_eq!(d.rule, "615.5");
        }
        assert!(damage_dealt(&out).is_empty());
        assert!(!out.draw);
        assert_eq!(out.ignored.len(), 1);
        assert!(out.ignored[0].reason.contains("733.3"));
        // A later step may start the loop anew.
        s.step(vec![Event::damage(10, Target::Player(P0), 3)]);
        assert_eq!(s.run().decisions.len(), 2 * asked.len());
    }
}

#[test]
fn the_player_with_a_choice_must_end_a_loop_the_others_part_in_is_mandatory() {
    cr!("104.4b", "733.3", "733.5");
    // P0's Channel Harm can deal its damage or not; what P1's effect ("prevent all damage that
    // would be dealt to creatures you control, and ~ deals that much damage to P0") does isn't
    // up to P1. P0 must end the loop even in P1's turn.
    let mut s = S::new(2);
    s.input.state.active_player = P1;
    s.creature(10, P1, "Bear", 2, 2);
    channel_harm(&mut s, 1, 30, P0, 10);
    s.add(31, P1, Zone::Graveyard, chars("Made up", &[Instant]));
    s.eff(Effect::resolved(
        2,
        Some(31),
        P1,
        Pattern::damage(ObjFilter::any(), RecipientFilter::object(you_creature())),
        Action::Prevent {
            amount: PreventAmount::All,
            then: vec![Template::Damage {
                source: ObjExpr::Source,
                to: RecipientExpr::Player(PlayerExpr::Is(P0)),
                amount: AmountExpr::EventAmount,
            }],
        },
    ));
    s.step(vec![Event::damage(10, Target::Player(P0), 3)]);
    let out = s.run();
    assert_eq!(choosers(&out), vec![P0]);
    assert!(damage_dealt(&out).is_empty() && !out.draw);
}

#[test]
fn channel_harm_may_deal_the_damage_it_prevented() {
    cr!("615.5", "615.6", "608.2d", "615.12");
    ruling!(
        "Channel Harm",
        "You can choose a creature you control as the target. If you do, the damage Channel Harm deals to that creature won’t be prevented."
    );
    ruling!(
        "Channel Harm",
        "Damage will still be prevented, even if Channel Harm can’t deal damage to that creature."
    );
    // P0's Channel Harm targeting P0's own creature.
    let scenario = |preventable: bool, creature_there: bool, answer: Answer| {
        let mut s = S::new(2);
        s.creature(10, P1, "Bear", 2, 2);
        s.creature(11, P0, "Wall", 0, 9);
        if !creature_there {
            s.obj(11).zone = Zone::Graveyard;
        }
        channel_harm(&mut s, 1, 30, P0, 11);
        s.step(vec![Event::Damage {
            source: 10,
            recipient: Target::Player(P0),
            amount: 3,
            combat: true,
            preventable,
            produced_by: None,
        }]);
        s.script(vec![answer]);
        s.run()
    };
    let out = scenario(true, true, yes());
    assert_eq!(damage_dealt(&out), vec![(30, Target::Object(11), 3)]);
    assert!(damage_dealt(&scenario(true, true, no())).is_empty());
    // It can't deal the damage: P0 isn't asked, but the damage is prevented.
    let out = scenario(true, false, yes());
    assert!(damage_dealt(&out).is_empty() && out.decisions.is_empty());
    assert_eq!(life(&out, P0), 20);
    // No damage was prevented "this way", so there's none to deal.
    let out = scenario(false, true, yes());
    assert_eq!(damage_dealt(&out), vec![(10, Target::Player(P0), 3)]);
    assert!(out.decisions.is_empty());
}

#[test]
fn two_comeuppances_are_a_draw() {
    cr!("104.4b", "733.4", "615.5", "614.5", "104.1");
    ruling!(
        "Comeuppance",
        "If it prevents damage, Comeuppance (not the original source) deals damage to the permanent or player as part of that prevention effect."
    );
    // "This is considered a different source of damage, so your Comeuppance applies again ...
    // and the game ends up in a draw" (Magic Rules Tips, December 12, 2014).
    for doubled in [false, true] {
        let mut s = S::new(2);
        s.add(40, P1, Zone::Stack, chars("Lightning Bolt", &[Instant]));
        if doubled {
            // The damage grows each time round, and it's no less of a loop.
            furnace(&mut s, 1, 20, P0);
        }
        comeuppance(&mut s, 2, 30, P0, P1);
        comeuppance(&mut s, 3, 31, P1, P0);
        s.step(vec![Event::damage(40, Target::Player(P0), 3)]);
        s.step(vec![Event::GainLife {
            player: P0,
            amount: 1,
            source: None,
        }]);
        let out = s.run();
        assert!(out.draw, "{doubled}");
        assert!(out.groups.is_empty());
        assert!(out.state.players.iter().all(|p| !p.won && !p.lost));
        assert_eq!(life(&out, P0), 20);
        // With one Comeuppance the damage is dealt.
        s.input.effects.pop();
        let out = s.run();
        assert!(!out.draw);
        assert_eq!(life(&out, P0), 21);
        assert_eq!(life(&out, P1), if doubled { 20 - 12 } else { 17 });
    }
}

#[test]
fn a_loop_with_another_effect_to_apply_ends_by_applying_it() {
    cr!("733.3", "616.1", "104.4b");
    // P1 also cast a Fog for noncombat damage: which of the two prevents the damage to P1 is
    // P1's choice (616.1e). Having gone round once with Comeuppance, P1 must choose the other.
    let mut s = S::new(2);
    s.add(40, P1, Zone::Stack, chars("Lightning Bolt", &[Instant]));
    comeuppance(&mut s, 1, 30, P0, P1);
    comeuppance(&mut s, 2, 31, P1, P0);
    s.eff(Effect::resolved(
        3,
        None,
        P1,
        Pattern::damage(ObjFilter::any(), RecipientFilter::player(PlayerRel::You)),
        Action::Prevent {
            amount: PreventAmount::All,
            then: vec![],
        },
    ));
    s.step(vec![Event::damage(40, Target::Player(P0), 3)]);
    let out = s.run();
    assert_eq!(choosers(&out), vec![P1]);
    assert_eq!(out.applied(), vec![1, 2, 1, 3]);
    assert!(!out.draw && out.groups.is_empty());
}

#[test]
fn a_chain_of_additional_effects_without_end_is_a_loop() {
    cr!("104.4b", "733.4");
    // Each time round deals 1 more damage ("... it deals that much damage plus 1 instead"), so
    // the same event never comes back; the reference stops after a number of them.
    let mut s = S::new(2);
    s.add(40, P1, Zone::Stack, chars("Lightning Bolt", &[Instant]));
    s.bf(20, P0, chars("Made up", &[Enchantment]));
    s.eff(Effect::static_ability(
        1,
        20,
        P0,
        Pattern::damage(ObjFilter::any(), RecipientFilter::any()),
        Action::AddDamage { amount: 1 },
    ));
    comeuppance(&mut s, 2, 30, P0, P1);
    comeuppance(&mut s, 3, 31, P1, P0);
    s.step(vec![Event::damage(40, Target::Player(P0), 3)]);
    let out = s.run();
    assert!(out.draw && out.groups.is_empty());
    // With Channel Harms it ends, and no damage is dealt.
    let mut s = two_channel_harms();
    s.bf(20, P0, chars("Made up", &[Enchantment]));
    s.eff(
        Effect::static_ability(
            3,
            20,
            P0,
            Pattern::damage(ObjFilter::any(), RecipientFilter::any()),
            Action::AddDamage { amount: 1 },
        )
        .at(0),
    );
    s.step(vec![Event::damage(10, Target::Player(P0), 3)]);
    let out = s.run();
    assert!(!out.draw && damage_dealt(&out).is_empty());
}

#[test]
fn damage_a_prevention_effect_deals_is_doubled_anew() {
    cr!("615.5", "614.5", "616.1");
    ruling!(
        "Deflecting Palm",
        "If multiple prevention and/or replacement effects are trying to apply to the same damage, the player who would be dealt damage chooses the order in which to apply them."
    );
    // Deflecting Palm: "The next time a source of your choice would deal damage to you this
    // turn, prevent that damage. If damage is prevented this way, Deflecting Palm deals that
    // much damage to that source's controller." Of 3 damage under Furnace of Rath, P0 has it
    // prevent 3 or 6, and what it then deals is doubled, being other damage.
    for (first, dealt) in [(1, 12), (2, 6)] {
        let mut s = S::new(2);
        s.creature(10, P1, "Attacker", 3, 3);
        s.add(
            30,
            P0,
            Zone::Graveyard,
            chars("Deflecting Palm", &[Instant]),
        );
        furnace(&mut s, 1, 20, P0);
        s.eff(
            Effect::resolved(
                2,
                Some(30),
                P0,
                Pattern::damage(ObjFilter::is(10), RecipientFilter::player(PlayerRel::You)),
                Action::Prevent {
                    amount: PreventAmount::All,
                    then: vec![Template::Damage {
                        source: ObjExpr::Source,
                        to: RecipientExpr::Player(PlayerExpr::Is(P1)),
                        amount: AmountExpr::EventAmount,
                    }],
                },
            )
            .once(),
        );
        s.step(vec![Event::damage(10, Target::Player(P0), 3)]);
        s.script(vec![pick_effect(first)]);
        let out = s.run();
        assert_eq!(damage_dealt(&out), vec![(30, Target::Player(P1), dealt)]);
    }
}

#[test]
fn damage_dealt_instead_isnt_a_new_event() {
    cr!("614.5", "614.6");
    // Two made-up replacement effects: "If a source would deal damage to [P0 / P1], ~ deals
    // that much damage to [P1 / P0] instead." What happens instead is the event modified, so
    // each applies once, and the damage is dealt; nothing loops.
    let mut s = S::new(2);
    s.creature(10, P1, "Bear", 2, 2);
    for (eff, id, from, to) in [(1, 20, P0, P1), (2, 21, P1, P0)] {
        s.bf(id, from, chars("Made up", &[Enchantment]));
        s.eff(Effect::static_ability(
            eff,
            id,
            from,
            Pattern::damage(ObjFilter::any(), RecipientFilter::player(PlayerRel::You)),
            Action::ReplaceWith {
                events: vec![Template::Damage {
                    source: ObjExpr::Source,
                    to: RecipientExpr::Player(PlayerExpr::Is(to)),
                    amount: AmountExpr::EventAmount,
                }],
            },
        ));
    }
    s.step(vec![Event::damage(10, Target::Player(P0), 2)]);
    let out = s.run();
    assert_eq!(out.applied(), vec![1, 2]);
    assert_eq!(damage_dealt(&out), vec![(21, Target::Player(P0), 2)]);
    assert!(!out.draw);
}

#[test]
fn json_form_of_may() {
    let t = Template::May {
        template: Box::new(Template::Damage {
            source: ObjExpr::Source,
            to: RecipientExpr::Object(ObjExpr::Is(10)),
            amount: AmountExpr::EventAmount,
        }),
    };
    assert_eq!(
        serde_json::to_value(&t).unwrap(),
        serde_json::json!({"kind": "may", "template": {"kind": "damage", "source": "source",
            "to": {"object": {"is": 10}}, "amount": "event_amount"}})
    );
}

#[test]
fn a_loop_through_a_life_total_that_is_set() {
    cr!("104.4b", "733.4", "615.5", "119.5");
    // Three effects (no such cards): damage to P0's creature is prevented, and then P0's life
    // total becomes 3; life P0 would lose otherwise than from damage is damage to P0 instead; life
    // P0 would lose to damage is damage to the creature instead. At 5 life the 2 life to lose go
    // round for good; at 3 there is nothing to lose.
    for (before, draw) in [(5, true), (3, false)] {
        let mut s = S::new(2);
        s.player(P0).life = before;
        s.creature(10, P0, "Mine", 2, 2);
        s.creature(20, P1, "Theirs", 2, 2);
        let mine = Target::Object(10);
        let prevented = Action::Prevent {
            amount: PreventAmount::All,
            then: vec![Template::SetLife {
                player: PlayerExpr::You,
                amount: AmountExpr::Fixed(3),
            }],
        };
        let to_mine = Pattern::damage(ObjFilter::any(), RecipientFilter::object(ObjFilter::is(10)));
        s.eff(Effect::resolved(1, None, P0, to_mine, prevented));
        for (id, from_damage, to) in [
            (2, false, RecipientExpr::Player(PlayerExpr::You)),
            (3, true, RecipientExpr::Object(ObjExpr::Is(10))),
        ] {
            let pattern = Pattern::LoseLife {
                player: PlayerRel::You,
                from_damage: Some(from_damage),
            };
            let events = vec![Template::Damage {
                source: ObjExpr::Is(20),
                to,
                amount: AmountExpr::EventAmount,
            }];
            let action = Action::ReplaceWith { events };
            s.eff(Effect::resolved(id, None, P0, pattern, action));
        }
        s.step(vec![Event::damage(20, mine, 1)]);
        let out = s.run();
        assert_eq!(out.draw, draw);
        assert_eq!(life(&out, P0), before);
        assert_eq!(out.decisions, vec![]);
    }
}

//! CR 616: interaction of replacement and prevention effects, with every example.

use crate::common::*;

#[test]
fn r616_1_affected_controller_owner_or_player_chooses() {
    cr!("616.1", "616.1e");
    // A creature P1 controls but P0 owns: its controller chooses.
    let mut s = S::new(2);
    s.creature(10, P0, "Borrowed", 2, 2);
    s.obj(10).controller = Some(P1);
    rest_in_peace(&mut s, 1, 20, P0);
    s.bf(21, P0, chars("Shuffler", &[Enchantment]));
    s.eff(Effect::static_ability(
        2,
        21,
        P0,
        Pattern::to_graveyard(ObjFilter::any()),
        Action::ChangeDestination {
            to: Zone::Library,
            counters: Default::default(),
        },
    ));
    s.step(vec![Event::destroy(10)]);
    let out = s.run();
    assert_eq!(out.decisions[0].chooser, P1);
    assert_eq!(out.decisions[0].rule, "616.1e");
    assert_eq!(
        out.decisions[0].options,
        vec![OptionValue::Effect(1), OptionValue::Effect(2)]
    );

    // A card in a hand has no controller: its owner chooses.
    let mut s = S::new(2);
    s.add(10, P1, Zone::Hand, chars("Discarded", &[Instant]));
    rest_in_peace(&mut s, 1, 20, P0);
    s.bf(21, P0, chars("Shuffler", &[Enchantment]));
    s.eff(Effect::static_ability(
        2,
        21,
        P0,
        Pattern::to_graveyard(ObjFilter::any()),
        Action::ChangeDestination {
            to: Zone::Library,
            counters: Default::default(),
        },
    ));
    s.step(vec![Event::discard(10)]);
    assert_eq!(s.run().decisions[0].chooser, P1);

    // Damage to a player: that player chooses.
    let mut s = S::new(2);
    s.creature(10, P0, "Source", 2, 2);
    furnace(&mut s, 1, 20, P0);
    s.eff(prevent_next(2, P0, Target::Player(P1), 1));
    s.step(vec![Event::damage(10, Target::Player(P1), 2)]);
    assert_eq!(s.run().decisions[0].chooser, P1);
}

#[test]
fn r616_1_simultaneous_choices_in_apnap_order() {
    cr!("616.1", "101.4");
    let mut s = S::new(3);
    s.input.state.active_player = P1;
    for (id, p) in [(10, P0), (11, P1), (12, P2)] {
        s.creature(id, p, "Creature", 1, 1);
    }
    rest_in_peace(&mut s, 1, 20, P0);
    s.bf(21, P0, chars("Shuffler", &[Enchantment]));
    s.eff(Effect::static_ability(
        2,
        21,
        P0,
        Pattern::to_graveyard(ObjFilter::any()),
        Action::ChangeDestination {
            to: Zone::Library,
            counters: Default::default(),
        },
    ));
    s.step(vec![
        Event::destroy(10),
        Event::destroy(12),
        Event::destroy(11),
    ]);
    let out = s.run();
    let choosers: Vec<PlayerId> = out.decisions.iter().map(|d| d.chooser).collect();
    assert_eq!(choosers, vec![P1, P2, P0]);
    // They all move at the same time (one group).
    assert_eq!(out.groups.len(), 1);
    assert_eq!(out.groups[0].len(), 3);
}

#[test]
fn r616_1_a_card_put_onto_the_battlefield_by_another_player() {
    cr!("616.1", "110.2a", "614.12");
    // P0 puts P1's creature card from P1's graveyard onto the battlefield: it enters
    // under P0's control (110.2a), so P1's "Creatures your opponents control enter
    // tapped" and P0's "Each other creature you control enters with an additional
    // +1/+1 counter" both apply, and P0, who will control it, orders them.
    let mut s = S::new(2);
    s.add(10, P1, Zone::Graveyard, creature_chars("Reanimated", 3, 3));
    s.creature(20, P1, "Urabrask", 4, 4);
    s.eff(Effect::static_ability(
        1,
        20,
        P1,
        Pattern::enters(ObjFilter::typed(Creature).controlled_by(PlayerRel::Opponent)),
        Action::EnterTapped { tapped: true },
    ));
    s.creature(21, P0, "Counter Lord", 2, 2);
    s.eff(Effect::static_ability(
        2,
        21,
        P0,
        Pattern::enters(you_creature().other()),
        Action::EnterWithCounters {
            counter: "+1/+1".into(),
            amount: 1,
        },
    ));
    s.step(vec![Event::enter(10, Zone::Graveyard, P0)]);
    let out = s.run();
    assert_eq!(out.decisions[0].chooser, P0);
    assert_eq!(out.decisions[0].kind, DecisionKind::ApplyEffect);
    let o = out.state.obj(10).unwrap();
    assert_eq!(o.controller, Some(P0));
    assert!(o.tapped);
    assert_eq!(o.counters["+1/+1"], 1);
}

#[test]
fn r616_1b_control_change_on_entering_first() {
    cr!("616.1b", "616.1e");
    // Gather Specimens (P0): "If a creature would enter under an opponent's control
    // this turn, it enters under your control instead." P0 also has Urabrask's
    // "Creatures your opponents control enter tapped". P1's creature enters: the
    // control change must be chosen first; then it enters under P0's control, and
    // Urabrask's effect no longer applies.
    let mut s = S::new(2);
    s.add(10, P1, Zone::Stack, creature_chars("Bear", 2, 2));
    s.bf(20, P0, creature_chars("Urabrask", 4, 4));
    s.eff(Effect::static_ability(
        1,
        20,
        P0,
        Pattern::enters(ObjFilter::typed(Creature).controlled_by(PlayerRel::Opponent)),
        Action::EnterTapped { tapped: true },
    ));
    s.eff(
        Effect::resolved(
            2,
            None,
            P0,
            Pattern::enters(ObjFilter::typed(Creature).controlled_by(PlayerRel::Opponent)),
            Action::EnterUnderYourControl,
        )
        .at(5),
    );
    s.step(vec![Event::resolve_permanent(10, P1)]);
    let out = s.run();
    assert!(out.decisions.is_empty());
    assert_eq!(out.applications[0].rule, "616.1b");
    let bear = out.state.obj(10).unwrap();
    assert_eq!(bear.controller, Some(P0));
    assert!(!bear.tapped);
}

#[test]
fn r616_1b_one_effect_with_a_control_part_is_chosen_first() {
    cr!("616.1b", "614.1c");
    // As r616_1b_control_change_on_entering_first, but the control change is one part of
    // an effect that also has the creature enter tapped (`all`, its control part last):
    // the effect "would modify under whose control an object would enter", so it's chosen
    // first, with no choice, and Urabrask's effect then no longer applies.
    let mut s = S::new(2);
    s.add(10, P1, Zone::Stack, creature_chars("Bear", 2, 2));
    s.bf(20, P0, creature_chars("Urabrask", 4, 4));
    s.eff(Effect::static_ability(
        1,
        20,
        P0,
        Pattern::enters(ObjFilter::typed(Creature).controlled_by(PlayerRel::Opponent)),
        Action::EnterTapped { tapped: true },
    ));
    s.eff(
        Effect::resolved(
            2,
            None,
            P0,
            Pattern::enters(ObjFilter::typed(Creature).controlled_by(PlayerRel::Opponent)),
            Action::All {
                actions: vec![
                    Action::EnterTapped { tapped: false },
                    Action::EnterUnderYourControl,
                ],
            },
        )
        .at(5),
    );
    s.step(vec![Event::resolve_permanent(10, P1)]);
    let out = s.run();
    assert!(out.decisions.is_empty(), "{:?}", out.decisions);
    assert_eq!(out.applications[0].effect, 2);
    assert_eq!(out.applications[0].rule, "616.1b");
    let bear = out.state.obj(10).unwrap();
    assert_eq!(bear.controller, Some(P0));
    assert!(!bear.tapped);
}

#[test]
fn r616_1c_copy_effects_first_essence_of_the_wild() {
    cr!("616.1c", "616.1f");
    cr_example!("616.1f", "Essence of the Wild reads");
    let mut s = S::new(2);
    s.bf(20, P0, creature_chars("Essence of the Wild", 6, 6));
    s.eff(Effect::static_ability(
        1,
        20,
        P0,
        Pattern::enters(you_creature()),
        Action::EnterAsCopy {
            of: ObjFilter::is(20),
            optional: false,
            add_types: vec![],
            tapped: false,
        },
    ));
    s.add(
        10,
        P0,
        Zone::Stack,
        Chars {
            types: vec![Artifact, Creature],
            ..creature_chars("Rusted Sentinel", 3, 4)
        },
    );
    // (Its own "enters tapped" is older than Essence's effect: the copy effect still
    // comes first, with no choice.)
    s.eff(enters_tapped(2, 10, P0).at(0));
    s.step(vec![Event::resolve_permanent(10, P0)]);
    let out = s.run();
    let o = out.state.obj(10).unwrap();
    assert_eq!(o.chars.name, "Essence of the Wild");
    assert!(!o.tapped);
    assert!(out.decisions.is_empty());
    assert_eq!(out.applied(), vec![1]);
    assert_eq!(out.applications[0].rule, "616.1c");
}

#[test]
fn r616_1d_back_face_up_before_the_rest() {
    cr!("616.1d");
    let mut s = S::new(2);
    s.add(10, P0, Zone::Graveyard, creature_chars("Werewolf", 2, 2));
    // "... return it to the battlefield transformed" (an effect, timestamp 9) and
    // "Creatures enter tapped" (timestamp 1).
    s.bf(20, P0, chars("Taps", &[Artifact]));
    s.eff(Effect::static_ability(
        1,
        20,
        P0,
        Pattern::enters(ObjFilter::any()),
        Action::EnterTapped { tapped: true },
    ));
    s.eff(
        Effect::resolved(
            2,
            None,
            P0,
            Pattern::enters(ObjFilter::is(10)),
            Action::EnterBackFaceUp,
        )
        .at(9),
    );
    s.step(vec![Event::enter(10, Zone::Graveyard, P0)]);
    let out = s.run();
    assert!(out.decisions.is_empty());
    assert_eq!(out.applied(), vec![2, 1]);
    let z = entered(&out, 10);
    assert!(z.enter.back_face_up && z.enter.tapped);
}

#[test]
fn r616_1f_examples_graveyard_and_shuffle() {
    cr!("616.1f", "616.1e");
    cr_example!(
        "616.1f",
        "If the creature is destroyed, its controller decides"
    );
    for (answer, zone) in [(1, Zone::Exile), (2, Zone::Library)] {
        let mut s = S::new(2);
        s.bf(20, P1, chars("Exiler", &[Enchantment]));
        s.eff(Effect::static_ability(
            1,
            20,
            P1,
            Pattern::to_graveyard(ObjFilter::any()),
            exile_instead(),
        ));
        s.creature(10, P0, "Shuffling Creature", 2, 2);
        s.eff(Effect::self_ability(
            2,
            10,
            P0,
            Pattern::dies(ObjFilter::this()),
            Action::ChangeDestination {
                to: Zone::Library,
                counters: Default::default(),
            },
        ));
        s.step(vec![Event::destroy(10)]);
        s.script(vec![pick_effect(answer)]);
        let out = s.run();
        assert_eq!(out.decisions[0].chooser, P0);
        assert_eq!(zone_of(&out, 10), zone);
        // The other does nothing.
        assert_eq!(out.applications.len(), 1);
    }
}

#[test]
fn r616_1g_contained_event_doubling_season_and_voice_of_all() {
    cr!("616.1g");
    cr_example!(
        "616.1g",
        "Because entering the battlefield is an event contained"
    );
    let mut s = S::new(2);
    s.bf(10, P0, creature_chars("Voice of All", 2, 2));
    s.eff(choose_color_on_enter(1, 10, P0));
    let (tokens, _) = doubling_season(&mut s, 2, 20, P0);
    s.step(vec![Event::CreateTokens {
        controller: P0,
        count: 1,
        token: TokenSpec {
            copy_of: Some(10),
            ..Default::default()
        },
        by_effect: true,
    }]);
    s.script(vec![
        Answer::Value(OptionValue::Color(Color::Blue)),
        Answer::Value(OptionValue::Color(Color::Black)),
    ]);
    let out = s.run();
    // Doubling Season first, then each token's color choice.
    assert_eq!(out.applications[0].effect, tokens);
    let toks: Vec<&Object> = out.state.objects.iter().filter(|o| o.token).collect();
    assert_eq!(toks.len(), 2);
    let colors: Vec<&str> = toks.iter().map(|t| t.choices["color"].as_str()).collect();
    assert_eq!(colors, vec!["blue", "black"]);
    assert_eq!(out.decisions.len(), 2);
}

#[test]
fn r616_1g_a_destruction_contains_the_zone_change_it_is() {
    cr!("616.1g", "701.8a", "614.8", "701.19a", "701.19c");
    ruling!("Annihilating Fire", "The creature can still regenerate.");
    // A destruction is a zone change (701.8a: "To destroy a permanent, move it from the
    // battlefield to its owner's graveyard"), worded as creating a token is its entering
    // (701.7a), 616.1g's own example: the effects on the destruction (a regeneration
    // shield) are chosen before those on the zone change (Rest in Peace; Annihilating
    // Fire's "If a creature dealt damage this way would die this turn, exile it instead.";
    // Kalitas's "If a nontoken creature an opponent controls would die, instead exile that
    // card and create a 2/2 black Zombie creature token."), with no choice; the shield
    // replaces the destruction and the others have nothing left to apply to. (Until
    // nversion-replacement-3's review the reference offered all of them under 616.1e, and
    // Kalitas chosen first ended the destruction: exiled, a Zombie, the shield unused.)
    for cant_be_regenerated in [false, true] {
        let mut s = S::new(2);
        s.creature(10, P1, "Grizzly Bears", 2, 2);
        s.eff(
            Effect::resolved(
                1,
                None,
                P1,
                Pattern::destroyed(ObjFilter::is(10)),
                Action::Regenerate,
            )
            .once()
            .at(30)
            .named("Regenerate"),
        );
        rest_in_peace(&mut s, 2, 20, P0);
        s.creature(21, P0, "Kalitas, Traitor of Ghet", 3, 4);
        s.eff(
            Effect::static_ability(
                3,
                21,
                P0,
                Pattern::dies(
                    ObjFilter::typed(Creature)
                        .token(false)
                        .controlled_by(PlayerRel::Opponent),
                ),
                Action::ReplaceWith {
                    events: vec![
                        Template::MoveEventObject { to: Zone::Exile },
                        Template::CreateTokens {
                            controller: PlayerExpr::You,
                            count: AmountExpr::Fixed(1),
                            token: TokenSpec {
                                chars: creature_chars("Zombie", 2, 2),
                                ..Default::default()
                            },
                        },
                    ],
                },
            )
            .named("Kalitas, Traitor of Ghet"),
        );
        s.eff(
            Effect::resolved(
                4,
                None,
                P0,
                Pattern::dies(ObjFilter::is(10)),
                Action::ChangeDestination {
                    to: Zone::Exile,
                    counters: Default::default(),
                },
            )
            .at(20)
            .named("Annihilating Fire"),
        );
        let Event::ZoneChange(mut z) = Event::destroy(10) else {
            unreachable!()
        };
        z.cant_be_regenerated = cant_be_regenerated;
        s.step(vec![Event::ZoneChange(z)]);
        // (The first listed option, if P1 were asked, would be Rest in Peace or Kalitas,
        // the oldest effects.)
        let out = s.run();
        let zombies = out
            .state
            .objects
            .iter()
            .filter(|o| o.token && o.zone == Zone::Battlefield)
            .count();
        if cant_be_regenerated {
            // "Can't be regenerated": the shield isn't applied (701.19c), and P1 chooses
            // among the effects on the zone change.
            assert_eq!(out.decisions.len(), 1);
            assert_eq!(out.decisions[0].chooser, P1);
            assert_eq!(out.decisions[0].options.len(), 3);
            assert_ne!(zone_of(&out, 10), Zone::Battlefield);
            assert!(!out.applied().contains(&1));
        } else {
            assert!(out.decisions.is_empty(), "{:?}", out.decisions);
            assert_eq!(out.applied(), vec![1]);
            assert_eq!(zone_of(&out, 10), Zone::Battlefield);
            assert!(out.state.obj(10).unwrap().tapped);
            assert_eq!(zombies, 0);
        }
    }
}

#[test]
fn r616_2_an_effect_can_become_applicable() {
    cr!("616.2");
    cr_example!("616.2", "Both effects combine");
    for order in [[1, 2], [2, 1]] {
        let mut s = S::new(2);
        s.library(P0, 100, 3);
        s.add(30, P0, Zone::Graveyard, chars("Graveyard Card", &[Sorcery]));
        s.bf(20, P0, chars("Life to Cards", &[Enchantment]));
        s.bf(21, P0, chars("Draw to Recursion", &[Enchantment]));
        let gain = Effect::static_ability(
            order[0],
            20,
            P0,
            Pattern::GainLife {
                player: PlayerRel::You,
            },
            Action::ReplaceWith {
                events: vec![Template::Draw {
                    player: PlayerExpr::You,
                    count: AmountExpr::EventAmount,
                }],
            },
        );
        let draw = Effect::static_ability(
            order[1],
            21,
            P0,
            Pattern::Draw {
                player: PlayerRel::You,
                except_first_in_own_draw_step: false,
            },
            Action::ReplaceWith {
                events: vec![Template::MoveChosen {
                    player: PlayerExpr::You,
                    zone: Zone::Graveyard,
                    filter: ObjFilter::any(),
                    count: 1,
                    to: Zone::Hand,
                }],
            },
        );
        s.eff(gain);
        s.eff(draw);
        s.step(vec![Event::GainLife {
            player: P0,
            amount: 1,
            source: None,
        }]);
        let out = s.run();
        assert_eq!(life(&out, P0), 20);
        assert_eq!(zone_of(&out, 30), Zone::Hand);
        assert_eq!(out.state.player(P0).unwrap().library.len(), 3);
    }
}

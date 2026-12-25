//! CR 614: replacement effects, with every example of the rule.

use crate::common::*;

pub fn regen_shield(eff: EffectId, controller: PlayerId, obj: ObjectId) -> Effect {
    Effect::resolved(
        eff,
        None,
        controller,
        Pattern::destroyed(ObjFilter::is(obj)),
        Action::Regenerate,
    )
    .once()
}

#[test]
fn r614_4_effect_must_exist_before_the_event() {
    cr!("614.4", "614.8");
    cr_example!("614.4", "too late to regenerate");
    // Destroyed with no shield in place: it's destroyed (a shield created afterwards
    // can't reach back; the effects of a run exist from its start).
    let mut s = S::new(2);
    s.creature(10, P0, "Bear", 2, 2);
    s.step(vec![Event::destroy(10)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Graveyard);

    // The same with the shield created first (in response): regenerated.
    let mut s = S::new(2);
    s.creature(10, P0, "Bear", 2, 2);
    s.eff(regen_shield(1, P0, 10));
    s.step(vec![Event::destroy(10)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Battlefield);
}

#[test]
fn r614_5_one_opportunity_per_effect() {
    cr!("614.5");
    cr_example!("614.5", "will deal 8 damage");
    let mut s = S::new(2);
    s.creature(10, P0, "Grizzly", 2, 2);
    for (eff, id) in [(1, 20), (2, 21)] {
        s.bf(id, P0, chars("Doubler", &[Enchantment]));
        s.eff(Effect::static_ability(
            eff,
            id,
            P0,
            Pattern::damage(you_creature(), RecipientFilter::any()),
            Action::MultiplyDamage { factor: 2 },
        ));
    }
    s.step(vec![Event::damage(10, Target::Player(P1), 2)]);
    let out = s.run();
    assert_eq!(damage_dealt(&out), vec![(10, Target::Player(P1), 8)]);
    assert_eq!(life(&out, P1), 12);
    assert_eq!(out.applied(), vec![1, 2]);
}

#[test]
fn r614_6_replaced_event_never_happens_and_impossible_parts_are_ignored() {
    cr!("614.6", "609.3");
    // "If a creature you control would die, instead exile it and sacrifice a land."
    let mut s = S::new(2);
    s.creature(10, P0, "Bear", 2, 2);
    s.bf(20, P0, chars("Odd Enchantment", &[Enchantment]));
    s.eff(Effect::static_ability(
        1,
        20,
        P0,
        Pattern::dies(you_creature()),
        Action::ReplaceWith {
            events: vec![
                Template::MoveEventObject { to: Zone::Exile },
                Template::Sacrifice {
                    player: PlayerExpr::You,
                    filter: ObjFilter::typed(Land),
                    count: Some(1),
                },
            ],
        },
    ));
    s.step(vec![Event::destroy(10)]);
    let out = s.run();
    // The original event (to the graveyard) never happened.
    assert!(zone_changes(&out).iter().all(|z| z.to != Zone::Graveyard));
    assert_eq!(zone_of(&out, 10), Zone::Exile);
    // P0 controls no land: that instruction is ignored.
    assert_eq!(out.ignored.len(), 1);
}

#[test]
fn r614_7_no_event_no_replacement() {
    cr!("614.7", "614.7a", "120.8");
    let mut s = S::new(2);
    s.creature(10, P0, "Bear", 2, 2);
    s.creature(11, P0, "Other Bear", 2, 2);
    s.eff(regen_shield(1, P0, 10));
    // Another creature is destroyed: the shield has nothing to replace and stays.
    s.step(vec![Event::destroy(11)]);
    let fur = furnace(&mut s, 5, 30, P1);
    // A source that would deal 0 damage deals no damage: Furnace has nothing to double.
    s.step(vec![Event::damage(11, Target::Player(P1), 0)]);
    let out = s.run();
    assert_eq!(out.effects[0].uses, Some(1));
    assert!(damage_dealt(&out).is_empty());
    assert!(!out.applied().contains(&fur));
}

#[test]
fn r614_7_an_event_about_an_object_that_left_never_happens() {
    cr!("614.7", "400.7");
    // Kalitas-like: "If a nontoken creature an opponent controls would die, instead
    // exile that card and create a 2/2 black Zombie creature token." The creature was
    // exiled by an earlier step; a later "destroy" of it never happens, so the effect
    // does nothing: no Zombie.
    let mut s = S::new(2);
    s.creature(10, P1, "Bear", 2, 2);
    s.creature(20, P0, "Kalitas", 3, 4);
    s.eff(Effect::static_ability(
        1,
        20,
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
    ));
    s.step(vec![Event::zone_change(
        10,
        Zone::Battlefield,
        Zone::Exile,
        Cause::Effect,
    )]);
    s.step(vec![Event::destroy(10)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Exile);
    assert!(out.applications.is_empty());
    assert!(out.state.objects.iter().all(|o| !o.token));
    assert_eq!(out.ignored.len(), 1);
}

#[test]
fn r614_8_regeneration() {
    cr!("614.8", "701.19a", "701.19b", "701.19c");
    let mut s = S::new(2);
    s.creature(10, P0, "Bear", 2, 2);
    s.obj(10).damage = 2;
    s.obj(10).in_combat = true;
    s.eff(regen_shield(1, P0, 10));
    s.step(vec![Event::destroy(10)]);
    s.step(vec![Event::destroy(10)]);
    let out = s.run();
    let first: Vec<&Event> = out.groups[0].iter().collect();
    assert!(first.contains(&&Event::RemoveAllDamage { object: 10 }));
    assert!(first.contains(&&Event::Tap { object: 10 }));
    assert!(first.contains(&&Event::RemoveFromCombat { object: 10 }));
    // A resolved shield is used up: the second destruction happens.
    assert_eq!(zone_of(&out, 10), Zone::Graveyard);

    // A static "regenerate" replaces each destruction (701.19b).
    let mut s = S::new(2);
    s.creature(10, P0, "Troll", 2, 2);
    s.eff(Effect::self_ability(
        1,
        10,
        P0,
        Pattern::destroyed(ObjFilter::this()),
        Action::Regenerate,
    ));
    s.step(vec![Event::destroy(10)]);
    s.step(vec![Event::destroy(10)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Battlefield);
    assert_eq!(out.applied(), vec![1, 1]);

    // "It can't be regenerated": the shield isn't applied (701.19c).
    let mut s = S::new(2);
    s.creature(10, P0, "Bear", 2, 2);
    s.eff(regen_shield(1, P0, 10));
    let Event::ZoneChange(mut z) = Event::destroy(10) else {
        unreachable!()
    };
    z.cant_be_regenerated = true;
    s.step(vec![Event::ZoneChange(z)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Graveyard);
    assert_eq!(out.effects[0].uses, Some(1));
}

#[test]
fn r614_9_redirection() {
    cr!("614.9");
    // "All damage that would be dealt to you is dealt to [creature 11] instead."
    let pariah = |eff, to: ObjectId| {
        Effect::resolved(
            eff,
            None,
            P0,
            Pattern::damage(ObjFilter::any(), RecipientFilter::player(PlayerRel::You)),
            Action::Redirect {
                to: Target::Object(to),
            },
        )
    };
    let mut s = S::new(2);
    s.creature(10, P1, "Attacker", 3, 3);
    s.creature(11, P0, "Shield Bearer", 1, 5);
    s.eff(pariah(1, 11));
    s.step(vec![Event::combat_damage(10, Target::Player(P0), 3)]);
    let out = s.run();
    assert_eq!(damage_dealt(&out), vec![(10, Target::Object(11), 3)]);
    assert_eq!(out.state.obj(11).unwrap().damage, 3);
    assert_eq!(life(&out, P0), 20);

    // The new recipient left the battlefield: the effect does nothing.
    let mut s = S::new(2);
    s.creature(10, P1, "Attacker", 3, 3);
    s.add(
        11,
        P0,
        Zone::Graveyard,
        creature_chars("Shield Bearer", 1, 5),
    );
    s.eff(pariah(1, 11));
    s.step(vec![Event::damage(10, Target::Player(P0), 3)]);
    let out = s.run();
    assert_eq!(damage_dealt(&out), vec![(10, Target::Player(P0), 3)]);

    // No longer a creature: the effect does nothing. A "the next time ..." redirection
    // that redirected nothing isn't used up (CR 609.7b).
    cr!("609.7b");
    let mut s = S::new(2);
    s.creature(10, P1, "Attacker", 3, 3);
    s.bf(11, P0, chars("Former Creature", &[Artifact]));
    s.eff(pariah(1, 11).once());
    s.step(vec![Event::damage(10, Target::Player(P0), 3)]);
    let out = s.run();
    assert_eq!(damage_dealt(&out), vec![(10, Target::Player(P0), 3)]);
    assert_eq!(out.applications[0].result, "no effect");
    assert_eq!(out.effects[0].uses, Some(1));

    // Damage to a player who has left the game isn't redirected.
    let mut s = S::new(3);
    s.creature(10, P1, "Attacker", 3, 3);
    s.creature(11, P2, "Shield Bearer", 1, 5);
    s.player(P0).left_game = true;
    s.eff(pariah(1, 11));
    s.step(vec![Event::damage(10, Target::Player(P0), 3)]);
    let out = s.run();
    assert_eq!(out.state.obj(11).unwrap().damage, 0);
}

#[test]
fn r614_10_skipping() {
    cr!("614.10", "614.10a", "614.10b", "500.11");
    // Two effects each skip P0's next upkeep: the next two are skipped.
    let skip = |eff| {
        Effect::resolved(
            eff,
            None,
            P0,
            Pattern::BeginStep {
                player: PlayerRel::You,
                step: Step::Upkeep,
            },
            Action::Skip,
        )
        .once()
    };
    let mut s = S::new(2);
    s.eff(skip(1));
    s.eff(skip(2));
    // (A draw step isn't an upkeep: not skipped.)
    s.step(vec![Event::BeginStep {
        player: P0,
        step: Step::Draw,
    }]);
    for _ in 0..3 {
        s.step(vec![Event::BeginStep {
            player: P0,
            step: Step::Upkeep,
        }]);
    }
    let out = s.run();
    let begun: Vec<Step> = out
        .events()
        .into_iter()
        .filter_map(|e| match e {
            Event::BeginStep { step, .. } => Some(*step),
            _ => None,
        })
        .collect();
    assert_eq!(begun, vec![Step::Draw, Step::Upkeep]);
    assert_eq!(out.applications.len(), 2);

    // "Skip your next draw step, then draw two cards" style: the action is scheduled
    // for the next occurrence.
    let mut s = S::new(2);
    s.eff(
        Effect::resolved(
            1,
            None,
            P0,
            Pattern::BeginStep {
                player: PlayerRel::You,
                step: Step::Draw,
            },
            Action::SkipThen {
                then: vec![Template::Draw {
                    player: PlayerExpr::You,
                    count: AmountExpr::Fixed(2),
                }],
            },
        )
        .once(),
    );
    s.step(vec![Event::BeginStep {
        player: P0,
        step: Step::Draw,
    }]);
    let out = s.run();
    assert!(out.groups.is_empty());
    assert_eq!(out.scheduled.len(), 1);
    assert_eq!(out.scheduled[0].events, vec![Event::draw(P0, 2)]);
}

/// "The next time you would draw a card this turn, you gain 5 life instead."
pub fn words_of_worship(eff: EffectId, source: ObjectId) -> Effect {
    Effect::resolved(
        eff,
        Some(source),
        P0,
        Pattern::Draw {
            player: PlayerRel::You,
            except_first_in_own_draw_step: false,
        },
        Action::ReplaceWith {
            events: vec![Template::GainLife {
                player: PlayerExpr::You,
                amount: AmountExpr::Fixed(5),
            }],
        },
    )
    .once()
}

#[test]
fn r614_11_draw_replacement_with_empty_library() {
    cr!("614.11", "121.6a", "121.4");
    let mut s = S::new(2);
    s.bf(20, P0, chars("Words of Worship", &[Enchantment]));
    s.eff(words_of_worship(1, 20));
    s.step(vec![Event::draw(P0, 1)]);
    let out = s.run();
    assert_eq!(life(&out, P0), 25);
    assert!(!out.state.player(P0).unwrap().drew_from_empty_library);
    // Without it, the draw is attempted from the empty library.
    let mut s = S::new(2);
    s.step(vec![Event::draw(P0, 1)]);
    assert!(s.run().state.player(P0).unwrap().drew_from_empty_library);
}

#[test]
fn r614_11a_replaced_draw_within_a_sequence() {
    cr!("614.11a", "121.2", "121.6b");
    let mut s = S::new(2);
    s.library(P0, 100, 3);
    s.bf(20, P0, chars("Words of Worship", &[Enchantment]));
    s.eff(words_of_worship(1, 20));
    s.step(vec![Event::draw(P0, 2)]);
    let out = s.run();
    // The first draw is replaced (life gained) before the second draw happens.
    let kinds: Vec<&str> = out
        .events()
        .iter()
        .filter_map(|e| match e {
            Event::GainLife { .. } => Some("life"),
            Event::Draw { .. } => Some("draw"),
            _ => None,
        })
        .collect();
    assert_eq!(kinds, vec!["life", "draw"]);
    assert_eq!(zone_of(&out, 100), Zone::Hand);
    assert_eq!(zone_of(&out, 101), Zone::Library);
}

#[test]
fn r614_12_examples() {
    cr!("614.12", "614.12a", "614.1c");
    // Voice of All: a token copy of it gets its own color choice as it's created.
    cr_example!("614.12", "Voice of All says");
    let mut s = S::new(2);
    s.bf(
        10,
        P0,
        Chars {
            name: "Voice of All".into(),
            types: vec![Creature],
            ..Default::default()
        },
    );
    s.eff(choose_color_on_enter(1, 10, P0));
    s.step(vec![Event::CreateTokens {
        controller: P0,
        count: 1,
        token: TokenSpec {
            copy_of: Some(10),
            ..Default::default()
        },
        by_effect: true,
    }]);
    s.script(vec![Answer::Value(OptionValue::Color(Color::Red))]);
    let out = s.run();
    assert_eq!(out.decisions.len(), 1);
    assert_eq!(out.decisions[0].kind, DecisionKind::EnterChoice);
    assert_eq!(out.decisions[0].chooser, P0);
    let tok = out.state.objects.iter().find(|o| o.token).unwrap();
    assert_eq!(tok.choices.get("color").map(String::as_str), Some("red"));
    assert_eq!(tok.chars.name, "Voice of All");

    // Yixlid Jailer + Scarwood Treefolk: the Treefolk put onto the battlefield from a
    // graveyard enters tapped (its ability is checked as it would exist there).
    cr_example!("614.12", "Yixlid Jailer says");
    let mut s = S::new(2);
    s.bf(10, P0, creature_chars("Yixlid Jailer", 2, 1));
    s.add(
        11,
        P0,
        Zone::Graveyard,
        creature_chars("Scarwood Treefolk", 3, 3),
    );
    s.eff(enters_tapped(1, 11, P0));
    s.step(vec![Event::enter(11, Zone::Graveyard, P0)]);
    let out = s.run();
    assert!(out.state.obj(11).unwrap().tapped);

    // Orb of Dreams: "Permanents enter tapped" doesn't affect itself, but affects what
    // enters later.
    cr_example!("614.12", "Orb of Dreams is an artifact");
    let mut s = S::new(2);
    s.add(10, P0, Zone::Stack, chars("Orb of Dreams", &[Artifact]));
    s.add(11, P0, Zone::Hand, chars("Forest", &[Land]));
    s.eff(Effect::static_ability(
        1,
        10,
        P0,
        Pattern::enters(ObjFilter::any()),
        Action::EnterTapped { tapped: true },
    ));
    s.step(vec![Event::resolve_permanent(10, P0)]);
    s.step(vec![Event::play_land(11, P0)]);
    let out = s.run();
    assert!(!out.state.obj(10).unwrap().tapped);
    assert!(out.state.obj(11).unwrap().tapped);
}

#[test]
fn r614_12a_choices_are_made_before_it_enters() {
    cr!("614.12a");
    let mut s = S::new(2);
    s.add(10, P0, Zone::Stack, creature_chars("Voice", 2, 2));
    s.eff(choose_color_on_enter(1, 10, P0));
    s.step(vec![Event::resolve_permanent(10, P0)]);
    let out = s.run();
    // The choice is part of the entering event itself.
    let z = entered(&out, 10);
    assert_eq!(
        z.enter.choices.get("color").map(String::as_str),
        Some("white")
    );
}

#[test]
fn r614_12a_a_choice_with_one_option_isnt_a_decision() {
    cr!("614.12a");
    ruling!(
        "Black Vise",
        "You choose one opposing player as it enters and it only affects that one player."
    );
    // Black Vise: "As this artifact enters, choose an opponent." Then a Voice of All.
    let scenario = |players: u32, answers: Vec<Answer>| {
        let mut s = S::new(players);
        s.add(10, P0, Zone::Stack, chars("Black Vise", &[Artifact]));
        s.eff(Effect::self_ability(
            1,
            10,
            P0,
            Pattern::enters(ObjFilter::this()),
            Action::EnterChoose {
                label: "opponent".into(),
                options: ChoiceSet::Opponent,
            },
        ));
        s.add(11, P0, Zone::Stack, creature_chars("Voice of All", 2, 2));
        s.eff(choose_color_on_enter(2, 11, P0));
        s.step(vec![Event::resolve_permanent(10, P0)]);
        s.step(vec![Event::resolve_permanent(11, P0)]);
        s.script(answers);
        s.run()
    };
    // Two players: the only opponent is chosen without a decision, so the scripted
    // answer goes to the color choice.
    let out = scenario(2, vec![Answer::Value(OptionValue::Color(Color::Blue))]);
    assert_eq!(out.decisions.len(), 1);
    assert_eq!(out.decisions[0].about, "color");
    assert_eq!(out.state.obj(10).unwrap().choices["opponent"], "player 1");
    assert_eq!(out.state.obj(11).unwrap().choices["color"], "blue");
    // Three players: two opponents to choose from.
    let out = scenario(
        3,
        vec![
            Answer::Value(OptionValue::Player(P2)),
            Answer::Value(OptionValue::Color(Color::Blue)),
        ],
    );
    assert_eq!(
        out.decisions[0].options,
        vec![OptionValue::Player(P1), OptionValue::Player(P2)]
    );
    assert_eq!(out.state.obj(10).unwrap().choices["opponent"], "player 2");
    assert_eq!(out.state.obj(11).unwrap().choices["color"], "blue");
}

/// Breeding Pool: "As this land enters, you may pay 2 life. If you don't, it enters
/// tapped."
pub fn breeding_pool(s: &mut S, eff: EffectId, id: ObjectId, owner: PlayerId, zone: Zone) {
    s.add(
        id,
        owner,
        zone,
        Chars {
            name: "Breeding Pool".into(),
            types: vec![Land],
            subtypes: vec!["Forest".into(), "Island".into()],
            ..Default::default()
        },
    );
    s.eff(Effect::self_ability(
        eff,
        id,
        owner,
        Pattern::enters(ObjFilter::this()),
        Action::EnterOptionalCost {
            cost: vec![Template::PayLife {
                player: PlayerExpr::You,
                amount: AmountExpr::Fixed(2),
            }],
        },
    ));
}

#[test]
fn r614_12b_combined_costs_must_be_payable() {
    cr!("614.12b", "119.4");
    let mut s = S::new(2);
    s.player(P0).life = 3;
    breeding_pool(&mut s, 1, 10, P0, Zone::Hand);
    breeding_pool(&mut s, 2, 11, P0, Zone::Graveyard);
    s.step(vec![
        Event::enter(10, Zone::Hand, P0),
        Event::enter(11, Zone::Graveyard, P0),
    ]);
    s.script(vec![yes(), yes()]);
    let out = s.run();
    // The first payment is chosen; the second can't be (3 life covers only one): no
    // decision is offered for it and it enters tapped.
    assert_eq!(out.decisions.len(), 1);
    assert_eq!(life(&out, P0), 1);
    assert!(!out.state.obj(10).unwrap().tapped);
    assert!(out.state.obj(11).unwrap().tapped);
}

#[test]
fn r614_12b_a_payment_already_made_isnt_counted_again() {
    cr!("614.12b", "119.4", "121.2");
    // "If you would draw a card, instead put a land card from your hand onto the
    // battlefield", and two draws: the Breeding Pools enter one at a time (the draws
    // do), not simultaneously, so the second payment only has to be payable after the
    // first was made: 4 life pays both.
    let mut s = S::new(2);
    s.player(P0).life = 4;
    breeding_pool(&mut s, 1, 10, P0, Zone::Hand);
    breeding_pool(&mut s, 2, 11, P0, Zone::Hand);
    s.bf(20, P0, chars("Draws to Lands", &[Enchantment]));
    s.eff(Effect::static_ability(
        3,
        20,
        P0,
        Pattern::Draw {
            player: PlayerRel::You,
            except_first_in_own_draw_step: false,
        },
        Action::ReplaceWith {
            events: vec![Template::MoveChosen {
                player: PlayerExpr::You,
                zone: Zone::Hand,
                filter: ObjFilter::typed(Land),
                count: 1,
                to: Zone::Battlefield,
            }],
        },
    ));
    s.step(vec![Event::draw(P0, 2)]);
    s.script(vec![pick_object(10), yes(), yes()]);
    let out = s.run();
    assert_eq!(out.decisions.len(), 3);
    assert_eq!(life(&out, P0), 0);
    assert!(!out.state.obj(10).unwrap().tapped);
    assert!(!out.state.obj(11).unwrap().tapped);
}

#[test]
fn r614_12c_anchor_word_choice() {
    cr!("614.12c");
    let mut s = S::new(2);
    s.add(10, P0, Zone::Stack, creature_chars("Siege Holder", 2, 2));
    s.eff(Effect::self_ability(
        1,
        10,
        P0,
        Pattern::enters(ObjFilter::this()),
        Action::EnterChoose {
            label: "anchor".into(),
            options: ChoiceSet::Labels(vec!["Khans".into(), "Dragons".into()]),
        },
    ));
    s.step(vec![Event::resolve_permanent(10, P0)]);
    s.script(vec![pick(1)]);
    let out = s.run();
    assert_eq!(
        out.state
            .obj(10)
            .unwrap()
            .choices
            .get("anchor")
            .map(String::as_str),
        Some("Dragons")
    );
    assert_eq!(out.decisions[0].options.len(), 2);
}

#[test]
fn r614_13a_cant_choose_objects_entering_at_the_same_time() {
    cr!("614.13", "614.13a");
    cr_example!("614.13a", "Sutured Ghoul says");
    let mut s = S::new(2);
    s.add(
        10,
        P0,
        Zone::Graveyard,
        creature_chars("Sutured Ghoul", 0, 0),
    );
    s.add(
        11,
        P0,
        Zone::Graveyard,
        creature_chars("Runeclaw Bear", 2, 2),
    );
    s.add(12, P0, Zone::Graveyard, creature_chars("Hill Giant", 3, 3));
    s.eff(Effect::self_ability(
        1,
        10,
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
    s.step(vec![
        Event::enter(10, Zone::Graveyard, P0),
        Event::enter(11, Zone::Graveyard, P0),
    ]);
    s.script(vec![Answer::Indices(vec![0])]);
    let out = s.run();
    assert_eq!(out.decisions.len(), 1);
    assert_eq!(out.decisions[0].options, vec![OptionValue::Object(12)]);
    assert_eq!(zone_of(&out, 12), Zone::Exile);
    assert_eq!(zone_of(&out, 11), Zone::Battlefield);
    assert_eq!(zone_of(&out, 10), Zone::Battlefield);
}

pub fn devour(eff: EffectId, source: ObjectId, n: u32) -> Effect {
    Effect::self_ability(
        eff,
        source,
        P0,
        Pattern::enters(ObjFilter::this()),
        Action::EnterMoveChosen {
            filter: ObjFilter::typed(Creature).controlled_by(PlayerRel::You),
            from: Zone::Battlefield,
            to: Zone::Graveyard,
            cause: Cause::Sacrifice,
            min: 0,
            max: None,
            counters_each: Some(("+1/+1".into(), n)),
        },
    )
}

#[test]
fn r614_13a_the_same_object_cant_be_chosen_for_two_effects() {
    cr!("614.13a");
    cr_example!("614.13a", "Jund (a plane card)");
    for (answers, counters) in [
        (vec![pick_effect(1), Answer::Indices(vec![0])], 3), // devour 3 first, sacrifice the Bear
        (vec![pick_effect(2), Answer::Indices(vec![0])], 5), // devour 5 first, sacrifice the Bear
        (vec![pick_effect(1), Answer::Indices(vec![])], 0),  // sacrifice nothing
    ] {
        let mut s = S::new(2);
        s.creature(11, P0, "Runeclaw Bear", 2, 2);
        s.add(
            10,
            P0,
            Zone::Stack,
            creature_chars("Thunder-Thrash Elder", 1, 1),
        );
        s.eff(devour(1, 10, 3));
        s.eff(devour(2, 10, 5)); // "it gains devour 5"
        s.step(vec![Event::resolve_permanent(10, P0)]);
        s.script(answers);
        let out = s.run();
        let elder = out.state.obj(10).unwrap();
        assert_eq!(
            elder.counters.get("+1/+1").copied().unwrap_or(0),
            counters,
            "{:?}",
            out.decisions
        );
        // Whatever the order, the Bear is offered at most once.
        let offered = out
            .decisions
            .iter()
            .filter(|d| d.options.contains(&OptionValue::Object(11)))
            .count();
        assert!(offered <= 1 || counters == 0);
    }
}

#[test]
fn r614_13a_creatures_entering_together_cant_share_a_devoured_creature() {
    cr!("614.13a", "702.82a");
    ruling!(
        "Thunder-Thrash Elder",
        "the creature with devour can't devour that other creature"
    );
    ruling!(
        "Thunder-Thrash Elder",
        "A creature you already control can be devoured by only one of them"
    );
    // Two Thunder-Thrash Elders (devour 3) enter at the same time: neither can devour
    // the other, and the Bear the first one devours isn't offered to the second.
    let mut s = S::new(2);
    s.creature(11, P0, "Runeclaw Bear", 2, 2);
    s.creature(12, P0, "Hill Giant", 3, 3);
    for (eff, id) in [(1, 10), (2, 13)] {
        s.add(
            id,
            P0,
            Zone::Graveyard,
            creature_chars("Thunder-Thrash Elder", 1, 1),
        );
        s.eff(devour(eff, id, 3));
    }
    s.step(vec![
        Event::enter(10, Zone::Graveyard, P0),
        Event::enter(13, Zone::Graveyard, P0),
    ]);
    s.script(vec![Answer::Indices(vec![0]), Answer::Indices(vec![0])]);
    let out = s.run();
    assert_eq!(
        out.decisions[0].options,
        vec![OptionValue::Object(11), OptionValue::Object(12)]
    );
    assert_eq!(out.decisions[1].options, vec![OptionValue::Object(12)]);
    for (id, zone) in [
        (10, Zone::Battlefield),
        (13, Zone::Battlefield),
        (11, Zone::Graveyard),
        (12, Zone::Graveyard),
    ] {
        assert_eq!(zone_of(&out, id), zone);
    }
    for id in [10, 13] {
        assert_eq!(out.state.obj(id).unwrap().counters["+1/+1"], 3);
    }
}

#[test]
fn creatures_devoured_by_permanents_entering_together_are_sacrificed_at_the_same_time() {
    cr!("614.13a", "702.82a");
    ruling!(
        "Thunder-Thrash Elder",
        "All creatures devoured this way are sacrificed at the same time."
    );
    // Found by nversion-replacement-2: the reference sacrificed each Elder's creatures in
    // a step of its own (its reading 3), against the ruling. Two Elders enter together,
    // each devouring one creature: both are sacrificed in one group, then the Elders
    // enter together.
    let mut s = S::new(2);
    s.creature(11, P0, "Runeclaw Bear", 2, 2);
    s.creature(12, P0, "Hill Giant", 3, 3);
    for (eff, id) in [(1, 10), (2, 13)] {
        s.add(
            id,
            P0,
            Zone::Graveyard,
            creature_chars("Thunder-Thrash Elder", 1, 1),
        );
        s.eff(devour(eff, id, 3));
    }
    s.step(vec![
        Event::enter(10, Zone::Graveyard, P0),
        Event::enter(13, Zone::Graveyard, P0),
    ]);
    s.script(vec![Answer::Indices(vec![0]), Answer::Indices(vec![0])]);
    let out = s.run();
    let groups: Vec<Vec<ObjectId>> = out
        .groups
        .iter()
        .map(|g| {
            let mut v: Vec<ObjectId> = g
                .iter()
                .filter_map(|e| match e {
                    Event::ZoneChange(z) => Some(z.object),
                    _ => None,
                })
                .collect();
            v.sort();
            v
        })
        .collect();
    assert_eq!(groups, vec![vec![11, 12], vec![10, 13]]);
}

#[test]
fn r614_13b_library_cards_entering_are_not_exiled() {
    cr!("614.13b", "614.12a");
    cr_example!("614.13b", "Ashiok, Wicked Manipulator has");
    let mut s = S::new(2);
    breeding_pool(&mut s, 1, 10, P0, Zone::Library);
    s.library(P0, 100, 3);
    s.bf(20, P0, chars("Ashiok, Wicked Manipulator", &[Planeswalker]));
    // "If you would pay life while your library has at least that many cards in it,
    // exile that many cards from the top of your library instead."
    s.eff(
        Effect::static_ability(
            2,
            20,
            P0,
            Pattern::PayLife {
                player: PlayerRel::You,
            },
            Action::ReplaceWith {
                events: vec![Template::ExileTop {
                    player: PlayerExpr::You,
                    count: AmountExpr::EventAmount,
                }],
            },
        )
        .when(Condition::YourLibraryAtLeastEventAmount),
    );
    s.step(vec![Event::enter(10, Zone::Library, P0)]);
    s.script(vec![yes()]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Battlefield);
    assert_eq!(zone_of(&out, 100), Zone::Exile);
    assert_eq!(zone_of(&out, 101), Zone::Exile);
    assert_eq!(zone_of(&out, 102), Zone::Library);
    assert_eq!(life(&out, P0), 20);
    // Reading (README): the payment was made, as replaced, so the land isn't tapped.
    assert!(!out.state.obj(10).unwrap().tapped);
}

#[test]
fn r614_15_self_replacement_effects_apply_first() {
    cr!("614.15", "616.1a");
    // A spell (object 50): "Destroy target creature. If it would be put into a
    // graveyard this way, put it on top of its owner's library instead." With Rest in
    // Peace out, the self-replacement must be applied first; Rest in Peace then no
    // longer applies.
    let mut s = S::new(2);
    s.creature(10, P1, "Bear", 2, 2);
    s.add(50, P0, Zone::Stack, chars("Spell", &[Sorcery]));
    let rip = rest_in_peace(&mut s, 1, 20, P1);
    let mut own = Effect::resolved(
        2,
        Some(50),
        P0,
        Pattern::to_graveyard(ObjFilter::any()),
        Action::ChangeDestination {
            to: Zone::Library,
            counters: Default::default(),
        },
    );
    own.origin = Origin::SelfReplacement { spell: 50 };
    own.timestamp = 99;
    s.eff(own);
    let Event::ZoneChange(mut z) = Event::destroy(10) else {
        unreachable!()
    };
    z.produced_by = Some(50);
    s.step(vec![Event::ZoneChange(z)]);
    // Another creature dies by something else: the self-replacement doesn't apply.
    s.creature(11, P1, "Other", 1, 1);
    s.step(vec![Event::destroy(11)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Library);
    assert_eq!(out.applications[0].effect, 2);
    assert_eq!(out.applications[0].rule, "616.1a");
    assert!(out.decisions.is_empty());
    assert_eq!(zone_of(&out, 11), Zone::Exile);
    assert_eq!(out.applications[1].effect, rip);
}

#[test]
fn r614_16_tokens_and_counters_from_replacement_effects() {
    cr!("614.16");
    // Kalitas-like: "If a nontoken creature an opponent controls would die, instead
    // exile that card and create a 2/2 black Zombie creature token." With Doubling
    // Season, the token creation (by a replacement effect) is doubled.
    let mut s = S::new(2);
    s.creature(10, P1, "Bear", 2, 2);
    s.bf(20, P0, creature_chars("Kalitas", 3, 4));
    s.eff(Effect::static_ability(
        1,
        20,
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
    ));
    doubling_season(&mut s, 2, 21, P0);
    s.step(vec![Event::destroy(10)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 10), Zone::Exile);
    let zombies = out
        .state
        .objects
        .iter()
        .filter(|o| o.token && o.zone == Zone::Battlefield && o.controller == Some(P0))
        .count();
    assert_eq!(zombies, 2);

    // Counters put as a cost aren't put by an effect: not doubled.
    let mut s = S::new(2);
    s.bf(10, P0, chars("Planeswalker", &[Planeswalker]));
    doubling_season(&mut s, 2, 21, P0);
    s.step(vec![Event::PutCounters {
        target: Target::Object(10),
        counter: "loyalty".into(),
        amount: 1,
        by_effect: false,
        by: None,
        parts: vec![],
    }]);
    s.step(vec![Event::put_counters(Target::Object(10), "loyalty", 1)]);
    let out = s.run();
    assert_eq!(out.state.obj(10).unwrap().counters["loyalty"], 3);

    // Once another replacement effect ("that many plus one ... instead") has changed how
    // many are put, that effect puts them, and they are: (1 + 1) x 2.
    let mut s = S::new(2);
    s.bf(10, P0, chars("Planeswalker", &[Planeswalker]));
    s.bf(20, P0, creature_chars("Pir", 1, 1));
    doubling_season(&mut s, 2, 21, P0);
    s.eff(Effect::static_ability(
        1,
        20,
        P0,
        Pattern::counters(RecipientFilter::any(), None),
        Action::ModifyCount {
            multiply: 1,
            divide: 1,
            add: 1,
        },
    ));
    s.step(vec![Event::PutCounters {
        target: Target::Object(10),
        counter: "loyalty".into(),
        amount: 1,
        by_effect: false,
        by: None,
        parts: vec![],
    }]);
    let out = s.run();
    assert_eq!(out.state.obj(10).unwrap().counters["loyalty"], 4);
}

#[test]
fn r614_17c_an_event_that_cant_happen_is_modified_only_by_self_replacements() {
    cr!("614.17", "614.17c", "119.7");
    // "If you would gain life, draw that many cards instead" can't modify a life gain
    // that can't happen.
    let mut s = S::new(2);
    s.library(P0, 100, 3);
    s.bf(20, P0, chars("Lifegain to Draws", &[Enchantment]));
    s.eff(Effect::static_ability(
        1,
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
    ));
    s.bf(21, P1, chars("No Gaining", &[Enchantment]));
    s.restrict(Restriction {
        id: 9,
        name: "can't gain life".into(),
        source: Some(21),
        controller: P1,
        origin: Origin::Static {
            self_only: false,
            zones: vec![Zone::Battlefield],
        },
        pattern: Pattern::GainLife {
            player: PlayerRel::Opponent,
        },
    });
    s.step(vec![Event::GainLife {
        player: P0,
        amount: 2,
        source: None,
    }]);
    let out = s.run();
    assert!(out.applications.is_empty());
    assert_eq!(life(&out, P0), 20);
    assert_eq!(out.state.player(P0).unwrap().library.len(), 3);
    assert_eq!(out.ignored.len(), 1);
}

#[test]
fn r614_17_an_instruction_that_cant_happen_does_nothing() {
    cr!("614.17");
    // "Players can't create tokens": a token creation is stopped as a whole, no token
    // enters.
    let mut s = S::new(2);
    s.bf(21, P1, chars("No Tokens", &[Enchantment]));
    s.restrict(Restriction {
        id: 9,
        name: "players can't create tokens".into(),
        source: Some(21),
        controller: P1,
        origin: Origin::Static {
            self_only: false,
            zones: vec![Zone::Battlefield],
        },
        pattern: Pattern::CreateTokens {
            controller: PlayerRel::Any,
        },
    });
    s.step(vec![Event::CreateTokens {
        controller: P0,
        count: 2,
        token: TokenSpec {
            chars: creature_chars("Soldier", 1, 1),
            ..Default::default()
        },
        by_effect: true,
    }]);
    let out = s.run();
    assert!(out.state.objects.iter().all(|o| !o.token));
    assert!(out.groups.is_empty());
    assert_eq!(out.ignored.len(), 1);
}

#[test]
fn r120_3_results_of_damage_dealt() {
    cr!("120.3a", "120.3c", "120.3e", "120.3f", "120.3h", "120.4c");
    // One source deals damage to a player, a creature, a planeswalker and a battle at
    // once: the damage and its results happen together.
    let mut s = S::new(2);
    s.creature(10, P0, "Source", 9, 9);
    s.creature(11, P1, "Creature", 4, 4);
    s.bf(12, P1, chars("Planeswalker", &[Planeswalker]));
    s.obj(12).counters.insert("loyalty".into(), 5);
    s.bf(13, P1, chars("Battle", &[Battle]));
    s.obj(13).counters.insert("defense".into(), 5);
    s.step(vec![
        Event::damage(10, Target::Player(P1), 1),
        Event::damage(10, Target::Object(11), 2),
        Event::damage(10, Target::Object(12), 3),
        Event::damage(10, Target::Object(13), 4),
    ]);
    let out = s.run();
    assert_eq!(out.groups.len(), 1);
    assert_eq!(out.groups[0].len(), 8);
    assert_eq!(life(&out, P1), 19);
    assert_eq!(out.state.obj(11).unwrap().damage, 2);
    assert_eq!(out.state.obj(12).unwrap().counters["loyalty"], 2);
    assert_eq!(out.state.obj(13).unwrap().counters["defense"], 1);

    // A creature destroyed at the same time as it's dealt damage is dealt it: a
    // lifelink source's controller gains that life.
    let mut s = S::new(2);
    s.creature(10, P0, "Lifelinker", 3, 3);
    s.obj(10).chars.keywords = vec!["lifelink".into()];
    s.creature(11, P1, "Destroyed", 4, 4);
    s.step(vec![
        Event::destroy(11),
        Event::damage(10, Target::Object(11), 3),
    ]);
    let out = s.run();
    assert_eq!(damage_dealt(&out), vec![(10, Target::Object(11), 3)]);
    assert_eq!(zone_of(&out, 11), Zone::Graveyard);
    assert_eq!(life(&out, P0), 23);
}

#[test]
fn r122_1_counters_that_create_replacement_effects() {
    cr!("122.1c", "122.1d", "122.1h", "615.1a");
    let mut s = S::new(2);
    // Stun: "If a permanent with a stun counter on it would become untapped, instead
    // remove a stun counter from it."
    s.creature(10, P0, "Stunned", 2, 2);
    s.obj(10).tapped = true;
    s.obj(10).counters.insert("stun".into(), 1);
    s.eff(Effect::self_ability(
        1,
        10,
        P0,
        Pattern::Untap {
            object: ObjFilter {
                has_counter: Some("stun".into()),
                ..ObjFilter::this()
            },
        },
        Action::ReplaceWith {
            events: vec![Template::RemoveCounters {
                on: RecipientExpr::Object(ObjExpr::Source),
                counter: "stun".into(),
                amount: AmountExpr::Fixed(1),
            }],
        },
    ));
    // Finality: "If this permanent would be put into a graveyard from the battlefield,
    // exile it instead."
    s.creature(11, P0, "Final", 2, 2);
    s.eff(Effect::self_ability(
        2,
        11,
        P0,
        Pattern::dies(ObjFilter::this()),
        exile_instead(),
    ));
    // Shield: "If this permanent would be destroyed as the result of an effect, instead
    // remove a shield counter from it" and "If damage would be dealt to this permanent,
    // prevent that damage and remove a shield counter from it."
    s.creature(12, P0, "Shielded", 2, 2);
    s.obj(12).counters.insert("shield".into(), 2);
    let remove = vec![Template::RemoveCounters {
        on: RecipientExpr::Object(ObjExpr::Is(12)),
        counter: "shield".into(),
        amount: AmountExpr::Fixed(1),
    }];
    s.eff(Effect::self_ability(
        3,
        12,
        P0,
        Pattern::destroyed_by_effect(ObjFilter {
            has_counter: Some("shield".into()),
            ..ObjFilter::this()
        }),
        Action::ReplaceWith {
            events: remove.clone(),
        },
    ));
    s.eff(Effect::self_ability(
        4,
        12,
        P0,
        Pattern::damage(
            ObjFilter::any(),
            RecipientFilter::object(ObjFilter {
                has_counter: Some("shield".into()),
                ..ObjFilter::this()
            }),
        ),
        Action::Prevent {
            amount: PreventAmount::All,
            then: remove,
        },
    ));
    s.creature(30, P1, "Hitter", 3, 3);
    s.step(vec![Event::Untap { object: 10 }]);
    s.step(vec![Event::Untap { object: 10 }]);
    s.step(vec![Event::dies_sba(11)]);
    s.step(vec![Event::destroy(12)]);
    s.step(vec![Event::damage(30, Target::Object(12), 3)]);
    // No counters left: destroyed by an effect, nothing replaces it.
    s.step(vec![Event::destroy(12)]);
    let out = s.run();
    assert!(!out.state.obj(10).unwrap().tapped);
    assert_eq!(out.state.obj(10).unwrap().counters["stun"], 0);
    assert_eq!(zone_of(&out, 11), Zone::Exile);
    assert_eq!(zone_of(&out, 12), Zone::Graveyard);
    assert!(damage_dealt(&out).is_empty());
}

#[test]
fn r122_1c_a_shield_counter_doesnt_stop_state_based_destruction() {
    cr!("122.1c", "704.5g");
    ruling!(
        "Protection Magic",
        "A creature with a shield counter on it may still be destroyed by state-based actions if it has damage marked on it equal to its toughness or has been dealt unpreventable damage by a source with deathtouch."
    );
    // Found by nversion-replacement-2: the reference gave lethal damage's destruction as
    // `destroy`, which the shield counter's "destroyed as the result of an effect"
    // replaced. A regeneration shield still replaces it (CR 701.19a).
    let mut s = S::new(2);
    s.creature(12, P0, "Shielded", 2, 2);
    s.obj(12).counters.insert("shield".into(), 1);
    s.eff(Effect::self_ability(
        3,
        12,
        P0,
        Pattern::destroyed_by_effect(ObjFilter {
            has_counter: Some("shield".into()),
            ..ObjFilter::this()
        }),
        Action::ReplaceWith {
            events: vec![Template::RemoveCounters {
                on: RecipientExpr::Object(ObjExpr::Is(12)),
                counter: "shield".into(),
                amount: AmountExpr::Fixed(1),
            }],
        },
    ));
    s.creature(13, P0, "Regenerating", 2, 2);
    s.eff(
        Effect::resolved(
            4,
            None,
            P0,
            Pattern::destroyed(ObjFilter::is(13)),
            Action::Regenerate,
        )
        .once(),
    );
    s.step(vec![Event::destroy_sba(12), Event::destroy_sba(13)]);
    let out = s.run();
    assert_eq!(zone_of(&out, 12), Zone::Graveyard);
    assert_eq!(zone_of(&out, 13), Zone::Battlefield);
}

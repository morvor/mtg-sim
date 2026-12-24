//! Rulings of draw replacements: Laboratory Maniac, Notion Thief, Underrealm Lich, the
//! "Words of" cycle.

use crate::common::*;

/// Laboratory Maniac: "If you would draw a card while your library has no cards in it,
/// you win the game instead."
pub fn lab_maniac(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) -> EffectId {
    s.creature(id, controller, "Laboratory Maniac", 2, 2);
    s.eff(
        Effect::static_ability(
            eff,
            id,
            controller,
            Pattern::Draw {
                player: PlayerRel::You,
                except_first_in_own_draw_step: false,
            },
            Action::ReplaceWith {
                events: vec![Template::WinGame {
                    player: PlayerExpr::You,
                }],
            },
        )
        .when(Condition::YourLibraryEmpty),
    )
}

/// Notion Thief: "If an opponent would draw a card except the first one they draw in
/// each of their draw steps, instead that player skips that draw and you draw a card."
pub fn notion_thief(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) -> EffectId {
    s.creature(id, controller, "Notion Thief", 3, 1);
    s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        Pattern::Draw {
            player: PlayerRel::Opponent,
            except_first_in_own_draw_step: true,
        },
        Action::ReplaceWith {
            events: vec![Template::Draw {
                player: PlayerExpr::You,
                count: AmountExpr::Fixed(1),
            }],
        },
    ))
}

/// Underrealm Lich: "If you would draw a card, instead look at the top three cards of
/// your library, then put one into your hand and the rest into your graveyard."
fn lich(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) -> EffectId {
    s.creature(id, controller, "Underrealm Lich", 4, 3);
    s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        Pattern::Draw {
            player: PlayerRel::You,
            except_first_in_own_draw_step: false,
        },
        Action::ReplaceWith {
            events: vec![Template::LookAtTopPutOneInHand {
                player: PlayerExpr::You,
                count: 3,
            }],
        },
    ))
}

fn hand(out: &Outcome, p: PlayerId) -> Vec<ObjectId> {
    let mut v: Vec<ObjectId> = out
        .state
        .objects
        .iter()
        .filter(|o| o.owner == p && o.zone == Zone::Hand)
        .map(|o| o.id)
        .collect();
    v.sort();
    v
}

fn draws(out: &Outcome) -> Vec<PlayerId> {
    out.events()
        .into_iter()
        .filter_map(|e| match e {
            Event::Draw { player, .. } => Some(*player),
            _ => None,
        })
        .collect()
}

#[test]
fn laboratory_maniac_cant_win_but_draw_still_replaced() {
    cr!("614.6", "121.4", "614.11");
    ruling!("Laboratory Maniac", "The draw was still replaced.");
    let mut s = S::new(2);
    lab_maniac(&mut s, 1, 20, P0);
    s.player(P0).cant_win = true;
    s.step(vec![Event::draw(P0, 1)]);
    let out = s.run();
    let p = out.state.player(P0).unwrap();
    assert!(!p.won);
    assert!(!p.drew_from_empty_library);
    assert_eq!(out.ignored.len(), 1);

    // With cards in the library, it's a normal draw.
    let mut s = S::new(2);
    lab_maniac(&mut s, 1, 20, P0);
    s.library(P0, 100, 1);
    s.step(vec![Event::draw(P0, 1)]);
    s.step(vec![Event::draw(P0, 1)]);
    let out = s.run();
    assert_eq!(hand(&out, P0), vec![100]);
    assert!(out.state.player(P0).unwrap().won);
}

#[test]
fn laboratory_maniac_each_player_draws_in_turn_order() {
    cr!("121.2c", "104.1", "101.4");
    ruling!(
        "Laboratory Maniac",
        "first the player whose turn it is draws that many cards"
    );
    let mut s = S::new(2);
    s.input.state.active_player = P1;
    lab_maniac(&mut s, 1, 20, P0);
    lab_maniac(&mut s, 2, 21, P1);
    s.library(P1, 100, 1);
    // "Each player draws two cards": P1 (active) draws 100, then would draw from an
    // empty library and wins; the game is over before P0 draws.
    s.step(vec![Event::draw(P0, 2), Event::draw(P1, 2)]);
    let out = s.run();
    assert!(out.state.player(P1).unwrap().won);
    assert!(!out.state.player(P0).unwrap().won);
    assert_eq!(hand(&out, P1), vec![100]);
}

#[test]
fn notion_thief_other_instructions_still_happen() {
    cr!("614.6", "614.1a");
    ruling!("Notion Thief", "that opponent still discards a card");
    let mut s = S::new(2);
    notion_thief(&mut s, 1, 20, P0);
    s.library(P0, 100, 2);
    s.library(P1, 200, 2);
    s.add(210, P1, Zone::Hand, chars("In Hand", &[Sorcery]));
    s.step(vec![Event::draw(P1, 1)]);
    s.step(vec![Event::Discard {
        player: P1,
        filter: ObjFilter::any(),
        count: 1,
    }]);
    let out = s.run();
    assert_eq!(draws(&out), vec![P0]);
    assert_eq!(hand(&out, P0), vec![100]);
    assert_eq!(zone_of(&out, 210), Zone::Graveyard);
}

#[test]
fn notion_thief_first_draw_in_their_draw_step() {
    cr!("614.1a", "121.1");
    ruling!("Narset, Parter of Veils", "that draw didn't happen");
    let mut s = S::new(2);
    notion_thief(&mut s, 1, 20, P0);
    s.library(P0, 100, 2);
    s.library(P1, 200, 3);
    s.input.state.active_player = P1;
    s.step(vec![Event::BeginStep {
        player: P1,
        step: Step::Draw,
    }]);
    s.step(vec![Event::draw(P1, 1)]);
    s.step(vec![Event::draw(P1, 1)]);
    let out = s.run();
    assert_eq!(draws(&out), vec![P1, P0]);

    // README reading 13: a draw another effect replaced isn't "the first one they
    // draw". P1's first draw becomes 5 life (P1's "the next time you would draw a card
    // this turn, you gain 5 life instead"); P1's next draw is still the first one
    // drawn, which Notion Thief leaves alone.
    let mut s = S::new(2);
    notion_thief(&mut s, 1, 20, P0);
    s.library(P0, 100, 2);
    s.library(P1, 200, 3);
    s.input.state.active_player = P1;
    s.eff(
        Effect::resolved(
            2,
            None,
            P1,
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
        .once(),
    );
    s.step(vec![Event::BeginStep {
        player: P1,
        step: Step::Draw,
    }]);
    s.step(vec![Event::draw(P1, 1)]);
    s.step(vec![Event::draw(P1, 1)]);
    s.step(vec![Event::draw(P1, 1)]);
    let out = s.run();
    assert_eq!(life(&out, P1), 25);
    assert_eq!(draws(&out), vec![P1, P0]);
}

/// README reading 13, this reference's inference from CR 121.1 and 121.4: "the first one they
/// draw" is the first card drawn, which an attempted draw from an empty library isn't.
#[test]
fn notion_thief_an_attempted_draw_isnt_the_first_card_drawn() {
    cr!("121.1", "121.4", "614.11");
    let mut s = S::new(2);
    notion_thief(&mut s, 1, 20, P0);
    s.library(P0, 100, 2);
    s.input.state.active_player = P1;
    s.add(200, P1, Zone::Graveyard, chars("Card", &[Sorcery]));
    s.add(201, P1, Zone::Graveyard, chars("Card", &[Sorcery]));
    s.step(vec![Event::BeginStep {
        player: P1,
        step: Step::Draw,
    }]);
    // P1 attempts to draw from an empty library.
    s.step(vec![Event::draw(P1, 1)]);
    // Two cards are put into it, and P1 would draw two more times.
    for id in [201, 200] {
        s.step(vec![Event::zone_change(
            id,
            Zone::Graveyard,
            Zone::Library,
            Cause::Effect,
        )]);
    }
    s.step(vec![Event::draw(P1, 2)]);
    let out = s.run();
    assert!(out.state.player(P1).unwrap().drew_from_empty_library);
    // The first card P1 draws in the step is theirs, the next draw is Notion Thief's.
    assert_eq!(draws(&out), vec![P1, P1, P0]);
    assert_eq!(hand(&out, P1), vec![200]);
    assert_eq!(zone_of(&out, 201), Zone::Library);
    assert_eq!(out.applied(), vec![1]);
    assert_eq!(out.state.player(P1).unwrap().cards_drawn_this_step, 1);
}

#[test]
fn notion_thief_two_of_them() {
    cr!("614.5", "616.1", "616.2");
    ruling!(
        "Notion Thief",
        "that player chooses one of the applicable Notion Thief effects to apply"
    );
    ruling!(
        "Notion Thief",
        "it really will be that player who draws a card"
    );
    let mut s = S::new(2);
    notion_thief(&mut s, 1, 20, P0);
    notion_thief(&mut s, 2, 21, P1);
    s.library(P0, 100, 2);
    s.library(P1, 200, 2);
    s.step(vec![Event::draw(P1, 1)]);
    let out = s.run();
    assert_eq!(out.applied(), vec![1, 2]);
    assert_eq!(draws(&out), vec![P1]);

    // Three players: P2's draw → P0's Thief (P2 chooses between P0's and P1's) → P0
    // draws → P1's Thief applies → P1 draws; each effect applied once.
    let mut s = S::new(3);
    notion_thief(&mut s, 1, 20, P0);
    notion_thief(&mut s, 2, 21, P1);
    for (p, first) in [(P0, 100), (P1, 200), (P2, 300)] {
        s.library(p, first, 2);
    }
    s.step(vec![Event::draw(P2, 1)]);
    s.script(vec![pick_effect(1)]);
    let out = s.run();
    assert_eq!(out.decisions[0].chooser, P2);
    assert_eq!(out.applied(), vec![1, 2]);
    assert_eq!(draws(&out), vec![P1]);
}

#[test]
fn underrealm_lich_rulings() {
    cr!("614.11", "614.11a", "121.2", "121.5");
    ruling!("Underrealm Lich", "you'll look at the top three cards of your library, put one into your hand, put the other two into your graveyard, and then repeat the process");
    ruling!(
        "Underrealm Lich",
        "applies even if you have fewer than three cards in your library"
    );
    let mut s = S::new(2);
    lich(&mut s, 1, 20, P0);
    s.library(P0, 100, 6);
    s.step(vec![Event::draw(P0, 2)]);
    s.script(vec![pick_object(101), pick_object(105)]);
    let out = s.run();
    assert_eq!(out.decisions.len(), 2);
    assert_eq!(
        out.decisions[1].options,
        vec![
            OptionValue::Object(103),
            OptionValue::Object(104),
            OptionValue::Object(105)
        ]
    );
    assert_eq!(hand(&out, P0), vec![101, 105]);
    for c in [100, 102, 103, 104] {
        assert_eq!(zone_of(&out, c), Zone::Graveyard);
    }
    assert!(draws(&out).is_empty());

    // Two cards left: one to hand, one to the graveyard.
    let mut s = S::new(2);
    lich(&mut s, 1, 20, P0);
    s.library(P0, 100, 2);
    s.step(vec![Event::draw(P0, 1)]);
    let out = s.run();
    assert_eq!(hand(&out, P0), vec![100]);
    assert_eq!(zone_of(&out, 101), Zone::Graveyard);
}

#[test]
fn underrealm_lich_empty_library() {
    cr!("614.11", "121.4");
    ruling!("Underrealm Lich", "If you have no cards in your library, you can't lose the game for trying to draw a card from an empty library.");
    let mut s = S::new(2);
    lich(&mut s, 1, 20, P0);
    s.step(vec![Event::draw(P0, 1)]);
    let out = s.run();
    assert!(!out.state.player(P0).unwrap().drew_from_empty_library);
}

#[test]
fn underrealm_lich_and_rest_in_peace() {
    cr!("616.2", "614.6");
    // The "rest into your graveyard" part is a zone change Rest in Peace replaces.
    let mut s = S::new(2);
    lich(&mut s, 1, 20, P0);
    rest_in_peace(&mut s, 2, 21, P1);
    s.library(P0, 100, 3);
    s.step(vec![Event::draw(P0, 1)]);
    let out = s.run();
    assert_eq!(hand(&out, P0), vec![100]);
    assert_eq!(zone_of(&out, 101), Zone::Exile);
    assert_eq!(zone_of(&out, 102), Zone::Exile);
}

fn words(eff: EffectId, source: ObjectId, events: Vec<Template>) -> Effect {
    Effect::resolved(
        eff,
        Some(source),
        P0,
        Pattern::Draw {
            player: PlayerRel::You,
            except_first_in_own_draw_step: false,
        },
        Action::ReplaceWith { events },
    )
    .once()
}

#[test]
fn words_cycle_choose_which_to_use_for_each_draw() {
    cr!("616.1", "616.1e", "614.11a");
    ruling!("Words of Wind", "If multiple Words have been used prior to drawing a card, then you can choose which one to apply (and use up) each time you draw a card.");
    ruling!("Words of War", "If multiple Words have been used prior to drawing a card, then you can choose which one to apply (and use up) each time you draw a card.");
    ruling!("Words of Waste", "If multiple Words have been used prior to drawing a card, then you can choose which one to apply (and use up) each time you draw a card.");
    ruling!("Words of Wilding", "If multiple Words have been used prior to drawing a card, then you can choose which one to apply (and use up) each time you draw a card.");
    ruling!("Words of Worship", "If multiple Words have been used prior to drawing a card, then you can choose which one to apply (and use up) each time you draw a card.");
    let mut s = S::new(2);
    s.library(P0, 100, 3);
    for (id, name) in [
        (20, "Words of Wind"),
        (21, "Words of War"),
        (22, "Words of Waste"),
        (23, "Words of Wilding"),
        (24, "Words of Worship"),
    ] {
        s.bf(id, P0, chars(name, &[Enchantment]));
    }
    s.creature(30, P0, "Mine", 1, 1);
    s.creature(31, P1, "Theirs", 1, 1);
    s.add(32, P1, Zone::Hand, chars("Their Card", &[Sorcery]));
    // Words of Wind: "each player returns a permanent they control to its owner's hand".
    s.eff(words(
        1,
        20,
        vec![Template::ForEach {
            players: PlayersExpr::Each,
            template: Box::new(Template::MoveChosen {
                player: PlayerExpr::Each,
                zone: Zone::Battlefield,
                filter: ObjFilter::any(),
                count: 1,
                to: Zone::Hand,
            }),
        }],
    ));
    // Words of War: "this enchantment deals 2 damage to any target".
    s.eff(words(
        2,
        21,
        vec![Template::Damage {
            source: ObjExpr::Source,
            to: RecipientExpr::ChooseAny,
            amount: AmountExpr::Fixed(2),
        }],
    ));
    // Words of Waste: "each opponent discards a card".
    s.eff(words(
        3,
        22,
        vec![Template::ForEach {
            players: PlayersExpr::EachOpponent,
            template: Box::new(Template::Discard {
                player: PlayerExpr::Each,
                filter: ObjFilter::any(),
                count: 1,
            }),
        }],
    ));
    // Words of Wilding: "create a 2/2 green Bear creature token".
    s.eff(words(
        4,
        23,
        vec![Template::CreateTokens {
            controller: PlayerExpr::You,
            count: AmountExpr::Fixed(1),
            token: TokenSpec {
                chars: creature_chars("Bear", 2, 2),
                ..Default::default()
            },
        }],
    ));
    // Words of Worship: "you gain 5 life".
    s.eff(words(
        5,
        24,
        vec![Template::GainLife {
            player: PlayerExpr::You,
            amount: AmountExpr::Fixed(5),
        }],
    ));
    // Six draws: five replaced (in the order chosen), the last one real.
    s.step(vec![Event::draw(P0, 6)]);
    s.script(vec![
        pick_effect(5),
        pick_effect(3),
        pick_effect(2),
        Answer::Value(OptionValue::Target(Target::Player(P1))),
        pick_effect(4),
        // Words of Wind: P0 picks among its permanents (the five Words, its creature
        // and the Bear); P1 has only its creature.
        pick_object(30),
    ]);
    let out = s.run();
    assert_eq!(out.applied(), vec![5, 3, 2, 4, 1]);
    assert_eq!(life(&out, P0), 25);
    assert_eq!(life(&out, P1), 18);
    assert_eq!(zone_of(&out, 32), Zone::Graveyard);
    assert_eq!(zone_of(&out, 30), Zone::Hand);
    assert_eq!(zone_of(&out, 31), Zone::Hand);
    assert_eq!(hand(&out, P0), vec![30, 100]);
    assert!(out.effects.iter().all(|e| e.uses == Some(0)));
}

/// Thought Reflection: "If you would draw a card, draw two cards instead."
fn thought_reflection(s: &mut S, eff: EffectId, id: ObjectId, controller: PlayerId) -> EffectId {
    s.bf(id, controller, chars("Thought Reflection", &[Enchantment]));
    s.eff(Effect::static_ability(
        eff,
        id,
        controller,
        Pattern::Draw {
            player: PlayerRel::You,
            except_first_in_own_draw_step: false,
        },
        Action::ReplaceWith {
            events: vec![Template::Draw {
                player: PlayerExpr::You,
                count: AmountExpr::Fixed(2),
            }],
        },
    ))
}

#[test]
fn thought_reflection_doubles_each_draw_once() {
    cr!("614.5", "121.2", "614.11a");
    ruling!(
        "Thought Reflection",
        "Thought Reflection's effect doubles each card draw"
    );
    ruling!(
        "Thought Reflection",
        "if you have two Thought Reflections on the battlefield, you'll draw four times the original number of cards"
    );
    // Harmonize ("Draw three cards"): six cards. The two draws replacing a draw are
    // the modified event, so the same Thought Reflection doesn't apply to them again.
    let mut s = S::new(2);
    thought_reflection(&mut s, 1, 20, P0);
    s.library(P0, 100, 10);
    s.step(vec![Event::draw(P0, 3)]);
    let out = s.run();
    assert_eq!(hand(&out, P0), (100..106).collect::<Vec<_>>());
    assert_eq!(out.applied(), vec![1, 1, 1]);

    // Two of them: four times.
    let mut s = S::new(2);
    thought_reflection(&mut s, 1, 20, P0);
    thought_reflection(&mut s, 2, 21, P0);
    s.library(P0, 100, 10);
    s.step(vec![Event::draw(P0, 1)]);
    let out = s.run();
    assert_eq!(hand(&out, P0), (100..104).collect::<Vec<_>>());
    assert_eq!(out.applied(), vec![1, 2, 2]);
}

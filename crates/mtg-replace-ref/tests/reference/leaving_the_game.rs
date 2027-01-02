//! A player who loses leaves the game at once, with their objects (CR 104.5, 800.4a), and a
//! player whose opponents have all left wins (104.2a): what the rules put after the step
//! (reading 3) sees neither the player nor their permanents, or doesn't happen at all.

use crate::cards_draw::{lab_maniac, notion_thief};
use crate::cards_zones::lich_s_mirror;
use crate::common::*;
use crate::cr614::devour;
use crate::simultaneous::darkness_crystal_and_nefarious_lich;

fn lose(player: PlayerId) -> Event {
    Event::LoseGame { player }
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

/// Stunning Reversal: "The next time you would lose the game this turn, instead draw seven
/// cards and your life total becomes 1."
fn stunning_reversal(s: &mut S, eff: EffectId, you: PlayerId) {
    s.eff(
        Effect::resolved(
            eff,
            None,
            you,
            Pattern::LoseGame {
                player: PlayerRel::You,
            },
            Action::ReplaceWith {
                events: vec![
                    Template::Draw {
                        player: PlayerExpr::You,
                        count: AmountExpr::Fixed(7),
                    },
                    Template::SetLife {
                        player: PlayerExpr::You,
                        amount: AmountExpr::Fixed(1),
                    },
                ],
            },
        )
        .once(),
    );
}

#[test]
fn a_losing_players_effects_dont_apply_to_what_follows_the_step() {
    cr!("104.5", "800.4a", "121.7", "614.4");
    // In one check of state-based actions P0 loses the game and P0's creature 10 dies. P1's
    // Darkness Crystal exiles it and has P1 gain 2 life, which P1's Nefarious Lich makes two
    // draws. They come after the step, when P0 has left the game with Notion Thief: P1 draws
    // both. If it's P2 who loses, Notion Thief is there and P0 draws them.
    for (loser, drawer) in [(P0, P1), (P2, P0)] {
        for loss_first in [true, false] {
            let mut s = S::new(3);
            s.creature(10, P0, "Bear", 2, 2);
            notion_thief(&mut s, 1, 20, P0);
            darkness_crystal_and_nefarious_lich(&mut s, [2, 3], [30, 31], P1);
            for p in [P0, P1, P2] {
                s.library(p, 100 * (p + 1), 5);
            }
            let mut step = vec![
                lose(loser),
                Event::zone_change(
                    10,
                    Zone::Battlefield,
                    Zone::Graveyard,
                    Cause::StateBasedDestroy,
                ),
            ];
            if !loss_first {
                step.reverse();
            }
            s.step(step);
            let out = s.run();
            assert_eq!(draws(&out), vec![drawer; 2], "{loser} {loss_first}");
            assert_eq!(out.applied().contains(&1), loser == P2);
            assert!(out.state.player(loser).unwrap().left_game);
        }
    }
}

#[test]
fn r800_4a_a_losing_players_objects_leave_the_game() {
    cr!("104.5", "800.4a", "800.4b");
    let mut s = S::new(3);
    // P0's objects, in every zone, one of them controlled by P1.
    for (id, zone) in [
        (10, Zone::Battlefield),
        (11, Zone::Hand),
        (12, Zone::Graveyard),
        (13, Zone::Exile),
        (14, Zone::Battlefield),
    ] {
        s.add(id, P0, zone, creature_chars("P0's", 1, 1));
    }
    s.obj(14).controller = Some(P1);
    s.library(P0, 100, 2);
    // P1's objects P0 controls: 20 because of an effect, 21 by default.
    for id in [20, 21, 22] {
        s.creature(id, P1, "P1's", 1, 1);
    }
    s.obj(20).controller = Some(P0);
    s.obj(20).control_effect = true;
    s.obj(21).controller = Some(P0);
    // Later: P0 gains life, creates a token, and puts P1's card 23 onto the battlefield.
    s.add(23, P1, Zone::Hand, creature_chars("P1's", 1, 1));
    s.step(vec![lose(P0)]);
    s.step(vec![
        Event::GainLife {
            player: P0,
            amount: 1,
            source: None,
        },
        Event::CreateTokens {
            controller: P0,
            count: 1,
            token: Default::default(),
            by_effect: true,
        },
        Event::enter(23, Zone::Hand, P0),
    ]);
    let out = s.run();
    for id in [10, 11, 12, 13, 14, 100, 101] {
        assert_eq!(zone_of(&out, id), Zone::Outside, "{id}");
    }
    let p0 = out.state.player(P0).unwrap();
    assert!(p0.lost && p0.left_game && p0.library.is_empty());
    assert_eq!(p0.life, 20);
    // The control effect ends; what P0 still controls is exiled.
    let o = out.state.obj(20).unwrap();
    assert_eq!(
        (o.zone, o.controller, o.control_effect),
        (Zone::Battlefield, Some(P1), false)
    );
    assert_eq!(zone_of(&out, 21), Zone::Exile);
    assert_eq!(zone_of(&out, 22), Zone::Battlefield);
    // Nothing of the second step happens.
    assert_eq!(zone_of(&out, 23), Zone::Hand);
    assert!(out.state.objects.iter().all(|o| !o.token));
    assert_eq!(out.ignored.len(), 3);
    assert_eq!(out.groups.len(), 2, "{:?}", out.groups);
    assert!(!out.state.players.iter().any(|p| p.won));
}

#[test]
fn a_choice_a_player_who_left_would_make_is_the_next_players() {
    cr!("800.4h", "614.9");
    // P0 resolved "The next 2 damage target source would deal this turn is dealt to P2
    // instead". Which of two simultaneous damages it takes is P0's choice; P0 has left, so
    // it's P1's, the next player's.
    for left in [false, true] {
        let mut s = S::new(3);
        s.player(P0).left_game = left;
        s.creature(10, P2, "Bear", 2, 9);
        s.creature(11, P2, "Other Bear", 2, 9);
        s.add(30, P2, Zone::Stack, chars("Pyroclasm", &[Sorcery]));
        s.eff(
            Effect::resolved(
                1,
                None,
                P0,
                Pattern::damage(ObjFilter::is(30), RecipientFilter::object(ObjFilter::any())),
                Action::RedirectNext {
                    to: Target::Player(P2),
                },
            )
            .with_shield(2),
        );
        s.step(vec![
            Event::damage(30, Target::Object(10), 2),
            Event::damage(30, Target::Object(11), 2),
        ]);
        let out = s.run();
        assert_eq!(out.decisions.len(), 1);
        assert_eq!(out.decisions[0].kind, DecisionKind::ShieldAmount);
        assert_eq!(out.decisions[0].chooser, if left { P1 } else { P0 });
    }
}

#[test]
fn stunning_reversal_wins_as_everyone_else_loses() {
    cr!("104.1", "104.2a", "104.5", "704.3");
    ruling!(
        "Stunning Reversal",
        "If each player would lose the game at the same time, but Stunning Reversal’s effect applies to you losing the game, you win the game as soon as everyone else has lost the game. This is true even if you’d lose the game immediately afterwards, perhaps because you don’t have seven cards in your library to draw"
    );
    for players in [2, 3] {
        for reversed in [false, true] {
            let mut s = S::new(players);
            stunning_reversal(&mut s, 1, P0);
            s.player(P0).life = -3;
            // 104.2a "overrides all effects that would preclude that player from winning".
            s.player(P0).cant_win = reversed;
            s.library(P0, 100, 3);
            let mut step: Vec<Event> = (0..players).map(lose).collect();
            if reversed {
                step.reverse();
            }
            s.step(step);
            s.step(vec![Event::draw(P0, 1)]);
            let out = s.run();
            let p0 = out.state.player(P0).unwrap();
            assert!(p0.won && !p0.lost && !p0.left_game);
            // The game has ended: no draws, no life gained, no later step.
            assert_eq!(p0.life, -3);
            assert_eq!(out.applied(), vec![1]);
            assert_eq!(out.groups.len(), 1);
            assert_eq!(out.groups[0].len(), players as usize - 1);
        }
    }
    // Another player is still in the game: P0 draws the three cards there are, attempts to
    // draw four more, and is left at 1 life.
    let mut s = S::new(3);
    stunning_reversal(&mut s, 1, P0);
    s.player(P0).life = -3;
    s.library(P0, 100, 3);
    s.step(vec![lose(P0), lose(P1)]);
    let out = s.run();
    let p0 = out.state.player(P0).unwrap();
    assert!(!p0.won && p0.drew_from_empty_library);
    assert_eq!(p0.life, 1);
    assert_eq!(draws(&out).len(), 7);
}

#[test]
fn lich_s_mirrors_controller_wins_as_everyone_else_loses() {
    cr!("104.2a", "104.1");
    ruling!(
        "Lich's Mirror",
        "the controller of Lich's Mirror wins the game because all of their opponents have lost."
    );
    let mut s = S::new(3);
    lich_s_mirror(&mut s, 1, 20, P1);
    s.library(P1, 100, 9);
    s.step(vec![lose(P0), lose(P1), lose(P2)]);
    let out = s.run();
    assert!(out.state.player(P1).unwrap().won);
    assert!(draws(&out).is_empty());
}

#[test]
fn a_game_every_player_loses_is_a_draw() {
    cr!("104.4a", "104.5");
    let mut s = S::new(2);
    s.library(P0, 100, 3);
    s.step(vec![lose(P0), lose(P1)]);
    s.step(vec![Event::draw(P0, 1)]);
    let out = s.run();
    for p in &out.state.players {
        assert!(p.lost && p.left_game && !p.won);
    }
    assert_eq!(out.groups.len(), 1);
    assert!(out.draw);
}

#[test]
fn a_player_who_would_both_win_and_lose_loses() {
    cr!("104.3f", "104.1");
    // Of three players P0 would win and lose at once: P0 loses, and the game goes on.
    for win_first in [true, false] {
        let mut s = S::new(3);
        s.library(P1, 100, 1);
        let mut step = vec![Event::WinGame { player: P0 }, lose(P0)];
        if !win_first {
            step.reverse();
        }
        s.step(step);
        s.step(vec![Event::draw(P1, 1)]);
        let out = s.run();
        assert!(out.state.player(P0).unwrap().lost);
        assert!(out.state.players.iter().all(|p| !p.won));
        assert_eq!(draws(&out), vec![P1]);
    }
}

/// P1 controls P2's permanent `id`: because of an effect, or else by default.
fn p1_controls_p2s(s: &mut S, id: ObjectId, control_effect: bool) {
    let o = s.obj(id);
    o.owner = P2;
    o.controller = Some(P1);
    o.control_effect = control_effect;
}

fn gain(player: PlayerId, amount: u32) -> Event {
    Event::GainLife {
        player,
        amount,
        source: None,
    }
}

/// Erebos, God of the Dead (object 20, controlled by P1): "Your opponents can't gain life."
fn opponents_cant_gain_life(origin: Origin) -> Restriction {
    Restriction {
        id: 9,
        name: String::new(),
        source: Some(20),
        controller: P1,
        origin,
        pattern: Pattern::GainLife {
            player: PlayerRel::Opponent,
        },
    }
}

#[test]
fn a_permanent_a_losing_player_controlled_works_for_its_owner_after_the_step() {
    cr!("109.5", "121.7", "614.4", "800.4a");
    // In one check of state-based actions P1 loses the game and P1's creature 10 dies. P0's
    // Darkness Crystal and Nefarious Lich make that two draws, which come after the check. P1
    // controlled P2's Notion Thief: because of an effect, which has ended, so the Thief is
    // P2's, whose opponent P0 is, and P2 draws both; or by default, so it has been exiled and
    // P0 draws them.
    for (control_effect, drawer) in [(true, P2), (false, P0)] {
        for loss_first in [true, false] {
            let mut s = S::new(3);
            s.creature(10, P1, "Bear", 2, 2);
            notion_thief(&mut s, 1, 20, P1);
            p1_controls_p2s(&mut s, 20, control_effect);
            darkness_crystal_and_nefarious_lich(&mut s, [2, 3], [30, 31], P0);
            for p in [P0, P1, P2] {
                s.library(p, 100 * (p + 1), 5);
            }
            let mut step = vec![
                lose(P1),
                Event::zone_change(
                    10,
                    Zone::Battlefield,
                    Zone::Graveyard,
                    Cause::StateBasedDestroy,
                ),
            ];
            if !loss_first {
                step.reverse();
            }
            s.step(step);
            let out = s.run();
            assert_eq!(draws(&out), vec![drawer; 2], "{control_effect}");
            assert_eq!(out.applied().contains(&1), control_effect);
            assert!(out.ignored.is_empty(), "{:?}", out.ignored);
        }
    }
}

#[test]
fn a_cant_effect_follows_its_permanent_but_not_if_it_resolved() {
    cr!("109.5", "611.2a", "611.3a", "614.4", "614.17", "800.4a");
    // Erebos, God of the Dead: "Your opponents can't gain life." P1 controls P2's Erebos
    // because of an effect and loses the game as P0 and P2 would gain life: neither does, as
    // both are opponents of P1, who controls Erebos as that would happen. Then Erebos is
    // P2's: P2 gains life, and P0 still can't. If the effect is instead that of an ability
    // of the permanent that has resolved (without a duration), it's P1's for good.
    for resolved in [false, true] {
        let mut s = S::new(3);
        s.creature(20, P1, "Erebos, God of the Dead", 5, 7);
        p1_controls_p2s(&mut s, 20, true);
        s.restrict(opponents_cant_gain_life(if resolved {
            Origin::Resolved
        } else {
            Origin::Static {
                self_only: false,
                zones: vec![Zone::Battlefield],
            }
        }));
        s.step(vec![gain(P0, 3), lose(P1), gain(P2, 3)]);
        s.step(vec![gain(P0, 4), gain(P2, 4)]);
        let out = s.run();
        assert_eq!(life(&out, P0), 20, "{resolved}");
        assert_eq!(life(&out, P2), if resolved { 20 } else { 24 }, "{resolved}");
        assert_eq!(out.ignored.len(), if resolved { 4 } else { 3 });
    }
}

#[test]
fn an_effects_condition_and_instructions_follow_its_permanent() {
    cr!("109.5", "611.3a", "800.4a");
    // Laboratory Maniac: "If you would draw a card while your library has no cards in it, you
    // win the game instead." P1 controls P2's because of an effect and loses. P2, who then
    // controls it, draws from a library with a card, then would from an empty one, and wins.
    // An ability of the permanent itself ("this permanent ...") is no different.
    for self_only in [false, true] {
        let mut s = S::new(3);
        lab_maniac(&mut s, 1, 20, P1);
        p1_controls_p2s(&mut s, 20, true);
        s.input.effects[0].origin = Origin::Static {
            self_only,
            zones: vec![Zone::Battlefield],
        };
        s.library(P2, 100, 1);
        s.step(vec![lose(P1)]);
        s.step(vec![Event::draw(P0, 1)]);
        s.step(vec![Event::draw(P2, 1)]);
        s.step(vec![Event::draw(P2, 1)]);
        let out = s.run();
        assert_eq!(draws(&out), vec![P0, P2], "{self_only}");
        assert_eq!(out.applied(), vec![1]);
        assert!(out.state.player(P2).unwrap().won);
    }
}

#[test]
fn a_resolved_effect_stays_with_the_player_who_left() {
    cr!("109.5", "611.2a", "800.4a");
    // P1 activated the ability of P2's Words of Worship ("The next time you would draw a card
    // this turn, you gain 5 life instead"), then loses. The enchantment is P2's again, but
    // "you" is still P1, the player who activated the ability: P2 draws.
    let mut s = S::new(3);
    s.bf(20, P1, chars("Words of Worship", &[Enchantment]));
    p1_controls_p2s(&mut s, 20, true);
    s.eff(
        Effect::resolved(
            1,
            Some(20),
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
    s.library(P2, 100, 1);
    s.step(vec![lose(P1)]);
    s.step(vec![Event::draw(P2, 1)]);
    let out = s.run();
    assert_eq!(draws(&out), vec![P2]);
    assert!(out.applied().is_empty());
    assert_eq!(life(&out, P2), 20);
    // A shield P1 made on P2 stays as well ("Prevent the next 3 damage that would be dealt to
    // target player this turn").
    let mut s = S::new(3);
    s.creature(10, P0, "Bear", 2, 2);
    s.eff(prevent_next(1, P1, Target::Player(P2), 3));
    s.step(vec![lose(P1)]);
    s.step(vec![Event::damage(10, Target::Player(P2), 2)]);
    let out = s.run();
    assert_eq!(life(&out, P2), 20);
    assert_eq!(out.effects[0].shield, Some(1));
}

#[test]
fn enters_under_your_control_means_the_current_controllers() {
    cr!("109.5", "800.4a", "614.1c");
    // A static ability worded like Gather Specimens' effect ("If a creature would enter under
    // an opponent's control, it enters under your control instead"; made up, no card has
    // one) of P2's permanent, controlled by P1 because of an effect until P1 loses.
    for loses in [false, true] {
        let mut s = S::new(3);
        s.bf(20, P1, chars("Made up", &[Enchantment]));
        p1_controls_p2s(&mut s, 20, true);
        s.eff(Effect::static_ability(
            1,
            20,
            P1,
            Pattern::enters(ObjFilter::typed(Creature).controlled_by(PlayerRel::Opponent)),
            Action::EnterUnderYourControl,
        ));
        s.add(10, P0, Zone::Stack, creature_chars("Bear", 2, 2));
        if loses {
            s.step(vec![lose(P1)]);
        }
        s.step(vec![Event::resolve_permanent(10, P0)]);
        let out = s.run();
        assert_eq!(zone_of(&out, 10), Zone::Battlefield);
        let bear = out.state.obj(10).unwrap();
        assert_eq!(bear.controller, Some(if loses { P2 } else { P1 }));
    }
}

#[test]
fn a_permanents_effects_are_its_controllers_however_that_changed() {
    cr!("109.5", "611.3a");
    // P1's Notion Thief enters under P0's control (Gather Specimens): it's P0 who draws
    // instead of P1, whatever controller the input gave the Thief's effect.
    let mut s = S::new(2);
    notion_thief(&mut s, 1, 20, P1);
    s.obj(20).zone = Zone::Stack;
    s.eff(Effect::resolved(
        2,
        None,
        P0,
        Pattern::enters(ObjFilter::typed(Creature).controlled_by(PlayerRel::Opponent)),
        Action::EnterUnderYourControl,
    ));
    for p in [P0, P1] {
        s.library(p, 100 * (p + 1), 3);
    }
    s.step(vec![Event::resolve_permanent(20, P1)]);
    s.step(vec![Event::draw(P1, 1)]);
    s.step(vec![Event::draw(P0, 1)]);
    let out = s.run();
    assert_eq!(draws(&out), vec![P0, P0]);
}

#[test]
fn you_is_the_controller_as_the_step_was_proposed() {
    cr!("109.5", "614.4", "614.13", "614.17");
    // P1's Thunder-Thrash Elder enters as P2 would gain life, and devours P2's Erebos, which
    // P1 controls. P2 can't gain that life: Erebos was P1's as the step was proposed, though
    // in the graveyard it has no controller, and "you" would be P2.
    for gain_first in [false, true] {
        let mut s = S::new(3);
        s.add(
            10,
            P1,
            Zone::Stack,
            creature_chars("Thunder-Thrash Elder", 1, 1),
        );
        s.eff(devour(1, 10, 3));
        s.creature(20, P1, "Erebos, God of the Dead", 5, 7);
        p1_controls_p2s(&mut s, 20, true);
        s.restrict(opponents_cant_gain_life(Origin::Static {
            self_only: false,
            zones: vec![Zone::Battlefield],
        }));
        let mut step = vec![Event::resolve_permanent(10, P1), gain(P2, 3)];
        if gain_first {
            step.reverse();
        }
        s.step(step);
        s.step(vec![gain(P2, 4)]);
        s.script(vec![Answer::Indices(vec![0])]);
        let out = s.run();
        assert_eq!(zone_of(&out, 20), Zone::Graveyard);
        assert_eq!(life(&out, P2), 24, "{gain_first}");
    }
}

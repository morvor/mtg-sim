//! A player who loses leaves the game at once, with their objects (CR 104.5, 800.4a), and a
//! player whose opponents have all left wins (104.2a): what the rules put after the step
//! (reading 3) sees neither the player nor their permanents, or doesn't happen at all.

use crate::cards_draw::notion_thief;
use crate::cards_zones::lich_s_mirror;
use crate::common::*;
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
            darkness_crystal_and_nefarious_lich(&mut s, [2, 3], [30, 31]);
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

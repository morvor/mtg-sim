//! The properties of whole games in the multiplayer variants (docs/PROPERTIES.md, property
//! 12): limited range of influence (CR 801), Two-Headed Giant with shared team turns (CR
//! 805, 810), Emperor (CR 809) and Grand Melee (CR 807), with players leaving (CR 800.4).

use super::common::*;
use mtg_engine::properties::*;

fn game(kind: GameKind, seed: u64) -> GameSetup {
    let decks = (0..kind.players())
        .map(|i| {
            if i % 2 == 0 {
                red_green()
            } else {
                white_blue()
            }
        })
        .collect();
    let mut s = kind.setup(decks, seed);
    s.max_turns = 12;
    s.max_actions = 1500;
    s.concede_rate = 0.01;
    s
}

#[test]
fn variant_games_dont_depend_on_seats() {
    for kind in GameKind::ALL {
        let s = game(kind, 3);
        for r in 1..=2 {
            seat_symmetry(&s, r).unwrap_or_else(|e| panic!("{}, rotation {r}: {e}", kind.name()));
        }
    }
}

#[test]
fn variant_games_continue_alike_from_a_copy() {
    for kind in GameKind::ALL {
        let r = snapshot_equivalence(&game(kind, 4), 150);
        r.unwrap_or_else(|e| panic!("{}: {e}", kind.name()));
    }
}

#[test]
fn reversed_actions_leave_variant_games_as_they_were() {
    let mut checked = 0;
    for kind in GameKind::ALL {
        let s = rollback_identity(&game(kind, 5));
        checked += s
            .unwrap_or_else(|e| panic!("{}: {e}", kind.name()))
            .rollbacks;
    }
    assert!(checked > 20, "{checked} reversals");
}

#[test]
fn the_same_variant_game_twice_is_the_same_game() {
    let mut left = 0;
    for kind in GameKind::ALL {
        let s = determinism(&game(kind, 6));
        left += s.unwrap_or_else(|e| panic!("{}: {e}", kind.name())).left;
    }
    assert!(left > 0, "some players leave their games");
}

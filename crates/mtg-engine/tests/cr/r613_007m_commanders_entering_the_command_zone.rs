//! CR 613.7d, 613.7m: commanders put into the command zone as a Commander game starts
//! (CR 103.2c, 903.6) receive timestamps as they enter it, in APNAP order from the
//! starting player. Found by the fuzzer's Commander games (item coverage-fuzz-2): they kept
//! the timestamps their cards were created with, in seat order, so the same game seated
//! differently gave the commanders another order (the seat symmetry property).

use crate::r100_common::pregame;
use mtg_engine::card::{card, CardDef};
use mtg_engine::game::GameConfig;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;
use std::sync::Arc;

fn deck_of(commander: &str, land: &str) -> Vec<Arc<CardDef>> {
    std::iter::once(card(commander))
        .chain((0..99).map(|_| card(land)))
        .collect()
}

#[test]
fn commanders_get_timestamps_in_apnap_order_as_they_enter_the_command_zone() {
    cr!("613.7d", "613.7m", "103.2c", "101.4e");
    interp!("simultaneous-entries-listed-by-owner-then-creation");
    let commanders = [
        "Isamaru, Hound of Konda",
        "Niv-Mizzet, Parun",
        "Kozilek, Butcher of Truth",
    ];
    for starting in [P0, P1, P2] {
        let mut t = pregame(
            GameConfig {
                skip_mulligans: true,
                starting_player: Some(starting),
                ..GameConfig::commander_game()
            },
            vec![
                deck_of(commanders[0], "Plains"),
                deck_of(commanders[1], "Island"),
                deck_of(commanders[2], "Wastes"),
            ],
        );
        let created = t.g.objects.iter().map(|o| o.timestamp).max().unwrap();
        for (i, name) in commanders.iter().enumerate() {
            assert!(t.g.designate_commander(PlayerId(i as u8), name));
        }
        t.g.start();
        let ts = |p: PlayerId| {
            let ids = t.g.find_in_zone(Zone::Command, commanders[p.idx()]);
            assert_eq!(ids.len(), 1);
            t.obj(ids[0]).timestamp
        };
        // In turn order from the starting player (CR 101.4e: the active player while
        // the game starts), each later than every card the decks were made of.
        let order: Vec<PlayerId> = (0..3)
            .map(|k| PlayerId(((starting.idx() + k) % 3) as u8))
            .collect();
        assert!(ts(order[0]) > created, "starting {starting:?}");
        assert!(ts(order[0]) < ts(order[1]), "starting {starting:?}");
        assert!(ts(order[1]) < ts(order[2]), "starting {starting:?}");
    }
}

/// Two commanders of one player (partners, CR 702.124) enter together with the other
/// player's: the starting player's first, then the other player's, in the order their cards
/// were created (the register's policy for the order 613.7m leaves to the player).
#[test]
fn a_players_two_commanders_get_timestamps_in_creation_order() {
    cr!("613.7m", "103.2c");
    interp!("simultaneous-entries-listed-by-owner-then-creation");
    let mut deck: Vec<Arc<CardDef>> = vec![card("Thrasios, Triton Hero"), card("Tymna the Weaver")];
    deck.extend((0..98).map(|_| card("Plains")));
    let mut t = pregame(
        GameConfig {
            skip_mulligans: true,
            starting_player: Some(P1),
            ..GameConfig::commander_game()
        },
        vec![deck, deck_of("Isamaru, Hound of Konda", "Plains")],
    );
    assert!(t.g.designate_commander(P0, "Tymna the Weaver"));
    assert!(t.g.designate_commander(P0, "Thrasios, Triton Hero"));
    assert!(t.g.designate_commander(P1, "Isamaru, Hound of Konda"));
    t.g.start();
    let ts = |name: &str| {
        let ids = t.g.find_in_zone(Zone::Command, name);
        assert_eq!(ids.len(), 1, "{name}");
        t.obj(ids[0]).timestamp
    };
    assert!(ts("Isamaru, Hound of Konda") < ts("Thrasios, Triton Hero"));
    assert!(ts("Thrasios, Triton Hero") < ts("Tymna the Weaver"));
}

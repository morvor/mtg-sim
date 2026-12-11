//! CR 101.4, 101.4e: choices made before the game begins ("If ~ is your commander, choose
//! a color before the game begins", CR 607.2p) are made in APNAP order from the starting
//! player. They were asked in the order of the cards' object ids, which follow the seats
//! (item coverage-fuzz-2's review: the same game seated differently asked them in another
//! order, which the fuzzer's Commander games can reach).

use crate::r100_common::pregame;
use mtg_engine::card::{card, CardDef};
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::*;
use std::sync::Arc;

fn deck_of(commander: &str, land: &str) -> Vec<Arc<CardDef>> {
    std::iter::once(card(commander))
        .chain((0..99).map(|_| card(land)))
        .collect()
}

#[test]
fn commanders_colors_are_chosen_in_apnap_order_from_the_starting_player() {
    cr!("101.4", "101.4e");
    for starting in [P0, P1, P2] {
        let mut t = pregame(
            GameConfig {
                skip_mulligans: true,
                starting_player: Some(starting),
                ..GameConfig::commander_game()
            },
            vec![
                deck_of("The Prismatic Piper", "Wastes"),
                deck_of("The Prismatic Piper", "Wastes"),
                deck_of("The Prismatic Piper", "Wastes"),
            ],
        );
        for p in [P0, P1, P2] {
            assert!(t.g.designate_commander(p, "The Prismatic Piper"));
        }
        t.g.start();
        let asked: Vec<PlayerId> = t.script.lock().unwrap().asked.iter().map(|(p, _)| *p).collect();
        let order: Vec<PlayerId> = (0..3)
            .map(|k| PlayerId(((starting.idx() + k) % 3) as u8))
            .collect();
        assert_eq!(asked, order, "starting {starting:?}");
    }
}

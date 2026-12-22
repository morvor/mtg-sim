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
        let asked: Vec<PlayerId> = t
            .script
            .lock()
            .unwrap()
            .asked
            .iter()
            .map(|(p, _)| *p)
            .collect();
        let order: Vec<PlayerId> = (0..3)
            .map(|k| PlayerId(((starting.idx() + k) % 3) as u8))
            .collect();
        assert_eq!(asked, order, "starting {starting:?}");
    }
}

/// Revealing a card from one's deck "before you shuffle your deck to start the game"
/// (Arcane Savant, CR 607.2n) is done in APNAP order from the starting player too: each
/// player's questions come together, the starting player's first. (They were asked in
/// seat order until item coverage-fuzz-2's review.)
#[test]
fn cards_are_revealed_before_shuffling_in_apnap_order_from_the_starting_player() {
    cr!("101.4", "101.4e");
    let deck = || -> Vec<Arc<CardDef>> {
        std::iter::once(card("Arcane Savant"))
            .chain((0..59).map(|_| card("Island")))
            .collect()
    };
    for starting in [P0, P1] {
        let mut t = pregame(
            GameConfig {
                skip_mulligans: true,
                starting_player: Some(starting),
                ..GameConfig::default()
            },
            vec![deck(), deck()],
        );
        // An instant each drafted that isn't in their deck.
        for p in [P0, P1] {
            assert_eq!(t.g.add_to_sideboard(p, vec![card("Opt")]).len(), 1);
        }
        t.g.start();
        let mut asked: Vec<PlayerId> = t
            .script
            .lock()
            .unwrap()
            .asked
            .iter()
            .map(|(p, _)| *p)
            .collect();
        asked.dedup();
        let other = PlayerId(1 - starting.0);
        assert_eq!(asked, vec![starting, other], "starting {starting:?}");
        // Each revealed their Arcane Savant and exiled their Opt.
        assert_eq!(t.g.exile.len(), 2, "starting {starting:?}");
    }
}

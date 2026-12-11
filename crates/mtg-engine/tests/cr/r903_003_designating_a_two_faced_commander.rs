//! CR 903.3, 903.6: a commander with two faces (a flip card, a double-faced card) can be
//! designated by its front face's name or by its full name ("A // B", the name decks and
//! the simulator's every-card games give it). The full name designated nothing (item
//! coverage-fuzz-2: the fuzzer's Commander decks name their commanders by full name), so
//! the card stayed in the library as an ordinary card.

use crate::r100_common::pregame;
use mtg_engine::card::{card, CardDef};
use mtg_engine::game::GameConfig;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use std::sync::Arc;

fn deck_of(commander: &str, land: &str) -> Vec<Arc<CardDef>> {
    std::iter::once(card(commander))
        .chain((0..99).map(|_| card(land)))
        .collect()
}

#[test]
fn a_two_faced_commander_is_designated_by_either_name() {
    mtg_engine::cr!("903.3", "903.6");
    for (full, front) in [
        (
            "Sasaya, Orochi Ascendant // Sasaya's Essence",
            "Sasaya, Orochi Ascendant",
        ),
        (
            "Kytheon, Hero of Akros // Gideon, Battle-Forged",
            "Kytheon, Hero of Akros",
        ),
    ] {
        for name in [full, front] {
            let mut t = pregame(
                GameConfig {
                    skip_mulligans: true,
                    starting_player: Some(P0),
                    ..GameConfig::commander_game()
                },
                vec![
                    deck_of(full, "Forest"),
                    deck_of("Isamaru, Hound of Konda", "Plains"),
                ],
            );
            // Names that aren't the card's (its back face's, the faces the other way
            // round) designate nothing.
            let back = full.split(" // ").nth(1).unwrap();
            let reversed = format!("{back} // {front}");
            assert!(!t.g.designate_commander(P0, back), "{back}");
            assert!(!t.g.designate_commander(P0, &reversed), "{reversed}");
            assert!(t.g.designate_commander(P0, name), "{name}");
            assert!(t.g.designate_commander(P1, "Isamaru, Hound of Konda"));
            t.g.start();
            let ids = t.g.find_in_zone(Zone::Command, front);
            assert_eq!(
                ids.len(),
                1,
                "{name}: the commander starts in the command zone"
            );
            assert!(t.obj(ids[0]).is_commander);
            assert_eq!(t.library_size(P0) + t.hand_size(P0), 99, "{name}");
        }
    }
}

//! Decks from bytes: verified cards only (`docs/verified-cards.tsv`), as `mtg-sim` and
//! `mtg_api::Session` play by default.

use crate::input::Input;
use mtg_engine::card_tiers::{Tier, TierTable};
use mtg_engine::{CardDb, CardDef};
use std::sync::{Arc, OnceLock};

const BASICS: [&str; 5] = ["Plains", "Island", "Swamp", "Mountain", "Forest"];

/// Verified paper cards legal somewhere, other than basic lands, by name, with their color
/// identity as a WUBRG mask.
pub fn pool() -> &'static [(String, u8)] {
    static POOL: OnceLock<Vec<(String, u8)>> = OnceLock::new();
    POOL.get_or_init(|| {
        let tiers = TierTable::global();
        let mut v: Vec<(String, u8)> = mtg_data::cards()
            .iter()
            .filter(|c| c.is_playable_card() && c.is_legal_somewhere() && c.is_paper())
            .filter(|c| !BASICS.contains(&c.name.as_str()))
            .filter(|c| {
                tiers
                    .recorded(&c.name)
                    .is_some_and(|t| t.tier >= Tier::Verified)
            })
            .map(|c| {
                let mask = c.color_identity.iter().fold(0u8, |m, s| {
                    m | match s.as_str() {
                        "W" => 1,
                        "U" => 2,
                        "B" => 4,
                        "R" => 8,
                        "G" => 16,
                        _ => 0,
                    }
                });
                (c.name.clone(), mask)
            })
            .collect();
        v.sort();
        v.dedup();
        v
    })
}

/// A deck read from `input`: a byte for its colors (one or two), a byte for the number
/// of distinct cards (3 to 7), two bytes per card (an index into the cards of those colors
/// or colorless), three copies of each, and 12 basic lands of its colors.
pub fn deck(input: &mut Input) -> Vec<Arc<CardDef>> {
    let c = input.u8() as usize;
    let mut colors = vec![c % 5];
    if (c / 5) % 2 == 1 && (c / 10) % 5 != c % 5 {
        colors.push((c / 10) % 5);
    }
    let mask = colors.iter().fold(0u8, |m, c| m | 1 << c);
    let candidates: Vec<&str> = pool()
        .iter()
        .filter(|(_, ci)| ci & !mask == 0)
        .map(|(n, _)| n.as_str())
        .collect();
    let picks = 3 + input.u8() as usize % 5;
    let db = CardDb::global();
    let mut deck: Vec<Arc<CardDef>> = (0..12)
        .filter_map(|i| db.get(BASICS[colors[i % colors.len()]]))
        .collect();
    for _ in 0..picks {
        let k = input.u16() as usize;
        let Some(name) = candidates.get(k % candidates.len().max(1)) else {
            continue;
        };
        if let Some(def) = db.get(name).filter(|d| d.is_fully_supported()) {
            for _ in 0..3 {
                deck.push(def.clone());
            }
        }
    }
    deck
}

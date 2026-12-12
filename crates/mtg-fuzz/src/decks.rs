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

/// The cards of `data/rare-cards.txt` still in [`pool`]: verified cards with an ability
/// using an AST node at most 5 verified cards use (see `examples/rare_cards.rs`), which
/// random decks seldom draw. The rare-mechanics decks of the game target's second format draw
/// from these.
pub fn rare_pool() -> &'static [(String, u8)] {
    static RARE: OnceLock<Vec<(String, u8)>> = OnceLock::new();
    RARE.get_or_init(|| {
        let names: std::collections::HashSet<&str> = include_str!("../data/rare-cards.txt")
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .collect();
        pool()
            .iter()
            .filter(|(n, _)| names.contains(n.as_str()))
            .cloned()
            .collect()
    })
}

/// The cards of [`pool`] that can be a commander (CR 903.3; with the Brawl option,
/// CR 903.12c, also the legendary planeswalkers), with a color identity of at least one
/// color (their decks' basic lands are of those colors). From `data/commanders.txt`
/// (`examples/rare_cards.rs`: finding them compiles every card, too slow for each fuzz
/// process).
pub fn commander_pool(brawl: bool) -> &'static [(String, u8)] {
    static POOLS: [OnceLock<Vec<(String, u8)>>; 2] = [OnceLock::new(), OnceLock::new()];
    POOLS[brawl as usize].get_or_init(|| {
        let names: std::collections::HashSet<&str> = include_str!("../data/commanders.txt")
            .lines()
            .filter_map(|l| match l.split_once('\t') {
                Some(("C", n)) => Some(n),
                Some(("B", n)) if brawl => Some(n),
                _ => None,
            })
            .collect();
        pool()
            .iter()
            .filter(|(n, mask)| *mask != 0 && names.contains(n.as_str()))
            .cloned()
            .collect()
    })
}

/// What a deck of the second format is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeckKind {
    /// Draw the cards from [`rare_pool`] (falling back on [`pool`] for colors it has none
    /// of).
    pub rare: bool,
    /// A Commander deck (`Some(brawl)`): a commander first, whose color identity the rest
    /// of the deck keeps to.
    pub commander: Option<bool>,
}

/// A deck of the second format and what [`board`] draws from.
pub struct Deck {
    pub cards: Vec<Arc<CardDef>>,
    pub commander: Option<String>,
    /// The deck's colors as a WUBRG mask.
    pub mask: u8,
    /// The deck's candidate cards (verified, within its colors).
    pub candidates: Vec<&'static str>,
}

/// A deck of the second format read from `input`: for a Commander deck, two bytes for
/// the commander (an index into [`commander_pool`]), whose color identity is the deck's;
/// otherwise a byte for its colors as in [`deck`]. Then as [`deck`]: a byte for the
/// number of distinct cards (3 to 7), two bytes per card (an index into the cards of
/// those colors or colorless, from [`rare_pool`] for a rare-mechanics deck), three copies
/// of each, and 12 basic lands of its colors; a Commander deck also holds its commander.
pub fn deck_of(input: &mut Input, kind: DeckKind) -> Deck {
    let db = CardDb::global();
    let mut commander = None;
    let mask = match kind.commander {
        Some(brawl) => {
            let cands = commander_pool(brawl);
            let k = input.u16() as usize;
            match cands.get(k % cands.len().max(1)) {
                Some((name, mask)) => {
                    commander = Some(name.clone());
                    *mask
                }
                None => 1,
            }
        }
        None => {
            let c = input.u8() as usize;
            let mut m = 1u8 << (c % 5);
            if (c / 5) % 2 == 1 {
                m |= 1 << ((c / 10) % 5);
            }
            m
        }
    };
    let colors: Vec<usize> = (0..5).filter(|c| mask & (1 << c) != 0).collect();
    let within = |p: &'static [(String, u8)]| -> Vec<&'static str> {
        p.iter()
            .filter(|(_, ci)| ci & !mask == 0)
            .map(|(n, _)| n.as_str())
            .collect()
    };
    let mut candidates = if kind.rare {
        within(rare_pool())
    } else {
        vec![]
    };
    if candidates.is_empty() {
        candidates = within(pool());
    }
    let picks = 3 + input.u8() as usize % 5;
    let mut cards: Vec<Arc<CardDef>> = (0..12)
        .filter_map(|i| db.get(BASICS[colors[i % colors.len()]]))
        .collect();
    if let Some(def) = commander.as_deref().and_then(|n| db.get(n)) {
        cards.push(def);
    }
    for _ in 0..picks {
        let k = input.u16() as usize;
        let Some(name) = candidates.get(k % candidates.len().max(1)) else {
            continue;
        };
        if let Some(def) = db.get(name).filter(|d| d.is_fully_supported()) {
            for _ in 0..3 {
                cards.push(def.clone());
            }
        }
    }
    Deck {
        cards,
        commander,
        mask,
        candidates,
    }
}

/// The cards of [`pool`] whose front face is a permanent card (CR 110.4: an artifact,
/// battle, creature, enchantment, land or planeswalker card), from their type lines (not
/// compiling every card, too slow for each fuzz process).
pub fn permanent_cards() -> &'static std::collections::HashSet<String> {
    static SET: OnceLock<std::collections::HashSet<String>> = OnceLock::new();
    SET.get_or_init(|| {
        let names: std::collections::HashSet<&str> =
            pool().iter().map(|(n, _)| n.as_str()).collect();
        const PERMANENT: [&str; 6] = [
            "Artifact",
            "Battle",
            "Creature",
            "Enchantment",
            "Land",
            "Planeswalker",
        ];
        mtg_data::cards()
            .iter()
            .filter(|c| names.contains(c.name.as_str()))
            .filter(|c| {
                let front = c
                    .card_faces
                    .as_ref()
                    .and_then(|f| f.first())
                    .and_then(|f| f.type_line.clone())
                    .or_else(|| c.type_line.clone())
                    .unwrap_or_default();
                let types = front.split('\u{2014}').next().unwrap_or("");
                types.split_whitespace().any(|t| PERMANENT.contains(&t))
            })
            .map(|c| c.name.clone())
            .collect()
    })
}

/// A starting board read from `input` for a deck: a byte for the number of permanents
/// (up to `max`), then two bytes per permanent, an index into the deck's candidates that
/// are permanent cards ([`permanent_cards`]), or the deck's basic lands when it has none.
pub fn board(input: &mut Input, deck: &Deck, max: usize) -> Vec<Arc<CardDef>> {
    if max == 0 {
        return vec![];
    }
    let db = CardDb::global();
    let n = input.u8() as usize % (max + 1);
    let permanents: Vec<&str> = deck
        .candidates
        .iter()
        .copied()
        .filter(|name| permanent_cards().contains(*name))
        .collect();
    let lands: Vec<Arc<CardDef>> = deck.cards.iter().take(12).cloned().collect();
    (0..n)
        .filter_map(|_| {
            let k = input.u16() as usize;
            if permanents.is_empty() {
                lands.get(k % lands.len().max(1)).cloned()
            } else {
                db.get(permanents[k % permanents.len()])
                    .filter(|d| d.is_fully_supported())
            }
        })
        .collect()
}

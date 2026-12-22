//! Decks for games the API starts: parsing decklists into cards, and the card-tier bar
//! (`mtg_engine::card_tiers`) every deck must meet. The bar is
//! [`ProtocolOptions::min_card_tier`](crate::ProtocolOptions::min_card_tier), `Verified`
//! by default; [`crate::Session`] checks it before the game starts. Tests and the engine's
//! `Game` never check tiers.

use mtg_engine::card_tiers::{BelowBar, Tier, TierTable};
use mtg_engine::{CardDb, CardDef};
use std::fmt;
use std::sync::Arc;

/// A parsed decklist: the main deck and the sideboard.
#[derive(Clone, Debug, Default)]
pub struct Decklist {
    pub main: Vec<Arc<CardDef>>,
    pub sideboard: Vec<Arc<CardDef>>,
}

/// Why decks can't be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeckError {
    /// A line names no card.
    UnknownCard { line: usize, name: String },
    /// Cards below the bar, per seat (0-based).
    BelowBar(Vec<(usize, BelowBar)>),
    /// A line's card count is out of range (more than [`MAX_COPIES`]).
    BadCount { line: usize, count: String },
    /// The decklist holds more than [`MAX_CARDS`] cards in all (from this line on).
    TooManyCards { line: usize },
    /// The game can't be set up as asked: no decks, more than 255 players, not one seat
    /// per deck, or a configuration naming a player the game doesn't have.
    Setup(String),
}

/// The most copies of a card one decklist line may ask for.
pub const MAX_COPIES: usize = 10_000;

/// The most cards a decklist may hold in all, main deck and sideboard (a decklist is
/// often someone else's text: its size shouldn't be able to exhaust memory).
pub const MAX_CARDS: usize = 10_000;

impl fmt::Display for DeckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeckError::UnknownCard { line, name } => {
                write!(f, "line {line}: unknown card {name:?}")
            }
            DeckError::BelowBar(seats) => {
                for (seat, b) in seats {
                    write!(f, "seat {seat}'s deck: {b}")?;
                }
                Ok(())
            }
            DeckError::BadCount { line, count } => {
                write!(
                    f,
                    "line {line}: card count {count} out of range (at most {MAX_COPIES})"
                )
            }
            DeckError::TooManyCards { line } => {
                write!(
                    f,
                    "line {line}: more than {MAX_CARDS} cards in the decklist"
                )
            }
            DeckError::Setup(why) => write!(f, "invalid game setup: {why}"),
        }
    }
}

impl std::error::Error for DeckError {}

/// Parses "4 Lightning Bolt" lines (also "4x"); the cards after a "Sideboard" or
/// "Companion" line are the sideboard; `#` and `//` start comments. A line asks for at
/// most [`MAX_COPIES`] copies, and the whole list for at most [`MAX_CARDS`] cards.
pub fn parse_decklist(text: &str) -> Result<Decklist, DeckError> {
    let mut d = Decklist::default();
    let mut side = false;
    for (n, line) in text.lines().enumerate() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') || l.starts_with("//") {
            continue;
        }
        if l.eq_ignore_ascii_case("sideboard") || l.eq_ignore_ascii_case("companion") {
            side = true;
            continue;
        }
        let (count, name) = match l.split_once(' ') {
            Some((k, rest))
                if !k.trim_end_matches('x').is_empty()
                    && k.trim_end_matches('x').bytes().all(|b| b.is_ascii_digit()) =>
            {
                let digits = k.trim_end_matches('x');
                match digits.parse::<usize>() {
                    Ok(c) if c <= MAX_COPIES => (c, rest.trim()),
                    _ => {
                        return Err(DeckError::BadCount {
                            line: n + 1,
                            count: digits.to_string(),
                        })
                    }
                }
            }
            _ => (1, l),
        };
        let Some(c) = CardDb::global().get(name) else {
            return Err(DeckError::UnknownCard {
                line: n + 1,
                name: name.to_string(),
            });
        };
        if d.main.len() + d.sideboard.len() + count > MAX_CARDS {
            return Err(DeckError::TooManyCards { line: n + 1 });
        }
        let out = if side { &mut d.sideboard } else { &mut d.main };
        out.extend(std::iter::repeat_n(c, count));
    }
    Ok(d)
}

/// Checks that a game can be set up with `decks` (one per player) and `seats` seats:
/// at least one player, at most 255, one seat per deck, and the configuration's starting
/// player and first-turn chooser within the game.
pub fn check_setup(
    config: &mtg_engine::GameConfig,
    decks: usize,
    seats: usize,
) -> Result<(), DeckError> {
    let err = |s: String| Err(DeckError::Setup(s));
    if decks == 0 {
        return err("a game needs at least one deck (one per player)".into());
    }
    if decks > u8::MAX as usize {
        return err(format!("{decks} decks: at most {} players", u8::MAX));
    }
    if seats != decks {
        return err(format!(
            "{decks} decks but {seats} seats: give one seat per deck"
        ));
    }
    for (what, p) in [
        ("starting_player", config.starting_player),
        ("first_turn_chooser", config.first_turn_chooser),
    ] {
        if let Some(p) = p {
            if p.idx() >= decks {
                return err(format!(
                    "{what} is player {}, but there are {decks} players",
                    p.0
                ));
            }
        }
    }
    Ok(())
}

/// Checks each seat's cards against `bar` with `table` (no check for
/// `Tier::Unsupported`).
pub fn check_decks(
    table: &TierTable,
    decks: &[Vec<Arc<CardDef>>],
    bar: Tier,
) -> Result<(), DeckError> {
    if bar == Tier::Unsupported {
        return Ok(());
    }
    let below: Vec<(usize, BelowBar)> = decks
        .iter()
        .enumerate()
        .filter_map(|(seat, d)| {
            mtg_engine::card_tiers::check_cards(table, d.iter().map(|c| c.as_ref()), bar)
                .err()
                .map(|e| (seat, e))
        })
        .collect();
    if below.is_empty() {
        Ok(())
    } else {
        Err(DeckError::BelowBar(below))
    }
}

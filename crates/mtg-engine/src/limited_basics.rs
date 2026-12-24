//! In limited play a player's sideboard includes any number of basic lands: "In a
//! tournament event, a card you choose from outside the game must come from your sideboard.
//! In Limited events, your sideboard also includes an arbitrary number of basic lands."
//! (North Wind Avatar ruling, 2026-01-27; Wish ruling, 2021-07-23). They're the cards
//! named Plains, Island, Swamp, Mountain and Forest, not basic snow lands or Wastes
//! (Magic Tournament Rules 7.2; CR 100.2b; `deck::check_limited`).
//!
//! In a limited game ([`crate::game::GameConfig::limited`]) each player has some of each
//! outside the game (CR 400.11a), and as one is brought into the game another takes its
//! place, so there are always as many as one effect can take of the same land ("up to
//! four cards", Research // Development).

use crate::card::CardDb;
use crate::game::Game;
use crate::types::*;

/// How many of each basic land are kept outside the game.
const OF_EACH: usize = 4;

const NAMES: [&str; 5] = ["Plains", "Island", "Swamp", "Mountain", "Forest"];

/// In a limited game, makes sure `p` has basic lands outside the game.
pub(crate) fn stock(g: &mut Game, p: PlayerId) {
    if !g.config.limited || !g.player(p).in_game() {
        return;
    }
    for name in NAMES {
        let have = g
            .player(p)
            .sideboard
            .iter()
            .filter(|o| g.obj(**o).base.name == name)
            .count();
        if have < OF_EACH {
            if let Some(card) = CardDb::global().get(name) {
                g.add_to_sideboard(p, vec![card; OF_EACH - have]);
            }
        }
    }
}

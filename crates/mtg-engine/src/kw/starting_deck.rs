//! The number of cards in a player's starting deck (CR 103.2a: their deck once their
//! sideboard has been set aside, before the game begins): "if you had 200 or more cards in
//! your starting deck" (Whtz, the Bibliophile). A commander is one of them (CR 702.139b), a
//! companion isn't: it stays outside the game. The number doesn't change during the game. A
//! subgame (CR 730.2) and a restarted game (CR 728.1) start by CR 103 too, each with starting
//! decks of its own.

use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;

/// `Value::Custom`: the number of cards in "your" starting deck.
pub const CARDS_IN_STARTING_DECK: &str = "cards in your starting deck";

pub struct StartingDeck;

impl super::KeywordRules for StartingDeck {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_value(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<i64> {
        (name == CARDS_IN_STARTING_DECK).then(|| {
            let deck = g.start.starting_decks.get(&ctx.controller);
            deck.map_or(0, |d| d.len() as i64)
        })
    }
}

inventory::submit! { super::KeywordRegistration(&StartingDeck) }

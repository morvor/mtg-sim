//! [`crate::ability::GameRule::RevealsDrawnCards`]: "The chosen player reveals each card they
//! draw." (Booby Trap): the card is revealed as it's drawn (CR 121.1, 701.20a), before
//! anything triggers on the draw, so a trigger about the drawn card's name can see it.

use super::{KeywordRegistration, KeywordRules};
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::types::{ObjectId, PlayerId};

struct RevealDrawn;

impl KeywordRules for RevealDrawn {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn after_draw(&self, g: &mut Game, p: PlayerId, card: ObjectId, _nth: u32) {
        if let Some(src) = crate::game_rules::reveals_drawn_cards(g, p) {
            crate::reveal::reveal(g, p, &[card], Some(src));
        }
    }
}

inventory::submit! { KeywordRegistration(&RevealDrawn) }

//! A card a player considers casting, gone from its zone: on the stack, as its targets are
//! chosen and its costs determined (CR 601.2a, 601.2c, 601.2f), it isn't in the hand, graveyard
//! or library it's cast from, so what reads that zone is judged without it (a creature that's
//! bigger the fewer cards its controller has in hand).
//!
//! That takes a copy of the game with everything's characteristics worked out again, so it's
//! only made if something in play reads that zone (`spell_preview::zone_read_in_play`), and one
//! copy serves every card looked at in the same position ([`CardGone`]).

use crate::game::Game;
use crate::object::Zone;
use crate::types::*;

/// The copy of a game used for the cards considered for casting in one position of it.
#[derive(Default)]
pub(crate) struct CardGone {
    copy: Option<Gone>,
}

struct Gone {
    game: Box<Game>,
    /// The card that has left its zone in it, and where it was there.
    card: ObjectId,
    zone: Zone,
    at: usize,
}

impl CardGone {
    /// `g` as it is with `card` having left the zone it would be cast from, if some permanent
    /// or effect may be different then: as it is while the card is cast, so that the next card
    /// of a library isn't revealed (CR 401.5). Every call is about the same position `g`.
    pub(crate) fn without(&mut self, g: &Game, card: ObjectId) -> Option<&Game> {
        let zone = g.obj(card).zone;
        if !crate::spell_preview::zone_read_in_play(g, zone) {
            return None;
        }
        if self.copy.as_ref().is_none_or(|c| c.card != card) {
            self.copy = self.take_out(g, card, zone);
        }
        self.copy.as_ref().map(|c| &*c.game)
    }

    fn take_out(&mut self, g: &Game, card: ObjectId, zone: Zone) -> Option<Gone> {
        let used = self.copy.take().and_then(|c| c.put_back(g));
        let mut game = used.unwrap_or_else(|| {
            let mut copy = Box::new(g.clone());
            copy.special.casting += 1;
            copy
        });
        let cards = game.zone_list_mut(zone)?;
        let at = cards.iter().position(|c| *c == card)?;
        cards.remove(at);
        game.dirty = true;
        game.recompute();
        Some(Gone {
            game,
            card,
            zone,
            at,
        })
    }
}

impl Gone {
    /// The copy with the card back where it was, for another card to be taken out: none if
    /// what happened as this one was gone lasts (an effect that ended, a permanent another
    /// player gained control of, a pair of creatures that isn't one any more).
    fn put_back(mut self, g: &Game) -> Option<Box<Game>> {
        let lasting = |g: &Game| {
            let permanents: Vec<_> = (g.battlefield.iter())
                .map(|id| (*id, g.obj(*id).controller, g.obj(*id).paired_with))
                .collect();
            (g.dependent_effects_shape(), permanents)
        };
        if lasting(&self.game) != lasting(g) {
            return None;
        }
        self.game
            .zone_list_mut(self.zone)?
            .insert(self.at, self.card);
        Some(self.game)
    }
}

/// Whether `could`, false in the game `g` as it is, is true once `card` is on the stack (on the
/// copy in `gone`).
pub(crate) fn judge(
    g: &Game,
    card: ObjectId,
    gone: &mut CardGone,
    could: impl Fn(&Game) -> bool,
) -> bool {
    gone.without(g, card).is_some_and(could)
}

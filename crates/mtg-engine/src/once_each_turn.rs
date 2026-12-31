//! "Do this only once each turn." (CR 603.2h): which players have taken the action of an
//! ability with that sentence this turn.
//!
//! The ability "triggers only if its source's controller has not yet taken the indicated
//! action that turn": the record is about one ability of one object (two Nykthos Paragons
//! each have their own, that card's rulings) and one player (whoever gains control of the
//! Paragon later in the turn hasn't taken the action yet). Choosing to do what the ability
//! offers ("you may ...") or paying for it is taking the action ("Once you choose to create a
//! token copy of an enchantment ..., that ability won't trigger again that turn", Ondu
//! Spiritdancer's ruling), so it's noted as soon as it's chosen: the events of the action's
//! own instructions don't trigger the ability again (Lucy MacLean's "you may have target
//! player ... create a token ..., then ..."). An action that turns out to be impossible (no
//! enchantment for Calix, Guided by Fate to copy) couldn't be chosen (CR 608.2d), so it isn't
//! taken.

use crate::eval::Ctx;
use crate::game::Game;
use crate::triggers::turn_keys::DONE_ONCE;
use crate::types::*;
use serde::{Deserialize, Serialize};

/// The action of an ability with this sentence ([`Ctx::once_action`] while it resolves).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnceAction {
    /// The ability's source.
    pub source: ObjectId,
    /// The ability's id.
    pub uid: u64,
    /// The player who controls the ability.
    pub player: PlayerId,
}

impl OnceAction {
    pub fn new(source: ObjectId, uid: u64, player: PlayerId) -> OnceAction {
        OnceAction {
            source,
            uid,
            player,
        }
    }

    /// Where the source keeps the players who took it.
    fn key(&self) -> u64 {
        crate::ability_origin::counted_as(self.uid) | DONE_ONCE
    }

    /// The player's bit in the value kept there (only 32 players have one of their own).
    fn bit(&self) -> u32 {
        1u32.rotate_left(self.player.0.into())
    }
}

/// Whether the player has taken this action this turn.
pub fn taken(g: &Game, a: OnceAction) -> bool {
    g.obj(a.source)
        .triggers_this_turn
        .get(&a.key())
        .is_some_and(|players| players & a.bit() != 0)
}

fn note(g: &mut Game, a: OnceAction, taken: bool) {
    let record = &mut g.objects[a.source.0 as usize].triggers_this_turn;
    let players = record.get(&a.key()).copied().unwrap_or(0);
    let now = if taken {
        players | a.bit()
    } else {
        players & !a.bit()
    };
    if now == 0 {
        record.remove(&a.key());
    } else {
        record.insert(a.key(), now);
    }
}

/// The optional action the resolving ability offers was chosen and is about to be performed:
/// it's taken, so an offer within it that's declined doesn't make it untaken. Returns what
/// [`performed`] needs.
pub fn chosen(g: &mut Game, ctx: &mut Ctx) -> Option<bool> {
    let before = ctx.offer_taken;
    offered(g, ctx, true);
    before
}

/// The action [`chosen`] (which returned `before`) has been performed: it was `taken`, or
/// turned out to be impossible.
pub fn performed(g: &mut Game, ctx: &mut Ctx, before: Option<bool>, taken: bool) {
    ctx.offer_taken = before;
    offered(g, ctx, taken);
}

/// An optional action was offered during this resolution, and `taken` or not: one of several
/// offers being taken is enough ([`Ctx::offer_taken`]).
pub fn offered(g: &mut Game, ctx: &mut Ctx, taken: bool) {
    let any = taken || ctx.offer_taken == Some(true);
    ctx.offer_taken = Some(any);
    if let Some(a) = ctx.once_action {
        note(g, a, any);
    }
}

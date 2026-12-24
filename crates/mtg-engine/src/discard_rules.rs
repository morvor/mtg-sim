//! CR 701.9 Discard.
//!
//! * "If an effect causes you to discard a card" (Library of Leng) applies to discards
//!   caused by effects, not to discarding as a cost, wherever the cost is paid: also a
//!   cost paid as a spell or ability resolves ("unless you discard a card", CR 118.12)
//!   ([`DISCARDED_BY_EFFECT`]).
//! * A discarded card that an effect puts into a hidden zone instead of its owner's
//!   graveyard, without revealing it, has undefined characteristics (CR 701.9c): it's
//!   still discarded ("whenever a player discards a card" triggers), but nothing that
//!   asks about its characteristics ("whenever a player discards a creature card") sees
//!   one.

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::Zone;
use crate::types::*;

/// `Filter::Custom` name: the card is being discarded because of an effect, not to pay a
/// cost: neither while a spell is cast or an ability activated (mana abilities included)
/// nor as a cost paid otherwise (a cost paid as a spell or ability resolves, CR 118.12; an
/// attack or block cost; a special action's cost: `SpecialState::cost_discards`).
pub const DISCARDED_BY_EFFECT: &str = "discarded by an effect";

/// "The discarded card": the cards discarded to pay the cost of the resolving spell or
/// ability, or by its latest discard instruction, as the new objects they became
/// (CR 400.7j).
pub const DISCARDED: Var = vars::USER + 145;

pub fn custom_filter(g: &Game, name: &str, _id: ObjectId, _ctx: &Ctx) -> Option<bool> {
    match name {
        DISCARDED_BY_EFFECT => Some(g.special.casting == 0 && g.special.cost_discards == 0),
        _ => None,
    }
}

/// Whether an instruction to discard `n` cards matching `filter` leaves nothing to choose among
/// `cards`, the ones in the hand: it discards all of them ("discards all nonland cards"), or
/// names cards chosen before it ("discard up to two cards" is a choice, then the discard). The
/// order they're put into the graveyard in is asked on its own (CR 404.3).
pub fn no_choice(filter: &Filter, n: &Value, k: u32, cards: &[ObjectId]) -> bool {
    let all = matches!(n, Value::HandSize(_)) || matches!(filter, Filter::In(_));
    all && k as usize == cards.len()
}

/// Whether a filter asks nothing about the object's characteristics ("a card").
fn asks_nothing(f: &Filter) -> bool {
    match f {
        Filter::Any | Filter::Card => true,
        Filter::And(v) => v.iter().all(asks_nothing),
        _ => false,
    }
}

/// Whether the discarded card `card` (as it is now) matches `f`. A card put into a hidden
/// zone without being revealed has undefined characteristics (CR 701.9c).
pub fn discarded_card_matches(g: &Game, card: ObjectId, f: &Filter, ctx: &Ctx) -> bool {
    let hidden = matches!(g.obj(card).zone, Zone::Library(_) | Zone::Hand(_))
        && !crate::reveal::is_revealed(g, card);
    if hidden {
        return asks_nothing(f);
    }
    g.matches(card, f, ctx)
}

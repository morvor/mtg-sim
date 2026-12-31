//! CR 701.9 Discard.
//!
//! * "If an effect causes you to discard a card" (Library of Leng) applies to discards
//!   caused by effects, not to discarding as a cost, wherever the cost is paid: also a
//!   cost paid as a spell or ability resolves ("unless you discard a card", CR 118.12)
//!   ([`DISCARDED_BY_EFFECT`]).
//! * A discarded card that an effect puts into a hidden zone instead of its owner's
//!   graveyard, without revealing it, has undefined characteristics (CR 701.9c): it's
//!   still discarded ("whenever a player discards a card" triggers, "for each card discarded
//!   this way" counts it), but nothing that asks about its characteristics sees one
//!   ("whenever a player discards a creature card", "if you discarded a nonland card this
//!   way"). Revealed or not, it can't be found there (CR 400.7j) ([`known`]).

use crate::ability::*;
use crate::eval::{Ctx, View};
use crate::events::Event;
use crate::game::Game;
use crate::object::{GameObject, ObjKind, StandIn, Zone};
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

/// Whether a player told to discard `n` cards matching `filter` chooses them (all of a hand
/// with no more than `n` too). Nobody chooses cards picked at random, nor all of a hand's or all
/// of its cards with some quality.
///
/// The cards several players choose are set aside face down until all have chosen (CR 101.4a),
/// "and then all of those cards are revealed and discarded at once" (Creeping Dread's ruling;
/// also those of Borderland Explorer, The True Scriptures and other cards that have each player
/// or opponent discard; register `cards-several-players-choose-to-discard-are-revealed`).
pub fn chosen(filter: &Filter, n: &Value, random: bool) -> bool {
    !random && (!matches!(n, Value::HandSize(_)) || matches!(filter, Filter::In(_)))
}

/// What is known of a card discarded from a hand, where it was `old`, that became `card`: by
/// the spell or ability that had it discarded, by abilities that trigger on it, and as they
/// resolve. That's `card` itself, unless a replacement effect put it into a hidden zone: the
/// card can't be found there (CR 400.7j), so what is known is an object that stands for it, in
/// no zone, which still counts as a card discarded.
///
/// * If the card wasn't revealed, its characteristics are undefined (CR 701.9c): no quality
///   describes it ([`undefined_matches`]) and a number read from it is 0 (CR 107.2).
/// * If it was, it's the card as it last existed in the hand. It was revealed in the hand
///   (`shown`: by the spell or ability that had it discarded, as Coercion does, see Library of
///   Leng's ruling; or with the whole hand, Telepathy), by the effect that put it into the
///   hidden zone (Nephalia Academy, Wheel of Sun and Moon, Darksteel Colossus: an event since
///   the index `since`), or it is revealed there (on top of a library, Courser of Kruphix).
///
/// The card itself, in the library, is an ordinary card for every other effect, and for later
/// instructions of the same one about the library.
pub fn known(g: &mut Game, old: ObjectId, card: ObjectId, shown: bool, since: usize) -> ObjectId {
    if !matches!(g.obj(card).zone, Zone::Library(_) | Zone::Hand(_)) {
        return card;
    }
    let revealed = |e: &Event| crate::reveal::is_reveal_of(e, old);
    let o = if shown
        || crate::reveal::is_revealed(g, card)
        || g.events[since.min(g.events.len())..].iter().any(revealed)
    {
        let mut o = g.obj(old).clone();
        (o.zone, o.prev, o.next) = (Zone::Nowhere, None, None);
        o.stand_in = Some(StandIn::Seen);
        o
    } else {
        let owner = g.obj(card).owner;
        let nothing = Default::default();
        let mut o = GameObject::new(card, ObjKind::Card, owner, Zone::Nowhere, nothing);
        o.stand_in = Some(StandIn::Undefined);
        o
    };
    g.push_object(o)
}

/// Whether the characteristics of `id` are undefined (CR 701.9c).
pub fn is_undefined(g: &Game, id: ObjectId) -> bool {
    g.obj(id).stand_in == Some(StandIn::Undefined)
}

/// For the negation of `c`, "all of them match `f`", about objects one of which has undefined
/// characteristics (CR 701.9c): whether one of them surely doesn't match ("a creature card was
/// discarded this way" is compiled as "not all of them aren't creature cards"). `None` about
/// anything else.
pub(crate) fn one_doesnt_match(g: &Game, c: &Condition, ctx: &Ctx) -> Option<bool> {
    let Condition::SelMatches(sel, f) = c else {
        return None;
    };
    let objs = g.eval_sel_objects(sel, ctx);
    if !objs.iter().any(|o| is_undefined(g, *o)) {
        return None;
    }
    let view = &crate::eval::Current;
    Some(objs.iter().any(|o| match is_undefined(g, *o) {
        true => undefined_matches(g, view, *o, f, ctx) == Some(false),
        false => !g.matches(*o, f, ctx),
    }))
}

/// Whether the object `id`, whose characteristics are undefined, matches `f`: `None` if that
/// depends on one of them, so that neither "a land card" nor "a nonland card" describes it.
pub(crate) fn undefined_matches(
    g: &Game,
    view: &dyn View,
    id: ObjectId,
    f: &Filter,
    ctx: &Ctx,
) -> Option<bool> {
    let each = |v: &[Filter]| -> Vec<Option<bool>> {
        v.iter()
            .map(|x| undefined_matches(g, view, id, x, ctx))
            .collect()
    };
    match f {
        Filter::Any | Filter::Card => Some(true),
        Filter::Token | Filter::Copy | Filter::Permanent | Filter::InZone(_) => Some(false),
        Filter::And(v) => {
            let v = each(v);
            if v.contains(&Some(false)) {
                Some(false)
            } else {
                (!v.contains(&None)).then_some(true)
            }
        }
        Filter::Or(v) => {
            let v = each(v);
            if v.contains(&Some(true)) {
                Some(true)
            } else {
                (!v.contains(&None)).then_some(false)
            }
        }
        Filter::Not(x) => undefined_matches(g, view, id, x, ctx).map(|b| !b),
        Filter::OwnedBy(rel) => Some(g.player_rel_matches(*rel, g.obj(id).owner, ctx)),
        Filter::OwnedByPlayer(r) => Some(g.eval_players(r, ctx).contains(&g.obj(id).owner)),
        Filter::In(sel) => Some(g.eval_sel(sel, ctx).contains(&Entity::Object(id))),
        Filter::Objects(v) => Some(v.contains(&id)),
        Filter::Source => Some(false),
        Filter::Other => Some(true),
        _ => None,
    }
}

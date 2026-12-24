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
//!   one. The spell or ability that had it discarded doesn't either ("if you discarded a
//!   nonland card this way"), and can't find the card there (CR 400.7j)
//!   ([`as_known_to_its_effect`]).

use crate::ability::*;
use crate::eval::{Ctx, View};
use crate::game::Game;
use crate::object::{GameObject, ObjKind, Zone};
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

/// Whether the discarded card `card` was put into a hidden zone without being revealed.
fn hidden(g: &Game, card: ObjectId) -> bool {
    matches!(g.obj(card).zone, Zone::Library(_) | Zone::Hand(_))
        && !crate::reveal::is_revealed(g, card)
}

/// Whether the discarded card `card` (as it is now) matches `f`. A card put into a hidden
/// zone without being revealed has undefined characteristics (CR 701.9c).
pub fn discarded_card_matches(g: &Game, card: ObjectId, f: &Filter, ctx: &Ctx) -> bool {
    if hidden(g, card) {
        return asks_nothing(f);
    }
    g.matches(card, f, ctx)
}

/// The card that was discarded and became `card`, as the spell or ability that had it
/// discarded knows it: `card`, or, if it was put into a hidden zone without being revealed,
/// an object in no zone with undefined characteristics (CR 701.9c). It still counts as a
/// card discarded this way, but no quality describes it ([`undefined_matches`]), a number
/// read from it is 0 (CR 107.2), and nothing can be done with the card (CR 400.7j: only a
/// public zone is looked in). The card itself, in the library, stays an ordinary card for
/// every other effect, and for this one's later instructions about the library.
pub fn as_known_to_its_effect(g: &mut Game, card: ObjectId) -> ObjectId {
    if !hidden(g, card) {
        return card;
    }
    let owner = g.obj(card).owner;
    let mut o = GameObject::new(
        card,
        ObjKind::Card,
        owner,
        Zone::Nowhere,
        Default::default(),
    );
    o.undefined = true;
    g.push_object(o)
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
    if !objs.iter().any(|o| g.obj(*o).undefined) {
        return None;
    }
    let view = &crate::eval::Current;
    Some(objs.iter().any(|o| match g.obj(*o).undefined {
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

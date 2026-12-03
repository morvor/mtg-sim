//! "Spend this mana only to cast the last card exiled with ~." (Ice Cauldron): the spell
//! being paid for was cast as the card its mana's source exiled most recently (rulings:
//! "the mana can only be used for the card that was exiled by the Cauldron when the most
//! recent charge counter was put there"; it can pay that spell's additional costs too).
//! The cards a source exiled are its linked objects that were cards put into exile (CR
//! 607.2a; `GameObject::linked` also holds what it created or put onto the battlefield,
//! 607.2c), the most recent the newest object. Parsed in
//! `oracle/patterns/cast_last_exiled_with.rs`.

use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};
use crate::object::{ObjKind, Zone};
use crate::types::ObjectId;

/// `Filter::Custom` in a spending restriction: the spell was cast as the last card the
/// mana's source (`ctx.source`) exiled.
pub const LAST_EXILED_WITH: &str = "spell: cast as the last card exiled with the mana's source";

/// The card `source` exiled most recently: of its linked objects, the newest that was a
/// card in exile (as it last existed there, if it has left since).
pub fn last_exiled_with(g: &Game, source: ObjectId) -> Option<ObjectId> {
    g.try_obj(source)?
        .linked
        .values()
        .flatten()
        .copied()
        .filter(|o| {
            g.try_obj(*o)
                .is_some_and(|x| {
                    x.zone == Zone::Exile && matches!(x.kind, ObjKind::Card | ObjKind::CardCopy)
                })
        })
        .max_by_key(|o| o.0)
}

struct LastExiledWith;

impl KeywordRules for LastExiledWith {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
        if name != LAST_EXILED_WITH {
            return None;
        }
        let Some(card) = ctx.source.and_then(|s| last_exiled_with(g, s)) else {
            return Some(false);
        };
        Some(g.try_obj(id).is_some_and(|o| o.prev == Some(card)))
    }
}

inventory::submit! { KeywordRegistration(&LastExiledWith) }

//! "a card of the other type" (Gale, Waterdeep Prodigy: "Whenever you cast an instant or
//! sorcery spell from your hand, you may cast up to one target card of the other type from
//! your graveyard."): a sorcery card for an instant spell, an instant card for a sorcery
//! spell, relative to the spell the ability triggered on. Parsed in
//! `oracle/patterns/cast_other_type.rs`.

use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};
use crate::types::{CardType, ObjectId};

/// `Filter::Custom`: an instant or sorcery card of the other type than the triggering
/// spell.
pub const OTHER_TYPE: &str = "card: of the other type (instant or sorcery) than that spell";

struct OtherType;

impl KeywordRules for OtherType {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
        if name != OTHER_TYPE {
            return None;
        }
        let Some(spell) = ctx.event.as_ref().and_then(|e| e.spell.or(e.object)) else {
            return Some(false);
        };
        let s = &g.obj(spell).chars;
        let c = &g.obj(id).chars;
        Some(match (s.is(CardType::Instant), s.is(CardType::Sorcery)) {
            (true, false) => c.is(CardType::Sorcery),
            (false, true) => c.is(CardType::Instant),
            _ => false,
        })
    }
}

inventory::submit! { KeywordRegistration(&OtherType) }

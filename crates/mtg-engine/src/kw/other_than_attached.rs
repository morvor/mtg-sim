//! `Filter::Custom` "other than the attached object": what "other" means in "for each
//! other creature you control" on a noncreature Aura or Equipment (Bravado, Vampirism,
//! Sigil of Valor; see `oracle::patterns::other_than_attached`) — neither the source nor
//! the object it's attached to. "Other than the attached object and the damaged object" is
//! "each other creature" in an ability that triggers on the attached creature dealing
//! damage to a creature (Kusari-Gama): the damaged creature is set apart too.

use super::{KeywordRegistration, KeywordRules};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::types::*;

pub const OTHER_THAN_ATTACHED: &str = "other than the attached object";

/// The same in an ability that triggers on the attached creature dealing damage to an
/// object: also other than that object.
pub const OTHER_THAN_ATTACHED_AND_DAMAGED: &str =
    "other than the attached object and the damaged object";

pub struct OtherThanAttached;

impl KeywordRules for OtherThanAttached {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
        match name {
            OTHER_THAN_ATTACHED => {}
            OTHER_THAN_ATTACHED_AND_DAMAGED => {
                let damaged = ctx.event.as_ref().and_then(|e| e.object);
                // (One that left and came back is another creature, CR 400.7.)
                if damaged == Some(id) {
                    return Some(false);
                }
            }
            _ => return None,
        }
        let Some(src) = ctx.source else {
            return Some(true);
        };
        let src = g.current(src);
        if src == id {
            return Some(false);
        }
        Some(match g.obj(src).attached_to {
            Some(Entity::Object(host)) => host != id && g.current(host) != id,
            _ => true,
        })
    }
}

inventory::submit! { KeywordRegistration(&OtherThanAttached) }

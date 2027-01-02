//! `Filter::Custom(PLAYED_THIS_WAY)`: a spell cast or a land played with the permission
//! "this way" refers to (CR 400.7h, 400.7i; see `permissions::PermissionUse`), and
//! `Filter::Custom(CAST_FROM_PERMITTED_CARD)`: the spell a card a permission is for became.

use super::{KeywordRegistration, KeywordRules};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::types::*;

pub struct PlayedThisWay;

impl KeywordRules for PlayedThisWay {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
        match name {
            crate::permissions::PLAYED_THIS_WAY => {
                Some(crate::permissions::played_this_way(g, id, ctx))
            }
            crate::permissions::CAST_FROM_PERMITTED_CARD => {
                Some(crate::permissions::cast_from_permitted_card(g, id, ctx))
            }
            _ => None,
        }
    }
}

inventory::submit! { KeywordRegistration(&PlayedThisWay) }

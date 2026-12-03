//! "You may cast a spell with suspend from your hand. If you do, pay its suspend cost
//! rather than its mana cost." (The Face of Boe): as the ability resolves, its controller
//! may cast one card in their hand that has the keyword (CR 608.2g: during the
//! resolution, so timing permissions don't matter; The Face of Boe's ruling), paying the
//! keyword's cost as an alternative cost (CR 118.9) rather than its mana cost; additional
//! costs may still be paid. The instruction is [`effect_name`]; the oracle wording is
//! parsed in `oracle/patterns/cast_for_keyword_cost.rs`.

use super::{KeywordRegistration, KeywordRules};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::CastMethod;
use crate::types::ObjectId;

const PREFIX: &str = "cast from hand for its keyword cost:";

/// The `Effect::Custom` name of casting a spell with keyword `k` from your hand for its
/// `k` cost.
pub fn effect_name(k: KeywordKind) -> String {
    format!("{PREFIX}{}", k.name())
}

/// The keyword of an [`effect_name`].
pub fn keyword_of(name: &str) -> Option<KeywordKind> {
    KeywordKind::from_name(name.strip_prefix(PREFIX)?)
}

struct CastForKeywordCost;

impl KeywordRules for CastForKeywordCost {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        let Some(k) = keyword_of(name) else {
            return false;
        };
        let p = ctx.controller;
        ctx.prev_happened = false;
        let with: Vec<(ObjectId, crate::ability::Cost)> = g
            .player(p)
            .hand
            .iter()
            .filter_map(|c| {
                let kw = g.obj(*c).chars.keywords().find(|x| x.kind == k)?.clone();
                Some((*c, kw.cost.unwrap_or_default()))
            })
            .collect();
        let cards: Vec<ObjectId> = with.iter().map(|(c, _)| *c).collect();
        let prompt = format!("Cast a spell with {} for its {} cost?", k.name(), k.name());
        let Some(card) = g
            .ask_objects(p, ctx.source, &prompt, cards.clone(), 0, 1)
            .first()
            .copied()
            .filter(|c| cards.contains(c))
        else {
            return true;
        };
        let cost = with
            .into_iter()
            .find(|(c, _)| *c == card)
            .map(|(_, cost)| cost)
            .unwrap_or_default();
        let saved = g.resolution_alt_cost.replace(cost);
        let cast = crate::casting::cast_during_resolution_as(g, p, card, CastMethod::Normal, None);
        g.resolution_alt_cost = saved;
        ctx.prev_happened = cast.is_ok();
        true
    }
}

inventory::submit! { KeywordRegistration(&CastForKeywordCost) }

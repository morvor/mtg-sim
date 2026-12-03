//! "You may cast a spell with [keyword] from your hand. If you do, pay its [keyword] cost
//! rather than its mana cost." (The Face of Boe, with suspend): as the ability resolves, its
//! controller may cast one card in their hand that has the keyword (CR 608.2g: during the
//! resolution, so timing permissions don't matter; The Face of Boe's ruling), paying the
//! keyword's cost as an alternative cost (CR 118.9) rather than its mana cost; additional
//! costs may still be paid. For a keyword that is itself an alternative cost to cast the card
//! from the hand ("Evoke [cost]" means "You may cast this card by paying [cost] rather than
//! paying its mana cost", CR 702.74a; dash, blitz, bestow, ...), the card is cast that way, so
//! the keyword's rules about its cost being paid apply ("if its evoke cost was paid"); a card
//! that couldn't be cast that way isn't offered (register
//! `keyword-cost-instruction-casts-that-way`). Suspend's cost is only paid (CR 702.62a: cast
//! this way the card isn't suspended). The instruction is [`effect_name`]; the oracle
//! wording is parsed in `oracle/patterns/cast_for_keyword_cost.rs`, for the keywords
//! [`supported`].

use super::{KeywordRegistration, KeywordRules};
use crate::casting::CastOption;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::CastMethod;
use crate::types::{ObjectId, PlayerId};

const PREFIX: &str = "cast from hand for its keyword cost:";

/// The `Effect::Custom` name of casting a spell with keyword `k` from your hand for its
/// `k` cost.
pub fn effect_name(k: KeywordKind) -> String {
    format!("{PREFIX}{}", k.name())
}

/// The keywords the instruction can name: suspend, whose cost is paid as an alternative cost,
/// and the keywords that are alternative costs to cast a card from the hand with no
/// condition or other cost of their own (CR 702.74a evoke, 702.96a overload, 702.103a bestow,
/// 702.109a dash, 702.113a awaken, 702.140a mutate, 702.148a cleave, 702.152a blitz), cast
/// that way. Not emerge: whether "its emerge cost" includes the creature sacrificed with it
/// (CR 702.119a, 702.119c) or is only the mana its reminder text calls "the emerge cost" is
/// a question for the card that prints the instruction with it (register
/// `keyword-cost-instruction-casts-that-way`).
pub fn supported(k: KeywordKind) -> bool {
    matches!(
        k,
        KeywordKind::Suspend
            | KeywordKind::Evoke
            | KeywordKind::Overload
            | KeywordKind::Bestow
            | KeywordKind::Dash
            | KeywordKind::Awaken
            | KeywordKind::Mutate
            | KeywordKind::Cleave
            | KeywordKind::Blitz
    )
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
        // Suspend's cost is paid as an alternative cost; another keyword's way of casting
        // the card is used (`supported`).
        let own_way = k != KeywordKind::Suspend;
        let hand = g.player(p).hand.clone();
        let mut with: Vec<(ObjectId, crate::ability::Cost)> = Vec::new();
        for c in hand {
            let Some(kw) = g.obj(c).chars.keywords().find(|x| x.kind == k).cloned() else {
                continue;
            };
            if own_way && keyword_way(g, p, c, k).is_none() {
                continue;
            }
            with.push((c, kw.cost.unwrap_or_default()));
        }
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
        if own_way {
            let cast = match keyword_way(g, p, card, k) {
                // CR 702.61a: not while a spell with split second is on the stack.
                Some(_) if g.split_second_on_stack() => false,
                Some(mut opt) => {
                    opt.any_time = true;
                    g.cast_with_option(p, card, opt).is_ok()
                }
                None => false,
            };
            ctx.prev_happened = cast;
            return true;
        }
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

/// The way to cast `card` from `p`'s hand for its keyword `k`'s alternative cost, as an
/// effect lets them cast it during its resolution (CR 608.2g, 118.9).
fn keyword_way(g: &mut Game, p: PlayerId, card: ObjectId, k: KeywordKind) -> Option<CastOption> {
    crate::casting::resolution_alternative_costs(g, p, card)
        .into_iter()
        .find(|o| o.method == CastMethod::Keyword(k))
}

inventory::submit! { KeywordRegistration(&CastForKeywordCost) }

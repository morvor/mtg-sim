//! CR 702.119 Emerge.
//!
//! * "Emerge [cost]" means "You may cast this spell by paying [cost] and sacrificing a
//!   creature rather than paying its mana cost" and "If you chose to pay this spell's
//!   emerge cost, its total cost is reduced by an amount of generic mana equal to the
//!   sacrificed creature's mana value." (CR 702.119a). It's an alternative cost
//!   (CR 601.2b, 601.2f–h): the spell's mana value doesn't change.
//! * "Emerge from [quality] [cost]" sacrifices a [quality] permanent instead (CR 702.119b);
//!   the quality is the keyword's filter.
//! * The permanent to sacrifice is chosen as the player chooses to pay the emerge cost
//!   (CR 601.2b, [`KeywordRules::permanent_to_choose`]), and sacrificed as the total cost is
//!   paid (CR 702.119c, 601.2h): it's still on the battlefield while the total cost is
//!   determined and mana abilities are activated, so it can be tapped for mana first.
//! * Only generic mana is reduced; the colored part of the emerge cost remains.

use super::chosen_permanent::Choice;
use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::CastOption;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::mana::ManaCost;
use crate::object::*;
use crate::types::*;

/// The name recorded in `CastInfo::paid` when a spell is cast for its emerge cost.
pub const EMERGE: &str = "emerge";

/// `Condition::Custom`: a spell with emerge that the ability's controller is casting is on
/// top of the stack ("When you sacrifice ~ while casting a spell with emerge"), whether or
/// not it's being cast for its emerge cost.
pub const CASTING_A_SPELL_WITH_EMERGE: &str = "emerge:you're casting a spell with emerge";

/// What the emerge ability says to sacrifice: a creature, or a [quality] permanent.
fn quality(kw: &Keyword) -> Filter {
    kw.filter.clone().unwrap_or_else(Filter::creature)
}

/// Permanents `p` could sacrifice to cast `card` for this emerge cost.
fn candidates(g: &Game, p: PlayerId, card: ObjectId, kw: &Keyword) -> Vec<ObjectId> {
    let q = quality(kw);
    let ctx = Ctx::new(Some(card), p);
    g.permanents()
        .filter(|o| o.controller == p && o.id != card)
        .map(|o| o.id)
        .filter(|o| g.matches(*o, &q, &ctx) && !g.cant_be_sacrificed(*o))
        .collect()
}

pub struct Emerge;

impl KeywordRules for Emerge {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Emerge]
    }

    fn custom_condition(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        if name != CASTING_A_SPELL_WITH_EMERGE {
            return None;
        }
        Some(
            g.special.casting > 0
                && g.stack.last().is_some_and(|s| {
                    let o = g.obj(*s);
                    o.is_spell()
                        && o.controller == ctx.controller
                        && o.chars.has_keyword(KeywordKind::Emerge)
                }),
        )
    }

    fn cast_options(&self, g: &Game, p: PlayerId, card: ObjectId, kw: &Keyword) -> Vec<CastOption> {
        let Some(cost) = kw.cost.clone() else {
            return vec![];
        };
        if candidates(g, p, card, kw).is_empty() {
            return vec![];
        }
        let o = g.obj(card);
        let mut opt = CastOption::normal(FaceState::Front);
        opt.method = CastMethod::Keyword(KeywordKind::Emerge);
        if o.zone != Zone::Hand(p) {
            let chars = crate::spell_preview::characteristics_as_begun(g, p, card, &opt);
            if !g.permitted_cards(p).contains(&card) || !g.permission_allows(p, card, &chars, false)
            {
                return vec![];
            }
        }
        super::set_alternative_keyword_cost(g, p, KeywordKind::Emerge, &cost, &mut opt);
        opt.tag = Some(EMERGE);
        vec![opt]
    }

    /// CR 702.119a, 702.119c: the total cost is reduced by generic mana equal to the mana
    /// value of the permanent chosen to be sacrificed.
    fn permanent_to_choose(
        &self,
        g: &Game,
        p: PlayerId,
        card: ObjectId,
        kw: &Keyword,
    ) -> Option<Choice> {
        Some(Choice {
            prompt: "Choose a permanent to sacrifice (emerge)",
            candidates: candidates(g, p, card, kw),
            or_none: false,
            pay: |filter, count| CostPart::Sacrifice { filter, count },
            less: |g, c| ManaCost::generic(g.mana_value_of(c)),
        })
    }
}

inventory::submit! { KeywordRegistration(&Emerge) }

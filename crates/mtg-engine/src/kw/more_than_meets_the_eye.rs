//! CR 702.162 More Than Meets the Eye: "More Than Meets the Eye [cost]" means "You may cast
//! this card converted by paying [cost] rather than its mana cost" (CR 702.162a). It
//! functions in any zone from which the spell may be cast, and follows the rules for
//! alternative costs (CR 601.2b, 601.2f–h): it can't be combined with another alternative
//! cost, but additional costs, cost increases and reductions apply to it.
//!
//! A spell cast converted is put onto the stack with its back face up and has only that
//! face's characteristics (CR 712.6b, 712.8a); its mana value is still that of its front
//! face (CR 202.3b). A copy of it has the back face's characteristics too (CR 707.2). A
//! resolving permanent spell enters with the same face up (CR 712.10).

use super::{KeywordRegistration, KeywordRules};
use crate::casting::CastOption;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::object::*;
use crate::types::*;

/// The name recorded in `CastInfo::paid` when a spell is cast converted with its More
/// Than Meets the Eye ability.
pub const MORE_THAN_MEETS_THE_EYE: &str = "more than meets the eye";

pub struct MoreThanMeetsTheEye;

impl KeywordRules for MoreThanMeetsTheEye {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::MoreThanMeetsTheEye]
    }

    fn cast_options(&self, g: &Game, p: PlayerId, card: ObjectId, kw: &Keyword) -> Vec<CastOption> {
        let o = g.obj(card);
        // Only a double-faced card can be cast converted (CR 712.8a).
        if !o.card.as_ref().is_some_and(|d| d.back().is_some()) {
            return vec![];
        }
        let Some(cost) = kw.cost.clone() else {
            return vec![];
        };
        let mut opt = CastOption::normal(FaceState::Back);
        opt.method = CastMethod::Keyword(KeywordKind::MoreThanMeetsTheEye);
        // Only from a zone the card could be cast from: its owner's hand, or a zone an
        // effect lets them cast it from (as the spell it would be, CR 601.3e).
        if o.zone != Zone::Hand(p) {
            let chars = crate::spell_preview::characteristics_as_begun(g, p, card, &opt);
            if !g.permitted_cards(p).contains(&card) || !g.permission_allows(p, card, &chars, false)
            {
                return vec![];
            }
        }
        super::set_alternative_keyword_cost(
            g,
            p,
            KeywordKind::MoreThanMeetsTheEye,
            &cost,
            &mut opt,
        );
        opt.tag = Some(MORE_THAN_MEETS_THE_EYE);
        vec![opt]
    }
}

inventory::submit! { KeywordRegistration(&MoreThanMeetsTheEye) }

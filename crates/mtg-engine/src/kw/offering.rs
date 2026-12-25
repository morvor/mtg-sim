//! CR 702.48 Offering: "[Quality] offering" means "As an additional cost to cast this
//! spell, you may sacrifice a [quality] permanent. If you chose to pay the additional
//! cost, this spell's total cost is reduced by the sacrificed permanent's mana cost, and
//! you may cast this spell any time you could cast an instant." (CR 702.48a).
//!
//! Casting with offering is a way of casting the card (the [`CastMethod::Keyword`]
//! `Offering`, with flash). The permanent is chosen as the spell is proposed
//! ([`KeywordRules::permanent_to_choose`]) and sacrificed as the total cost is paid
//! (CR 702.48b), so it can be tapped for mana first; its mana cost reduces the total cost as
//! that's determined (CR 702.48c, 118.7, 601.2f).

use super::chosen_permanent::Choice;
use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::CastOption;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::object::{CastMethod, FaceState, Zone};
use crate::types::*;

/// The name recorded in the spell's paid costs when it's cast with offering.
pub const OFFERING: &str = "offering";

/// Permanents `p` could sacrifice for this offering.
fn offerable(g: &Game, p: PlayerId, card: ObjectId, kw: &Keyword) -> Vec<ObjectId> {
    let quality = kw.filter.clone().unwrap_or(Filter::Permanent);
    let ctx = Ctx::new(Some(card), p);
    g.permanents()
        .filter(|o| o.controller == p && o.id != card)
        .map(|o| o.id)
        .filter(|o| g.matches(*o, &quality, &ctx) && !g.cant_be_sacrificed(*o))
        .collect()
}

pub struct Offering;

impl KeywordRules for Offering {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Offering]
    }

    /// Casting it with offering: any time an instant could be cast (CR 702.48a).
    fn cast_options(&self, g: &Game, p: PlayerId, card: ObjectId, kw: &Keyword) -> Vec<CastOption> {
        let o = g.obj(card);
        if o.zone != Zone::Hand(p) && !g.permitted_cards(p).contains(&card) {
            return vec![];
        }
        if offerable(g, p, card, kw).is_empty() {
            return vec![];
        }
        let mut opt = CastOption::normal(FaceState::Front);
        opt.method = CastMethod::Keyword(KeywordKind::Offering);
        opt.flash = true;
        opt.tag = Some(OFFERING);
        vec![opt]
    }

    /// CR 702.48a–c: the total cost is reduced by the mana cost of the permanent chosen to be
    /// sacrificed.
    fn permanent_to_choose(
        &self,
        g: &Game,
        p: PlayerId,
        card: ObjectId,
        kw: &Keyword,
    ) -> Option<Choice> {
        Some(Choice {
            prompt: "Choose a permanent to sacrifice (offering)",
            candidates: offerable(g, p, card, kw),
            or_none: false,
            pay: |filter, count| CostPart::Sacrifice { filter, count },
            less: |g, c| g.obj(c).chars.mana_cost.clone().unwrap_or_default(),
        })
    }
}

inventory::submit! { KeywordRegistration(&Offering) }

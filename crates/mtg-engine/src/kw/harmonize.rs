//! CR 702.180 Harmonize.
//!
//! * "Harmonize [cost]" means "You may cast this card from your graveyard by paying
//!   [cost] and tapping up to one untapped creature you control rather than paying this
//!   spell's mana cost," "If you cast this spell using its harmonize ability, its total
//!   cost is reduced by an amount of generic mana equal to the tapped creature's power,"
//!   and "If the harmonize cost was paid, exile this card instead of putting it anywhere
//!   else any time it would leave the stack." (CR 702.180a). It's an alternative cost
//!   (CR 601.2b, 601.2f–h): timing restrictions still apply, and the spell's mana value
//!   doesn't change.
//! * The creature to tap is chosen as the player chooses to pay the harmonize cost
//!   (CR 601.2b, [`KeywordRules::permanent_to_choose`]) and tapped as the total cost is paid
//!   (CR 702.180b, 601.2h), so no mana ability can tap it. Its power is a cost reduction
//!   (CR 601.2f; the cards' rulings), of generic mana only, applied before an effect that sets
//!   a minimum total cost.
//! * A harmonize ability granted with "Its harmonize cost is equal to its mana cost" has
//!   no cost of its own ([`Keyword::cost`] is `None`): the card's mana cost is paid.

use super::chosen_permanent::Choice;
use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::CastOption;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::mana::ManaCost;
use crate::object::*;
use crate::types::*;

/// The name recorded in `CastInfo::paid` when a spell is cast using its harmonize
/// ability.
pub const HARMONIZE: &str = "harmonize";

fn is_harmonize(method: &CastMethod) -> bool {
    *method == CastMethod::Keyword(KeywordKind::Harmonize)
}

/// Whether the spell was cast using its harmonize ability.
pub fn cast_with_harmonize(g: &Game, spell: ObjectId) -> bool {
    g.obj(spell)
        .stack
        .as_deref()
        .is_some_and(|s| is_harmonize(&s.cast.method))
}

/// Untapped creatures `p` controls that could be tapped for the harmonize cost of `card`.
fn candidates(g: &Game, p: PlayerId, card: ObjectId) -> Vec<ObjectId> {
    g.permanents()
        .filter(|o| o.controller == p && o.id != card && o.is_creature() && !o.tapped)
        .map(|o| o.id)
        .collect()
}

pub struct Harmonize;

impl KeywordRules for Harmonize {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Harmonize]
    }

    /// "If the harmonize cost was paid, exile this card instead of putting it anywhere
    /// else any time it would leave the stack."
    fn derived(&self, _kw: &Keyword) -> Option<Vec<Ability>> {
        let mut s = StaticAbility::new(StaticEffect::Replacement(ReplacementDef {
            event: ReplacementEvent::ZoneChange {
                filter: Filter::Source,
                from: Some(ZoneKind::Stack),
                to: None,
            },
            action: ReplacementAction::MoveInstead(Destination::zone(ZoneKind::Exile)),
            self_replacement: false,
            optional: false,
        }));
        s.zone = FunctionZone::Stack;
        s.condition = Some(Condition::CostPaid(HARMONIZE.into()));
        Some(vec![AbilityDef::new(
            AbilityKind::Static(s),
            KeywordKind::Harmonize.name(),
        )])
    }

    /// "You may cast this card from your graveyard by paying [cost] ... rather than paying
    /// this spell's mana cost."
    fn cast_options(&self, g: &Game, p: PlayerId, card: ObjectId, kw: &Keyword) -> Vec<CastOption> {
        if !crate::as_though::in_graveyard_for(g, p, card) {
            return vec![];
        }
        let mut opt = CastOption::normal(FaceState::Front);
        opt.method = CastMethod::Keyword(KeywordKind::Harmonize);
        let cost = match &kw.cost {
            Some(c) => c.clone(),
            None => {
                // A card with no mana cost has an unpayable harmonize cost (CR 118.6).
                let chars = g.option_characteristics(card, &opt);
                Cost::mana(
                    chars
                        .mana_cost
                        .clone()
                        .unwrap_or_else(crate::cost_rules::unpayable),
                )
            }
        };
        super::set_alternative_keyword_cost(g, p, KeywordKind::Harmonize, &cost, &mut opt);
        opt.tag = Some(HARMONIZE);
        vec![opt]
    }

    /// CR 702.180a–b: the total cost is reduced by generic mana equal to the power of the
    /// creature chosen to be tapped, if one is.
    fn permanent_to_choose(
        &self,
        g: &Game,
        p: PlayerId,
        card: ObjectId,
        _kw: &Keyword,
    ) -> Option<Choice> {
        Some(Choice {
            prompt: "Choose up to one untapped creature to tap (harmonize)",
            candidates: candidates(g, p, card),
            or_none: true,
            pay: |filter, count| CostPart::TapUntapped { filter, count },
            less: |g, c| ManaCost::generic(g.obj(c).power().max(0) as u32),
        })
    }

    /// "Exile it instead of putting it anywhere else" applies wherever the card would go,
    /// after any other replacement effect: its controller has nothing to choose among the
    /// keywords' destinations.
    fn resolved_destination_replaces(&self) -> bool {
        false
    }

    /// But an effect replacing the spell's being put into a graveyard may be applied
    /// first, and then this one doesn't apply (CR 616.1).
    fn resolved_destination_anywhere_else(&self) -> bool {
        true
    }

    fn resolved_destination(
        &self,
        g: &Game,
        spell: ObjectId,
        _kw: &Keyword,
    ) -> Option<(Zone, LibraryPosition)> {
        cast_with_harmonize(g, spell).then_some((Zone::Exile, LibraryPosition::Top))
    }
}

inventory::submit! { KeywordRegistration(&Harmonize) }

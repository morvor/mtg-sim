//! CR 702.196 Beam me up.
//!
//! * "Beam me up [cost]" means "You may cast this card from your graveyard if the
//!   resulting spell is an instant or sorcery spell by paying [cost] and returning a
//!   creature you control to its owner's hand rather than paying its mana cost" and "If
//!   the beam me up cost was paid, exile this card instead of putting it anywhere else any
//!   time it would leave the stack." (CR 702.196a). It's an alternative cost (CR 601.2b,
//!   601.2f–h): timing restrictions still apply.
//! * The creature returned is part of the cost (`CostPart::ReturnToHand`), chosen and
//!   returned as the cost is paid. A creature that can't be beamed up
//!   (`ObjectAction::BeamedUp`, "Enchanted permanent ... can't be beamed up", Marooned)
//!   can't be returned to pay it (CR 702.196b).
//! * An effect may grant it with "The beam me up cost is equal to that spell's mana cost"
//!   (Scotty, Miracle Worker): the keyword then has no cost of its own ([`Keyword::cost`]
//!   is `None`), and the mana cost of the spell the card becomes is paid (an unpayable
//!   cost for one with no mana cost, CR 118.6). "Scotty can't be beamed up to cast a spell
//!   this way" is the granted keyword's [`Keyword::filter`]: which creatures can be
//!   returned to pay for that ability, not for another beam me up ability the card has.

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::CastOption;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::object::*;
use crate::types::*;

/// The name recorded in `CastInfo::paid` when a spell is cast using its beam me up
/// ability.
pub const BEAM_ME_UP: &str = "beam me up";

/// `Filter::Custom`: a creature that can be beamed up (CR 702.196b).
pub const CAN_BE_BEAMED_UP: &str = "beam me up: can be beamed up";

/// Whether the spell was cast using its beam me up ability.
pub fn cast_with_beam_me_up(g: &Game, spell: ObjectId) -> bool {
    g.obj(spell)
        .stack
        .as_deref()
        .is_some_and(|s| s.cast.method == CastMethod::Keyword(KeywordKind::BeamMeUp))
}

/// The creatures that can pay the return-to-hand part of `kw`'s cost.
fn returnable(kw: &Keyword) -> Filter {
    let mut parts = vec![
        Filter::creature().you_control(),
        Filter::Custom(CAN_BE_BEAMED_UP.into()),
    ];
    // "[This permanent] can't be beamed up to cast a spell this way."
    parts.extend(kw.filter.clone());
    Filter::and(parts)
}

pub struct BeamMeUp;

impl KeywordRules for BeamMeUp {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::BeamMeUp]
    }

    /// "If the beam me up cost was paid, exile this card instead of putting it anywhere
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
        s.condition = Some(Condition::CostPaid(BEAM_ME_UP.into()));
        Some(vec![AbilityDef::new(
            AbilityKind::Static(s),
            KeywordKind::BeamMeUp.name(),
        )])
    }

    /// "You may cast this card from your graveyard if the resulting spell is an instant or
    /// sorcery spell by paying [cost] and returning a creature you control to its owner's
    /// hand rather than paying its mana cost."
    fn cast_options(&self, g: &Game, p: PlayerId, card: ObjectId, kw: &Keyword) -> Vec<CastOption> {
        if !crate::as_though::in_graveyard_for(g, p, card) {
            return vec![];
        }
        // One way per face or half it could be cast as (CR 709.3): "if the resulting spell
        // is an instant or sorcery spell".
        let mut out = Vec::new();
        for face in crate::casting::castable_faces(g, card) {
            let mut opt = CastOption::normal(face);
            opt.method = CastMethod::Keyword(KeywordKind::BeamMeUp);
            let chars = g.option_characteristics(card, &opt);
            if !(chars.is(CardType::Instant) || chars.is(CardType::Sorcery)) {
                continue;
            }
            let cost = match &kw.cost {
                Some(c) => c.clone(),
                // "The beam me up cost is equal to that spell's mana cost."
                None => Cost::mana(
                    chars
                        .mana_cost
                        .clone()
                        .unwrap_or_else(crate::cost_rules::unpayable),
                ),
            };
            let cost = cost.with(CostPart::ReturnToHand {
                filter: returnable(kw),
                count: Value::c(1),
            });
            super::set_alternative_keyword_cost(g, p, KeywordKind::BeamMeUp, &cost, &mut opt);
            opt.tag = Some(BEAM_ME_UP);
            out.push(opt);
        }
        out
    }

    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, _ctx: &Ctx) -> Option<bool> {
        (name == CAN_BE_BEAMED_UP)
            .then(|| !crate::prohibitions::object_cant(g, id, ObjectAction::BeamedUp))
    }

    /// "Exile it instead of putting it anywhere else" applies wherever the card would go,
    /// after any other replacement effect.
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
        cast_with_beam_me_up(g, spell).then_some((Zone::Exile, LibraryPosition::Top))
    }
}

inventory::submit! { KeywordRegistration(&BeamMeUp) }

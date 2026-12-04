//! "{X}: You may choose a creature card in your hand whose mana cost could be paid by some
//! amount of, or all of, the mana you spent on {X}. If you do, you may cast that card face
//! down as a 2/2 creature spell without paying its mana cost. If the creature that spell
//! becomes as it resolves has not been turned face up and would assign or deal damage, be
//! dealt damage, or become tapped, instead it's turned face up and assigns or deals damage,
//! is dealt damage, or becomes tapped. Activate only as a sorcery." (Illusionary Mask).
//!
//! The cost and the activation restriction are compiled as usual; the three sentences are
//! a choice of a card in your hand (`kw/face_down_cast.rs`'s filter), the face-down cast
//! if you chose one (CR 608.2g, 708.4), and the replacement effect on the creature that
//! spell becomes (CR 614.1a), each a construct of `kw/face_down_cast.rs`.

use super::AbilityPattern;
use crate::ability::*;
use crate::kw::face_down_cast as fdc;
use crate::oracle::CompileContext;
use std::sync::Arc;

/// The card chosen.
pub const CHOSEN_CARD: Var = vars::USER + 52_190;

const CHOOSE: &str = "You may choose a creature card in your hand whose mana cost could be paid by some amount of, or all of, the mana you spent on {X}. ";
const CAST: &str = "If you do, you may cast that card face down as a 2/2 creature spell without paying its mana cost. ";
const INSTEAD: &str = "If the creature that spell becomes as it resolves has not been turned face up and would assign or deal damage, be dealt damage, or become tapped, instead it's turned face up and assigns or deals damage, is dealt damage, or becomes tapped.";

fn face_down_cast(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if block.contains('\n') {
        return None;
    }
    let (cost, effect) = crate::oracle::split_cost(block)?;
    // "mana you spent on {X}": the cost is {X}.
    if cost.trim() != "{X}" {
        return None;
    }
    let rest = effect.trim().strip_prefix(CHOOSE)?;
    let rest = rest.strip_prefix(CAST)?;
    let tail = rest.strip_prefix(INSTEAD)?;
    // The cost and the activation restrictions, with a placeholder effect.
    let v = crate::oracle::parse_ability(&format!("{cost}: You gain 1 life.{tail}"), ctx)?;
    let [a] = v.as_slice() else {
        return None;
    };
    let mut a = (**a).clone();
    let AbilityKind::Activated(act) = &mut a.kind else {
        return None;
    };
    if !matches!(act.body.effect, Effect::GainLife { .. }) {
        return None;
    }
    let card = Filter::and(vec![
        Filter::Type(crate::types::CardType::Creature),
        Filter::InZone(ZoneKind::Hand),
        Filter::OwnedBy(PlayerRel::You),
        Filter::Custom(fdc::PAYABLE_WITH_SPENT.into()),
    ]);
    act.body = Body::effect(Effect::seq(vec![
        Effect::Store {
            var: CHOSEN_CARD,
            sel: Sel::Choose {
                chooser: PlayerRef::You,
                filter: card,
                count: Value::Const(1),
                up_to: true,
                store: None,
            },
        },
        Effect::If {
            cond: Condition::SelNonEmpty(Sel::Var(CHOSEN_CARD)),
            then: Box::new(Effect::seq(vec![
                Effect::Custom(fdc::cast_face_down(CHOSEN_CARD).into()),
                Effect::Custom(fdc::TURNS_UP_INSTEAD.into()),
            ])),
            otherwise: Box::new(Effect::Noop),
        },
    ]));
    a.text = block.to_string();
    Some(vec![Arc::new(a)])
}

inventory::submit! { AbilityPattern { name: "face-down cast: choose a creature card payable with the mana spent on {X}, cast it face down, turn it face up instead", priority: 41, parse: face_down_cast } }

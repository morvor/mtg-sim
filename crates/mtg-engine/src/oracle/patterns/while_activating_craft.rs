//! "When ~ is exiled from the battlefield while you're activating a craft ability, ..."
//! (Market Gnome): the zone-change trigger qualified by the activation in progress
//! (CR 602.2: activating an ability includes paying its costs, CR 601.2g-h): it's exiled
//! as a material paying a craft ability's cost (CR 702.167a), or by a mana ability
//! activated while paying it (its rulings). The condition is part of the trigger event
//! ([`TriggerCond::Where`]), checked as the event happens.

use super::TriggerPattern;
use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};

/// [`Condition::Custom`]: the ability's controller is activating a craft ability (one is
/// being put onto the stack or its costs paid).
pub const ACTIVATING_CRAFT: &str = "activating: you're activating a craft ability";

fn while_activating_craft(t: &str) -> Option<(TriggerCond, Sel, PlayerRef)> {
    let t = crate::oracle::phrases::end(t.trim());
    let head = t.strip_suffix(" while you're activating a craft ability")?;
    if head != "~ is exiled from the battlefield" {
        return None;
    }
    let (trigger, it, player) =
        crate::oracle::triggers::parse_trigger_condition(&format!("when {head}"))?;
    Some((
        TriggerCond::Where {
            trigger: Box::new(trigger),
            cond: Condition::Custom(ACTIVATING_CRAFT.into()),
        },
        it,
        player,
    ))
}

inventory::submit! { TriggerPattern { name: "~ is exiled from the battlefield while you're activating a craft ability", priority: 100, parse: while_activating_craft } }

struct ActivatingCraft;

impl KeywordRules for ActivatingCraft {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    /// A craft ability of an object is being activated by the ability's controller (the
    /// game records the abilities being activated, including while mana abilities are
    /// activated to pay their costs).
    fn custom_condition(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        if name != ACTIVATING_CRAFT {
            return None;
        }
        Some(g.special.activating.iter().any(|(p, src, uid)| {
            *p == ctx.controller
                && g.try_obj(*src).is_some_and(|o| {
                    o.chars
                        .abilities
                        .iter()
                        .any(|a| a.uid == *uid && crate::kw::craft::is_craft_ability(a))
                })
        }))
    }
}

inventory::submit! { KeywordRegistration(&ActivatingCraft) }

//! "At the beginning of your upkeep, ~ deals 2 damage to each opponent. This ability
//! triggers only if ~ is on the battlefield or if ~ is in your graveyard and you control a
//! Giant." (Quakebringer; CR 113.6, 603.3)
//!
//! The ability functions on the battlefield and, under a condition, in your graveyard: it
//! is compiled as the same triggered ability twice, once for each zone it functions in,
//! the graveyard one triggering only if the condition is true as the event happens (a
//! condition of the trigger event, not an intervening "if" checked again on resolution).
//! On the battlefield it triggers whether or not the condition holds (Quakebringer's
//! ruling: "its ability will trigger even if it's no longer a Giant and you don't control
//! another Giant").

use super::AbilityPattern;
use crate::ability::*;
use crate::oracle::CompileContext;

const TAIL: &str =
    " This ability triggers only if ~ is on the battlefield or if ~ is in your graveyard and ";

fn triggers_only_if_zones(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (ability, cond) = block.split_once(TAIL)?;
    let cond = cond.strip_suffix('.')?;
    let base = crate::oracle::parse_ability(ability, ctx)?;
    let [base] = base.as_slice() else { return None };
    let AbilityKind::Triggered(t) = &base.kind else {
        return None;
    };
    if t.zone != FunctionZone::Battlefield || t.intervening_if.is_some() {
        return None;
    }
    let cond = crate::oracle::statics::parse_condition(&cond.to_lowercase(), ctx)?;
    let mut g = t.clone();
    g.trigger = TriggerCond::Where {
        trigger: Box::new(t.trigger.clone()),
        cond,
    };
    g.zone = FunctionZone::Graveyard;
    Some(vec![
        AbilityDef::new(AbilityKind::Triggered(t.clone()), block),
        AbilityDef::new(AbilityKind::Triggered(g), block),
    ])
}

inventory::submit! { AbilityPattern { name: "[triggered ability]. This ability triggers only if ~ is on the battlefield or if ~ is in your graveyard and [condition]", priority: 50, parse: triggers_only_if_zones } }

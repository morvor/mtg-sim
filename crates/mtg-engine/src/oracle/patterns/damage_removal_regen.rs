//! "[Objects] can't be regenerated this turn." (CR 701.19c): a restriction lasting until
//! end of turn that stops regeneration shields and effects from replacing the objects'
//! destruction (including destruction for lethal damage, CR 704.5g).
//!
//! - "Target creature can't be regenerated this turn."
//! - "~ deals 1 damage to target creature. It can't be regenerated this turn."
//! - "A creature dealt damage this way can't be regenerated this turn."

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::{object_ref, Builder};

fn p_cant_regenerate(l: &str, b: &mut Builder) -> Option<Effect> {
    let who = l.strip_suffix(" can't be regenerated this turn")?;
    let filter = match who {
        "a creature dealt damage this way" | "creatures dealt damage this way" => {
            Filter::and(vec![
                Filter::In(Box::new(Sel::Var(vars::DAMAGED))),
                Filter::creature(),
            ])
        }
        _ => {
            let (what, rest) = object_ref(who, b)?;
            if !rest.trim().is_empty() {
                return None;
            }
            match what {
                Sel::Target(_) | Sel::This | Sel::TriggerObject | Sel::Var(_) => {
                    Filter::In(Box::new(what))
                }
                _ => return None,
            }
        }
    };
    Some(Effect::AddRestriction {
        restriction: Restriction::CantBeRegenerated(filter),
        duration: Duration::EndOfTurn,
    })
}

inventory::submit! { EffectPattern { name: "damage_removal: can't be regenerated this turn", priority: 50, parse: p_cant_regenerate } }

/// "~ deals 2 damage to any target. If ~ was kicked, that creature can't be regenerated this
/// turn and if it would die this turn, exile it instead." (Scorching Lava): any target may be
/// a player, planeswalker or battle (CR 115.4), which "that creature" isn't about.
fn that_creature_of_any_target(l: &str, b: &mut Builder) -> Option<Effect> {
    let (then, sel) = match l.strip_prefix("that creature ") {
        Some(r) => (format!("it {r}"), b.it.clone()),
        None => {
            let r = l.strip_prefix("if that creature would die this turn, ")?;
            (format!("if it would die this turn, {r}"), b.it.clone())
        }
    };
    let Sel::Target(slot) = sel else {
        return None;
    };
    if !matches!(b.targets.get(slot as usize)?.what, TargetKind::AnyTarget) {
        return None;
    }
    Some(Effect::If {
        cond: Condition::SelMatches(sel, Filter::creature()),
        then: Box::new(crate::oracle::effects::parse_clause(&then, b)?),
        otherwise: Box::new(Effect::Noop),
    })
}

inventory::submit! { EffectPattern { name: "that creature, of any target", priority: 40, parse: that_creature_of_any_target } }

//! "you own a card named ~ in exile, in your hand, in your graveyard, and on the
//! battlefield" (Hedron Alignment): one card with that name in each of the zones at once
//! (CR 400.1), each the condition "you own a card named ~ in [zone]" the condition
//! grammar reads on its own.

use super::ConditionPattern;
use crate::ability::*;

fn own_named_in_zones(c: &str) -> Option<Condition> {
    let c = crate::oracle::phrases::end(c.trim());
    let head = "you own a card named ~ ";
    let zones = c.strip_prefix(head)?;
    let parts: Vec<&str> = zones
        .split(", ")
        .map(|z| z.strip_prefix("and ").unwrap_or(z))
        .collect();
    if parts.len() < 3 || !zones.contains(", and ") {
        return None;
    }
    let conds = parts
        .iter()
        .map(|z| crate::oracle::statics::parse_condition_free(&format!("{head}{z}")))
        .collect::<Option<Vec<Condition>>>()?;
    Some(Condition::And(conds))
}

inventory::submit! { ConditionPattern { name: "you own a card named ~ in [zone], [zone], and [zone]", priority: 100, parse: own_named_in_zones } }

//! Targets a spell has only if a cost was paid ("~ deals 4 damage to target creature. If ~ was
//! kicked, it also deals 4 damage to target player or planeswalker.", CR 601.2c, 702.33g).
//! Oracle text says so only by naming the target in the part that has its effect only then, so
//! the words can't show whether the target is chosen under that condition: a spell that wants
//! the second target without being kicked reads the same. This compares the two instead.

use super::Renderer;
use crate::ability::{Condition, Effect, TargetSpec};
use serde_json::Value as Json;

/// The conditions in force at each mention of target slot `slot` in `j`.
fn mentions(j: &Json, slot: usize, under: &mut Vec<Json>, out: &mut Vec<Vec<Json>>) {
    match j {
        Json::Array(v) => v.iter().for_each(|x| mentions(x, slot, under, out)),
        Json::Object(m) => {
            if m.len() == 1 && m.get("Target").and_then(Json::as_u64) == Some(slot as u64) {
                out.push(under.clone());
                return;
            }
            let parts = m.get("If").filter(|_| m.len() == 1).and_then(|f| {
                let part = |k: &str| f.get(k);
                Some((part("cond")?, part("then")?, part("otherwise")?))
            });
            if let Some((cond, then, otherwise)) = parts {
                mentions(cond, slot, under, out);
                under.push(cond.clone());
                mentions(then, slot, under, out);
                under.pop();
                under.push(match cond.get("Not") {
                    Some(c) => c.clone(),
                    None => serde_json::json!({ "Not": cond }),
                });
                mentions(otherwise, slot, under, out);
                under.pop();
                return;
            }
            m.values().for_each(|x| mentions(x, slot, under, out));
        }
        _ => {}
    }
}

/// Whether a condition is about the costs paid for the spell, known as its targets are chosen.
fn about_a_cost(c: &Json) -> bool {
    match c {
        Json::Object(m) => match (m.get("Not"), m.get("Custom")) {
            (Some(c), _) => about_a_cost(c),
            (_, Some(n)) => n.as_str().is_some_and(|n| n.contains("cost was paid")),
            _ => m.contains_key("CostPaid"),
        },
        _ => false,
    }
}

/// Whether slot `slot` is chosen exactly when the instructions that name it are performed, as
/// far as the costs paid decide that.
fn chosen_as_named(slot: usize, chosen_if: Option<&Condition>, e: &Json) -> bool {
    let mut at = Vec::new();
    mentions(e, slot, &mut Vec::new(), &mut at);
    match chosen_if {
        Some(c) => {
            let c = serde_json::to_value(c).unwrap_or_default();
            at.iter().all(|under| under.contains(&c))
        }
        // (Named both if the cost was paid and otherwise: "Target creature gets -2/-2. If ~ was
        // kicked, that creature gets -5/-5 instead.")
        None => !at.first().is_some_and(|first| {
            let costs = first.iter().filter(|c| about_a_cost(c));
            costs.into_iter().any(|c| at.iter().all(|u| u.contains(c)))
        }),
    }
}

impl Renderer<'_> {
    /// A gap for each target chosen under another condition than its instructions'.
    pub(crate) fn check_target_conditions(&mut self, targets: &[TargetSpec], e: &Effect) {
        if targets.is_empty() {
            return;
        }
        let said = format!("{e:?}");
        let about_costs = said.contains("CostPaid") || said.contains("cost was paid");
        if !about_costs && targets.iter().all(|t| t.condition.is_none()) {
            return;
        }
        let Ok(j) = serde_json::to_value(e) else {
            return;
        };
        for (i, t) in targets.iter().enumerate() {
            if !chosen_as_named(i, t.condition.as_ref(), &j) {
                self.gap("a target chosen under another condition than its instruction's");
            }
        }
    }
}

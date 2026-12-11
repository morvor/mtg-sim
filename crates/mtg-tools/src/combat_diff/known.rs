//! Disagreements a registered reading of the engine (docs/interpretations/combat.md) or a
//! named harness limitation explains. Each is recognized by its exact shape, so that a new
//! disagreement of another shape on the same board still counts as unexplained.

use super::Mismatch;
use mtg_combat_ref::{Ability, Combat, Effect, ObjectId, State, Target};
use serde_json::Value as J;

/// The register id (or harness limitation) explaining the disagreement, if any.
pub fn reading(rec: &J, state: &State, m: &Mismatch) -> Option<&'static str> {
    if zero_tax(rec, state, m) {
        return Some("combat-tax-of-zero-is-a-cost");
    }
    if banding_trample(rec, state, m) {
        return Some("banding-assigner-may-trample-over");
    }
    None
}

/// `combat-tax-of-zero-is-a-cost` (decided): a tax that comes to {0} is still a cost, so a
/// requirement doesn't oblige the creature to attack or block; the reference leaves costs
/// of zero out (its attack/block cost parts "of zero are left out"). Shape: the engine
/// accepts a declaration the reference rejects only for not maximizing requirements, and
/// every creature of the reference's witness that the declaration doesn't use has a cost
/// of zero to attack or block.
fn zero_tax(rec: &J, state: &State, m: &Mismatch) -> bool {
    let attack = matches!(
        m.field.as_str(),
        "declared attack" | "random attack legality"
    );
    let block = matches!(m.field.as_str(), "declared block" | "random block legality");
    if !(attack || block) || m.engine.as_bool() == Some(false) || m.reference == J::Bool(true) {
        return false;
    }
    let Some(v) = violations(&m.detail) else {
        return false;
    };
    let only_maximize = v.iter().all(|x| {
        matches!(
            x["violation"].as_str(),
            Some("attack_requirements_not_maximized") | Some("block_requirements_not_maximized")
        )
    });
    if v.is_empty() || !only_maximize {
        return false;
    }
    let declared = declaration(&m.detail);
    let used: Vec<u64> = declared
        .as_ref()
        .map(|d| {
            let key = if attack { "attackers" } else { "blockers" };
            d[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|x| x["creature"].as_u64())
                .collect()
        })
        .unwrap_or_default();
    let zero_cost = |id: ObjectId| -> bool {
        let Some(p) = state.permanent(id) else {
            return false;
        };
        let own = if attack {
            p.abilities.contains(&Ability::AttackCost(0))
        } else {
            p.abilities.contains(&Ability::BlockCost(0))
        };
        let tax = state.effects.iter().any(|e| match e {
            Effect::AttackCost { amount: 0, .. } => attack,
            Effect::BlockCost { amount: 0 } => block,
            _ => false,
        });
        own || tax
    };
    let _ = rec;
    // The witness's creatures the declaration leaves out: at least one, each with a cost
    // of zero (a creature the declaration uses, paying a real cost, isn't this reading).
    v.iter().all(|x| {
        let unused: Vec<u64> = x["witness"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|w| w["creature"].as_u64())
            .filter(|c| !used.contains(c))
            .collect();
        !unused.is_empty() && unused.iter().all(|c| zero_cost(*c as ObjectId))
    })
}

/// `banding-assigner-may-trample-over` (provisional): when banding makes the defending
/// player assign a blocked trampler's damage (702.22j), the engine lets them assign the
/// excess beyond lethal damage to the player, planeswalker or battle it attacks (trample,
/// 702.19b); the reference's reading 7 keeps it among the blockers. Shape: a damage
/// assignment the reference rejects for a recipient that is the source's attack target (or
/// the attacked planeswalker's controller), or engine-offered recipients that add only
/// those, for a trampler blocked by a creature with banding or "bands with other".
fn banding_trample(rec: &J, state: &State, m: &Mismatch) -> bool {
    if rec["kind"] != "damage" {
        return false;
    }
    let Ok(combat) = serde_json::from_value::<Combat>(rec["combat"].clone()) else {
        return false;
    };
    let qualifies = |src: ObjectId, to: &[Target]| -> bool {
        let Some(p) = state.permanent(src) else {
            return false;
        };
        if !(p.has_ability(&Ability::Trample) || p.has_ability(&Ability::TrampleOverPlaneswalkers))
        {
            return false;
        }
        let Some(a) = combat.attacker(src) else {
            return false;
        };
        let banded = combat.blockers_of(src).iter().any(|b| {
            state.permanent(*b).is_some_and(|x| {
                x.has(|ab| matches!(ab, Ability::Banding | Ability::BandsWithOther(_)))
            })
        });
        let mut beyond: Vec<Target> = a.target.into_iter().collect();
        if let Some(Target::Permanent(pw)) = a.target {
            if let Some(x) = state.permanent(pw) {
                beyond.push(Target::Player(x.controller));
            }
        }
        banded && !to.is_empty() && to.iter().all(|t| beyond.contains(t))
    };
    match m.field.as_str() {
        "damage assignment" => {
            // "source N can't assign damage to X (510.1b-d, 702.19)"
            let d = &m.detail;
            let Some(i) = d.find("source ") else {
                return false;
            };
            let rest = &d[i + 7..];
            let src: Option<ObjectId> = rest.split_whitespace().next().and_then(|x| x.parse().ok());
            let Some(j) = rest.find("can't assign damage to ") else {
                return false;
            };
            let t = &rest[j + "can't assign damage to ".len()..];
            let to = if let Some(x) = t.strip_prefix("Player(") {
                x.split(')')
                    .next()
                    .and_then(|n| n.parse().ok())
                    .map(Target::Player)
            } else if let Some(x) = t.strip_prefix("Permanent(") {
                x.split(')')
                    .next()
                    .and_then(|n| n.parse().ok())
                    .map(Target::Permanent)
            } else {
                None
            };
            matches!((src, to), (Some(s), Some(to)) if qualifies(s, &[to]))
        }
        "damage recipients offered" => {
            let src: Option<ObjectId> = m
                .detail
                .strip_prefix("creature ")
                .and_then(|x| x.parse().ok());
            let e: Vec<Target> = serde_json::from_value(m.engine.clone()).unwrap_or_default();
            let r: Vec<Target> = serde_json::from_value(m.reference.clone()).unwrap_or_default();
            let extra: Vec<Target> = e.iter().filter(|t| !r.contains(t)).copied().collect();
            let missing = r.iter().any(|t| !e.contains(t));
            !missing && matches!(src, Some(s) if qualifies(s, &extra))
        }
        _ => false,
    }
}

/// The reference's violations in a mismatch's detail ("... violations [...] (obeyed ...").
fn violations(detail: &str) -> Option<Vec<J>> {
    let i = detail.find(" violations ")?;
    let rest = &detail[i + " violations ".len()..];
    let j = rest.rfind(" (obeyed")?;
    serde_json::from_str(&rest[..j]).ok()
}

/// The declaration in a mismatch's detail ("declaration {...} violations ...").
fn declaration(detail: &str) -> Option<J> {
    let rest = detail.strip_prefix("declaration ")?;
    let j = rest.find(" violations ")?;
    serde_json::from_str(&rest[..j]).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn mismatch(field: &str, detail: &str) -> Mismatch {
        Mismatch {
            field: field.into(),
            engine: json!(true),
            reference: json!(false),
            detail: detail.into(),
        }
    }

    /// A zero tax explains a declaration that leaves out the witness's creature with a cost
    /// of zero, not one whose witness creature the declaration uses paying a real cost (the
    /// engine's old paid-block behavior, which this reading must not hide).
    #[test]
    fn zero_tax_reading_needs_an_unused_zero_cost_creature() {
        let state: State = serde_json::from_value(json!({
            "active_player": 1,
            "players": [{"id": 1}, {"id": 2}],
            "permanents": [
                {"id": 10, "controller": 1, "types": ["creature"],
                 "abilities": ["attacks_each_combat_if_able", {"attack_cost": 0}]},
                {"id": 20, "controller": 2, "types": ["creature"], "abilities": [{"block_cost": 1}]},
            ]
        }))
        .unwrap();
        let rec = json!({"kind": "attack"});
        let zero = mismatch(
            "random attack legality",
            r#"declaration {"attackers":[],"bands":[]} violations [{"violation":"attack_requirements_not_maximized","obeyed":0,"max":1,"witness":[{"creature":10,"target":{"player":2}}]}] (obeyed 0, max 1)"#,
        );
        assert_eq!(
            reading(&rec, &state, &zero),
            Some("combat-tax-of-zero-is-a-cost")
        );
        let paid = mismatch(
            "declared block",
            r#"declaration {"blockers":[{"creature":20,"attackers":[11]}]} violations [{"violation":"block_requirements_not_maximized","obeyed":0,"max":1,"witness":[{"creature":20,"attackers":[10]}]}] (obeyed 0, max 1)"#,
        );
        assert_eq!(reading(&json!({"kind": "block"}), &state, &paid), None);
    }
}

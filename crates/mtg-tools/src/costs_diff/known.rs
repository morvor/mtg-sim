//! Disagreements a registered reading (docs/interpretations/) fully explains, counted apart
//! from the unexplained ones. Each reading re-runs the reference with the reading applied,
//! so a disagreement is explained only when the reading accounts for all of it (unit tests
//! on doctored records below).

use super::{announcements, engine_keys, ref_key, subject, x_in, Key, Mismatch};
use mtg_costs_ref::*;
use serde_json::{json, Value as J};
use std::collections::BTreeSet;

/// The register entry explaining `m` on `rec`, if one does.
pub fn reading(rec: &J, m: &Mismatch) -> Option<&'static str> {
    if m.field != "total cost" {
        return None;
    }
    if minimum_counts_symbols(rec) {
        return Some("minimum-total-cost-counts-symbols-before-the-ways-are-applied");
    }
    if phyrexian_reduced(rec) {
        return Some("phyrexian-symbol-colored-reduction");
    }
    None
}

/// The totals the reference reaches for `rec`, its announcements changed by `ann` and its
/// minimum total mana by `min` (given the announcement).
fn totals(
    rec: &J,
    any_phyrexian: bool,
    min: impl Fn(&Announcement, &[ManaCost], u64) -> u64,
) -> Option<(BTreeSet<Key>, BTreeSet<Key>)> {
    let mut rec = rec.clone();
    if any_phyrexian {
        for w in rec["phyrexian"].as_array_mut().into_iter().flatten() {
            w["way"] = json!("auto");
        }
    }
    let base_min = rec["minimum"].as_u64().unwrap_or(0);
    let x_raw = rec["x"].as_u64().unwrap_or(0);
    let probe = subject(&rec).ok()?;
    let x = if x_in(&probe.costs) { x_raw } else { 0 };
    let alt = probe
        .card
        .as_ref()
        .is_some_and(|c| !c.alt_costs.is_empty())
        .then_some(0);
    let anns = announcements(&probe.costs, &rec["phyrexian"], x).ok()?;
    let mut keys = BTreeSet::new();
    for mut a in anns {
        a.alternative = alt;
        let mut r = rec.clone();
        r["minimum"] = json!(min(&a, &probe.costs, base_min));
        let s = subject(&r).ok()?;
        for t in s.all_totals(&a).ok()? {
            keys.insert(ref_key(&t));
        }
    }
    Some((engine_keys(&rec["engine"]["total"]).ok()?, keys))
}

/// `minimum-total-cost-counts-symbols-before-the-ways-are-applied` (provisional): the
/// minimum total cost (Trinisphere) counts a Phyrexian symbol as one mana and a {2/C}
/// symbol as two whatever way they're paid. Applied: the minimum is lowered by one for each
/// Phyrexian symbol announced as 2 life and each monocolored hybrid symbol announced as
/// its color.
fn minimum_counts_symbols(rec: &J) -> bool {
    if rec["minimum"].as_u64().unwrap_or(0) == 0 {
        return false;
    }
    let Some((eng, reached)) = totals(rec, false, |a, costs, min| {
        let mut less = a.phyrexian.iter().filter(|p| **p == PhyPay::Life).count() as u64;
        let mut k = 0;
        for c in costs {
            for s in &c.symbols {
                if let Symbol::Hybrid(HybridHalf::Generic(n), _)
                | Symbol::Hybrid(_, HybridHalf::Generic(n)) = *s
                {
                    if !matches!(a.hybrid.get(k), Some(HybridHalf::Generic(_))) {
                        less += n.saturating_sub(1);
                    }
                }
                if matches!(s, Symbol::Hybrid(..)) {
                    k += 1;
                }
            }
        }
        min.saturating_sub(less)
    }) else {
        return false;
    };
    eng.is_subset(&reached)
}

/// `phyrexian-symbol-colored-reduction` (decided): a reduction by colored mana reduces a
/// Phyrexian symbol of its color, the player taken to have announced paying it with mana.
/// Applied: each Phyrexian symbol of a color a reduction names may be announced either way.
fn phyrexian_reduced(rec: &J) -> bool {
    let colors: BTreeSet<char> = rec["effects"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["kind"] == "reduce_mana")
        .flat_map(|e| {
            e["cost"]
                .as_str()
                .unwrap_or("")
                .chars()
                .filter(|c| "WUBRG".contains(*c))
                .collect::<Vec<_>>()
        })
        .collect();
    let named = rec["phyrexian"].as_array().into_iter().flatten().any(|w| {
        w["way"] == "life"
            && w["symbol"]
                .as_str()
                .is_some_and(|s| s.chars().any(|c| colors.contains(&c)))
    });
    if !named {
        return false;
    }
    let Some((eng, reached)) = totals(rec, true, |_, _, m| m) else {
        return false;
    };
    eng.is_subset(&reached)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(cost: &str, total: &[&str], life: u64, way: &str, minimum: u64, effects: J) -> J {
        json!({
            "kind": "cast",
            "payer": 0,
            "active": [0],
            "main_phase": true,
            "players": [
                {"id": 0, "life": 20, "left": false, "pool": [], "hand": [], "graveyard": []},
                {"id": 1, "life": 20, "left": false, "pool": [], "hand": [], "graveyard": []}
            ],
            "permanents": [],
            "omitted": [],
            "spell": {"id": 50, "name": "Doctored", "mana_cost": cost, "types": ["sorcery"],
                "subtypes": [], "colors": [], "snow": false, "power": 0, "convoke": false,
                "delve": false, "improvise": false, "x_colors": null},
            "alt": null,
            "additional": [],
            "own_additional": [],
            "x": 0,
            "phyrexian": [{"symbol": "{U/P}", "way": way}],
            "effects": effects,
            "minimum": minimum,
            "engine": {"total": {"symbols": total, "any_type": false, "unpayable": false,
                "life": life, "loyalty": null, "other": []}, "mana_value": 1}
        })
    }

    fn mismatch() -> Mismatch {
        Mismatch {
            field: "total cost".into(),
            engine: J::Null,
            reference: J::Null,
            detail: String::new(),
        }
    }

    #[test]
    fn trinisphere_counting_a_phyrexian_symbol_paid_with_life_is_explained() {
        // Gitaxian Probe under Trinisphere, {U/P} announced as 2 life: the engine's {2}
        // and 2 life (the reading); the reference's {3} and 2 life.
        let r = record("{U/P}", &["{2}"], 2, "life", 3, json!([]));
        assert_eq!(
            reading(&r, &mismatch()),
            Some("minimum-total-cost-counts-symbols-before-the-ways-are-applied")
        );
        // A total the reading doesn't give is not explained.
        let r = record("{U/P}", &["{1}"], 2, "life", 3, json!([]));
        assert_eq!(reading(&r, &mismatch()), None);
        // Nor without a minimum.
        let r = record("{U/P}", &["{2}"], 2, "life", 0, json!([]));
        assert_eq!(reading(&r, &mismatch()), None);
    }

    #[test]
    fn a_colored_reduction_of_a_phyrexian_symbol_announced_as_life_is_explained() {
        // {1}{U/P} announced as 2 life, "costs {U} less": the engine's {1} (the reduction
        // took the symbol, no life); the reference's {1} and 2 life.
        let red =
            json!([{"kind": "reduce_mana", "cost": "{U}", "times": 1, "colored_only": false}]);
        let r = record("{1}{U/P}", &["{1}"], 0, "life", 0, red.clone());
        assert_eq!(
            reading(&r, &mismatch()),
            Some("phyrexian-symbol-colored-reduction")
        );
        // {0} isn't what the reading gives.
        let r = record("{1}{U/P}", &["{0}"], 0, "life", 0, red);
        assert_eq!(reading(&r, &mismatch()), None);
        // A reduction of another color doesn't explain it.
        let other =
            json!([{"kind": "reduce_mana", "cost": "{B}", "times": 1, "colored_only": false}]);
        let r = record("{1}{U/P}", &["{1}"], 0, "life", 0, other);
        assert_eq!(reading(&r, &mismatch()), None);
    }
}

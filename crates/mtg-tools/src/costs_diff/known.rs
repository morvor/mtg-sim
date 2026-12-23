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
    None
}

/// The totals the reference reaches for `rec`, its minimum total mana given by `min` (for
/// each announcement), with the engine's totals.
fn totals(
    rec: &J,
    min: impl Fn(&Announcement, &[ManaCost], u64) -> u64,
) -> Option<(BTreeSet<Key>, BTreeSet<Key>)> {
    let base_min = rec["minimum"].as_u64().unwrap_or(0);
    let x_raw = rec["x"].as_u64().unwrap_or(0);
    let probe = subject(rec).ok()?;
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
    let Some((eng, reached)) = totals(rec, |a, costs, min| {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn record(cost: &str, total: &[&str], life: u64, way: &str, minimum: u64, effects: J) -> J {
        record_ways(cost, total, life, &[("{U/P}", way)], minimum, effects)
    }

    /// A doctored record of a sorcery costing `cost`, its Phyrexian symbols announced as
    /// `ways` (symbol, way), and the engine's total `total` and `life`.
    fn record_ways(
        cost: &str,
        total: &[&str],
        life: u64,
        ways: &[(&str, &str)],
        minimum: u64,
        effects: J,
    ) -> J {
        let phyrexian: Vec<J> = ways
            .iter()
            .map(|(s, w)| json!({"symbol": s, "way": w}))
            .collect();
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
            "phyrexian": phyrexian,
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
    fn a_colored_reduction_taking_a_phyrexian_symbol_announced_as_life_isnt_explained() {
        // {1}{U/P} announced as 2 life, "costs {U} less": a total of {1} without the 2 life
        // would be a bug (interpretation `phyrexian-symbol-announced-as-life-isnt-reduced`;
        // the engine and the reference both charge {1} and 2 life).
        let red =
            json!([{"kind": "reduce_mana", "cost": "{U}", "times": 1, "colored_only": false}]);
        let r = record("{1}{U/P}", &["{1}"], 0, "life", 0, red);
        assert_eq!(reading(&r, &mismatch()), None);
        // Thundering Tanadon's {4}{G/P}{G/P}, one announced {G} and the other 2 life, under
        // a colored-only {G} reduction: {4} and 2 life. Taking the one announced as life
        // and keeping the {G} would be another.
        let ways = [("{G/P}", "mana:G"), ("{G/P}", "life")];
        let red = json!([{"kind": "reduce_mana", "cost": "{G}", "times": 1, "colored_only": true}]);
        let r = record_ways("{4}{G/P}{G/P}", &["{4}", "{G}"], 0, &ways, 0, red);
        assert_eq!(reading(&r, &mismatch()), None);
    }
}

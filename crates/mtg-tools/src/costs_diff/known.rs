//! Disagreements a registered reading (docs/interpretations/) fully explains, counted apart
//! from the unexplained ones. Each reading re-runs the reference with the reading applied,
//! so a disagreement is explained only when the reading accounts for all of it (unit tests
//! on doctored records below).

use super::{
    announcements, cheapest_by_halves, engine_keys, engine_offers, half_name, model, ref_key,
    subject, x_in, Key, Mismatch, HYBRID_FIELD,
};
use mtg_costs_ref::*;
use serde_json::{json, Value as J};
use std::collections::{BTreeMap, BTreeSet};

/// The register entry explaining `m` on `rec`, if one does.
pub fn reading(rec: &J, m: &Mismatch) -> Option<&'static str> {
    if m.field == HYBRID_FIELD {
        return hybrid_half_reduced(rec).then_some("hybrid-half-for-a-reduction");
    }
    if m.field != "total cost" {
        return None;
    }
    if phyrexian_reduced(rec) {
        return Some("phyrexian-symbol-colored-reduction");
    }
    None
}

/// `hybrid-half-for-a-reduction` (decided): a reduction that finds no plain mana of the
/// cost to reduce takes a hybrid symbol of it, as though its controller had announced the
/// half it reduces; the halves of the other symbols are free. So the engine's offers are
/// explained if they're exactly the reference's cheapest totals over the announcements that
/// give some of the symbols one half each: a generic half for a reduction by generic mana, a
/// colored one for a reduction by mana of that color, and no more symbols than the
/// reductions have mana of each.
fn hybrid_half_reduced(rec: &J) -> bool {
    // The mana the reductions name, by half: colors, and generic mana (`None`).
    let mut by_color: BTreeMap<String, u64> = BTreeMap::new();
    let mut generic = 0;
    for e in rec["effects"].as_array().into_iter().flatten() {
        let times = e["times"].as_u64().unwrap_or(1);
        match e["kind"].as_str() {
            Some("reduce_generic") => generic += e["amount"].as_u64().unwrap_or(0),
            Some("reduce_mana") => {
                for s in e["cost"].as_str().unwrap_or("").split(['{', '}']) {
                    if let Ok(n) = s.parse::<u64>() {
                        generic += n * times;
                    } else if !s.is_empty() {
                        *by_color.entry(s.to_string()).or_default() += times;
                        // Colored mana the cost has none of reduces generic mana, unless
                        // the effect says it reduces colored mana only.
                        if e["colored_only"] != true {
                            generic += times;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let Ok(subj) = subject(rec) else {
        return false;
    };
    let x = if x_in(&subj.costs) {
        rec["x"].as_u64().unwrap_or(0)
    } else {
        0
    };
    let alt = subj
        .card
        .as_ref()
        .is_some_and(|c| !c.alt_costs.is_empty())
        .then_some(0);
    let (Ok(offers), Ok(anns)) = (
        engine_offers(rec),
        announcements(&subj.costs, &rec["phyrexian"], x),
    ) else {
        return false;
    };
    let mut reached = Vec::new();
    for mut a in anns {
        a.alternative = alt;
        match subj.all_totals(&a) {
            Ok(ts) => reached.extend(ts.into_iter().map(|t| (a.clone(), t))),
            Err(_) => return false,
        }
    }
    let by_halves = cheapest_by_halves(&reached);
    let hybrids: Vec<[HybridHalf; 2]> = subj
        .costs
        .iter()
        .flat_map(|c| &c.symbols)
        .filter_map(|s| match *s {
            Symbol::Hybrid(a, b) => Some([a, b]),
            _ => None,
        })
        .collect();
    // Each symbol free, or given one of its halves.
    (1..3usize.pow(hybrids.len() as u32)).any(|mut i| {
        let mut given: Vec<Option<String>> = Vec::new();
        let (mut of_color, mut of_generic) = (BTreeMap::<String, u64>::new(), 0);
        for h in &hybrids {
            let half = (i % 3 > 0).then(|| h[i % 3 - 1]);
            i /= 3;
            match half {
                Some(HybridHalf::Generic(_)) => of_generic += 1,
                Some(h) => *of_color.entry(half_name(&h)).or_default() += 1,
                None => {}
            }
            given.push(half.as_ref().map(half_name));
        }
        if of_generic > generic
            || of_color
                .iter()
                .any(|(c, n)| by_color.get(c).is_none_or(|have| n > have))
        {
            return false;
        }
        let agreeing: Vec<&BTreeSet<Key>> = by_halves
            .iter()
            .filter(|(halves, _)| {
                let same = |(g, h): (&Option<String>, &String)| g.as_ref().is_none_or(|g| g == h);
                given.iter().zip(halves.iter()).all(same)
            })
            .map(|(_, keys)| keys)
            .collect();
        agreeing.iter().all(|keys| !keys.is_disjoint(&offers))
            && offers
                .iter()
                .all(|o| agreeing.iter().any(|keys| keys.contains(o)))
    })
}

/// The totals the reference reaches for `rec`, with the engine's totals.
fn totals(rec: &J) -> Option<(BTreeSet<Key>, BTreeSet<Key>)> {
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
        for t in probe.all_totals(&a).ok()? {
            keys.insert(ref_key(&t));
        }
    }
    Some((engine_keys(&rec["engine"]["total"]).ok()?, keys))
}

/// The colors a symbol of the reference's model is (or may be paid with).
fn symbol_colors(s: &Symbol) -> Vec<Color> {
    match *s {
        Symbol::Color(c) | Symbol::Phyrexian(c) => vec![c],
        Symbol::HybridPhyrexian(a, b) => vec![a, b],
        Symbol::Hybrid(a, b) => [a, b]
            .into_iter()
            .filter_map(|h| match h {
                HybridHalf::Color(c) => Some(c),
                _ => None,
            })
            .collect(),
        _ => vec![],
    }
}

/// `phyrexian-symbol-colored-reduction` (decided): a reduction by colored mana reduces a
/// Phyrexian symbol of its color, the player taken to have announced paying it with mana
/// (the symbols announced to be paid with mana go first; the announcements of 2 life carry
/// over to the symbols left). Applied exactly where the number of symbols it takes is
/// plain: for each color the reductions name whose only symbols in the cost are Phyrexian
/// symbols announced as 2 life, as many of them as the reductions have symbols of that
/// color are announced as mana instead (any of them: they're alike); a cost with another
/// symbol of that color isn't explained.
fn phyrexian_reduced(rec: &J) -> bool {
    let mut by_color: BTreeMap<char, u64> = BTreeMap::new();
    for e in rec["effects"].as_array().into_iter().flatten() {
        if e["kind"] != "reduce_mana" {
            continue;
        }
        let times = e["times"].as_u64().unwrap_or(1);
        for c in e["cost"].as_str().unwrap_or("").chars() {
            if "WUBRG".contains(c) {
                *by_color.entry(c).or_default() += times;
            }
        }
    }
    let Ok(probe) = subject(rec) else {
        return false;
    };
    let ways: Vec<String> = rec["phyrexian"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|w| w["way"].as_str().unwrap_or("auto").to_string())
        .collect();
    let letter = |c: Color| {
        model::type_letter(ManaType::Color(c))
            .chars()
            .next()
            .unwrap_or('?')
    };
    let mut rec = rec.clone();
    let mut flipped = false;
    for (&c, &n) in &by_color {
        // The cost's symbols of that color: Phyrexian ones announced as life (by their
        // index among the Phyrexian symbols), and any other.
        let mut life = Vec::new();
        let mut other = false;
        let mut k = 0;
        for cost in &probe.costs {
            for s in &cost.symbols {
                let phyrexian = matches!(s, Symbol::Phyrexian(_) | Symbol::HybridPhyrexian(..));
                let has = symbol_colors(s).into_iter().any(|x| letter(x) == c);
                if has {
                    if phyrexian && ways.get(k).map(String::as_str) == Some("life") {
                        life.push(k);
                    } else {
                        other = true;
                    }
                }
                if phyrexian {
                    k += 1;
                }
            }
        }
        if life.is_empty() {
            continue;
        }
        if other {
            return false;
        }
        for &i in life.iter().take(n as usize) {
            rec["phyrexian"][i]["way"] = json!(format!("mana:{c}"));
            flipped = true;
        }
    }
    if !flipped {
        return false;
    }
    let Some((eng, reached)) = totals(&rec) else {
        return false;
    };
    eng.is_subset(&reached)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(cost: &str, total: &[&str], life: u64, way: &str, effects: J) -> J {
        record_ways(cost, total, life, &[("{U/P}", way)], effects)
    }

    /// A doctored record of a sorcery costing `cost`, its Phyrexian symbols announced as
    /// `ways` (symbol, way), and the engine's total `total` and `life`.
    fn record_ways(cost: &str, total: &[&str], life: u64, ways: &[(&str, &str)], effects: J) -> J {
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
            "minimum": 0,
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
    fn a_colored_reduction_of_a_phyrexian_symbol_announced_as_life_is_explained() {
        // {1}{U/P} announced as 2 life, "costs {U} less": the engine's {1} (the reduction
        // took the symbol, no life); the reference's {1} and 2 life.
        let red =
            json!([{"kind": "reduce_mana", "cost": "{U}", "times": 1, "colored_only": false}]);
        let r = record("{1}{U/P}", &["{1}"], 0, "life", red.clone());
        assert_eq!(
            reading(&r, &mismatch()),
            Some("phyrexian-symbol-colored-reduction")
        );
        // {0} isn't what the reading gives.
        let r = record("{1}{U/P}", &["{0}"], 0, "life", red);
        assert_eq!(reading(&r, &mismatch()), None);
        // A reduction of another color doesn't explain it.
        let other =
            json!([{"kind": "reduce_mana", "cost": "{B}", "times": 1, "colored_only": false}]);
        let r = record("{1}{U/P}", &["{1}"], 0, "life", other);
        assert_eq!(reading(&r, &mismatch()), None);
    }

    fn reduce(cost: &str, colored_only: bool) -> J {
        json!([{"kind": "reduce_mana", "cost": cost, "times": 1, "colored_only": colored_only}])
    }

    #[test]
    fn a_reduction_of_one_color_doesnt_open_another_colors_phyrexian_symbol() {
        // {U/P}{B/P}, both announced as 2 life, "costs {U} less": the reading takes the
        // {U/P} (no life for it) and leaves the {B/P} to 2 life: {0} and 2 life.
        let ways = [("{U/P}", "life"), ("{B/P}", "life")];
        let r = record_ways("{U/P}{B/P}", &[], 2, &ways, reduce("{U}", false));
        assert_eq!(
            reading(&r, &mismatch()),
            Some("phyrexian-symbol-colored-reduction")
        );
        // An engine that charged the {B/P} announced as life with mana instead isn't
        // following the reading (re-running the reference with every Phyrexian symbol open
        // would reach {B}).
        let r = record_ways("{U/P}{B/P}", &["{B}"], 0, &ways, reduce("{U}", false));
        assert_eq!(reading(&r, &mismatch()), None);
    }

    #[test]
    fn only_as_many_symbols_as_the_reduction_takes_are_opened() {
        // {U/P}{U/P}, both announced as 2 life, "costs {U} less": one is taken, the other
        // still costs 2 life.
        let ways = [("{U/P}", "life"), ("{U/P}", "life")];
        let r = record_ways("{U/P}{U/P}", &[], 2, &ways, reduce("{U}", false));
        assert_eq!(
            reading(&r, &mismatch()),
            Some("phyrexian-symbol-colored-reduction")
        );
        // Charging the other one with mana isn't the reading.
        let r = record_ways("{U/P}{U/P}", &["{U}"], 0, &ways, reduce("{U}", false));
        assert_eq!(reading(&r, &mismatch()), None);
        // Nor is taking both with one {U}.
        let r = record_ways("{U/P}{U/P}", &[], 0, &ways, reduce("{U}", false));
        assert_eq!(reading(&r, &mismatch()), None);
    }

    #[test]
    fn a_symbol_announced_as_mana_goes_first() {
        // Thundering Tanadon's {4}{G/P}{G/P}, one announced {G} and the other 2 life, under
        // a colored-only {G} reduction (the register entry's example): {4} and 2 life,
        // which the reference reaches itself. A total that took the one announced as life
        // and kept the {G} isn't explained.
        let ways = [("{G/P}", "mana:G"), ("{G/P}", "life")];
        let r = record_ways(
            "{4}{G/P}{G/P}",
            &["{4}", "{G}"],
            0,
            &ways,
            reduce("{G}", true),
        );
        assert_eq!(reading(&r, &mismatch()), None);
    }
}

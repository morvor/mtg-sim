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
/// give the symbols the reductions take those halves ([`halves_taken`]).
fn hybrid_half_reduced(rec: &J) -> bool {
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
    let (Ok(offers), Ok(anns), Ok(taken)) = (
        engine_offers(rec),
        announcements(&subj.costs, &rec["phyrexian"], x),
        halves_taken(rec, &subj.costs, x),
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
    taken.iter().any(|given| {
        if given.iter().all(Option::is_none) {
            return false;
        }
        let agreeing: Vec<&BTreeSet<Key>> = by_halves
            .iter()
            .filter(|(halves, _)| {
                let same = |(g, h): (&Option<HybridHalf>, &String)| {
                    g.as_ref().is_none_or(|g| half_name(g) == *h)
                };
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

/// What the reductions have left of a cost.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Left {
    /// The mana that isn't hybrid: colored and colorless by type, and generic.
    plain: BTreeMap<ManaType, u64>,
    generic: u64,
    /// For each hybrid symbol of the cost, the half a reduction took it as, if one did.
    given: Vec<Option<HybridHalf>>,
}

impl Left {
    fn add(&mut self, c: &ManaCost, x: u64) {
        for s in &c.symbols {
            match *s {
                Symbol::Generic(n) => self.generic += n,
                Symbol::X => self.generic += x,
                Symbol::Color(c) => *self.plain.entry(ManaType::Color(c)).or_default() += 1,
                Symbol::Colorless => *self.plain.entry(ManaType::Colorless).or_default() += 1,
                Symbol::Hybrid(..) => self.given.push(None),
                _ => {}
            }
        }
    }

    /// Each way to take a symbol of `hybrids` that isn't taken yet as a half `f` accepts.
    fn symbols(
        &self,
        hybrids: &[[HybridHalf; 2]],
        f: impl Fn(HybridHalf) -> bool,
    ) -> Vec<(Left, HybridHalf)> {
        let mut out = Vec::new();
        for (i, h) in hybrids.iter().enumerate() {
            for half in h {
                if self.given[i].is_none() && f(*half) {
                    let mut l = self.clone();
                    l.given[i] = Some(*half);
                    out.push((l, *half));
                }
            }
        }
        out
    }

    /// `n` generic mana less: the plain generic mana first, then symbols taken as their
    /// generic half (what the reduction doesn't use of the last one is left to pay).
    fn less_generic(mut self, n: u64, hybrids: &[[HybridHalf; 2]]) -> BTreeSet<Left> {
        let n = {
            let plain = n.min(self.generic);
            self.generic -= plain;
            n - plain
        };
        let ways = self.symbols(hybrids, |h| matches!(h, HybridHalf::Generic(_)));
        if n == 0 || ways.is_empty() {
            return BTreeSet::from([self]);
        }
        let mut out = BTreeSet::new();
        for (mut l, half) in ways {
            if let HybridHalf::Generic(worth) = half {
                l.generic += worth.saturating_sub(n);
                out.extend(l.less_generic(n.saturating_sub(worth), hybrids));
            }
        }
        out
    }

    /// One mana of type `t` less: a plain symbol, or else a hybrid symbol with such a half,
    /// or else, unless the effect reduces colored mana only, a generic mana (CR 118.7b-d).
    fn less_mana(
        mut self,
        t: ManaType,
        colored_only: bool,
        hybrids: &[[HybridHalf; 2]],
    ) -> BTreeSet<Left> {
        if let Some(n) = self.plain.get_mut(&t).filter(|n| **n > 0) {
            *n -= 1;
            return BTreeSet::from([self]);
        }
        let ways = self.symbols(hybrids, |h| match h {
            HybridHalf::Color(c) => ManaType::Color(c) == t,
            HybridHalf::Colorless => t == ManaType::Colorless,
            HybridHalf::Generic(_) => false,
        });
        if !ways.is_empty() {
            return ways.into_iter().map(|(l, _)| l).collect();
        }
        if colored_only {
            return BTreeSet::from([self]);
        }
        self.less_generic(1, hybrids)
    }

    /// The mana left, each hybrid symbol as its larger half (CR 202.3f).
    fn mana(&self, hybrids: &[[HybridHalf; 2]]) -> u64 {
        let worth = |h: &HybridHalf| match h {
            HybridHalf::Generic(n) => *n,
            _ => 1,
        };
        let free = hybrids.iter().zip(&self.given).filter(|(_, g)| g.is_none());
        self.generic
            + self.plain.values().sum::<u64>()
            + free
                .map(|(h, _)| h.iter().map(worth).max().unwrap_or(0))
                .sum::<u64>()
    }
}

/// The halves the reductions of `rec` take the hybrid symbols of `costs` as (in order;
/// `None`: not taken), for each choice of the symbols taken (the reading doesn't say which
/// of several alike). The reductions are applied in the engine's order (`activation_costs.rs`,
/// register `cost-reductions-in-the-cheapest-order`): by an amount of generic mana, those
/// that leave one mana first, then by mana symbols, those by colored mana only first.
fn halves_taken(
    rec: &J,
    costs: &[ManaCost],
    x: u64,
) -> Result<BTreeSet<Vec<Option<HybridHalf>>>, String> {
    let hybrids: Vec<[HybridHalf; 2]> = costs
        .iter()
        .flat_map(|c| &c.symbols)
        .filter_map(|s| match *s {
            Symbol::Hybrid(a, b) => Some([a, b]),
            _ => None,
        })
        .collect();
    let mut start = Left {
        plain: BTreeMap::new(),
        generic: 0,
        given: Vec::new(),
    };
    for c in costs {
        start.add(c, x);
    }
    // Each reduction: its place in the order, its mana, and whether it's colored mana only.
    let mut reductions: Vec<(u8, ManaCost, bool)> = Vec::new();
    for e in rec["effects"].as_array().into_iter().flatten() {
        match e["kind"].as_str() {
            Some("increase") => {
                if let Some(m) = &model::cost_spec(&e["cost"])?.mana {
                    if m.symbols.iter().any(|s| matches!(s, Symbol::Hybrid(..))) {
                        return Err("an increase with hybrid symbols".into());
                    }
                    start.add(m, x);
                }
            }
            Some("reduce_generic") => {
                let n = Symbol::Generic(e["amount"].as_u64().unwrap_or(0));
                let order = if e["floor_one"] == true { 0 } else { 1 };
                reductions.push((order, ManaCost { symbols: vec![n] }, false));
            }
            Some("reduce_mana") => {
                let m = model::parse_mana(e["cost"].as_str().unwrap_or(""))?;
                let only = e["colored_only"] == true;
                for _ in 0..e["times"].as_u64().unwrap_or(1) {
                    reductions.push((if only { 2 } else { 3 }, m.clone(), only));
                }
            }
            _ => {}
        }
    }
    reductions.sort_by_key(|(order, ..)| *order);
    let mut ways = BTreeSet::from([start]);
    for (order, by, only) in reductions {
        for s in by.symbols {
            let mut next = BTreeSet::new();
            for l in ways {
                let mana = |c: Color| ManaType::Color(c);
                next.extend(match s {
                    Symbol::Generic(n) if order == 0 => {
                        let most = l.mana(&hybrids).saturating_sub(1);
                        l.less_generic(n.min(most), &hybrids)
                    }
                    Symbol::Generic(n) => l.less_generic(n, &hybrids),
                    Symbol::Snow => l.less_generic(1, &hybrids),
                    Symbol::Color(c) | Symbol::Phyrexian(c) => l.less_mana(mana(c), only, &hybrids),
                    Symbol::Colorless => l.less_mana(ManaType::Colorless, only, &hybrids),
                    // CR 118.7e: the player chooses the half.
                    Symbol::Hybrid(a, b) => {
                        let mut out = BTreeSet::new();
                        for h in [a, b] {
                            out.extend(match h {
                                HybridHalf::Color(c) => {
                                    l.clone().less_mana(mana(c), only, &hybrids)
                                }
                                HybridHalf::Colorless => {
                                    l.clone().less_mana(ManaType::Colorless, only, &hybrids)
                                }
                                HybridHalf::Generic(n) => l.clone().less_generic(n, &hybrids),
                            });
                        }
                        out
                    }
                    Symbol::X | Symbol::HybridPhyrexian(..) => BTreeSet::from([l]),
                });
            }
            ways = next;
        }
    }
    Ok(ways.into_iter().map(|l| l.given).collect())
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

    /// A doctored record of a sorcery costing `cost`, with the engine's total before the
    /// halves of its hybrid symbols are announced (`open`).
    fn hybrid_record(cost: &str, open: &[&str], effects: J) -> J {
        let mut r = record_ways(cost, open, 0, &[], effects);
        r["engine"]["total_open"] = r["engine"]["total"].clone();
        r
    }

    fn hybrid_mismatch() -> Mismatch {
        Mismatch {
            field: HYBRID_FIELD.into(),
            ..mismatch()
        }
    }

    fn generic_less(amount: u64, floor_one: bool) -> J {
        json!([{"kind": "reduce_generic", "amount": amount, "floor_one": floor_one}])
    }

    /// Asserts that `right` is explained as the reading's total of `cost` before the halves
    /// are announced, and that none of `wrong` is.
    fn check_taken(cost: &str, effects: J, right: &[&[&str]], wrong: &[&[&str]]) {
        let read = |open: &[&str]| {
            reading(
                &hybrid_record(cost, open, effects.clone()),
                &hybrid_mismatch(),
            )
        };
        for open in right {
            assert_eq!(
                read(open),
                Some("hybrid-half-for-a-reduction"),
                "{cost} with {effects}: {open:?}"
            );
        }
        for open in wrong {
            assert_eq!(read(open), None, "{cost} with {effects}: {open:?}");
        }
    }

    #[test]
    fn plain_mana_is_reduced_before_a_hybrid_symbol() {
        // {B}{B/R}, "costs {B} less": the {B} goes, and {B/R} is left open. An engine that
        // took the {B/R} and kept the {B} isn't following the reading.
        check_taken(
            "{B}{B/R}",
            reduce("{B}", true),
            &[],
            &[&["{B}"], &["{B/R}"]],
        );
        // Two {B} take both.
        let two = json!([{"kind": "reduce_mana", "cost": "{B}", "times": 2, "colored_only": true}]);
        check_taken("{B}{B/R}", two, &[&[]], &[&["{B}"]]);
        // {1}{2/W}, "costs {1} less": the {1} goes; {2/W} isn't made {1}.
        check_taken(
            "{1}{2/W}",
            generic_less(1, false),
            &[],
            &[&["{1}", "{1}"], &["{2}"]],
        );
        // "Costs {2} less" makes it {1}.
        check_taken("{1}{2/W}", generic_less(2, false), &[&["{1}"]], &[&["{W}"]]);
    }

    #[test]
    fn a_reduction_takes_no_more_symbols_than_it_has_mana_for() {
        // One {B} takes {B/R}, and isn't generic mana too that makes {2/W} {1} or {2}.
        check_taken(
            "{B/R}{2/W}",
            reduce("{B}", false),
            &[&["{2/W}"]],
            &[&["{2}"], &["{W}"], &["{1}"]],
        );
        // {2} is one {2/W}'s generic half, not one of each of two.
        check_taken(
            "{2/W}{2/U}",
            generic_less(2, false),
            &[&["{2/W}"], &["{2/U}"]],
            &[&["{2}"], &["{1}", "{1}"]],
        );
        check_taken(
            "{2/W}{2/U}",
            generic_less(3, false),
            &[&["{1}"]],
            &[&["{2/U}"]],
        );
    }

    #[test]
    fn a_reduction_that_keeps_one_mana_takes_symbols_too() {
        // "... can't reduce the mana in that cost to less than one mana": {2/W} becomes
        // {1}, not {0}; the last of {2/W}{2/U} too.
        check_taken(
            "{2/W}",
            generic_less(2, true),
            &[&["{1}"]],
            &[&[], &["{2}"]],
        );
        check_taken(
            "{2/W}{2/U}",
            generic_less(5, true),
            &[&["{1}"]],
            &[&[], &["{2/U}"]],
        );
    }

    #[test]
    fn colored_mana_the_cost_has_none_of_reduces_generic_halves() {
        // CR 118.7b-c: {W}{U} less takes one {2/W} as {W}, and one generic mana of the
        // other; an effect that reduces only colored mana leaves the other open.
        check_taken(
            "{2/W}{2/W}",
            reduce("{W}{U}", false),
            &[&["{1}"]],
            &[&["{2/W}"], &[]],
        );
        check_taken(
            "{2/W}{2/W}",
            reduce("{W}{U}", true),
            &[&["{2/W}"]],
            &[&["{1}"]],
        );
    }

    #[test]
    fn mana_a_cost_increase_adds_is_plain_mana() {
        // {2/W} with "costs {1} more" and "costs {1} less": the increase absorbs the
        // reduction, and every half is open.
        let both = json!([
            {"kind": "increase", "cost": {"mana": "{1}"}},
            {"kind": "reduce_generic", "amount": 1, "floor_one": false}
        ]);
        check_taken("{2/W}", both, &[], &[&["{1}", "{1}"], &["{1}"], &["{2/W}"]]);
    }
}

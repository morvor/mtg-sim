//! `layers-diff`: differential testing of the engine's layer system (CR 613) against the
//! clean-room reference implementation `crates/mtg-layers-ref` (work item nversion-layers-2).
//!
//! The engine exports a game state in the reference's JSON input format with what it
//! computed for each object (`mtg_engine::layers_export`); this module runs the reference on
//! it and compares names, card types, subtypes (and the every-creature-type flag),
//! supertypes, colors, ability multisets, power/toughness, base power/toughness, controller
//! and, for copies and face-down objects, copiable values. On a disagreement it prints the
//! reference's per-layer trace of the object.
//!
//! ```text
//! mtg-tools layers-diff --snapshots DIR       # boards the engine's tests end with (MTG_LAYERS_SNAPSHOT=DIR cargo test -p mtg-engine)
//! mtg-tools layers-diff --games N [--seed S] [--jobs J] [--turns T]   # random games of layer-heavy decks, every priority pass
//! mtg-tools layers-diff --stress              # hand-built stress boards (the reference's own test boards with real cards)
//! mtg-tools layers-diff --state FILE          # one exported state ({"state": ..., "observed": ...})
//! ```
//! Options: `--show N` disagreements printed in full (default 20), `--dump DIR` writes every
//! disagreeing state there, `--show-known` prints every disagreement a registered reading or
//! a named harness limitation explains (`known.rs`), `--quiet`.
//! `--game-timeout SECS` (`--games`, default 300): a game still running after that long is
//! reported as a HANG with its seed (and `hang_seed_N.json` in the `--dump` directory) and
//! left behind while the run goes on (after 3 HANGs no more games start); the run then
//! exits 1 (`crate::game_guard`). With `--snapshots`, a record whose comparison panics is
//! counted as an error (and dumped as `panic_*.json`), and the run goes on to the other
//! records.

pub mod games;
pub mod known;
pub mod stress;

use mtg_layers_ref::model::{Ability, Characteristics};
use mtg_layers_ref::{ComputedObject, ComputedState};
use serde_json::{json, Value as J};
use std::collections::{BTreeMap, HashSet};
use std::sync::OnceLock;

/// One field on which the engine and the reference disagree.
#[derive(Debug, Clone)]
pub struct Mismatch {
    pub object: String,
    pub name: String,
    pub field: String,
    pub engine: J,
    pub reference: J,
}

/// The outcome of comparing one exported state.
pub struct Outcome {
    pub mismatches: Vec<Mismatch>,
    /// Disagreements a registered reading explains, with its register id.
    pub known: Vec<(Mismatch, &'static str)>,
    pub computed: ComputedState,
}

fn names_of(abilities: &[Ability]) -> Vec<String> {
    let mut v: Vec<String> = abilities.iter().map(|a| a.name.to_lowercase()).collect();
    v.sort();
    v
}

fn lower_sorted(v: &J) -> Vec<String> {
    let mut out: Vec<String> = v
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str())
                .map(|s| s.to_lowercase())
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

fn strs<T: serde::Serialize>(v: &[T]) -> Vec<String> {
    let mut out: Vec<String> = v
        .iter()
        .filter_map(|x| serde_json::to_value(x).ok())
        .filter_map(|x| x.as_str().map(|s| s.to_lowercase()))
        .collect();
    out.sort();
    out
}

/// Subtypes compared: with the every-creature-type flag, the creature types are implied.
fn subtypes_cmp(v: Vec<String>, all: bool) -> Vec<String> {
    let mut v: Vec<String> = v
        .into_iter()
        .map(|s| s.replace('\u{2019}', "'"))
        .filter(|s| !(all && is_creature_type(s)))
        .collect();
    v.sort();
    v.dedup();
    v
}

/// Whether a subtype, compared in lowercase, is a creature type (some have a capital inside
/// a word: "Jem'Hadar", "Vau-N'Akat").
fn is_creature_type(lower: &str) -> bool {
    static LOWER: OnceLock<HashSet<String>> = OnceLock::new();
    LOWER
        .get_or_init(|| {
            mtg_engine::types::subtype_lists()
                .creature_set
                .iter()
                .map(|s| s.to_lowercase())
                .collect()
        })
        .contains(lower)
}

struct Side {
    name: J,
    colors: Vec<String>,
    card_types: Vec<String>,
    subtypes: Vec<String>,
    all_creature_types: bool,
    /// "All names of nonlegendary creature cards" (CR 612.7).
    all_creature_names: bool,
    supertypes: Vec<String>,
    abilities: Vec<String>,
    power: J,
    toughness: J,
}

fn engine_side(o: &J) -> Side {
    let all = o["all_creature_types"].as_bool().unwrap_or(false);
    Side {
        name: o["name"].clone(),
        colors: lower_sorted(&o["colors"]),
        card_types: lower_sorted(&o["card_types"]),
        subtypes: subtypes_cmp(lower_sorted(&o["subtypes"]), all),
        all_creature_types: all,
        all_creature_names: o["all_creature_names"].as_bool().unwrap_or(false),
        supertypes: lower_sorted(&o["supertypes"]),
        abilities: lower_sorted(&o["abilities"]),
        power: o["power"].clone(),
        toughness: o["toughness"].clone(),
    }
}

fn reference_side(c: &ComputedObject) -> Side {
    Side {
        name: json!(c.name),
        colors: strs(&c.colors),
        card_types: strs(&c.card_types),
        subtypes: subtypes_cmp(
            c.subtypes.iter().map(|s| s.to_lowercase()).collect(),
            c.all_creature_types,
        ),
        all_creature_types: c.all_creature_types,
        all_creature_names: c.all_creature_names,
        supertypes: strs(&c.supertypes),
        abilities: names_of(&c.abilities),
        power: json!(c.power),
        toughness: json!(c.toughness),
    }
}

fn reference_copiable(c: &Characteristics) -> Side {
    let colors = c.colors.clone().unwrap_or_else(|| {
        let mut v = c
            .mana_cost
            .as_deref()
            .map(mtg_layers_ref::mana::colors)
            .unwrap_or_default();
        for x in c.color_indicator.clone().unwrap_or_default() {
            if !v.contains(&x) {
                v.push(x);
            }
        }
        v
    });
    let all = false;
    Side {
        name: json!(c.name),
        colors: strs(&colors),
        card_types: strs(&c.card_types),
        subtypes: subtypes_cmp(c.subtypes.iter().map(|s| s.to_lowercase()).collect(), all),
        all_creature_types: all,
        all_creature_names: false,
        supertypes: strs(&c.supertypes),
        abilities: names_of(&c.abilities),
        power: json!(c.power),
        toughness: json!(c.toughness),
    }
}

fn diff_sides(out: &mut Vec<Mismatch>, id: &str, name: &str, prefix: &str, e: &Side, r: &Side) {
    let mut push = |field: &str, a: J, b: J| {
        if a != b {
            out.push(Mismatch {
                object: id.to_string(),
                name: name.to_string(),
                field: format!("{prefix}{field}"),
                engine: a,
                reference: b,
            });
        }
    };
    push("name", e.name.clone(), r.name.clone());
    push("colors", json!(e.colors), json!(r.colors));
    push("card_types", json!(e.card_types), json!(r.card_types));
    push("subtypes", json!(e.subtypes), json!(r.subtypes));
    if prefix.is_empty() {
        push(
            "all_creature_types",
            json!(e.all_creature_types),
            json!(r.all_creature_types),
        );
        push(
            "all_creature_names",
            json!(e.all_creature_names),
            json!(r.all_creature_names),
        );
    }
    push("supertypes", json!(e.supertypes), json!(r.supertypes));
    push("abilities", json!(e.abilities), json!(r.abilities));
    push("power", e.power.clone(), r.power.clone());
    push("toughness", e.toughness.clone(), r.toughness.clone());
}

/// Objects whose copiable values are compared: those a copy effect affects and face-down
/// ones.
fn copy_objects(state: &J) -> Vec<String> {
    let mut v = Vec::new();
    for e in state["effects"].as_array().into_iter().flatten() {
        let is_copy = e["mods"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|m| m.get("copy").is_some());
        if is_copy {
            for o in e["affects"]["objects"].as_array().into_iter().flatten() {
                if let Some(s) = o.as_str() {
                    v.push(s.to_string());
                }
            }
        }
    }
    for o in state["objects"].as_array().into_iter().flatten() {
        if o["face_down"].as_bool() == Some(true) {
            if let Some(s) = o["id"].as_str() {
                v.push(s.to_string());
            }
        }
    }
    v
}

/// Runs the reference on an exported state and compares it with what the engine observed.
pub fn compare(state: &J, observed: &J) -> Result<Outcome, String> {
    let gs = mtg_layers_ref::from_json(&state.to_string()).map_err(|e| e.to_string())?;
    let computed = mtg_layers_ref::compute(&gs).map_err(|e| e.to_string())?;
    let mut mismatches = Vec::new();
    let copies = copy_objects(state);
    for c in &computed.objects {
        let Some(o) = observed.get(&c.id) else {
            continue;
        };
        // A phased-out permanent is treated as though it doesn't exist (CR 702.26b): its
        // characteristics aren't observable, and the two implementations needn't agree on
        // which effects reach it (the reference applies none, reading 18).
        if c.phased_out {
            continue;
        }
        let name = o["name"].as_str().unwrap_or("").to_string();
        let e = engine_side(o);
        let r = reference_side(c);
        diff_sides(&mut mismatches, &c.id, &name, "", &e, &r);
        let zone = o["zone"].as_str().unwrap_or("");
        let on_bf = zone == "battlefield";
        if on_bf || zone == "stack" {
            let ec = o["controller"].as_u64().map(|x| x as u32);
            if ec != c.controller {
                mismatches.push(Mismatch {
                    object: c.id.clone(),
                    name: name.clone(),
                    field: "controller".into(),
                    engine: json!(ec),
                    reference: json!(c.controller),
                });
            }
        }
        // Base power and toughness where meaningful: a creature on the battlefield.
        if on_bf
            && c.card_types
                .contains(&mtg_layers_ref::model::CardType::Creature)
        {
            let eb = (o["base_power"].clone(), o["base_toughness"].clone());
            let rb = (json!(c.base_power), json!(c.base_toughness));
            if eb != rb {
                mismatches.push(Mismatch {
                    object: c.id.clone(),
                    name: name.clone(),
                    field: "base_pt".into(),
                    engine: json!([eb.0, eb.1]),
                    reference: json!([rb.0, rb.1]),
                });
            }
        }
        if copies.contains(&c.id) {
            let ec = engine_side(&o["copiable"]);
            let rc = reference_copiable(&c.copiable);
            diff_sides(&mut mismatches, &c.id, &name, "copiable.", &ec, &rc);
        }
    }
    let (known, mismatches): (Vec<_>, Vec<_>) = mismatches
        .into_iter()
        .map(|m| {
            let r = known::reading(state, observed, &computed, &m);
            (m, r)
        })
        .partition(|(_, r)| r.is_some());
    Ok(Outcome {
        mismatches: mismatches.into_iter().map(|(m, _)| m).collect(),
        known: known
            .into_iter()
            .map(|(m, r)| (m, r.unwrap_or_default()))
            .collect(),
        computed,
    })
}

/// The reference's trace for one object: each effect applied to it, by layer.
pub fn trace_of(computed: &ComputedState, id: &str) -> Vec<String> {
    computed
        .trace
        .iter()
        .filter(|t| t.objects.iter().any(|o| o == id))
        .map(|t| format!("{:>4}  {}", t.layer, t.effect))
        .collect()
}

/// A human-readable report of one disagreeing state.
pub fn describe(label: &str, state: &J, outcome: &Outcome) -> String {
    let mut s = format!("=== {label}\n");
    let mut by_obj: BTreeMap<&str, Vec<&Mismatch>> = BTreeMap::new();
    for m in &outcome.mismatches {
        by_obj.entry(&m.object).or_default().push(m);
    }
    for (id, ms) in by_obj {
        s.push_str(&format!("  {id} ({}):\n", ms[0].name));
        for m in ms {
            s.push_str(&format!(
                "    {}: engine {} | reference {}\n",
                m.field, m.engine, m.reference
            ));
        }
        s.push_str("    reference trace:\n");
        for t in trace_of(&outcome.computed, id) {
            s.push_str(&format!("      {t}\n"));
        }
    }
    let names: Vec<String> = state["objects"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|o| o["zone"] == "battlefield")
        .map(|o| {
            format!(
                "{}={}",
                o["id"].as_str().unwrap_or(""),
                o["printed"]["name"].as_str().unwrap_or("")
            )
        })
        .collect();
    s.push_str(&format!("  battlefield: {}\n", names.join(", ")));
    s
}

/// Counts for a run.
#[derive(Default)]
pub struct Tally {
    pub compared: usize,
    pub agreed: usize,
    pub disagreed: usize,
    pub skipped: BTreeMap<String, usize>,
    pub errors: BTreeMap<String, usize>,
    /// Disagreements grouped by (field, battlefield card names), with a sample label.
    pub groups: BTreeMap<String, (usize, String)>,
    pub reports: Vec<String>,
    /// States with disagreements a registered reading (or a named harness limitation)
    /// explains, by register id.
    pub readings: BTreeMap<String, usize>,
    /// The explained disagreements, printed with `--show-known`.
    pub known_reports: Vec<String>,
}

impl Tally {
    pub fn skip(&mut self, reason: &str) {
        *self.skipped.entry(reason.to_string()).or_default() += 1;
    }

    /// An error of the run: the reference rejected a state, or the engine or the export
    /// panicked. The run fails on any.
    pub fn error(&mut self, what: &str) {
        *self
            .errors
            .entry(what.chars().take(120).collect())
            .or_default() += 1;
    }

    /// Compares one exported state and records the outcome.
    pub fn record(&mut self, label: &str, state: &J, observed: &J, opts: &Opts) {
        match compare(state, observed) {
            Err(e) => self.error(&format!("reference error: {e}")),
            Ok(out) => {
                self.compared += 1;
                let mut ids: Vec<&str> = out.known.iter().map(|(_, r)| *r).collect();
                ids.sort();
                ids.dedup();
                for r in ids {
                    *self.readings.entry(r.to_string()).or_default() += 1;
                }
                if opts.show_known {
                    for (m, r) in &out.known {
                        self.known_reports.push(format!(
                            "=== {label}\n  {} ({}): {}: engine {} | reference {}\n    explained by: {r}",
                            m.object, m.name, m.field, m.engine, m.reference
                        ));
                    }
                }
                if out.mismatches.is_empty() {
                    self.agreed += 1;
                    if opts.dump_all {
                        if let Some(dir) = &opts.dump {
                            let _ = std::fs::create_dir_all(dir);
                            let file = format!("{}/ok_{}.json", dir, sanitize(label));
                            let _ = std::fs::write(
                                file,
                                serde_json::to_string_pretty(&json!({"label": label, "state": state, "observed": observed, "computed": out.computed}))
                                    .unwrap_or_default(),
                            );
                        }
                    }
                    return;
                }
                self.disagreed += 1;
                let mut fields: Vec<String> = out
                    .mismatches
                    .iter()
                    .map(|m| format!("{} of {}", m.field, m.name))
                    .collect();
                fields.sort();
                fields.dedup();
                let key = fields.join("; ");
                let e = self.groups.entry(key).or_insert((0, label.to_string()));
                e.0 += 1;
                let text = describe(label, state, &out);
                if let Some(dir) = &opts.dump {
                    let _ = std::fs::create_dir_all(dir);
                    let file = format!("{}/{}.json", dir, sanitize(label));
                    let _ = std::fs::write(
                        file,
                        serde_json::to_string_pretty(
                            &json!({"label": label, "state": state, "observed": observed}),
                        )
                        .unwrap_or_default(),
                    );
                }
                if e.0 == 1 && self.reports.len() < opts.show {
                    self.reports.push(text);
                }
            }
        }
    }

    pub fn merge(&mut self, o: Tally) {
        self.compared += o.compared;
        self.agreed += o.agreed;
        self.disagreed += o.disagreed;
        for (k, v) in o.skipped {
            *self.skipped.entry(k).or_default() += v;
        }
        for (k, v) in o.errors {
            *self.errors.entry(k).or_default() += v;
        }
        for (k, v) in o.readings {
            *self.readings.entry(k).or_default() += v;
        }
        for (k, (n, l)) in o.groups {
            let e = self.groups.entry(k).or_insert((0, l));
            e.0 += n;
        }
        self.reports.extend(o.reports);
        self.known_reports.extend(o.known_reports);
    }

    pub fn print(&self, what: &str, quiet: bool) {
        if !quiet {
            for r in &self.reports {
                println!("{r}");
            }
        }
        for r in &self.known_reports {
            println!("{r}");
        }
        println!("## {what}");
        println!(
            "compared {} states: {} agree, {} disagree",
            self.compared, self.agreed, self.disagreed
        );
        if !self.readings.is_empty() {
            println!("states with disagreements explained by registered readings:");
            for (k, v) in &self.readings {
                println!("  {v:>6}  {k}");
            }
        }
        let skipped: usize = self.skipped.values().sum();
        println!("skipped {skipped}:");
        let mut sk: Vec<_> = self.skipped.iter().collect();
        sk.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (k, v) in sk {
            println!("  {v:>6}  {k}");
        }
        if !self.errors.is_empty() {
            println!("errors:");
            for (k, v) in &self.errors {
                println!("  {v:>6}  {k}");
            }
        }
        if !self.groups.is_empty() {
            println!("disagreements by kind ({}):", self.groups.len());
            let mut gs: Vec<_> = self.groups.iter().collect();
            gs.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then(a.0.cmp(b.0)));
            for (k, (n, l)) in gs {
                println!("  {n:>6}  {k}   [e.g. {l}]");
            }
        }
    }
}

fn sanitize(label: &str) -> String {
    label
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect()
}

#[derive(Clone)]
pub struct Opts {
    pub dump_all: bool,
    pub show: usize,
    pub dump: Option<String>,
    pub quiet: bool,
    /// Print every explained disagreement (`--show-known`).
    pub show_known: bool,
}

fn arg<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

/// Compares the snapshots `MTG_LAYERS_SNAPSHOT=DIR cargo test` wrote.
pub fn snapshots(dir: &str, opts: &Opts) -> Tally {
    snapshots_with(dir, opts, &|t, label, v, opts| {
        t.record(label, &v["state"], &v["observed"], opts)
    })
}

/// [`snapshots`], comparing each board with `record`. A board whose comparison panics is an
/// error of the run (dumped as `panic_<label>.json`), and the run goes on. Each board is
/// labelled by its test, numbered from the second board of a test on (`<test> #2`, ...), so
/// several boards of one test don't share a label or a dump file.
pub(crate) fn snapshots_with(
    dir: &str,
    opts: &Opts,
    record: &dyn Fn(&mut Tally, &str, &J, &Opts),
) -> Tally {
    let mut t = Tally::default();
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .map(|d| d.filter_map(|e| e.ok()).map(|e| e.path()).collect())
        .unwrap_or_default();
    files.sort();
    let mut n_by_test: BTreeMap<String, usize> = BTreeMap::new();
    for f in files {
        let Ok(text) = std::fs::read_to_string(&f) else {
            continue;
        };
        for line in text.lines() {
            let Ok(v) = serde_json::from_str::<J>(line) else {
                t.skip("unreadable line");
                continue;
            };
            let test = v["test"].as_str().unwrap_or("?").to_string();
            // This harness's own tests (the stress boards, (c)) aren't the engine's tests.
            if test.starts_with("layers_diff::") {
                continue;
            }
            let n = n_by_test.entry(test.clone()).or_default();
            *n += 1;
            let label = if *n == 1 {
                test
            } else {
                format!("{test} #{n}")
            };
            if let Some(r) = v["skip"].as_str() {
                t.skip(r);
                continue;
            }
            if let Err(m) = crate::record_guard::catch(|| record(&mut t, &label, &v, opts)) {
                t.error(&format!("comparison panicked ({label}): {m}"));
                if let Some(dir) = &opts.dump {
                    let _ = std::fs::create_dir_all(dir);
                    let _ = std::fs::write(
                        format!("{}/panic_{}.json", dir, sanitize(&label)),
                        serde_json::to_string_pretty(&json!({"label": label, "state": v["state"], "observed": v["observed"]}))
                            .unwrap_or_default(),
                    );
                }
            }
        }
    }
    t
}

pub fn run(args: &[String]) {
    let opts = Opts {
        show: arg(args, "--show")
            .and_then(|s| s.parse().ok())
            .unwrap_or(20),
        dump: arg(args, "--dump").map(String::from),
        quiet: args.iter().any(|a| a == "--quiet"),
        dump_all: args.iter().any(|a| a == "--dump-all"),
        show_known: args.iter().any(|a| a == "--show-known"),
    };
    let mut any = false;
    // Exit status 1 when a run has an unexplained disagreement or an error (the reference
    // rejected a state, or the engine or the export panicked), for CI.
    let mut failed = false;
    let mut report = |t: Tally, what: &str| {
        t.print(what, opts.quiet);
        failed |= t.disagreed > 0 || !t.errors.is_empty();
    };
    if let Some(dir) = arg(args, "--snapshots") {
        any = true;
        report(snapshots(dir, &opts), "(a) test boards");
    }
    if args.iter().any(|a| a == "--stress") {
        any = true;
        report(stress::run(&opts), "(c) stress boards");
    }
    if let Some(n) = arg(args, "--games").and_then(|s| s.parse::<u64>().ok()) {
        any = true;
        let seed = arg(args, "--seed")
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);
        let jobs = arg(args, "--jobs")
            .and_then(|s| s.parse().ok())
            .unwrap_or(2);
        let turns = arg(args, "--turns")
            .and_then(|s| s.parse().ok())
            .unwrap_or(12);
        let limit = crate::game_guard::limit_from_args(args);
        report(
            games::run(n, seed, jobs, turns, limit, &opts),
            "(b) random games",
        );
    }
    if let Some(f) = arg(args, "--state") {
        any = true;
        let text = std::fs::read_to_string(f).expect("state file");
        let v: J = serde_json::from_str(&text).expect("JSON");
        match compare(&v["state"], &v["observed"]) {
            Ok(out) => {
                for (m, r) in &out.known {
                    println!(
                        "explained: {} ({}): {}: engine {} | reference {} [{r}]",
                        m.object, m.name, m.field, m.engine, m.reference
                    );
                }
                if out.mismatches.is_empty() {
                    println!("agree");
                } else {
                    println!("{}", describe(f, &v["state"], &out));
                    failed = true;
                }
            }
            Err(e) => {
                println!("reference error: {e}");
                failed = true;
            }
        }
    }
    if failed {
        std::process::exit(1);
    }
    if !any {
        eprintln!("usage: mtg-tools layers-diff [--snapshots DIR] [--stress] [--games N [--seed S] [--jobs J] [--turns T] [--game-timeout SECS]] [--state FILE] [--show N] [--dump DIR] [--dump-all] [--show-known] [--quiet]");
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An every-creature-type object's listed creature types are implied by the flag, those
    /// with a capital or an apostrophe inside a word too (diff-triage-2); its other subtypes
    /// are compared.
    #[test]
    fn creature_types_are_implied_by_the_every_creature_type_flag() {
        let subtypes = || {
            [
                "jem'hadar",
                "vau-n'akat",
                "jem\u{2019}hadar",
                "el-aurian",
                "q",
                "time lord",
                "treasure",
            ]
            .map(String::from)
            .to_vec()
        };
        assert_eq!(subtypes_cmp(subtypes(), true), ["treasure"]);
        assert_eq!(
            subtypes_cmp(subtypes(), false),
            [
                "el-aurian",
                "jem'hadar",
                "q",
                "time lord",
                "treasure",
                "vau-n'akat"
            ]
        );
    }
}

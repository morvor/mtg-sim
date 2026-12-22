//! `mtg-tools stack-diff`: differential testing of the engine's targets and resolution (CR
//! 115, 601.2c–d, 608.2b, 115.7, 707.10c, 707.10e) against the clean-room reference
//! `crates/mtg-stack-ref` (work item nversion-stack-2).
//!
//! The engine writes records (`mtg_engine::stack_export`): each announcement, each
//! resolution of a spell or ability with targets, each change of targets (a copy's new
//! targets included) and each copy with a specified target, with the board around it in the
//! reference's vocabulary. Each record is translated into the reference's model
//! (`model.rs`) and the engine's decisions are checked against it:
//!
//! - *candidates*: the legal targets of each instance of "target" (CR 115, 601.2c) are the
//!   reference's `candidates`;
//! - *modes*: the modes the engine let be chosen are the reference's modes with a legal
//!   choice of targets, mode by mode (CR 700.2a);
//! - *announcement*: the engine's modes, targets and division are a legal announcement for
//!   the reference (`cast`, `activate`, `trigger`), an announcement the engine found
//!   impossible has no legal choice in the reference, and a modal triggered ability whose
//!   controller chose no mode is removed from the stack in both (CR 700.2b);
//! - *legal on resolution*: the targets the engine still found legal as the spell or ability
//!   resolved are the reference's `legal_now` (CR 608.2b), and it resolved exactly when the
//!   reference's `resolve` says so;
//! - *change*: whether each target was legal before the change, the new targets offered for
//!   each (CR 115.7a–d), and the outcome: a change the engine made is one of the reference's
//!   options; one it refused (the player's final set) isn't, and with no option at all the
//!   engine changed nothing (CR 115.7a, 115.7e);
//! - *copy with a target*: whether each object or player offered could be the copy's target
//!   for every instance of "target" (CR 707.10e), and whether the copy was made.
//!
//! A record with a construct the reference doesn't model carries a skip reason (counted by
//! reason); `known.rs` counts apart the disagreements a registered reading explains.
//!
//! ```sh
//! cargo run --release -p mtg-tools -- stack-diff --scenarios
//! cargo run --release -p mtg-tools -- stack-diff --games 300 --seed 1 --jobs 2
//! MTG_STACK_SNAPSHOT=$PWD/target/stacksnap cargo test --workspace
//! cargo run --release -p mtg-tools -- stack-diff --snapshots target/stacksnap
//! # --show N, --dump DIR, --record FILE (a dumped record), --show-known, --quiet
//! ```

pub mod games;
pub mod known;
pub mod model;
pub mod scenarios;

use model::*;
use mtg_stack_ref::*;
use serde_json::{json, Value as J};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub struct Mismatch {
    pub check: String,
    pub engine: String,
    pub reference: String,
}

#[derive(Default)]
pub struct Outcome {
    pub kind: String,
    pub checks: BTreeMap<String, usize>,
    pub mismatches: Vec<Mismatch>,
    /// Disagreements a registered reading explains: (mismatch, reading).
    pub known: Vec<(Mismatch, &'static str)>,
    pub skipped: Option<String>,
    /// Checks not made inside a compared record, by reason.
    pub not_checked: Vec<String>,
    pub errors: Vec<String>,
}

impl Outcome {
    fn check(&mut self, name: &str) {
        *self.checks.entry(name.to_string()).or_default() += 1;
    }
    fn differ(&mut self, check: &str, engine: String, reference: String) {
        self.mismatches.push(Mismatch {
            check: check.to_string(),
            engine,
            reference,
        });
    }
}

fn set_of(built: &Built, v: &[TargetRef]) -> BTreeSet<String> {
    v.iter().map(|t| built.show(t)).collect()
}

fn json_set(v: &J) -> BTreeSet<String> {
    v.as_array().into_iter().flatten().map(show_json).collect()
}

fn fmt_set(s: &BTreeSet<String>) -> String {
    format!("{{{}}}", s.iter().cloned().collect::<Vec<_>>().join(", "))
}

/// Compares one record.
pub fn compare_record(rec: &J) -> Outcome {
    let mut out = Outcome {
        kind: rec["kind"].as_str().unwrap_or("?").to_string(),
        ..Default::default()
    };
    if let Some(s) = rec["skip"].as_str() {
        if s == mtg_engine::stack_export::EXPORT_PANICKED {
            out.errors.push(s.to_string());
        }
        out.skipped = Some(s.to_string());
        return out;
    }
    let r = match out.kind.as_str() {
        "announce" => announce(rec, &mut out),
        "resolve" => resolve(rec, &mut out),
        "change" => change(rec, &mut out),
        "copy_target" => copy_target(rec, &mut out),
        k => Err(format!("unknown record kind {k}")),
    };
    if let Err(e) = r {
        if e.starts_with("skip: ") {
            out.skipped = Some(e[6..].to_string());
        } else {
            out.errors.push(e);
        }
    }
    out
}

fn modes_of(rec: &J, key: &J) -> Vec<usize> {
    let _ = rec;
    key.as_array()
        .into_iter()
        .flatten()
        .filter_map(J::as_u64)
        .map(|m| m as usize)
        .collect()
}

/// An announcement (CR 601.2c–d, 602.2b, 603.3d, 700.2a).
fn announce(rec: &J, out: &mut Outcome) -> Result<(), String> {
    let item = &rec["item"];
    let n_modes = item["modal"]["modes"].as_u64().unwrap_or(0) as usize;
    let all_modes: Vec<usize> = (0..n_modes).collect();
    if item["slots"].as_array().is_none_or(|v| v.is_empty()) {
        return Err("skip: no target slots".into());
    }
    let mut built = board(rec, false)?;
    // Candidates, instance by instance.
    for c in rec["engine"]["candidates"].as_array().into_iter().flatten() {
        let slot = c["slot"].as_u64().unwrap_or(0) as usize;
        let bound = c["bound"].as_u64().map(|p| p as usize);
        let engine = json_set(&c["targets"]);
        let reference = with_temp_item(&mut built, rec, &all_modes, |g, id| {
            g.candidates(id, slot, bound)
        })?;
        let reference = set_of(&built, &reference);
        out.check("candidates");
        if engine != reference {
            out.differ(
                &format!(
                    "candidates (slot {slot}{})",
                    bound.map(|b| format!(" for p{b}")).unwrap_or_default()
                ),
                fmt_set(&engine),
                fmt_set(&reference),
            );
        }
    }
    // Modes with a legal choice of targets, mode by mode (CR 700.2a).
    if let Some(avail) = rec["engine"]["available_modes"].as_array() {
        let engine: BTreeSet<usize> = avail
            .iter()
            .filter_map(J::as_u64)
            .map(|m| m as usize)
            .collect();
        let mut reference = BTreeSet::new();
        for m in 0..n_modes {
            if with_temp_item(&mut built, rec, &[m], |g, id| g.has_legal_choice(id))? {
                reference.insert(m);
            }
        }
        out.check("modes");
        if engine != reference {
            out.differ("modes", format!("{engine:?}"), format!("{reference:?}"));
        }
    }
    // The engine's check that a legal choice of targets exists (non-modal).
    if let Some(possible) = rec["engine"]["possible"].as_bool() {
        let reference = with_temp_item(&mut built, rec, &[], |g, id| g.has_legal_choice(id))?;
        out.check("targets possible");
        if possible != reference {
            out.differ(
                "targets possible",
                format!("{possible}"),
                format!("{reference}"),
            );
        }
    }
    let ok = rec["ok"] == true;
    if !ok && rec["engine"]["possible"] == true {
        // The player's choices left a later instance of "target" without a legal target:
        // the announcement is reversed (CR 734.1), though a legal one exists.
        out.not_checked
            .push("no legal announcement after the player's choices (734.1)".into());
        return Ok(());
    }
    if ok {
        let modes = modes_of(rec, &rec["engine"]["modes"]);
        let division = rec["engine"]["division_after_costs"] != true;
        if !division {
            out.not_checked
                .push("division announced after the costs".into());
        }
        let chosen = chosen(&built, &rec["engine"]["chosen"])?;
        let ann = Announcement {
            modes,
            x: item["x"].as_i64().unwrap_or(0) as i32,
            kicks: 0,
            sacrificed: None,
            targets: chosen.iter().map(|c| c.targets.clone()).collect(),
            division: if division {
                chosen.iter().map(|c| c.division.clone()).collect()
            } else {
                vec![]
            },
        };
        // The reference activates an ability as its source's controller: an ability another
        // player activated isn't replayed (its candidates, modes and possible targets, which
        // the reference computes for the item's own controller, were compared above).
        let other_activator = item["kind"] == "activated"
            && item["source"]
                .as_u64()
                .and_then(|s| built.ids.get(&s))
                .is_some_and(|s| {
                    built.game.obj(*s).controller as u64 != item["controller"].as_u64().unwrap_or(0)
                });
        if other_activator {
            out.not_checked.push(
                "announcement of an ability activated by another player than its source's controller"
                    .into(),
            );
            return Ok(());
        }
        let r = announce_ref(&mut built, rec, ann, division)?;
        out.check("announcement");
        if let Err(e) = r {
            out.differ(
                "announcement",
                format!("announced {}", show_instances(&built, &chosen)),
                format!("illegal: {e}"),
            );
        }
    } else if item["kind"] == "triggered"
        && n_modes > 0
        && rec["engine"]["picked_modes"]
            .as_array()
            .is_some_and(|v| v.is_empty())
    {
        // Its controller chose no mode ("choose up to one"), so it was removed from the
        // stack (CR 700.2b, 603.3c): the reference removes it when no mode is announced.
        let ann = Announcement {
            x: item["x"].as_i64().unwrap_or(0) as i32,
            ..Announcement::default()
        };
        let before = built.game.events.len();
        let r = announce_ref(&mut built, rec, ann, true)?;
        let removed = built.game.events[before..]
            .iter()
            .any(|e| matches!(e, Event::RemovedFromStack(_)));
        out.check("no mode chosen");
        if r.is_ok() || !removed {
            out.differ(
                "no mode chosen",
                "removed from the stack".into(),
                match r {
                    Ok(_) => "put on the stack with no mode".into(),
                    Err(e) => format!("refused, not removed: {e}"),
                },
            );
        }
    } else {
        // The engine found no legal choice: neither does the reference.
        let any = with_temp_item(&mut built, rec, &[], |g, id| {
            if n_modes > 0 {
                g.has_any_legal_choice(id)
            } else {
                g.has_legal_choice(id)
            }
        })?;
        out.check("no legal choice");
        if any {
            let first = with_temp_item(&mut built, rec, &[], |g, id| {
                if n_modes > 0 {
                    None
                } else {
                    g.first_legal_choice(id)
                }
            })?;
            out.differ(
                "no legal choice",
                "no legal announcement".into(),
                match first {
                    Some(c) => format!("legal: {}", show_instances(&built, &c)),
                    None => "a legal choice of modes and targets exists".into(),
                },
            );
        }
    }
    Ok(())
}

fn show_instances(built: &Built, c: &[Chosen]) -> String {
    c.iter()
        .map(|c| {
            format!(
                "s{}{}:[{}]{}",
                c.slot,
                c.bound.map(|b| format!("p{b}")).unwrap_or_default(),
                c.targets
                    .iter()
                    .map(|t| built.show(t))
                    .collect::<Vec<_>>()
                    .join(","),
                if c.division.is_empty() {
                    String::new()
                } else {
                    format!("{:?}", c.division)
                }
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Announces the record's spell or ability in the reference.
fn announce_ref(
    built: &mut Built,
    rec: &J,
    ann: Announcement,
    division: bool,
) -> Result<Result<ObjId, String>, String> {
    let item = &rec["item"];
    let ctl = item["controller"].as_u64().unwrap_or(0) as usize;
    let d = def(item, division)?;
    Ok(match item["kind"].as_str() {
        Some("spell") => {
            let c = chars(&item_object(rec)?)?;
            built.game.cast(ctl, c, d, ann)
        }
        Some(k) => {
            let src = item["source"]
                .as_u64()
                .and_then(|s| built.ids.get(&s).copied())
                .ok_or("source not on the board")?;
            if k == "activated" {
                if built.game.obj(src).controller != ctl {
                    return Err(
                        "skip: an ability activated by another player than its source's controller"
                            .into(),
                    );
                }
                built.game.activate(src, d, ann)
            } else {
                built.game.trigger(src, ctl, d, ann)
            }
        }
        None => return Err("item without kind".into()),
    })
}

/// A resolution (CR 608.2b).
fn resolve(rec: &J, out: &mut Outcome) -> Result<(), String> {
    let mut built = board(rec, true)?;
    let chosen = chosen(&built, &rec["chosen"])?;
    let id = set_item(&mut built, rec, chosen.clone(), true)?;
    let reference = built.game.legal_now(id);
    let engine: Vec<Vec<bool>> = rec["engine"]["legal"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| {
            v.as_array()
                .into_iter()
                .flatten()
                .map(|b| *b == true)
                .collect()
        })
        .collect();
    out.check("legal on resolution");
    if engine != reference {
        let show = |l: &[Vec<bool>]| {
            chosen
                .iter()
                .zip(l)
                .map(|(c, v)| {
                    c.targets
                        .iter()
                        .zip(v)
                        .map(|(t, ok)| format!("{}{}", built.show(t), if *ok { "" } else { "✗" }))
                        .collect::<Vec<_>>()
                        .join(",")
                })
                .collect::<Vec<_>>()
                .join(" | ")
        };
        out.differ("legal on resolution", show(&engine), show(&reference));
    }
    if rec["item"]["resolves_despite"] == true {
        out.not_checked
            .push("\"still resolves if its target becomes illegal\"".into());
    } else if rec["engine"]["resolved"].is_boolean() {
        let ev = built.game.resolve(id);
        let reference = !ev.iter().any(|e| matches!(e, Event::DidNotResolve(_)));
        let engine = rec["engine"]["resolved"] == true;
        out.check("resolved");
        if engine != reference {
            out.differ(
                "resolved",
                if engine { "resolved" } else { "didn't resolve" }.into(),
                if reference {
                    "resolved"
                } else {
                    "didn't resolve"
                }
                .into(),
            );
        }
    }
    Ok(())
}

/// A change of targets (CR 115.7) or a copy's new targets (707.10c).
fn change(rec: &J, out: &mut Outcome) -> Result<(), String> {
    let how = rec["how"].as_str().unwrap_or("");
    if how == "Any" {
        return Err("skip: change any targets (115.7c)".into());
    }
    let mut built = board(rec, true)?;
    let before = chosen(&built, &rec["chosen"])?;
    let id = set_item(&mut built, rec, before.clone(), true)?;
    let positions: Vec<(usize, usize)> = rec["positions"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| {
            (
                p[0].as_u64().unwrap_or(0) as usize,
                p[1].as_u64().unwrap_or(0) as usize,
            )
        })
        .collect();
    let eng = &rec["engine"];
    // Legal before the change.
    let legal = built.game.legal_now(id);
    let lb: Vec<bool> = eng["legal_before"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|b| *b == true)
        .collect();
    if lb.len() != positions.len() {
        return Err("positions don't match".into());
    }
    out.check("legal before the change");
    let refb: Vec<bool> = positions.iter().map(|(i, j)| legal[*i][*j]).collect();
    if lb != refb {
        out.differ(
            "legal before the change",
            format!("{lb:?}"),
            format!("{refb:?}"),
        );
    }
    let forced: Option<BTreeSet<String>> = rec["forced"]
        .as_array()
        .map(|v| v.iter().map(show_json).collect());
    // The new targets offered for each target.
    for (k, (i, j)) in positions.iter().enumerate() {
        let c = &before[*i];
        let original = c.targets[*j];
        let mut cands: BTreeSet<String> = built
            .game
            .candidates(id, c.slot, c.bound)
            .into_iter()
            .filter(|t| *t != original)
            .map(|t| built.show(&t))
            .collect();
        if let Some(f) = &forced {
            cands.retain(|t| f.contains(t));
        }
        let engine = json_set(&eng["alternatives"][k]);
        out.check("new targets offered");
        if engine != cands {
            out.differ(
                &format!("new targets offered (instead of {})", built.show(&original)),
                fmt_set(&engine),
                fmt_set(&cands),
            );
        }
    }
    // The outcome.
    let flat = |c: &[Chosen]| -> Vec<String> {
        c.iter()
            .flat_map(|x| x.targets.iter().map(|t| built.show(t)))
            .collect()
    };
    // Engine flat order → reference flat order.
    let to_ref_order = |v: &[String]| -> Vec<String> {
        let mut out: Vec<Vec<String>> = before
            .iter()
            .map(|c| vec![String::new(); c.targets.len()])
            .collect();
        for (k, (i, j)) in positions.iter().enumerate() {
            if let Some(s) = v.get(k) {
                out[*i][*j] = s.clone();
            }
        }
        out.into_iter().flatten().collect()
    };
    let before_flat = flat(&before);
    let mut options: Vec<Vec<String>> = built
        .game
        .new_target_options(id, true)
        .iter()
        .map(|o| flat(o))
        .collect();
    let changed_positions = |o: &[String]| -> Vec<usize> {
        (0..o.len()).filter(|k| o[*k] != before_flat[*k]).collect()
    };
    options.retain(|o| {
        let ch = changed_positions(o);
        if let Some(f) = &forced {
            if ch.iter().any(|k| !f.contains(&o[*k])) {
                return false;
            }
        }
        match how {
            // 115.7a: every target changes.
            "All" => ch.len() == before_flat.len(),
            // 115.7b: one target changes.
            "One" => ch.len() == 1,
            _ => true,
        }
    });
    if how == "All" {
        // 115.7a's options: every target changed to another legal target, the final set
        // legal (the reference's own enumeration, which needs no unchanged target).
        options = built
            .game
            .new_target_options(id, false)
            .iter()
            .map(|o| flat(o))
            .filter(|o| {
                forced
                    .as_ref()
                    .is_none_or(|f| o.iter().all(|t| f.contains(t)))
            })
            .collect();
    }
    let changed = eng["changed"] == true;
    let after: Vec<String> = to_ref_order(
        &eng["after"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(show_json)
            .collect::<Vec<_>>(),
    );
    out.check("change outcome");
    if changed {
        if !options.contains(&after) {
            out.differ(
                "change made",
                format!("{before_flat:?} → {after:?}"),
                format!("not an option ({} options)", options.len()),
            );
        }
    } else {
        match eng["attempt"].as_array() {
            Some(a) => {
                let attempt = to_ref_order(&a.iter().map(show_json).collect::<Vec<_>>());
                if attempt != before_flat && options.contains(&attempt) {
                    out.differ(
                        "change refused",
                        format!("refused {before_flat:?} → {attempt:?}"),
                        "a legal change".into(),
                    );
                }
            }
            None => {
                // No final set was chosen: the engine found nothing to change to.
                let real: Vec<&Vec<String>> =
                    options.iter().filter(|o| **o != before_flat).collect();
                if !real.is_empty() {
                    out.differ(
                        "change refused",
                        "nothing offered".into(),
                        format!("{} options, e.g. {:?}", real.len(), real[0]),
                    );
                }
            }
        }
    }
    Ok(())
}

/// A copy with a specified new target (CR 707.10e).
fn copy_target(rec: &J, out: &mut Outcome) -> Result<(), String> {
    let built0 = board(rec, true)?;
    let mut built = built0;
    let chosen = chosen(&built, &rec["chosen"])?;
    let id = set_item(&mut built, rec, chosen, true)?;
    let controller = rec["controller"].as_u64().unwrap_or(0) as usize;
    for v in rec["engine"]["verdicts"].as_array().into_iter().flatten() {
        let t = built.tref(&v[0])?;
        let engine = v[1] == true;
        let mut g = built.game.clone();
        let made = g.copy_with_target(id, controller, t).is_some();
        out.check("copy target legal");
        if engine != made {
            out.differ(
                &format!("copy with target {}", built.show(&t)),
                if engine {
                    "legal for each instance"
                } else {
                    "not legal"
                }
                .into(),
                if made { "copy made" } else { "copy not made" }.into(),
            );
        }
    }
    let m = &rec["engine"]["made"];
    if m.is_object() {
        let t = built.tref(&m["target"])?;
        let mut g = built.game.clone();
        let made = g.copy_with_target(id, controller, t).is_some();
        out.check("copy made");
        if (m["created"] == true) != made {
            out.differ(
                &format!("copy made with target {}", built.show(&t)),
                format!("{}", m["created"]),
                format!("{made}"),
            );
        }
    }
    Ok(())
}

// ----- tallies -----

#[derive(Default)]
pub struct Tally {
    pub records: usize,
    pub by_kind: BTreeMap<String, usize>,
    pub checks: BTreeMap<String, usize>,
    pub agreed: usize,
    pub disagreed: usize,
    pub skipped: BTreeMap<String, usize>,
    pub not_checked: BTreeMap<String, usize>,
    pub errors: BTreeMap<String, usize>,
    pub readings: BTreeMap<String, usize>,
    pub groups: BTreeMap<String, (usize, String)>,
    pub reports: Vec<String>,
    pub known_reports: Vec<String>,
}

pub struct Opts {
    pub show: usize,
    pub dump: Option<String>,
    pub quiet: bool,
    pub show_known: bool,
}

impl Opts {
    pub fn copy(&self) -> Opts {
        Opts {
            show: self.show,
            dump: self.dump.clone(),
            quiet: self.quiet,
            show_known: self.show_known,
        }
    }
}

fn sanitize(label: &str) -> String {
    label
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect()
}

/// The names of the objects of a record (for reports).
fn names(rec: &J) -> BTreeMap<u64, String> {
    let mut out = BTreeMap::new();
    for o in rec["board"]["objects"].as_array().into_iter().flatten() {
        if let Some(id) = o["id"].as_u64() {
            out.insert(
                id,
                format!(
                    "{} [{} of P{}{}]",
                    o["name"].as_str().unwrap_or(""),
                    o["zone"].as_str().unwrap_or(""),
                    o["controller"],
                    if o["exists"] == false { ", gone" } else { "" }
                ),
            );
        }
    }
    out
}

pub fn describe(label: &str, rec: &J, out: &Outcome) -> String {
    let names = names(rec);
    let mut text = format!(
        "=== {label}\n  {} of {} ({}, P{})\n",
        out.kind,
        rec["item"]["name"].as_str().unwrap_or("?"),
        rec["item"]["kind"].as_str().unwrap_or("?"),
        rec["item"]["controller"]
    );
    let mut ids = BTreeSet::new();
    for m in &out.mismatches {
        text.push_str(&format!(
            "  {}\n    engine:    {}\n    reference: {}\n",
            m.check, m.engine, m.reference
        ));
        let blob = format!("{} {} {}", m.check, m.engine, m.reference);
        for w in blob.split(|c: char| !c.is_ascii_alphanumeric()) {
            if let Some(n) = w.strip_prefix('o').and_then(|n| n.parse::<u64>().ok()) {
                ids.insert(n);
            }
        }
    }
    if let Some(id) = rec["item"]["id"].as_u64() {
        ids.insert(id);
    }
    for id in ids {
        if let Some(n) = names.get(&id) {
            text.push_str(&format!("    o{id} = {n}\n"));
        }
    }
    text
}

impl Tally {
    pub fn skip(&mut self, why: &str) {
        *self.skipped.entry(why.to_string()).or_default() += 1;
    }

    pub fn error(&mut self, what: &str) {
        *self
            .errors
            .entry(what.chars().take(160).collect())
            .or_default() += 1;
    }

    pub fn total_compared(&self) -> usize {
        self.agreed + self.disagreed
    }

    /// Compares one record and adds its outcome.
    pub fn record(&mut self, label: &str, rec: &J, opts: &Opts) {
        let mut out = compare_record(rec);
        known::explain(rec, &mut out);
        self.records += 1;
        *self.by_kind.entry(out.kind.clone()).or_default() += 1;
        for e in &out.errors {
            self.error(e);
        }
        if let Some(s) = &out.skipped {
            self.skip(&format!("{}: {s}", out.kind));
            return;
        }
        for (k, v) in &out.checks {
            *self.checks.entry(k.clone()).or_default() += v;
        }
        for r in &out.not_checked {
            *self.not_checked.entry(r.clone()).or_default() += 1;
        }
        let mut ids: Vec<&str> = out.known.iter().map(|(_, r)| *r).collect();
        ids.sort();
        ids.dedup();
        for r in ids {
            *self.readings.entry(r.to_string()).or_default() += 1;
        }
        if opts.show_known {
            for (m, r) in &out.known {
                self.known_reports.push(format!(
                    "=== {label}\n  {}: engine {} | reference {}\n    explained by: {r}",
                    m.check, m.engine, m.reference
                ));
            }
        }
        if !out.errors.is_empty() {
            if self.reports.len() < opts.show {
                self.reports
                    .push(format!("=== {label}\n  errors: {:?}\n", out.errors));
            }
            dump(opts, label, rec);
        }
        if out.mismatches.is_empty() {
            self.agreed += 1;
            return;
        }
        self.disagreed += 1;
        let mut fields: Vec<String> = out
            .mismatches
            .iter()
            .map(|m| format!("{}: {}", out.kind, m.check.split(" (").next().unwrap_or("")))
            .collect();
        fields.sort();
        fields.dedup();
        let key = fields.join("; ");
        let e = self.groups.entry(key).or_insert((0, label.to_string()));
        e.0 += 1;
        dump(opts, label, rec);
        if e.0 <= 2 && self.reports.len() < opts.show {
            self.reports.push(describe(label, rec, &out));
        }
    }

    pub fn merge(&mut self, o: Tally) {
        self.records += o.records;
        self.agreed += o.agreed;
        self.disagreed += o.disagreed;
        for (k, v) in o.by_kind {
            *self.by_kind.entry(k).or_default() += v;
        }
        for (k, v) in o.checks {
            *self.checks.entry(k).or_default() += v;
        }
        for (k, v) in o.skipped {
            *self.skipped.entry(k).or_default() += v;
        }
        for (k, v) in o.not_checked {
            *self.not_checked.entry(k).or_default() += v;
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
        let skipped: usize = self.skipped.values().sum();
        println!(
            "records: {} ({}); compared {} ({} agree, {} disagree), skipped {}",
            self.records,
            self.by_kind
                .iter()
                .map(|(k, v)| format!("{k} {v}"))
                .collect::<Vec<_>>()
                .join(", "),
            self.total_compared(),
            self.agreed,
            self.disagreed,
            skipped
        );
        println!(
            "checks: {} ({})",
            self.checks.values().sum::<usize>(),
            self.checks
                .iter()
                .map(|(k, v)| format!("{k} {v}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        if !self.readings.is_empty() {
            println!("records with disagreements explained by registered readings:");
            for (k, v) in &self.readings {
                println!("  {v:>6}  {k}");
            }
        }
        println!("skipped {skipped}:");
        let mut sk: Vec<_> = self.skipped.iter().collect();
        sk.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (k, v) in sk {
            println!("  {v:>6}  {k}");
        }
        if !self.not_checked.is_empty() {
            println!("checks not made in compared records:");
            for (k, v) in &self.not_checked {
                println!("  {v:>6}  {k}");
            }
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

fn dump(opts: &Opts, label: &str, rec: &J) {
    if let Some(dir) = &opts.dump {
        let _ = std::fs::create_dir_all(dir);
        let file = format!("{}/{}.json", dir, sanitize(label));
        let _ = std::fs::write(
            file,
            serde_json::to_string_pretty(&json!({"label": label, "record": rec}))
                .unwrap_or_default(),
        );
    }
}

fn arg<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

/// Compares the records `MTG_STACK_SNAPSHOT=DIR cargo test` wrote.
pub fn snapshots(dir: &str, opts: &Opts) -> Tally {
    snapshots_with(dir, opts, &|t, label, v, opts| t.record(label, v, opts))
}

/// [`snapshots`], comparing each record with `record`. A record whose comparison panics is
/// an error of the run (dumped as `panic_<label>.json`), and the run goes on.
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
                t.error("unreadable line");
                continue;
            };
            let test = v["test"].as_str().unwrap_or("?").to_string();
            // This harness's own scenarios aren't the engine's tests.
            if test.starts_with("stack_diff::") {
                continue;
            }
            let n = n_by_test.entry(test.clone()).or_default();
            *n += 1;
            let label = format!("{test} #{n}");
            if let Err(m) = crate::record_guard::catch(|| record(&mut t, &label, &v, opts)) {
                t.error(&format!("comparison panicked ({label}): {m}"));
                if let Some(dir) = &opts.dump {
                    let _ = std::fs::create_dir_all(dir);
                    let _ = std::fs::write(
                        format!("{}/panic_{}.json", dir, sanitize(&label)),
                        serde_json::to_string_pretty(&json!({"label": label, "record": v}))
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
        show_known: args.iter().any(|a| a == "--show-known"),
    };
    let mut any = false;
    // Exit status 1 when a run has an unexplained disagreement or an error, for CI.
    let mut failed = false;
    let mut report = |t: Tally, what: &str| {
        t.print(what, opts.quiet);
        failed |= t.disagreed > 0 || !t.errors.is_empty();
    };
    if let Some(dir) = arg(args, "--snapshots") {
        any = true;
        report(snapshots(dir, &opts), "(a) engine tests");
    }
    if args.iter().any(|a| a == "--scenarios") {
        any = true;
        report(
            scenarios::run_writing(&opts, arg(args, "--write-records")),
            "(b) scenarios",
        );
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
            .unwrap_or(14);
        let limit = crate::game_guard::limit_from_args(args);
        report(
            games::run(n, seed, jobs, turns, limit, &opts),
            "(c) random games",
        );
    }
    if let Some(f) = arg(args, "--record") {
        any = true;
        let text = std::fs::read_to_string(f).expect("record file");
        let v: J = serde_json::from_str(&text).expect("JSON");
        let rec = if v.get("record").is_some() {
            v["record"].clone()
        } else {
            v
        };
        let mut t = Tally::default();
        t.record(
            f,
            &rec,
            &Opts {
                show: 1,
                ..opts.copy()
            },
        );
        report(t, "record");
    }
    if failed {
        std::process::exit(1);
    }
    if !any {
        eprintln!("usage: mtg-tools stack-diff [--snapshots DIR] [--scenarios] [--games N [--seed S] [--jobs J] [--turns T] [--game-timeout SECS]] [--record FILE] [--show N] [--dump DIR] [--show-known] [--quiet]");
        std::process::exit(2);
    }
}

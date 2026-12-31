//! `mtg-tools parun-scenarios <checkout>`: plays the scenarios of Parun
//! (<https://github.com/tfausak/parun>, 0BSD licence) with this engine. The checkout is read as
//! the tool runs; nothing of it is in this repository. `read.rs` writes a scenario as a
//! [`Timeline`](crate::scenario::timeline::Timeline), `scenario/exact.rs` plays it.
//!
//! `docs/parun-scenarios/README.md` says how to use it and what the index records.

mod areas;
pub mod read;
#[cfg(test)]
mod tests;

use crate::scenario::ask::brief;
use crate::scenario::batch::{play_all, report, Fate, Index, Options, Play};
use crate::scenario::timeline::Timeline;
use crate::scenario::{exact, perturb};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const USAGE: &str =
    "usage: mtg-tools parun-scenarios <checkout> [--only TEXT]... [--first N] [--jobs N] \
[--shard K/N] [--game-timeout SECS] [--index] [--json] [--trace] [--report PATH] [--perturb N]";

const INDEX: Index = Index {
    path: "docs/parun-scenarios/index.tsv",
    column: "scenario",
    what: "scenarios",
    triaged: &[
        "parun-wrong",
        "outdated",
        "differs",
        "harness",
        "engine-gap",
        "covered",
    ],
    ignored: "ignored by Parun",
    note: 80,
};

/// The scenarios below a directory, by their paths without `.json`.
fn find(root: &Path) -> std::io::Result<Vec<String>> {
    let mut out = Vec::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(&d)? {
            let p = e?.path();
            if p.is_dir() {
                dirs.push(p);
            } else if p.extension().is_some_and(|x| x == "json") {
                let of = p.strip_prefix(root).unwrap_or(&p).with_extension("");
                out.push(of.to_string_lossy().into_owned());
            }
        }
    }
    out.sort();
    Ok(out)
}

pub fn run(args: &[String]) {
    let o = Options::read(args, USAGE);
    let root: PathBuf = o.checkout.join("data/scenarios");
    let all = find(&root).unwrap_or_else(|e| {
        eprintln!("{}: {e}", root.display());
        std::process::exit(2)
    });
    let ids: Vec<String> = all
        .into_iter()
        .enumerate()
        .filter(|(i, id)| i % o.shard.1 == o.shard.0 && o.wants(id))
        .map(|(_, id)| id)
        .take(o.first)
        .collect();
    let of = ids.clone();
    let load = move |i: usize| {
        let p = root.join(format!("{}.json", of[i]));
        let t = std::fs::read_to_string(&p).map_err(|e| format!("can't be read: {e}"))?;
        read::read(&t)
    };
    if o.json {
        for i in 0..ids.len() {
            if let Ok(t) = load(i) {
                println!("{}", serde_json::to_string(&t).unwrap_or_default());
            }
        }
        return;
    }
    if let Some(most) = o.perturb {
        return perturbed(&o, &ids, most, Arc::new(load));
    }
    let one: Arc<Play> = Arc::new(move |i, progress| exact::play(&load(i)?, progress));
    let (fates, details) = play_all(&ids, one, &o);
    report(&o, &INDEX, &fates, &details);
    if ids.len() > 1 {
        println!("\n{}", areas::table(&fates));
    }
}

/// Plays what passes again with one thing it says changed, `most` times each, and reports the
/// changes nothing noticed.
fn perturbed(
    o: &Options,
    ids: &[String],
    most: usize,
    load: Arc<dyn Fn(usize) -> Result<Timeline, String> + Send + Sync>,
) {
    let tally: Arc<Mutex<perturb::Tally>> = Arc::default();
    let sum = tally.clone();
    let one: Arc<Play> = Arc::new(move |i, progress| {
        let t = load(i)?;
        let first = exact::play(&t, progress.clone())?;
        if !first.failures.is_empty() {
            return Err("doesn't pass".into());
        }
        let mut out = crate::scenario::run::Outcome::default();
        for c in perturb::changes(&t, most, i) {
            let changed = exact::play(&c.timeline, progress.clone());
            let changed = changed.ok().filter(|o| o.failures.is_empty());
            let mut sum = sum.lock().unwrap_or_else(|e| e.into_inner());
            let n = sum.entry(c.kind.clone()).or_default();
            n.0 += 1;
            let Some(changed) = changed else { continue };
            // (What the pass leaves open that it didn't before.)
            let mut was = first.loose.clone();
            let more = changed.loose.iter().find(|x| {
                let i = was.iter().position(|y| y == *x);
                i.map(|i| was.swap_remove(i)).is_none()
            });
            let what = brief(&c.what, 200);
            out.failures.push(match more {
                Some((kind, _)) => {
                    n.1 += 1;
                    format!("{}: passes, open: {kind}: {what}", c.kind)
                }
                None => {
                    n.2 += 1;
                    format!("{}: passes unnoticed: {what}", c.kind)
                }
            });
        }
        Ok(out)
    });
    let (fates, details) = play_all(ids, one, o);
    for (id, f) in &fates {
        if matches!(f, Fate::Failed(_)) {
            println!(
                "## {id}\n{}",
                details.get(id).map(String::as_str).unwrap_or("")
            );
        }
    }
    let passed = fates.values().filter(|f| !matches!(f, Fate::Refused(_)));
    println!("{} passing scenarios changed", passed.count());
    print!(
        "{}",
        perturb::table(&tally.lock().unwrap_or_else(|e| e.into_inner()))
    );
}

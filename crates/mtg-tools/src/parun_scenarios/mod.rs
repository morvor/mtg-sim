//! `mtg-tools parun-scenarios <checkout>`: plays the scenarios of Parun
//! (<https://github.com/tfausak/parun>, 0BSD licence) with this engine. The checkout is read as
//! the tool runs; nothing of it is in this repository. `read.rs` writes a scenario as a
//! [`Timeline`](crate::scenario::timeline::Timeline), `scenario/exact.rs` plays it.
//!
//! `docs/parun-scenarios/README.md` says how to use it and what the index records.

pub mod read;

use crate::scenario::batch::{play_all, report, Index, Options, Play};
use crate::scenario::exact;
use std::path::{Path, PathBuf};
use std::sync::Arc;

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
    let one: Arc<Play> = Arc::new(move |i, progress| exact::play(&load(i)?, progress));
    let (fates, details) = play_all(&ids, one, &o);
    report(&o, &INDEX, &fates, &details);
}

//! `mtg-tools xmage-tests <checkout>`: plays the tests of XMage
//! (<https://github.com/magefree/mage>, MIT licence) with this engine. The checkout is read
//! as the tool runs; nothing of it is in this repository. `java.rs` parses a test,
//! `translate.rs` writes it as a [`crate::scenario::Scenario`], `scenario/run.rs` plays it.
//!
//! `docs/xmage-tests/README.md` says how to use it and what the index records.

// (The syntax tree is whole; the translator reads the parts of it the tests need.)
#[allow(dead_code)]
pub mod java;
pub mod translate;

use crate::scenario::batch::{play_all, report, Fate, Index, Options, Play};
use crate::scenario::run::play;
use crate::scenario::Scenario;
use std::collections::BTreeMap;
use std::sync::Arc;

const USAGE: &str =
    "usage: mtg-tools xmage-tests <checkout> [--only TEXT]... [--first N] [--jobs N] \
[--game-timeout SECS] [--index] [--json] [--trace] [--report PATH]";

const INDEX: Index = Index {
    path: "docs/xmage-tests/index.tsv",
    column: "test",
    what: "tests",
    triaged: &[
        "xmage-wrong",
        "outdated",
        "differs",
        "harness",
        "engine-gap",
        "covered",
    ],
    ignored: "ignored by XMage",
    note: 120,
};

pub fn run(args: &[String]) {
    let o = Options::read(args, USAGE);
    let src = translate::Source::read(&o.checkout).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    });
    for (f, e) in &src.unparsed {
        eprintln!("can't parse {f}: {e}");
    }
    let mut fates: BTreeMap<String, Fate> = BTreeMap::new();
    let mut ids: Vec<String> = Vec::new();
    let mut games: Vec<Scenario> = Vec::new();
    for t in src.tests.iter().filter(|t| o.wants(&t.id)) {
        match src.translate(t) {
            Ok(s) if games.len() < o.first => {
                ids.push(t.id.clone());
                games.push(s);
            }
            Ok(_) => {}
            Err(e) => {
                fates.insert(t.id.clone(), Fate::Refused(e));
            }
        }
    }
    if o.json {
        for s in &games {
            println!("{}", serde_json::to_string(s).unwrap_or_default());
        }
        return;
    }
    let one: Arc<Play> = Arc::new(move |i, progress| play(&games[i], progress));
    let (res, details) = play_all(&ids, one, &o);
    fates.extend(res);
    report(&o, &INDEX, &fates, &details);
}

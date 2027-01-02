//! What the `vg6*` structure-coverage tests (item `verified-gap-6`) share: the helpers of
//! `verified-gap-4`, and [`cases`], which can also check the cases themselves. With
//! `MTG_CASE_MUTANTS=<file>` set it runs each case again on every form of its card with one
//! node of a compiled ability changed (the changes of `mtg-tools roundtrip --mutate`), and
//! appends to the file the changed forms the case doesn't notice, so that a test that would
//! pass with a wrong filter, amount, player or condition shows:
//!
//! ```sh
//! MTG_CASE_MUTANTS=$PWD/target/mutants.tsv cargo test -p mtg-engine --test cards vg6a
//! ```
//!
//! - `MTG_CASE_ABILITIES=<file>` (`card<TAB>text`, or a file of `mtg-tools verified
//!   --gain-tsv`): only the abilities with these texts are changed (of a card not in the
//!   file: all).
//! - `MTG_CASE_ONLY=<text>`: only the cards whose names contain it.
//!
//! A line is `card, node, from, to`; the last line of a case has the number of forms tried
//! and unnoticed. A form that means the same for the rules is no fault of the test.

#![allow(dead_code)]

pub use super::vg3_common::Case;
pub use super::vg4k_common::*;
use mtg_engine::ability::AbilityDef;
use mtg_engine::card::{card, CardDb, CardDef};
use serde_json::Value as J;
use std::collections::HashSet;
use std::io::Write as _;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

#[allow(dead_code)]
#[path = "../../../mtg-tools/src/roundtrip_mutate/mutations.rs"]
mod mutations;

/// Runs every case as `vg3_common::cases` does, and its card's changed forms if asked to.
#[track_caller]
pub fn cases(cs: &[Case]) {
    super::vg3_common::cases(cs);
    let Ok(out) = std::env::var("MTG_CASE_MUTANTS") else {
        return;
    };
    // The changed card stands in the global database: one case at a time.
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let only = std::env::var("MTG_CASE_ONLY").unwrap_or_default();
    for c in cs.iter().filter(|c| c.0.contains(&only)) {
        let report = unnoticed(c);
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&out)
            .expect("the file MTG_CASE_MUTANTS names");
        f.write_all(report.as_bytes()).expect("written");
    }
}

/// The texts of the abilities of `name` to change; empty: all.
fn chosen_texts(name: &str) -> Vec<String> {
    let Ok(file) = std::env::var("MTG_CASE_ABILITIES") else {
        return vec![];
    };
    let all = std::fs::read_to_string(file).expect("the file MTG_CASE_ABILITIES names");
    all.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let (card, text) = (f.len().checked_sub(2)?, f.len() - 1);
            (f[card] == name).then(|| f[text].to_string())
        })
        .collect()
}

/// The changed forms of the case's card with which it passes, a line each.
fn unnoticed(c: &Case) -> String {
    let def = card(c.0);
    let texts = chosen_texts(c.0);
    let (mut out, mut tried, mut missed) = (String::new(), 0, 0);
    for (what, from, to, changed) in changed_forms(&def, &texts) {
        tried += 1;
        CardDb::global().register(changed);
        let (test, name) = (c.1, c.0);
        let (done, wait) = mpsc::channel();
        // (A changed form can loop: its thread is left behind.)
        std::thread::spawn(move || {
            let run = std::panic::AssertUnwindSafe(|| {
                let mut t = TestGame::new(2);
                test(&mut t, name);
            });
            let _ = done.send(std::panic::catch_unwind(run).is_ok());
        });
        if wait.recv_timeout(Duration::from_secs(20)) == Ok(true) {
            missed += 1;
            out += &format!("{}\t{what}\t{from}\t{to}\n", c.0);
        }
    }
    CardDb::global().register((*def).clone());
    out + &format!("{}\t{tried} forms\t{missed} unnoticed\t\n", c.0)
}

/// Every form of the card with one node of an ability with one of `texts` changed: where,
/// the node, what it became, and the card.
fn changed_forms(def: &Arc<CardDef>, texts: &[String]) -> Vec<(String, J, J, CardDef)> {
    let mut out = vec![];
    let abilities = def.faces.iter().enumerate().flat_map(|(fi, face)| {
        let all = face.chars.abilities.iter().enumerate();
        all.map(move |(ai, a)| (fi, ai, a))
    });
    let named = |a: &AbilityDef| texts.contains(&a.text.replace(['\n', '\t'], " / "));
    let any = abilities.clone().any(|(_, _, a)| named(a));
    for (fi, ai, ability) in abilities.filter(|(_, _, a)| !any || named(a)) {
        let full = serde_json::to_value(ability.as_ref()).expect("an ability is JSON");
        let mut seen = HashSet::from([mutations::canonical(&full).to_string()]);
        for (path, from, to) in mutations::of_ability(&full) {
            let mut j = full.clone();
            if mutations::replace(&mut j, &path, to.clone()).is_none() {
                continue;
            }
            fresh_ids(&mut j);
            let Ok(a) = serde_json::from_value::<AbilityDef>(j) else {
                continue;
            };
            let back = serde_json::to_value(&a).expect("an ability is JSON");
            if seen.insert(mutations::canonical(&back).to_string()) {
                let mut d = (**def).clone();
                d.faces[fi].chars.abilities[ai] = Arc::new(a);
                out.push((format!("{fi}.{ai}.{}", path.join(".")), from, to, d));
            }
        }
    }
    out
}

/// Gives the ability, and every ability it grants, an id of its own: what the engine remembers
/// about the card's real one under its id (`layers`: the abilities objects have gained) isn't
/// about this one.
fn fresh_ids(j: &mut J) {
    match j {
        J::Object(m) => {
            for (k, v) in m.iter_mut() {
                if k == "uid" {
                    *v = J::from(mtg_engine::ability::next_ability_uid());
                } else {
                    fresh_ids(v);
                }
            }
        }
        J::Array(v) => v.iter_mut().for_each(fresh_ids),
        _ => {}
    }
}

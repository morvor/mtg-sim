//! The index of the leads of the comparison with other programs' structured cards:
//! `docs/card-votes/index.tsv` (sources, statuses and terms: `docs/card-votes/README.md`).
//!
//! ```text
//! card<TAB>face<TAB>ability<TAB>facet<TAB>difference<TAB>sources<TAB>status<TAB>ref<TAB>note
//! ```
//!
//! [`check`] is run by `cargo test -p mtg-data`; what it checks of every such index is in
//! [`crate::outside_index`].

use std::path::Path;

use crate::outside_index::{Needs, OutsideIndex, Row};

/// The index, relative to the repository root.
pub const INDEX: &str = "docs/card-votes/index.tsv";

/// The index's first line.
pub const HEADER: &str =
    "card\tface\tability\tfacet\tdifference\tsources\tstatus\tref\tnote";

/// The sources by their letters, in the order the `sources` column has them: Forge, mtgish,
/// Parun and phase.rs.
pub const SOURCES: &str = "FMUP";

const FORM: OutsideIndex = OutsideIndex {
    file: INDEX,
    header: HEADER,
    key: &["card", "face", "ability", "facet", "difference"],
    may_be_empty: &["ability", "ref"],
    statuses: &[
        ("our-bug", Needs::Test),
        ("sources-wrong", Needs::Nothing),
        ("representation", Needs::Nothing),
        ("judgment", Needs::Entry),
        ("out-of-scope", Needs::Nothing),
    ],
};

/// Checks the index under `root` and returns the problems found: those every index can have,
/// and sources or ability numbers not of their form.
pub fn check(root: &Path) -> Vec<String> {
    FORM.check(root, row_problems)
}

fn row_problems(row: &Row) -> Vec<String> {
    let mut problems = Vec::new();
    let sources = row.get("sources");
    let known: String = SOURCES.chars().filter(|c| sources.contains(*c)).collect();
    if known != sources || sources.len() < 2 {
        problems.push(format!("sources {sources:?}"));
    }
    let ability = row.get("ability");
    if !ability.bytes().all(|b| b.is_ascii_digit()) {
        problems.push(format!("ability {ability:?}"));
    }
    problems
}

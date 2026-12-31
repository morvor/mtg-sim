//! The index of what other implementations got wrong: `docs/other-engines/index.tsv`
//! (sources, statuses and terms: `docs/other-engines/README.md`).
//!
//! ```text
//! source<TAB>link<TAB>cards<TAB>status<TAB>ref<TAB>note
//! ```
//!
//! `ref` is a `; `-separated list of tests (`tests/<dir>/<file>.rs::<fn>`, relative to
//! `crates/mtg-engine`) and register entries (`interp:<id>`). [`check`] is run by
//! `cargo test -p mtg-data`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::question_sets::function_name;

/// The index, relative to the repository root.
pub const INDEX: &str = "docs/other-engines/index.tsv";

/// The index's first line.
pub const HEADER: &str = "source\tlink\tcards\tstatus\tref\tnote";

/// What can have become of an entry.
pub const STATUSES: &[&str] = &["agrees", "covered", "differs", "outdated", "out-of-scope"];

/// Checks the index under `root`: rows are well formed, none is there twice, their status is
/// known, they have a note, and the tests and register entries they name exist. Returns the
/// problems found.
pub fn check(root: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(root.join(INDEX)).unwrap_or_default();
    let mut problems = Vec::new();
    if text.lines().next() != Some(HEADER) {
        problems.push(format!("{INDEX}:1: expected the header {HEADER:?}"));
    }
    let entries: BTreeSet<String> =
        crate::interpretations::load(&root.join("docs/interpretations"))
            .into_iter()
            .map(|e| e.id)
            .collect();
    let mut sources: BTreeMap<&str, Option<String>> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for (i, l) in text.lines().enumerate().skip(1) {
        let at = format!("{INDEX}:{}", i + 1);
        let cols: Vec<&str> = l.split('\t').collect();
        let &[source, link, cards, status, refs, note] = cols.as_slice() else {
            problems.push(format!("{at}: {} columns, expected 6", cols.len()));
            continue;
        };
        if [source, link, cards, note]
            .iter()
            .any(|c| c.trim().is_empty())
        {
            problems.push(format!("{at}: an empty column"));
        }
        if !seen.insert((source, link, cards)) {
            problems.push(format!("{at}: this entry is there twice"));
        }
        if !STATUSES.contains(&status) {
            problems.push(format!("{at}: status {status:?}, not of {STATUSES:?}"));
        }
        let refs: Vec<&str> = refs
            .split(';')
            .map(str::trim)
            .filter(|r| !r.is_empty())
            .collect();
        let mut tests = 0;
        for r in &refs {
            if let Some(entry) = r.strip_prefix("interp:") {
                if !entries.contains(entry) {
                    problems.push(format!("{at}: the register has no entry {entry:?}"));
                }
                continue;
            }
            tests += 1;
            let found = r.split_once("::").is_some_and(|(file, function)| {
                sources
                    .entry(file)
                    .or_insert_with(|| {
                        std::fs::read_to_string(root.join("crates/mtg-engine").join(file)).ok()
                    })
                    .as_deref()
                    .is_some_and(|s| s.lines().any(|l| function_name(l) == Some(function)))
            });
            if !found {
                problems.push(format!("{at}: there is no test {r}"));
            }
        }
        if tests == 0 && matches!(status, "agrees" | "covered") {
            problems.push(format!("{at}: {status}, but names no test"));
        }
        if refs.is_empty() && status == "differs" {
            problems.push(format!("{at}: differs, but names no test or entry"));
        }
    }
    problems
}

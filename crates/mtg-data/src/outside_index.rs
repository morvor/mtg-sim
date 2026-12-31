//! What the indexes of outside sources share (`docs/other-engines/index.tsv`,
//! `docs/wizards-answers/index.tsv`): a tab-separated file with one row for each thing a source
//! says, a `status` column, and a `ref` column naming what became of it here.
//!
//! `ref` is a `; `-separated list of tests (`tests/<dir>/<file>.rs::<fn>`, relative to
//! `crates/mtg-engine`) and register entries (`interp:<id>`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::question_sets::function_name;

/// What a status asks of a row's `ref` column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Needs {
    /// Nothing: the note says it all.
    Nothing,
    /// A test.
    Test,
    /// A test or a register entry.
    TestOrEntry,
    /// A register entry.
    Entry,
}

/// The form of an index: where it is, its columns and its statuses.
pub struct OutsideIndex {
    /// The file, relative to the repository root.
    pub file: &'static str,
    /// Its first line. Among the columns are `status` and `ref`.
    pub header: &'static str,
    /// The columns that together tell one row from another.
    pub key: &'static [&'static str],
    /// The columns that may be empty.
    pub may_be_empty: &'static [&'static str],
    /// The statuses, with what each needs.
    pub statuses: &'static [(&'static str, Needs)],
}

/// One row of an index, by the names of its columns.
pub struct Row<'r, 'a> {
    header: &'r [&'static str],
    columns: &'r [&'a str],
}

impl<'a> Row<'_, 'a> {
    /// The text of the column `name`, which the header must have.
    pub fn get(&self, name: &str) -> &'a str {
        let i = self.header.iter().position(|h| *h == name);
        self.columns[i.unwrap_or_else(|| panic!("the index has no column {name}"))]
    }
}

impl OutsideIndex {
    /// Checks the index under `root`: rows are well formed, none is there twice, their status
    /// is known, only the columns that may be empty are, and the tests and register entries
    /// they name exist. `more` returns what else is wrong with a row. Returns the problems
    /// found.
    pub fn check(&self, root: &Path, more: impl Fn(&Row) -> Vec<String>) -> Vec<String> {
        let file = self.file;
        let text = std::fs::read_to_string(root.join(file)).unwrap_or_default();
        let mut problems = Vec::new();
        if text.lines().next() != Some(self.header) {
            problems.push(format!("{file}:1: expected the header {:?}", self.header));
        }
        let header: Vec<&'static str> = self.header.split('\t').collect();
        let statuses: Vec<&str> = self.statuses.iter().map(|(s, _)| *s).collect();
        let entries: BTreeSet<String> =
            crate::interpretations::load(&root.join("docs/interpretations"))
                .into_iter()
                .map(|e| e.id)
                .collect();
        let mut sources: BTreeMap<&str, Option<String>> = BTreeMap::new();
        let mut seen = BTreeSet::new();
        for (i, l) in text.lines().enumerate().skip(1) {
            let at = format!("{file}:{}", i + 1);
            let columns: Vec<&str> = l.split('\t').collect();
            if columns.len() != header.len() {
                problems.push(format!(
                    "{at}: {} columns, expected {}",
                    columns.len(),
                    header.len()
                ));
                continue;
            }
            let row = Row {
                header: &header,
                columns: &columns,
            };
            // Those two have messages of their own.
            let may_be_empty =
                |h: &str| h == "status" || h == "ref" || self.may_be_empty.contains(&h);
            if (header.iter()).any(|h| row.get(h).trim().is_empty() && !may_be_empty(h)) {
                problems.push(format!("{at}: an empty column"));
            }
            if !seen.insert(self.key.iter().map(|k| row.get(k)).collect::<Vec<_>>()) {
                problems.push(format!("{at}: this entry is there twice"));
            }
            let status = row.get("status");
            let needs = self.statuses.iter().find(|(s, _)| *s == status);
            if needs.is_none() {
                problems.push(format!("{at}: status {status:?}, not of {statuses:?}"));
            }
            let refs = row.get("ref").split(';').map(str::trim);
            let (mut tests, mut named) = (0, 0);
            for r in refs.filter(|r| !r.is_empty()) {
                if let Some(entry) = r.strip_prefix("interp:") {
                    named += 1;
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
            let missing = match needs.map_or(Needs::Nothing, |(_, n)| *n) {
                Needs::Test if tests == 0 => "test",
                Needs::TestOrEntry if tests + named == 0 => "test or entry",
                Needs::Entry if named == 0 => "entry",
                _ => "",
            };
            if !missing.is_empty() {
                problems.push(format!("{at}: {status}, but names no {missing}"));
            }
            problems.extend(more(&row).into_iter().map(|p| format!("{at}: {p}")));
        }
        problems
    }
}

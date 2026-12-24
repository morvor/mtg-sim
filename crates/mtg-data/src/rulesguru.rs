//! The index of RulesGuru's questions: `docs/rulesguru/index.tsv`.
//!
//! RulesGuru (<https://rulesguru.org>, created by Isaac King) is a public database of rules
//! questions. Its terms (`docs/rulesguru/README.md`) keep every question's and answer's
//! text out of this repository: the index has only ids, what became of each question here
//! and a note in our own words.
//!
//! ```text
//! id<TAB>status<TAB>ref<TAB>note
//! 1234<TAB>agrees<TAB>tests/rulings/rulesguru_x.rs::a_test<TAB>the note
//! ```
//!
//! `ref` is a `; `-separated list of tests (`tests/<dir>/<file>.rs::<fn>`, relative to
//! `crates/mtg-engine`) and register entries (`interp:<id>`). Tests that play a question's
//! situation out cite it with [`rulesguru!`](crate::rulesguru!). [`check`] (run by
//! `cargo test -p mtg-data`) verifies that the index, the citations and the batches agree;
//! `mtg-tools rulesguru-coverage` counts the questions by status.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::OnceLock;

use crate::interpretations::{macro_args_in, repo_root, rust_files, test_dirs};

/// The index, relative to the repository root.
pub const INDEX: &str = "docs/rulesguru/index.tsv";

/// The split of the open questions into batches, one line per batch: the batch's name and
/// the ids, separated by spaces.
pub const BATCHES: &str = "docs/rulesguru/batches.tsv";

/// The index's first line.
pub const HEADER: &str = "id\tstatus\tref\tnote";

/// What can have become of a question.
pub const STATUSES: &[&str] = &[
    // Not looked at yet.
    "open",
    // A test cites it: the rules, RulesGuru and the engine agree, or RulesGuru calls the
    // answer unclear and the engine's is one it leaves open.
    "agrees",
    // An existing test already asserts the same thing.
    "covered",
    // RulesGuru's answer isn't the engine's; the note and the register entry say why.
    "differs",
    // A dated rules or Oracle change overtook the answer.
    "outdated",
    // Deferred cards, tournament policy, nothing an engine can test.
    "out-of-scope",
];

/// One question's row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub id: u32,
    pub status: String,
    /// Tests (`tests/<dir>/<file>.rs::<fn>`) and register entries (`interp:<id>`).
    pub refs: Vec<String>,
    pub note: String,
    /// The line in the index (1-based).
    pub line: usize,
}

/// Parses the index; the second value is what's wrong with its lines.
pub fn parse_index(text: &str) -> (Vec<Question>, Vec<String>) {
    let mut out: Vec<Question> = Vec::new();
    let mut problems = Vec::new();
    let mut lines = text.lines().enumerate();
    if lines.next().map(|(_, l)| l) != Some(HEADER) {
        problems.push(format!("{INDEX}:1: expected the header {HEADER:?}"));
    }
    for (i, l) in lines {
        let at = format!("{INDEX}:{}", i + 1);
        let cols: Vec<&str> = l.split('\t').collect();
        let &[id, status, refs, note] = cols.as_slice() else {
            problems.push(format!("{at}: {} columns, expected 4", cols.len()));
            continue;
        };
        let Ok(id) = id.parse::<u32>() else {
            problems.push(format!("{at}: {id:?} is not a question's id"));
            continue;
        };
        if out.last().is_some_and(|q| q.id >= id) {
            problems.push(format!("{at}: {id} is not in ascending order"));
        }
        out.push(Question {
            id,
            status: status.to_string(),
            refs: refs
                .split(';')
                .map(str::trim)
                .filter(|r| !r.is_empty())
                .map(str::to_string)
                .collect(),
            note: note.trim().to_string(),
            line: i + 1,
        });
    }
    (out, problems)
}

/// Loads the index under `root` (nothing if there is none).
pub fn load_index(root: &Path) -> Vec<Question> {
    parse_index(&std::fs::read_to_string(root.join(INDEX)).unwrap_or_default()).0
}

/// Parses the batches: (name, ids); the second value is what's wrong with its lines.
pub fn parse_batches(text: &str) -> (Vec<(String, Vec<u32>)>, Vec<String>) {
    let mut out = Vec::new();
    let mut problems = Vec::new();
    for (i, l) in text.lines().enumerate().filter(|(_, l)| !l.is_empty()) {
        let at = format!("{BATCHES}:{}", i + 1);
        let Some((name, ids)) = l.split_once('\t') else {
            problems.push(format!("{at}: expected a batch's name, a tab and its ids"));
            continue;
        };
        let mut parsed = Vec::new();
        for id in ids.split_whitespace() {
            match id.parse() {
                Ok(id) => parsed.push(id),
                Err(_) => problems.push(format!("{at}: {id:?} is not a question's id")),
            }
        }
        out.push((name.to_string(), parsed));
    }
    (out, problems)
}

/// Loads the batches under `root`.
pub fn load_batches(root: &Path) -> Vec<(String, Vec<u32>)> {
    parse_batches(&std::fs::read_to_string(root.join(BATCHES)).unwrap_or_default()).0
}

static QUESTIONS: OnceLock<Vec<Question>> = OnceLock::new();

/// Asserts that the index has question `id`. Used by the
/// [`rulesguru!`](crate::rulesguru!) citation macro.
pub fn assert_question_exists(id: u32) {
    let index = QUESTIONS.get_or_init(|| load_index(&repo_root()));
    assert!(
        index.binary_search_by_key(&id, |q| q.id).is_ok(),
        "cited RulesGuru question {id} has no row in {INDEX}"
    );
}

/// One `rulesguru!(...)` citation: the question, and the function it is in as an index
/// row names it (`tests/<dir>/<file>.rs::<fn>`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Citation {
    pub id: u32,
    pub test: String,
    pub line: usize,
}

/// The `rulesguru!(...)` citations in one source text, named `file` in the index.
pub fn citations_in(file: &str, text: &str) -> (Vec<Citation>, Vec<String>) {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut problems = Vec::new();
    for (line, args) in macro_args_in(text, "rulesguru!(") {
        let function = lines[..line].iter().rev().find_map(|l| function_name(l));
        for a in args {
            match a.parse() {
                Ok(id) => out.push(Citation {
                    id,
                    test: format!("{file}::{}", function.unwrap_or("?")),
                    line,
                }),
                Err(_) => problems.push(format!("{file}:{line}: rulesguru!({a}) isn't a number")),
            }
        }
    }
    (out, problems)
}

/// The name of the function a source line starts, if it starts one.
pub(crate) fn function_name(line: &str) -> Option<&str> {
    let l = line.trim_start();
    let l = l.strip_prefix("pub ").unwrap_or(l);
    let name = l.strip_prefix("fn ")?;
    let end = name.find(|c: char| !(c.is_alphanumeric() || c == '_'))?;
    Some(&name[..end])
}

/// Every `rulesguru!` citation in the tests under `root`. Tests outside `mtg-engine` are
/// named by their path from the repository root.
pub fn citations(root: &Path) -> (Vec<Citation>, Vec<String>) {
    let engine = root.join("crates/mtg-engine");
    let mut out = Vec::new();
    let mut problems = Vec::new();
    // This module's own tests cite questions that aren't there.
    let own = root.join("crates/mtg-data/tests/rulesguru.rs");
    for f in rust_files(&test_dirs(root)) {
        if f == own {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&f) else {
            continue;
        };
        let name = f
            .strip_prefix(&engine)
            .or_else(|_| f.strip_prefix(root))
            .unwrap_or(&f)
            .to_string_lossy()
            .replace('\\', "/");
        let (cites, bad) = citations_in(&name, &text);
        out.extend(cites);
        problems.extend(bad);
    }
    (out, problems)
}

/// Checks the index against the tests, the register and the batches under `root`: rows are
/// well formed, in order and have a known status; a row says which tests and entries it
/// means, and they exist; every citation is in a test its question's row names, and an
/// `agrees` question is cited by one; every open question is in exactly one batch. Returns
/// the problems found.
pub fn check(root: &Path) -> Vec<String> {
    let (index, mut problems) =
        parse_index(&std::fs::read_to_string(root.join(INDEX)).unwrap_or_default());
    let (cites, bad) = citations(root);
    problems.extend(bad);
    let entries: BTreeSet<String> =
        crate::interpretations::load(&root.join("docs/interpretations"))
            .into_iter()
            .map(|e| e.id)
            .collect();
    let by_id: BTreeMap<u32, &Question> = index.iter().map(|q| (q.id, q)).collect();
    let mut sources: BTreeMap<String, Option<String>> = BTreeMap::new();
    for q in &index {
        let at = format!("{INDEX}:{}: question {}", q.line, q.id);
        let status = q.status.as_str();
        if !STATUSES.contains(&status) {
            problems.push(format!("{at} has status {status:?}, not of {STATUSES:?}"));
        }
        if status == "open" {
            if !q.refs.is_empty() {
                problems.push(format!("{at} is open but names a test or an entry"));
            }
            continue;
        }
        if q.note.is_empty() {
            problems.push(format!("{at} is {status} and has no note"));
        }
        if q.refs.is_empty() && matches!(status, "agrees" | "covered" | "differs") {
            problems.push(format!("{at} is {status} and names no test or entry"));
        }
        for r in &q.refs {
            if let Some(entry) = r.strip_prefix("interp:") {
                if !entries.contains(entry) {
                    problems.push(format!("{at}: the register has no entry {entry:?}"));
                }
                continue;
            }
            let Some((file, function)) = r.split_once("::") else {
                problems.push(format!("{at}: {r:?} is neither a test nor an entry"));
                continue;
            };
            let source = sources.entry(file.to_string()).or_insert_with(|| {
                std::fs::read_to_string(root.join("crates/mtg-engine").join(file)).ok()
            });
            let found = source
                .as_deref()
                .is_some_and(|s| s.lines().any(|l| function_name(l) == Some(function)));
            if !found {
                problems.push(format!("{at}: there is no test {r}"));
            }
        }
        let tests = || q.refs.iter().filter(|r| !r.starts_with("interp:"));
        if status == "covered" && tests().next().is_none() {
            problems.push(format!("{at} is covered and names no test"));
        }
        if status == "agrees"
            && !cites
                .iter()
                .any(|c| c.id == q.id && q.refs.contains(&c.test))
        {
            problems.push(format!("{at} agrees, but no test it names cites it"));
        }
    }
    for c in &cites {
        let Some(q) = by_id.get(&c.id) else {
            problems.push(format!(
                "{}:{}: rulesguru!({}) has no row",
                c.test, c.line, c.id
            ));
            continue;
        };
        if !q.refs.contains(&c.test) {
            problems.push(format!(
                "{INDEX}:{}: question {} ({}) doesn't name {}, which cites it",
                q.line, q.id, q.status, c.test
            ));
        }
    }
    let (batches, bad) =
        parse_batches(&std::fs::read_to_string(root.join(BATCHES)).unwrap_or_default());
    problems.extend(bad);
    let mut batch_of: BTreeMap<u32, &str> = BTreeMap::new();
    for (name, ids) in &batches {
        for id in ids {
            if !by_id.contains_key(id) {
                problems.push(format!("{BATCHES}: {name} has {id}, which has no row"));
            }
            if let Some(other) = batch_of.insert(*id, name) {
                problems.push(format!("{BATCHES}: {id} is in {other} and in {name}"));
            }
        }
    }
    for q in index.iter().filter(|q| q.status == "open") {
        if !batch_of.contains_key(&q.id) {
            problems.push(format!("{BATCHES}: open question {} is in no batch", q.id));
        }
    }
    problems
}

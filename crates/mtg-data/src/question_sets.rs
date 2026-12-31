//! The indexes of rules questions others published: what became of each question here.
//!
//! Each [`Source`] of [`SOURCES`] is a set of questions with a folder of its own holding
//! `index.tsv`. None of the sets lets its texts be copied here (`docs/rulesguru/README.md`,
//! `docs/question-sets/README.md`): an index has only ids, what became of each question
//! and a note in our own words.
//!
//! ```text
//! id<TAB>status<TAB>ref<TAB>note
//! 1234<TAB>agrees<TAB>tests/rulings/rulesguru_x.rs::a_test<TAB>the note
//! ```
//!
//! `ref` is a `; `-separated list of tests (`tests/<dir>/<file>.rs::<fn>`, relative to
//! `crates/mtg-engine`) and register entries (`interp:<id>`). Tests that play a question's
//! situation out cite it with [`question!`](crate::question!) (RulesGuru's also with
//! [`rulesguru!`](crate::rulesguru!)). [`check`] (run by `cargo test -p mtg-data`) verifies
//! that the indexes, the citations and the batches agree; `mtg-tools question-coverage`
//! counts the questions by source and status.
//!
//! To add a source: a row in [`SOURCES`] and a folder with its `index.tsv`.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use std::sync::OnceLock;

use crate::interpretations::{macro_args_in, repo_root, rust_files, test_dirs};

/// A set of questions.
#[derive(Debug)]
pub struct Source {
    /// How citations and `--source` name it.
    pub name: &'static str,
    pub title: &'static str,
    /// Who wrote the questions and where they are, for the attribution.
    pub author: &'static str,
    /// The folder with its index, relative to the repository root.
    pub folder: &'static str,
    /// Where a question can be read; `None` if the text isn't one of the source's ids.
    pub link: fn(&str) -> Option<String>,
    /// Whether the open questions are split into batches (`batches.tsv`: a line per batch,
    /// its name, a tab and the ids, separated by spaces).
    pub batches: bool,
}

/// Every set, in the order the reports list them.
pub static SOURCES: &[Source] = &[
    Source {
        name: "rulesguru",
        title: "RulesGuru",
        author: "created by Isaac King, https://rulesguru.org",
        folder: "docs/rulesguru",
        link: |id| number(id).map(|n| format!("https://rulesguru.org/?{n}")),
        batches: true,
    },
    Source {
        name: "name-the-rule",
        title: "The Name of the Rule: set quizzes",
        author: "by Simon Matthee, https://blogs.magicjudges.org/nametherule/",
        folder: "docs/question-sets/name-the-rule",
        link: |id| {
            let (set, n) = id.split_once('-')?;
            let n = number(n)?;
            let lower = !set.is_empty() && set.bytes().all(|b| b.is_ascii_lowercase());
            lower.then(|| {
                format!("https://blogs.magicjudges.org/nametherule/rules-quiz-{set}/#question-{n}")
            })
        },
        batches: false,
    },
    Source {
        name: "no-mercy",
        title: "No Mercy 1-4",
        author: "Judging FtW, https://blogs.magicjudges.org/ftw/",
        folder: "docs/question-sets/no-mercy",
        link: |id| {
            let (article, place) = id.split_once('-')?;
            number(place)?;
            let path = match article {
                "1" => "2014/12/09/107",
                "2" => "2015/12/15/no-mercy-2-2015-12-15",
                "3" => "2016/12/17/no-mercy-3",
                "4" => "2017/12/31/no-mercy-4",
                _ => return None,
            };
            Some(format!("https://blogs.magicjudges.org/ftw/{path}/"))
        },
        batches: false,
    },
];

/// The positive number `s` writes, without leading zeros or a sign.
fn number(s: &str) -> Option<u32> {
    let digits = s.bytes().all(|b| b.is_ascii_digit()) && !s.starts_with('0');
    if digits {
        s.parse().ok()
    } else {
        None
    }
}

/// The source called `name`.
pub fn source(name: &str) -> Option<&'static Source> {
    SOURCES.iter().find(|s| s.name == name)
}

impl Source {
    /// The index, relative to the repository root.
    pub fn index(&self) -> String {
        format!("{}/index.tsv", self.folder)
    }

    /// The split of the open questions into batches, relative to the repository root.
    pub fn batch_file(&self) -> String {
        format!("{}/batches.tsv", self.folder)
    }

    fn is_id(&self, id: &str) -> bool {
        (self.link)(id).is_some()
    }
}

/// An index's first line.
pub const HEADER: &str = "id\tstatus\tref\tnote";

/// What can have become of a question.
pub const STATUSES: &[&str] = &[
    // Not looked at yet.
    "open",
    // A test cites it: the rules, the source and the engine agree, or the source calls the
    // answer unclear and the engine's is one it leaves open.
    "agrees",
    // An existing test already asserts the same thing.
    "covered",
    // The source's answer isn't the engine's; the note and the register entry say why.
    "differs",
    // A dated rules or Oracle change overtook the answer.
    "outdated",
    // Deferred cards, tournament policy, nothing an engine can test.
    "out-of-scope",
];

/// One question's row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub id: String,
    pub status: String,
    /// Tests (`tests/<dir>/<file>.rs::<fn>`) and register entries (`interp:<id>`).
    pub refs: Vec<String>,
    pub note: String,
    /// The line in the index (1-based).
    pub line: usize,
}

/// A key that sorts ids naturally: runs of digits by their value (`spm-9` before
/// `spm-10`), everything else by its characters.
pub fn natural_key(id: &str) -> Vec<(bool, u64, String)> {
    let mut out: Vec<(bool, u64, String)> = Vec::new();
    let mut rest = id;
    while let Some(first) = rest.chars().next() {
        let digits = first.is_ascii_digit();
        let end = rest
            .find(|c: char| c.is_ascii_digit() != digits)
            .unwrap_or(rest.len());
        let (run, tail) = rest.split_at(end);
        let value = if digits {
            run.parse().unwrap_or(u64::MAX)
        } else {
            0
        };
        let text = if digits { "" } else { run };
        // Numbers sort before letters.
        out.push((!digits, value, text.to_string()));
        rest = tail;
    }
    out
}

/// Parses a source's index; the second value is what's wrong with its lines.
pub fn parse_index(source: &Source, text: &str) -> (Vec<Question>, Vec<String>) {
    let file = source.index();
    let mut out: Vec<Question> = Vec::new();
    let mut problems = Vec::new();
    let mut lines = text.lines().enumerate();
    if lines.next().map(|(_, l)| l) != Some(HEADER) {
        problems.push(format!("{file}:1: expected the header {HEADER:?}"));
    }
    for (i, l) in lines {
        let at = format!("{file}:{}", i + 1);
        let cols: Vec<&str> = l.split('\t').collect();
        let &[id, status, refs, note] = cols.as_slice() else {
            problems.push(format!("{at}: {} columns, expected 4", cols.len()));
            continue;
        };
        if !source.is_id(id) {
            problems.push(format!("{at}: {id:?} is not a question's id"));
            continue;
        }
        if out
            .last()
            .is_some_and(|q| natural_key(&q.id) >= natural_key(id))
        {
            problems.push(format!("{at}: {id} is not in ascending order"));
        }
        out.push(Question {
            id: id.to_string(),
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

/// Loads a source's index under `root` (nothing if there is none).
pub fn load_index(root: &Path, source: &Source) -> Vec<Question> {
    parse_index(source, &read(root, &source.index())).0
}

fn read(root: &Path, file: &str) -> String {
    std::fs::read_to_string(root.join(file)).unwrap_or_default()
}

/// Batches: (name, ids).
pub type Batches = Vec<(String, Vec<String>)>;

/// Parses a source's batches; the second value is what's wrong with its lines.
pub fn parse_batches(source: &Source, text: &str) -> (Batches, Vec<String>) {
    let file = source.batch_file();
    let mut out = Vec::new();
    let mut problems = Vec::new();
    for (i, l) in text.lines().enumerate().filter(|(_, l)| !l.is_empty()) {
        let at = format!("{file}:{}", i + 1);
        let Some((name, ids)) = l.split_once('\t') else {
            problems.push(format!("{at}: expected a batch's name, a tab and its ids"));
            continue;
        };
        let (good, bad): (Vec<&str>, Vec<&str>) =
            ids.split_whitespace().partition(|id| source.is_id(id));
        problems.extend(
            bad.iter()
                .map(|id| format!("{at}: {id:?} is not a question's id")),
        );
        out.push((
            name.to_string(),
            good.into_iter().map(str::to_string).collect(),
        ));
    }
    (out, problems)
}

/// Loads a source's batches under `root` (none if it has no batches).
pub fn load_batches(root: &Path, source: &Source) -> Batches {
    if !source.batches {
        return Vec::new();
    }
    parse_batches(source, &read(root, &source.batch_file())).0
}

static IDS: OnceLock<BTreeMap<&'static str, HashSet<String>>> = OnceLock::new();

/// Asserts that the index of the source called `name` has question `id`. Used by the
/// [`question!`](crate::question!) and [`rulesguru!`](crate::rulesguru!) citation macros.
pub fn assert_question_exists(name: &str, id: &str) {
    let ids = IDS.get_or_init(|| {
        let root = repo_root();
        let of = |s: &Source| load_index(&root, s).into_iter().map(|q| q.id).collect();
        SOURCES.iter().map(|s| (s.name, of(s))).collect()
    });
    let Some(s) = source(name) else {
        panic!(
            "cited questions of an unknown source {name:?}; the sources are {:?}",
            SOURCES.iter().map(|s| s.name).collect::<Vec<_>>()
        );
    };
    assert!(
        ids[s.name].contains(id),
        "cited {} question {id} has no row in {}",
        s.title,
        s.index()
    );
}

/// One citation of a question: the source, the id, and the function it is in as an index
/// row names it (`tests/<dir>/<file>.rs::<fn>`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Citation {
    pub source: &'static str,
    pub id: String,
    pub test: String,
    pub line: usize,
}

/// The `question!(...)` and `rulesguru!(...)` citations in one source text, named `file`
/// in the indexes.
pub fn citations_in(file: &str, text: &str) -> (Vec<Citation>, Vec<String>) {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut problems = Vec::new();
    let mut cite = |line: usize, source: &'static Source, id: &str| {
        let function = lines[..line].iter().rev().find_map(|l| function_name(l));
        out.push(Citation {
            source: source.name,
            id: id.to_string(),
            test: format!("{file}::{}", function.unwrap_or("?")),
            line,
        });
    };
    let rulesguru = source("rulesguru").expect("RulesGuru is a source");
    for (line, args) in macro_args_in(text, "rulesguru!(") {
        for a in args {
            if rulesguru.is_id(&a) {
                cite(line, rulesguru, &a);
            } else {
                problems.push(format!("{file}:{line}: rulesguru!({a}) isn't a number"));
            }
        }
    }
    let literal = |a: &str| Some(a.strip_prefix('"')?.strip_suffix('"')?.to_string());
    for (line, args) in macro_args_in(text, "question!(") {
        let args: Vec<Option<String>> = args.iter().map(|a| literal(a)).collect();
        let Some((name, ids)) = args.split_first() else {
            problems.push(format!("{file}:{line}: question!() names no source"));
            continue;
        };
        let Some(s) = name.as_deref().and_then(source) else {
            problems.push(format!("{file}:{line}: question! names an unknown source"));
            continue;
        };
        if ids.is_empty() {
            problems.push(format!("{file}:{line}: question! names no question"));
        }
        for id in ids {
            match id.as_deref().filter(|id| s.is_id(id)) {
                Some(id) => cite(line, s, id),
                None => problems.push(format!(
                    "{file}:{line}: question!({:?}, ...) has something that isn't an id",
                    s.name
                )),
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

/// Every citation of a question in the tests under `root`. Tests outside `mtg-engine` are
/// named by their path from the repository root.
pub fn citations(root: &Path) -> (Vec<Citation>, Vec<String>) {
    let engine = root.join("crates/mtg-engine");
    let mut out = Vec::new();
    let mut problems = Vec::new();
    // This module's own tests cite questions that aren't there.
    let own = root.join("crates/mtg-data/tests/question_sets.rs");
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

/// Checks the indexes of `sources` against the tests, the register and the batches under
/// `root`: rows are well formed, in order and have a known status; a row says which tests
/// and entries it means, and they exist; every citation is in a test its question's row
/// names, and an `agrees` question is cited by one; where the source has batches, every
/// open question is in exactly one. Returns the problems found.
pub fn check(root: &Path, sources: &[&Source]) -> Vec<String> {
    let (cites, mut problems) = citations(root);
    let entries: BTreeSet<String> =
        crate::interpretations::load(&root.join("docs/interpretations"))
            .into_iter()
            .map(|e| e.id)
            .collect();
    for source in sources {
        let cites: Vec<&Citation> = cites.iter().filter(|c| c.source == source.name).collect();
        problems.extend(check_source(root, source, &cites, &entries));
    }
    problems
}

/// [`check`] for one source, with the citations of its questions and the register's ids.
fn check_source(
    root: &Path,
    source: &Source,
    cites: &[&Citation],
    entries: &BTreeSet<String>,
) -> Vec<String> {
    let file = source.index();
    let (index, mut problems) = parse_index(source, &read(root, &file));
    let by_id: BTreeMap<&str, &Question> = index.iter().map(|q| (q.id.as_str(), q)).collect();
    let mut texts: BTreeMap<String, Option<String>> = BTreeMap::new();
    for q in &index {
        let at = format!("{file}:{}: question {}", q.line, q.id);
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
            let Some((path, function)) = r.split_once("::") else {
                problems.push(format!("{at}: {r:?} is neither a test nor an entry"));
                continue;
            };
            let text = texts.entry(path.to_string()).or_insert_with(|| {
                std::fs::read_to_string(root.join("crates/mtg-engine").join(path)).ok()
            });
            let found = text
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
    for c in cites {
        let Some(q) = by_id.get(c.id.as_str()) else {
            problems.push(format!(
                "{}:{}: {} question {} has no row in {file}",
                c.test, c.line, source.name, c.id
            ));
            continue;
        };
        if !q.refs.contains(&c.test) {
            problems.push(format!(
                "{file}:{}: question {} ({}) doesn't name {}, which cites it",
                q.line, q.id, q.status, c.test
            ));
        }
    }
    if !source.batches {
        return problems;
    }
    let file = source.batch_file();
    let (batches, bad) = parse_batches(source, &read(root, &file));
    problems.extend(bad);
    let mut batch_of: BTreeMap<&str, &str> = BTreeMap::new();
    for (name, ids) in &batches {
        for id in ids {
            if !by_id.contains_key(id.as_str()) {
                problems.push(format!("{file}: {name} has {id}, which has no row"));
            }
            if let Some(other) = batch_of.insert(id, name) {
                problems.push(format!("{file}: {id} is in {other} and in {name}"));
            }
        }
    }
    for q in index.iter().filter(|q| q.status == "open") {
        if !batch_of.contains_key(q.id.as_str()) {
            problems.push(format!("{file}: open question {} is in no batch", q.id));
        }
    }
    problems
}

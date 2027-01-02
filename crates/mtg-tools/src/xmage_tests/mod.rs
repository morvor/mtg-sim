//! `mtg-tools xmage-tests <checkout>`: plays the tests of XMage
//! (<https://github.com/magefree/mage>, MIT licence) with this engine. The checkout is read
//! as the tool runs; nothing of it is in this repository. `java.rs` parses a test,
//! `translate.rs` writes it as a [`crate::scenario::Scenario`], `scenario/run.rs` plays it.
//!
//! `docs/xmage-tests/README.md` says how to use it and what the index records.

// (The syntax tree is whole; the translator reads the parts of it the tests need.)
mod altered;
#[allow(dead_code)]
pub mod java;
pub mod translate;

use crate::game_guard::{self, Failed, Progress};
use crate::scenario::ask::brief;
use crate::scenario::run::{play, Loose};
use crate::scenario::Scenario;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// What became of a test.
#[derive(Clone, Debug)]
enum Fate {
    Refused(String),
    /// With what the test said that the game made no use of.
    Passed(Vec<(Loose, String)>),
    Failed(String),
}

const USAGE: &str =
    "usage: mtg-tools xmage-tests <checkout> [--only TEXT]... [--first N] [--jobs N] \
[--game-timeout SECS] [--index] [--json] [--altered | --altered-answers] [--trace] \
[--report PATH]";

pub fn run(args: &[String]) {
    let mut only: Vec<String> = Vec::new();
    let mut checkout = None;
    let (mut first, mut jobs) = (usize::MAX, 2);
    let (mut index, mut json, mut trace, mut report) = (false, false, false, None);
    // (Whether it's the answers that are.)
    let mut altered = None;
    let mut it = args.iter();
    let limit = match args.iter().any(|a| a == "--game-timeout") {
        true => game_guard::limit_from_args(args),
        false => Duration::from_secs(60),
    };
    let usage = || -> ! {
        eprintln!("{USAGE}");
        std::process::exit(2)
    };
    while let Some(a) = it.next() {
        let mut value = || it.next().cloned().unwrap_or_else(|| usage());
        match a.as_str() {
            "--only" => only.push(value()),
            "--first" => first = value().parse().unwrap_or_else(|_| usage()),
            "--jobs" => jobs = value().parse().unwrap_or_else(|_| usage()),
            "--game-timeout" => drop(value()),
            "--report" => report = Some(PathBuf::from(value())),
            "--index" => index = true,
            "--json" => json = true,
            "--altered" => altered = Some(false),
            "--altered-answers" => altered = Some(true),
            "--trace" => trace = true,
            _ if a.starts_with("--") || checkout.is_some() => usage(),
            _ => checkout = Some(PathBuf::from(a)),
        }
    }
    let checkout = checkout.unwrap_or_else(|| usage());
    let src = translate::Source::read(&checkout).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    });
    for (f, e) in &src.unparsed {
        eprintln!("can't parse {f}: {e}");
    }
    let mut fates: BTreeMap<String, Fate> = BTreeMap::new();
    let mut games: Vec<(String, Scenario)> = Vec::new();
    for t in &src.tests {
        if !only.is_empty() && !only.iter().any(|o| t.id.contains(o.as_str())) {
            continue;
        }
        match src.translate(t) {
            Ok(s) if games.len() < first => games.push((t.id.clone(), s)),
            Ok(_) => {}
            Err(e) => {
                fates.insert(t.id.clone(), Fate::Refused(e));
            }
        }
    }
    if json {
        for (_, s) in &games {
            println!("{}", serde_json::to_string(s).unwrap_or_default());
        }
        return;
    }
    if let Some(answers) = altered {
        play_altered(games, answers, jobs, limit, trace);
        return;
    }
    let (res, details) = play_all(games, jobs, limit, trace);
    fates.extend(res);
    let failed: Vec<(&String, &String)> = fates
        .iter()
        .filter_map(|(k, f)| match f {
            Fate::Failed(e) => Some((k, e)),
            _ => None,
        })
        .collect();
    let mut text = String::new();
    for (k, _) in &failed {
        text += &format!(
            "## {k}\n{}\n",
            details.get(*k).map(String::as_str).unwrap_or("")
        );
    }
    match &report {
        Some(p) => {
            if let Err(e) = std::fs::write(p, &text) {
                eprintln!("{}: {e}", p.display());
            }
        }
        None => print!("{text}"),
    }
    if trace {
        for (k, f) in &fates {
            if matches!(f, Fate::Passed(_)) {
                println!(
                    "## {k} (passed)\n{}",
                    details.get(k).map(String::as_str).unwrap_or("")
                );
            }
        }
    }
    // (A card we don't have or don't support is found as the game is set up.)
    let refused = fates.values().filter(|f| matches!(f, Fate::Refused(_)));
    let refused = refused.count();
    let played = fates.len() - refused;
    let open = |f: &&Fate| matches!(f, Fate::Passed(v) if !v.is_empty());
    println!(
        "{} tests: {} can't be translated, {played} played: {} pass ({} leave something open), \
         {} fail",
        refused + played,
        refused,
        played - failed.len(),
        fates.values().filter(open).count(),
        failed.len()
    );
    let refusals = fates.values().filter_map(|f| match f {
        Fate::Refused(e) => Some(e.as_str()),
        _ => None,
    });
    for (n, k) in translate::by_construct(refusals).into_iter().take(60) {
        println!("{n:6} {k}");
    }
    if index {
        let p = crate::repo_root().join("docs/xmage-tests/index.tsv");
        // (A file that can't be read may still have its tests.)
        let known = src.tests.iter().map(|t| t.id.as_str()).collect();
        let known = src.unparsed.is_empty().then_some(known);
        match write_index(&p, &fates, known) {
            Ok(gone) => {
                for row in gone {
                    println!("no longer in the checkout, dropped: {row}");
                }
            }
            Err(e) => {
                eprintln!("{}: {e}", p.display());
                std::process::exit(1);
            }
        }
        println!("wrote {}", p.display());
    }
}

/// Plays copies of the scenarios that pass, each with another expectation or answer
/// (`altered.rs`), and lists those that pass too, with nothing more left open.
fn play_altered(
    games: Vec<(String, Scenario)>,
    answers: bool,
    jobs: usize,
    limit: Duration,
    trace: bool,
) {
    let (res, _) = play_all(games.clone(), jobs, limit, false);
    let mut copies = Vec::new();
    let mut open = BTreeMap::new();
    for (id, s) in &games {
        let Some(Fate::Passed(loose)) = res.get(id) else {
            continue;
        };
        for (i, (what, s)) in altered::copies(s, answers).into_iter().enumerate() {
            let id = format!("{id} [{i}] {what}");
            open.insert(id.clone(), loose.len());
            copies.push((id, s));
        }
    }
    let n = copies.len();
    let (res, details) = play_all(copies, jobs, limit, trace);
    let unseen = res.iter().filter(|(k, f)| match f {
        Fate::Failed(_) => false,
        Fate::Passed(loose) => open.get(*k).is_none_or(|n| loose.len() <= *n),
        Fate::Refused(_) => true,
    });
    let unseen: Vec<_> = unseen.collect();
    for (k, f) in &unseen {
        match f {
            Fate::Refused(why) => println!("not noticed: {k} (not played: {why})"),
            _ => println!("not noticed: {k}"),
        }
        if let Some(d) = details.get(*k).filter(|_| trace) {
            print!("{d}");
        }
    }
    println!("{n} altered copies, {} not noticed", unseen.len());
}

/// Plays the scenarios, each with a time limit.
fn play_all(
    games: Vec<(String, Scenario)>,
    jobs: usize,
    limit: Duration,
    trace: bool,
) -> (BTreeMap<String, Fate>, BTreeMap<String, String>) {
    let games = Arc::new(games);
    let next = Mutex::new(0usize);
    let out = Mutex::new((BTreeMap::new(), BTreeMap::new()));
    std::thread::scope(|sc| {
        for _ in 0..jobs.max(1) {
            sc.spawn(|| loop {
                let i = {
                    let mut n = next.lock().unwrap_or_else(|e| e.into_inner());
                    *n += 1;
                    *n - 1
                };
                let Some((id, _)) = games.get(i) else {
                    return;
                };
                let all = games.clone();
                let one = Arc::new(move |i: u64, p: Arc<Progress>| play(&all[i as usize].1, p));
                let r = game_guard::play(i as u64, limit, Some(256 << 20), one);
                let (fate, detail) = match r {
                    Ok(Ok(o)) => {
                        let mut d = String::new();
                        for f in &o.failures {
                            d += &format!("  FAIL {f}\n");
                        }
                        for (kind, what) in &o.loose {
                            d += &format!("  open {kind}: {what}\n");
                        }
                        for n in &o.notes {
                            d += &format!("  note {n}\n");
                        }
                        if trace {
                            for t in &o.trace {
                                d += &format!("  ask  {t}\n");
                            }
                            for t in &o.log {
                                d += &format!("  log  {t}\n");
                            }
                        }
                        match o.failures.first() {
                            None => (Fate::Passed(o.loose), d),
                            Some(f) => (Fate::Failed(f.clone()), d),
                        }
                    }
                    Ok(Err(e)) => (Fate::Refused(e), String::new()),
                    Err(Failed::Panicked(m)) => {
                        let m = m.lines().next().unwrap_or("").to_string();
                        (
                            Fate::Failed(format!("panic: {m}")),
                            format!("  FAIL panic: {m}\n"),
                        )
                    }
                    Err(Failed::Hang { last }) => {
                        let m = format!("no end within the time limit, at {last:?}");
                        (Fate::Failed(m.clone()), format!("  FAIL {m}\n"))
                    }
                    Err(Failed::Lost) => (Fate::Failed("the game was lost".into()), String::new()),
                };
                let mut o = out.lock().unwrap_or_else(|e| e.into_inner());
                o.0.insert(id.clone(), fate);
                o.1.insert(id.clone(), detail);
            });
        }
    });
    out.into_inner().unwrap_or_else(|e| e.into_inner())
}

/// Rows whose status a person gave (a triaged failure) are kept while the test still fails.
const TRIAGED: &[&str] = &[
    "xmage-wrong",
    "outdated",
    "differs",
    "harness",
    "engine-gap",
    "covered",
];

/// What the tool's own part of a passing row's note begins with: what the test says that the
/// game made no use of.
const OPEN: &str = "open: ";

/// Updates the index: `test, status, ref, note`. The rows of tests that aren't among `known`
/// (XMage removed or renamed them) are dropped and returned.
fn write_index(
    p: &Path,
    fates: &BTreeMap<String, Fate>,
    known: Option<BTreeSet<&str>>,
) -> std::io::Result<Vec<String>> {
    let old = std::fs::read_to_string(p).unwrap_or_default();
    let (new, gone) = updated_index(&old, fates, known);
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(p, new)?;
    Ok(gone)
}

fn updated_index(
    old: &str,
    fates: &BTreeMap<String, Fate>,
    known: Option<BTreeSet<&str>>,
) -> (String, Vec<String>) {
    let mut rows: BTreeMap<String, [String; 3]> = BTreeMap::new();
    for l in old.lines().skip(1) {
        let mut c = l.split('\t').map(str::to_string);
        if let Some(id) = c.next() {
            let mut cell = || c.next().unwrap_or_default();
            rows.insert(id, [cell(), cell(), cell()]);
        }
    }
    for (id, f) in fates {
        let row = rows.entry(id.clone()).or_default();
        let clean = |s: &str| s.replace(['\t', '\n'], " ");
        match f {
            Fate::Refused(e) if e == "ignored by XMage" => {
                *row = ["ignored".into(), String::new(), String::new()]
            }
            Fate::Refused(e) => *row = ["untranslated".into(), String::new(), clean(e)],
            Fate::Passed(open) => {
                // What was fixed for it stays on record (how it's played now is no longer news).
                let known = TRIAGED.contains(&row[0].as_str()) && row[0] != "harness";
                let keep = row[0] == "pass" || known;
                row[0] = "pass".into();
                if !keep {
                    row[1].clear();
                    row[2].clear();
                }
                let own = row[2].split(OPEN).next().unwrap_or("");
                let mut note = vec![own.trim_end_matches("; ").to_string()];
                // (How many of each kind: `--trace` says what.)
                let mut kinds: BTreeMap<Loose, u32> = BTreeMap::new();
                for (kind, _) in open {
                    *kinds.entry(*kind).or_default() += 1;
                }
                let kinds: Vec<String> = kinds
                    .iter()
                    .map(|(k, n)| match n {
                        1 => k.to_string(),
                        n => format!("{k} ({n} times)"),
                    })
                    .collect();
                if !kinds.is_empty() {
                    note.push(format!("{OPEN}{}", kinds.join(", ")));
                }
                note.retain(|n| !n.is_empty());
                row[2] = note.join("; ");
            }
            Fate::Failed(e) => {
                if !TRIAGED.contains(&row[0].as_str()) {
                    *row = ["fail".into(), String::new(), brief(&clean(e), 120)];
                }
            }
        }
    }
    let (mut s, mut gone) = (String::from("test\tstatus\tref\tnote\n"), vec![]);
    for (id, [a, b, c]) in &rows {
        let row = format!("{id}\t{a}\t{b}\t{c}\n");
        match known.as_ref().is_none_or(|k| k.contains(id.as_str())) {
            true => s += &row,
            false => gone.push(row.trim_end().to_string()),
        }
    }
    (s, gone)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A row goes with its test; what a person wrote of one that fails stays, and of one that now
    /// passes its test here.
    #[test]
    fn what_becomes_of_the_indexs_rows() {
        let old = "test\tstatus\tref\tnote\n\
                   A#gone\tpass\t\t\n\
                   A#wrong\txmage-wrong\ttests/a.rs\twhy\n\
                   A#mended\tengine-gap\ttests/b.rs\twhat\n\
                   A#other\tpass\t\t\n";
        let fates = BTreeMap::from([
            ("A#wrong".to_string(), Fate::Failed("life".into())),
            ("A#mended".into(), Fate::Passed(vec![])),
            ("A#new".into(), Fate::Failed("life".into())),
        ]);
        let all = ["A#wrong", "A#mended", "A#other", "A#new"];
        let (new, gone) = updated_index(old, &fates, Some(all.into()));
        assert_eq!(gone, ["A#gone\tpass"]);
        let rows: Vec<&str> = new.lines().skip(1).collect();
        assert_eq!(
            rows,
            [
                "A#mended\tpass\ttests/b.rs\twhat",
                "A#new\tfail\t\tlife",
                "A#other\tpass\t\t",
                "A#wrong\txmage-wrong\ttests/a.rs\twhy",
            ]
        );
        // (Not known which tests there are.)
        assert!(updated_index(old, &fates, None).1.is_empty());
    }
}

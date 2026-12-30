//! What the readers of scenarios (`xmage_tests`, `parun_scenarios`) share: the options of
//! their commands, playing many scenarios at once, the report, and the index that records
//! what became of each.

use super::ask::brief;
use super::run::{Loose, Outcome};
use crate::game_guard::{self, Failed, Progress};
use std::collections::BTreeMap;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// What became of a scenario.
#[derive(Clone, Debug)]
pub enum Fate {
    Refused(String),
    /// With what the scenario said that the game made no use of.
    Passed(Vec<(Loose, String)>),
    Failed(String),
}

/// The options of a command that plays scenarios.
pub struct Options {
    pub checkout: PathBuf,
    pub only: Vec<String>,
    pub first: usize,
    pub jobs: usize,
    pub limit: Duration,
    /// Of `.1` parts of the scenarios, the part `.0` (from 0).
    pub shard: (usize, usize),
    pub index: bool,
    pub json: bool,
    pub trace: bool,
    pub report: Option<PathBuf>,
    /// Play what passes again with an expected value changed: how many of its changes.
    pub perturb: Option<usize>,
}

impl Options {
    /// Reads the options; prints `usage` and ends the program if they're wrong.
    pub fn read(args: &[String], usage: &str) -> Options {
        let wrong = || -> ! {
            eprintln!("{usage}");
            std::process::exit(2)
        };
        let mut o = Options {
            checkout: PathBuf::new(),
            only: vec![],
            first: usize::MAX,
            jobs: 2,
            limit: match args.iter().any(|a| a == "--game-timeout") {
                true => game_guard::limit_from_args(args),
                false => Duration::from_secs(60),
            },
            shard: (0, 1),
            index: false,
            json: false,
            trace: false,
            report: None,
            perturb: None,
        };
        let mut checkout = None;
        let mut it = args.iter();
        while let Some(a) = it.next() {
            let mut value = || it.next().cloned().unwrap_or_else(|| wrong());
            // (Not every command has every option.)
            if a.starts_with("--") && !usage.contains(&format!("[{a}")) {
                wrong();
            }
            match a.as_str() {
                "--only" => o.only.push(value()),
                "--first" => o.first = value().parse().unwrap_or_else(|_| wrong()),
                "--jobs" => o.jobs = value().parse().unwrap_or_else(|_| wrong()),
                "--game-timeout" => drop(value()),
                "--shard" => {
                    let v = value();
                    let (k, n) = v.split_once('/').unwrap_or_else(|| wrong());
                    let k: usize = k.parse().unwrap_or_else(|_| wrong());
                    let n: usize = n.parse().unwrap_or_else(|_| wrong());
                    if k == 0 || k > n {
                        wrong();
                    }
                    o.shard = (k - 1, n);
                }
                "--perturb" => o.perturb = Some(value().parse().unwrap_or_else(|_| wrong())),
                "--report" => o.report = Some(PathBuf::from(value())),
                "--index" => o.index = true,
                "--json" => o.json = true,
                "--trace" => o.trace = true,
                _ if a.starts_with("--") || checkout.is_some() => wrong(),
                _ => checkout = Some(PathBuf::from(a)),
            }
        }
        o.checkout = checkout.unwrap_or_else(|| wrong());
        o
    }

    pub fn wants(&self, id: &str) -> bool {
        self.only.is_empty() || self.only.iter().any(|o| id.contains(o.as_str()))
    }
}

/// Plays the scenario at a place in the list. `Err`: it can't be read, or set up.
pub type Play = dyn Fn(usize, Arc<Progress>) -> Result<Outcome, String> + Send + Sync;

/// Plays the scenarios, each with a time limit.
pub fn play_all(
    ids: &[String],
    play: Arc<Play>,
    o: &Options,
) -> (BTreeMap<String, Fate>, BTreeMap<String, String>) {
    let (limit, trace) = (o.limit, o.trace);
    let next = Mutex::new(0usize);
    let began = Instant::now();
    let watched = std::io::stderr().is_terminal() || ids.len() > 10_000;
    let out = Mutex::new((BTreeMap::new(), BTreeMap::new()));
    std::thread::scope(|sc| {
        for _ in 0..o.jobs.max(1) {
            sc.spawn(|| loop {
                let i = {
                    let mut n = next.lock().unwrap_or_else(|e| e.into_inner());
                    *n += 1;
                    *n - 1
                };
                let Some(id) = ids.get(i) else {
                    return;
                };
                if watched && i > 0 && i.is_multiple_of(5_000) {
                    let s = began.elapsed().as_secs();
                    eprintln!("{i} of {} begun, {s} s", ids.len());
                }
                let play = play.clone();
                let one = Arc::new(move |i: u64, p: Arc<Progress>| play(i as usize, p));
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

/// Prints the report (what fails and why; with `--trace` what passes too), the counts and
/// what can't be translated, and updates the index if that's asked for.
pub fn report(
    o: &Options,
    index: &Index,
    fates: &BTreeMap<String, Fate>,
    details: &BTreeMap<String, String>,
) {
    let failed: Vec<&String> = fates
        .iter()
        .filter_map(|(k, f)| matches!(f, Fate::Failed(_)).then_some(k))
        .collect();
    let detail = |k: &str| details.get(k).map(String::as_str).unwrap_or("");
    let mut text = String::new();
    for k in &failed {
        text += &format!("## {k}\n{}\n", detail(k));
    }
    match &o.report {
        Some(p) => {
            if let Err(e) = std::fs::write(p, &text) {
                eprintln!("{}: {e}", p.display());
            }
        }
        None => print!("{text}"),
    }
    if o.trace {
        for (k, f) in fates {
            if matches!(f, Fate::Passed(_)) {
                println!("## {k} (passed)\n{}", detail(k));
            }
        }
    }
    // (A card we don't have or don't support is found as the game is set up.)
    let refused = fates.values().filter(|f| matches!(f, Fate::Refused(_)));
    let refused = refused.count();
    let played = fates.len() - refused;
    let open = |f: &&Fate| matches!(f, Fate::Passed(v) if !v.is_empty());
    println!(
        "{} {}: {} can't be translated, {played} played: {} pass ({} leave something open), \
         {} fail",
        refused + played,
        index.what,
        refused,
        played - failed.len(),
        fates.values().filter(open).count(),
        failed.len()
    );
    let refusals = fates.values().filter_map(|f| match f {
        Fate::Refused(e) => Some(e.as_str()),
        _ => None,
    });
    for (n, k) in by_construct(refusals).into_iter().take(60) {
        println!("{n:6} {k}");
    }
    if o.index {
        let p = crate::repo_root().join(index.path);
        if let Err(e) = write_index(&p, index, fates) {
            eprintln!("{}: {e}", p.display());
            std::process::exit(1);
        }
        println!("wrote {}", p.display());
    }
}

/// How many scenarios each construct stops, most first.
fn by_construct<'a>(refusals: impl Iterator<Item = &'a str>) -> Vec<(u32, String)> {
    let mut m: BTreeMap<String, u32> = BTreeMap::new();
    for r in refusals {
        *m.entry(r.to_string()).or_default() += 1;
    }
    let mut v: Vec<(u32, String)> = m.into_iter().map(|(k, n)| (n, k)).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    v
}

/// What the tool's own part of a passing row's note begins with: what the test says that the
/// game made no use of.
const OPEN: &str = "open: ";

/// An index of scenarios.
pub struct Index {
    /// Below the repository.
    pub path: &'static str,
    /// What its first column is, and what the counts are of.
    pub column: &'static str,
    pub what: &'static str,
    /// Rows whose status a person gave (a triaged failure) are kept while the scenario still
    /// fails.
    pub triaged: &'static [&'static str],
    /// The refusal of a scenario its own project ignores.
    pub ignored: &'static str,
    /// The most characters of a failure in a note.
    pub note: usize,
}

/// Updates the index: the scenario, its status, ref and note.
fn write_index(p: &Path, index: &Index, fates: &BTreeMap<String, Fate>) -> std::io::Result<()> {
    let old = std::fs::read_to_string(p).unwrap_or_default();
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
            Fate::Refused(e) if e == index.ignored => {
                *row = ["ignored".into(), String::new(), String::new()]
            }
            Fate::Refused(e) => *row = ["untranslated".into(), String::new(), clean(e)],
            Fate::Passed(open) => {
                // What was fixed for it stays on record (how it's played now is no longer news).
                let known = index.triaged.contains(&row[0].as_str()) && row[0] != "harness";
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
                if !index.triaged.contains(&row[0].as_str()) {
                    *row = ["fail".into(), String::new(), brief(&clean(e), index.note)];
                }
            }
        }
    }
    let mut s = format!("{}\tstatus\tref\tnote\n", index.column);
    for (id, [a, b, c]) in &rows {
        s += &format!("{id}\t{a}\t{b}\t{c}\n");
    }
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(p, s)
}

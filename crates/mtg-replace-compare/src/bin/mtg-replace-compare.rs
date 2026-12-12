//! `mtg-replace-compare`: compares our replacement pipeline with the reference (README).

use mtg_replace_compare::compare::Status;
use mtg_replace_compare::*;

fn show(c: &compare::Comparison, verbose: bool) {
    if let Status::Disagree(f) = &c.status {
        let reading = c
            .reading
            .map(|id| format!(" (registered reading {id})"))
            .unwrap_or_default();
        println!("--- DISAGREE{reading} {} [{}]", c.label, c.cards.join(", "));
        for x in f {
            println!("    {}: {}", x.kind, x.detail);
        }
        println!("    ours applied: {:?}", c.our_applied);
        println!("    ref applied:  {:?}", c.ref_applied);
        if verbose {
            println!("    ours:   {:?}", c.ours);
            println!("    theirs: {:?}", c.theirs);
            if let Some(i) = &c.input {
                println!("    input: {}", serde_json::to_string(i).unwrap());
            }
        }
    } else if let (true, Status::Skipped(why)) = (verbose, &c.status) {
        println!("--- skipped {} [{}]: {why}", c.label, c.cards.join(", "));
    }
}

/// The shape of a definition: the variant names of its event and action, two levels
/// deep.
fn shape(d: &serde_json::Value) -> String {
    fn names(v: &serde_json::Value, depth: usize) -> String {
        match v {
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Object(m) if depth > 0 => m
                .iter()
                .map(|(k, x)| {
                    let inner = names(x, depth - 1);
                    if inner.is_empty() {
                        k.clone()
                    } else {
                        format!("{k}({inner})")
                    }
                })
                .collect::<Vec<_>>()
                .join(","),
            serde_json::Value::Array(a) if depth > 0 => a
                .iter()
                .map(|x| names(x, depth - 1))
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(","),
            _ => String::new(),
        }
    }
    match (d.get("event"), d.get("action")) {
        (Some(e), Some(a)) => format!("{} => {}", names(e, 2), names(a, 2)),
        _ => d.to_string().chars().take(80).collect(),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let verbose = args.iter().any(|a| a == "-v");
    match args.first().map(String::as_str) {
        Some("dump") => {
            let name = args.get(1).cloned().unwrap_or_default();
            for s in scenarios::all() {
                if s.name.contains(&name) {
                    for r in scenarios::run(&s) {
                        println!("{}", serde_json::to_string_pretty(&r).unwrap());
                    }
                }
            }
        }
        Some("scenarios") => {
            let filter = args
                .get(1)
                .filter(|a| !a.starts_with('-'))
                .cloned()
                .unwrap_or_default();
            let mut sum = Summary::default();
            for s in scenarios::all() {
                if !s.name.contains(&filter) {
                    continue;
                }
                let recs = scenarios::run(&s);
                for c in compare_records(&recs) {
                    sum.add(&c);
                    show(&c, verbose);
                    if verbose {
                        if let Status::Agree = c.status {
                            println!("--- agree {} {:?}", c.label, c.ours);
                        }
                    }
                }
            }
            sum.print("scenarios");
        }
        Some("logs") => {
            // `logs <dir> [--min-applied N] [--card NAME] [--label TEXT] [-v] [--shapes]
            // [--agreements]`
            let dir = args.get(1).expect("logs <dir>");
            let min_applied: usize = args
                .iter()
                .position(|a| a == "--min-applied")
                .and_then(|i| args.get(i + 1))
                .and_then(|n| n.parse().ok())
                .unwrap_or(0);
            let card = args
                .iter()
                .position(|a| a == "--card")
                .and_then(|i| args.get(i + 1))
                .cloned();
            let label = args
                .iter()
                .position(|a| a == "--label")
                .and_then(|i| args.get(i + 1))
                .cloned();
            let shapes_wanted = args.iter().any(|a| a == "--shapes");
            let agreements = args.iter().any(|a| a == "--agreements");
            let mut shapes: std::collections::BTreeMap<String, (usize, String)> =
                Default::default();
            let mut sum = Summary::default();
            let mut below = 0usize;
            let mut files: Vec<_> = std::fs::read_dir(dir)
                .expect("log directory")
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
                .collect();
            files.sort();
            // Lines that aren't a record (a process stopped while writing one: mtg-sim's
            // hang check, a timeout) are counted, not compared.
            let mut unreadable = 0usize;
            for f in files {
                let text = std::fs::read_to_string(&f).unwrap_or_default();
                let recs: Vec<mtg_engine::replace_log::Record> = text
                    .lines()
                    .filter_map(|l| {
                        let r = serde_json::from_str(l).ok();
                        unreadable += usize::from(r.is_none() && !l.trim().is_empty());
                        r
                    })
                    .collect();
                // Records of one test or game are compared together (their batches).
                let mut by_label: std::collections::BTreeMap<String, Vec<_>> = Default::default();
                for r in recs {
                    by_label.entry(r.label.clone()).or_default().push(r);
                }
                for (l, recs) in &by_label {
                    if label.as_ref().is_some_and(|x| !l.contains(x.as_str())) {
                        continue;
                    }
                    let afters = translate::afters(recs);
                    for g in translate::groups(recs) {
                        if g.applied_count() < min_applied {
                            below += 1;
                            continue;
                        }
                        let after = g.primary[0]
                            .batch
                            .and_then(|b| afters.get(&(g.label.clone(), b)).copied());
                        let Some(c) = sum.compare_guarded(&g.label, || compare::compare(&g, after))
                        else {
                            continue;
                        };
                        if card.as_ref().is_some_and(|n| !c.cards.contains(n)) {
                            continue;
                        }
                        sum.add(&c);
                        show(&c, verbose);
                        // (`--agreements`: what each side did in the groups that agree,
                        // to spot-check that they compare something.)
                        if let (true, Status::Agree) = (agreements, &c.status) {
                            println!("--- agree {} [{}]", c.label, c.cards.join(", "));
                            println!("    ours:   {:?}", c.ours);
                            println!("    theirs: {:?}", c.theirs);
                            println!("    ref applied:  {:?}", c.ref_applied);
                        }
                        if let (true, Some(d)) = (shapes_wanted, &c.untranslated) {
                            let e = shapes.entry(shape(d)).or_default();
                            e.0 += 1;
                            if e.1.is_empty() {
                                e.1 = d.to_string().chars().take(400).collect();
                            }
                        }
                    }
                }
            }
            if shapes_wanted {
                let mut v: Vec<_> = shapes.into_iter().collect();
                v.sort_by(|a, b| b.1 .0.cmp(&a.1 .0));
                for (k, (n, ex)) in v.iter().take(80) {
                    println!("shape {n:6}  {k}\n        e.g. {ex}");
                }
            }
            if min_applied > 0 {
                println!("groups with fewer than {min_applied} effects applied: {below}");
            }
            if unreadable > 0 {
                println!("log lines that aren't a record (not compared): {unreadable}");
            }
            sum.print(dir);
            if !sum.panicked.is_empty() {
                std::process::exit(1);
            }
        }
        Some("pool") => {
            // `pool [FILE]`: the fully supported cards with a replacement or prevention
            // effect, for `mtg-sim --random-decks --random-pool FILE`.
            let names = pool::cards();
            let text: String = names.iter().map(|n| format!("{n}\n")).collect();
            match args.get(1) {
                Some(f) => {
                    std::fs::write(f, text).expect("write the pool");
                    eprintln!("{} cards written to {f}", names.len());
                }
                None => print!("{text}"),
            }
        }
        _ => eprintln!(
            "usage: mtg-replace-compare dump <scenario> | scenarios [filter] [-v] | logs <dir> | pool [FILE]"
        ),
    }
}

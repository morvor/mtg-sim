//! `mtg-replace-compare`: compares our replacement pipeline with the reference (README).

use mtg_replace_compare::compare::Status;
use mtg_replace_compare::damage::Compared;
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

/// What the reference does with `input`, step by step.
fn show_reference(input: &mtg_replace_ref::Input) {
    use mtg_replace_ref::engine::{describe, run};
    for e in input.steps.iter().flatten() {
        println!("    in:  {}", describe(e));
    }
    let out = run(input);
    for d in &out.decisions {
        println!(
            "    ref asks {}: {:?} about {}: {:?}, {:?}",
            d.chooser, d.kind, d.about, d.options, d.chosen
        );
    }
    for a in &out.applications {
        println!(
            "    ref applies {:?} to {}: {}",
            a.effect,
            describe(&a.event),
            a.result
        );
    }
    for e in out.groups.iter().flatten() {
        println!("    out: {}", describe(e));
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
                    let recs = &*translate::without_replaced_losses(recs);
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
        Some("damage") => {
            // `damage <from> <count> [--orders | --all-choices] [--only FILE] [--show N] [-v]`:
            // boards from this number on, with the cards FILE names (one per line) or any with an
            // effect on damage.
            let value = |name: &str| {
                let i = args.iter().position(|a| a == name)?;
                args.get(i + 1)
            };
            let number = |s: Option<&String>| s.and_then(|n| n.parse::<u64>().ok());
            let from = number(args.get(1)).expect("damage <from> <count>");
            let count = number(args.get(2)).expect("damage <from> <count>");
            let show_at_most = number(value("--show")).unwrap_or(10);
            let cards = match value("--only") {
                Some(f) => {
                    let text = std::fs::read_to_string(f).expect("a file of card names");
                    text.lines().map(String::from).collect()
                }
                None => damage::cards(),
            };
            let is = |name: &str| args.iter().any(|a| a == name);
            let mut shown = 0;
            if is("--orders") || is("--all-choices") {
                let (mut differ, mut alike, mut shares) = (0, 0, 0);
                for seed in from..from + count {
                    let compared = match is("--orders") {
                        true => damage::in_another_order(seed, &cards),
                        false => damage::as_in_the_reference(seed, &cards),
                    };
                    let (what, findings) = match compared {
                        None => continue,
                        Some(Compared::Same) => {
                            alike += 1;
                            continue;
                        }
                        Some(Compared::Different(f)) => {
                            differ += 1;
                            ("DIFFERENT", f)
                        }
                        Some(Compared::SharesAShield(f)) => {
                            shares += 1;
                            if !verbose {
                                continue;
                            }
                            ("A SHARED SHIELD", f)
                        }
                    };
                    shown += 1;
                    if shown <= show_at_most {
                        println!("--- {what} damage {seed}");
                        for f in findings {
                            println!("    {f}");
                        }
                    }
                }
                let of = if is("--orders") { "in any order" } else { "by all choices" };
                println!(
                    "damage {of}: {count} boards, {alike} the same, {differ} different \
                     (and {shares} with a shield for several recipients)"
                );
                if differ > 0 {
                    std::process::exit(1);
                }
                return;
            }
            let mut sum = Summary::default();
            for seed in from..from + count {
                let (dealt, compared) = damage::compared(seed, &cards);
                for c in compared {
                    sum.add(&c);
                    if !matches!(c.status, Status::Disagree(_)) {
                        continue;
                    }
                    shown += 1;
                    if shown <= show_at_most {
                        show(&c, verbose);
                        println!("    {}", dealt.board);
                        for c in &dealt.choices {
                            println!("      {c}");
                        }
                        if let (true, Some(input)) = (verbose, &c.input) {
                            show_reference(input);
                        }
                    }
                }
            }
            sum.print("damage");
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
            "usage: mtg-replace-compare dump <scenario> | scenarios [filter] [-v] | logs <dir> | damage <from> <count> [--orders | --all-choices] | pool [FILE]"
        ),
    }
}

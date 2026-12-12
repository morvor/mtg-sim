//! `verified`: every card's tier (`mtg_engine::card_tiers`): unsupported < compiled <
//! round-trip < verified, with the checks each card fails, written to
//! `docs/verified-cards.tsv`.
//!
//! Inputs:
//! * the live compile status and the live Oracle round trip;
//! * `docs/roundtrip-passing.txt` (`--passing PATH`);
//! * `manual-check` for cards with hand-written abilities;
//! * a structure log directory (`--logs DIR`, default `target/structlog`), from
//!   `MTG_STRUCTURE_LOG=<dir> cargo test --workspace`;
//! * an every-card report (`--report FILE`, default `target/every-card.tsv`), from
//!   `mtg-sim --every-card --report FILE`.
//!
//! Options: `--write` (write `docs/verified-cards.tsv`), `--out PATH` (write there
//! instead), `--card NAME` (print one card's tier and checks), `--fuzz-from TIERS` (take
//! each card's sweep results from an earlier tier file instead of an every-card report:
//! after adding tests, which can't change the sweep, this recomputes the tiers without
//! re-running it; with `--report FILE` as well, that report's results are merged over the
//! carried-over ones, so a sweep of just some cards, `mtg-sim --every-card --names FILE`,
//! updates those cards only), `--gain N` (print the N unexercised structures with the highest
//! verified gain: the cards whose only failed check is that one structure), `--gain-tsv PATH`
//! (with `--gain`: write every such structure, one line per card with its ability text).
//!
//! The regeneration recipe (about three hours, most of it the sweep, run in chunks):
//!
//! ```sh
//! rm -rf target/structlog
//! MTG_STRUCTURE_LOG=$PWD/target/structlog cargo test --workspace          # structure log
//! # The every-card sweep: about 2.5 hours with 3 threads, so four chunks of ~40 min each
//! # (they cover 34,000 cards; the pool is 32,672)
//! cargo run --release -p mtg-sim -- --every-card --threads 3 --from 0 --count 8500 --report target/every-card-0.tsv
//! cargo run --release -p mtg-sim -- --every-card --threads 3 --from 8500 --count 8500 --report target/every-card-1.tsv
//! cargo run --release -p mtg-sim -- --every-card --threads 3 --from 17000 --count 8500 --report target/every-card-2.tsv
//! cargo run --release -p mtg-sim -- --every-card --threads 3 --from 25500 --count 8500 --report target/every-card-3.tsv
//! cat target/every-card-[0123].tsv > target/every-card.tsv
//! cargo run --release -p mtg-tools -- roundtrip --write docs/ROUNDTRIP.md     # if round trips changed
//! cargo run --release -p mtg-tools -- verified --logs target/structlog --report target/every-card.tsv --write
//! cargo run --release -p mtg-tools -- card-coverage --write docs/CARD_COVERAGE.md
//! ```
//!
//! When only tests changed since the last sweep, skip the sweep:
//! `verified --logs target/structlog --fuzz-from docs/verified-cards.tsv --write`.

use mtg_engine::card::CardDef;
use mtg_engine::card_tiers::{check, classify, CardTier, Evidence, FuzzOutcome, Tier, TIERS_FILE};
use mtg_engine::structure;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;

/// The cards the tier file lists: the ones `card-coverage` counts (playable paper cards
/// legal in some format, sticker sheets aside).
pub fn listed(c: &mtg_data::scryfall::ScryfallCard) -> bool {
    crate::roundtrip::counted(c) && !c.is_sticker_sheet()
}

/// Parses an every-card report's outcome lines
/// (`outcome<TAB>index<TAB>card<TAB>cast | exempt: why | not cast: why<TAB>kinds`).
pub fn parse_report(text: &str) -> HashMap<String, FuzzOutcome> {
    let mut out = HashMap::new();
    for line in text.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.first() != Some(&"outcome") || cols.len() < 4 {
            continue;
        }
        let name = cols[2];
        let cast = cols[3];
        let failures: Vec<String> = cols
            .get(4)
            .unwrap_or(&"")
            .split(',')
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        let (cast, exempt, not_cast) = if cast == "cast" {
            (true, None, None)
        } else if let Some(why) = cast.strip_prefix("exempt: ") {
            (false, Some(why.to_string()), None)
        } else {
            let why = cast.strip_prefix("not cast: ").unwrap_or(cast);
            (false, None, Some(why.to_string()))
        };
        out.insert(
            name.to_lowercase(),
            FuzzOutcome::Swept {
                cast,
                exempt,
                not_cast,
                failures,
            },
        );
    }
    out
}

/// The sweep results an earlier tier file recorded, by lowercased card name: its
/// `fuzz-swept`, `fuzz-cast` and `fuzz-clean` checks and its `fuzz-cast exempt: why` note
/// (`--fuzz-from`). A card the file lists as unsupported has no recorded sweep result (its
/// fuzz checks aren't written), so it counts as missing from the sweep.
pub fn fuzz_from_tiers(text: &str) -> HashMap<String, FuzzOutcome> {
    let mut out = HashMap::new();
    for line in text.lines() {
        if line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 3 {
            continue;
        }
        match Tier::parse(cols[1]) {
            None | Some(Tier::Unsupported) => continue,
            Some(_) => {}
        }
        let failed: Vec<(&str, &str)> = cols[2]
            .split("; ")
            .filter(|s| !s.trim().is_empty())
            .map(|f| match f.split_once(" (") {
                Some((c, d)) => (c, d.strip_suffix(')').unwrap_or(d)),
                None => (f, ""),
            })
            .collect();
        if failed.iter().any(|(c, _)| *c == check::FUZZ_SWEPT) {
            continue;
        }
        let exempt = cols
            .get(3)
            .and_then(|n| n.strip_prefix(&format!("{} exempt: ", check::FUZZ_CAST)))
            .map(str::to_string);
        let not_cast = failed
            .iter()
            .find(|(c, _)| *c == check::FUZZ_CAST)
            .map(|(_, d)| d.to_string());
        let failures = failed
            .iter()
            .find(|(c, _)| *c == check::FUZZ_CLEAN)
            .map(|(_, d)| d.split(", ").map(str::to_string).collect())
            .unwrap_or_default();
        out.insert(
            cols[0].to_lowercase(),
            FuzzOutcome::Swept {
                cast: not_cast.is_none() && exempt.is_none(),
                exempt,
                not_cast,
                failures,
            },
        );
    }
    out
}

/// The cards a failed game's message names as objects ("Sight Beyond Sight #53 is listed in
/// ..."; the report writes the ids as `#N`): each object name is looked up in `names`
/// (lowercased card and face names to the card's key), longest match first.
pub fn named_in(message: &str, names: &HashMap<String, String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let bytes = message.as_bytes();
    let mut i = 0;
    while let Some(k) = message[i..].find(" #") {
        let at = i + k;
        i = at + 2;
        if !bytes
            .get(at + 2)
            .is_some_and(|b| *b == b'N' || b.is_ascii_digit())
        {
            continue;
        }
        let before = &message[..at];
        // Every start of a word before the id, longest name first.
        let starts = std::iter::once(0).chain(
            before
                .char_indices()
                .filter(|(_, c)| *c == ' ' || *c == '(' || *c == '[')
                .map(|(j, _)| j + 1),
        );
        if let Some(card) = starts
            .filter_map(|j| names.get(&before[j..].to_lowercase()))
            .next()
        {
            if !out.contains(card) {
                out.push(card.clone());
            }
        }
    }
    out
}

/// Adds the report's failed games to the cards their messages name as objects (besides
/// the card each game was built around, which its outcome line already charges): a card
/// in a rules-check violation, panic or hang message was involved in it, so it isn't
/// fuzz-clean either. (The report doesn't list the other cards of a failed game's decks,
/// so those aren't charged.)
/// Merges a partial every-card report (`mtg-sim --every-card --names FILE`) over sweep
/// results carried over from a tier file: the report's cards take its results, and its
/// failed games also charge the carried-over cards they name. Cards in neither stay
/// unswept. Returns the number of cards the report has results for.
pub fn merge_partial(
    fuzz: &mut HashMap<String, FuzzOutcome>,
    text: &str,
    names: &HashMap<String, String>,
) -> usize {
    let r = parse_report(text);
    let merged = r.len();
    fuzz.extend(r);
    charge_named(text, names, fuzz);
    merged
}

pub fn charge_named(
    text: &str,
    names: &HashMap<String, String>,
    fuzz: &mut HashMap<String, FuzzOutcome>,
) {
    for line in text.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.first() != Some(&"failure") || cols.len() < 3 {
            continue;
        }
        let around = cols[1]
            .split(" (--from ")
            .next()
            .unwrap_or("")
            .to_lowercase();
        let kind = cols[2].split(':').next().unwrap_or("").trim();
        for card in named_in(cols[2], names) {
            if card == around {
                continue;
            }
            let what = format!(
                "{kind} in a game of {}",
                cols[1].split(" (--from ").next().unwrap_or("")
            );
            if let Some(FuzzOutcome::Swept { failures, .. }) = fuzz.get_mut(&card) {
                if !failures.contains(&what) {
                    failures.push(what);
                }
            }
        }
    }
}

/// The notes column: why a check doesn't apply.
fn notes(e: &Evidence) -> String {
    match &e.fuzz {
        FuzzOutcome::Swept {
            cast: false,
            exempt: Some(why),
            ..
        } => format!("{} exempt: {why}", check::FUZZ_CAST),
        _ => String::new(),
    }
}

/// One card's row: its tier, the evidence and the notes.
pub struct Row {
    pub name: String,
    pub tier: CardTier,
    pub notes: String,
}

/// The prefix of the tier file's lines saying which sweeps its results come from, and when.
pub const SWEPT: &str = "# Swept: ";

/// The tier file's text. `swept` says which sweeps the results come from (`# Swept:`
/// lines, carried over by `--fuzz-from`, so the file always says when each part was swept).
pub fn render(rows: &[Row], inputs: &str, swept: &[String]) -> String {
    let mut s = String::new();
    s.push_str("# Card tiers (crates/mtg-engine/src/card_tiers.rs): unsupported < compiled < round-trip < verified.\n");
    s.push_str("# Generated by `mtg-tools verified --write` (recipe in docs/CARD_COVERAGE.md); do not edit by hand.\n");
    s.push_str(&format!("# Inputs: {inputs}\n"));
    for w in swept {
        s.push_str(&format!("{SWEPT}{w}\n"));
    }
    s.push_str("name\ttier\tfailed\tnotes\n");
    for r in rows {
        s.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            r.name,
            r.tier.tier,
            r.tier.failed_text(),
            r.notes
        ));
    }
    s
}

/// The `# Swept:` lines of a tier file written with `--fuzz-from`: those of the earlier
/// file `old` (whose results for `carried` cards are carried over), then `new` (the line of
/// the report merged now, if any). Only a line identical to `new` (the same report merged
/// again) is dropped: an earlier partial sweep written to the same path (CLAUDE.md's recipe
/// reuses `target/every-card-partial.tsv`) keeps its line, since the cards it swept and the
/// new one didn't still carry its results.
fn merged_swept_lines(old: &str, carried: usize, new: Option<String>) -> Vec<String> {
    let mut swept: Vec<String> = old
        .lines()
        .filter_map(|l| l.strip_prefix(SWEPT))
        .filter(|l| new.as_deref() != Some(*l))
        .map(str::to_string)
        .collect();
    if swept.is_empty() {
        swept.push(format!(
            "{carried} cards carried over from an earlier tier file that doesn't record when they were swept"
        ));
    }
    swept.extend(new);
    swept
}

pub fn run(args: &[String], repo_root: PathBuf) {
    let root = repo_root.canonicalize().unwrap_or(repo_root);
    let mut logs = root.join("target/structlog");
    let mut report = root.join("target/every-card.tsv");
    let mut passing = root.join(crate::roundtrip::PASSING_LIST);
    let mut out: Option<PathBuf> = None;
    let mut card: Option<String> = None;
    let mut fuzz_from: Option<PathBuf> = None;
    let mut gain: Option<usize> = None;
    let mut gain_tsv: Option<PathBuf> = None;
    let mut report_given = false;
    let mut i = 0;
    while i < args.len() {
        let value = |i: usize| -> String {
            args.get(i + 1).cloned().unwrap_or_else(|| {
                eprintln!("{} needs a value", args[i]);
                std::process::exit(2)
            })
        };
        match args[i].as_str() {
            "--logs" => {
                logs = PathBuf::from(value(i));
                i += 1;
            }
            "--report" => {
                report = PathBuf::from(value(i));
                report_given = true;
                i += 1;
            }
            "--passing" => {
                passing = PathBuf::from(value(i));
                i += 1;
            }
            "--write" => out = Some(root.join(TIERS_FILE)),
            "--out" => {
                out = Some(PathBuf::from(value(i)));
                i += 1;
            }
            "--card" => {
                card = Some(value(i).to_lowercase());
                i += 1;
            }
            "--fuzz-from" => {
                fuzz_from = Some(PathBuf::from(value(i)));
                i += 1;
            }
            "--gain" => {
                gain = Some(value(i).parse().unwrap_or_else(|_| {
                    eprintln!("--gain needs a number");
                    std::process::exit(2)
                }));
                i += 1;
            }
            "--gain-tsv" => {
                gain_tsv = Some(PathBuf::from(value(i)));
                i += 1;
            }
            other => {
                eprintln!("unknown option {other}");
                std::process::exit(2);
            }
        }
        i += 1;
    }
    let exercised = structure::read_logs(&logs);
    if exercised.is_empty() {
        eprintln!(
            "error: no structure logs in {} (run `MTG_STRUCTURE_LOG={} cargo test --workspace` first)",
            logs.display(),
            logs.display()
        );
        std::process::exit(1);
    }
    let mut names: HashMap<String, String> = HashMap::new();
    for c in mtg_data::cards().iter().filter(|c| listed(c)) {
        let key = c.name.to_lowercase();
        for f in c.card_faces.iter().flatten() {
            names.entry(f.name.to_lowercase()).or_insert(key.clone());
        }
        names.insert(key.clone(), key);
    }
    let fuzz_source = fuzz_from.as_ref().unwrap_or(&report);
    let mut fuzz = match std::fs::read_to_string(fuzz_source) {
        Ok(t) if fuzz_from.is_some() => fuzz_from_tiers(&t),
        Ok(t) => {
            let mut f = parse_report(&t);
            charge_named(&t, &names, &mut f);
            f
        }
        Err(e) => {
            eprintln!(
                "error: can't read the every-card report {}: {e} (run `mtg-sim --every-card --report FILE`)",
                fuzz_source.display()
            );
            std::process::exit(1);
        }
    };
    if fuzz.is_empty() {
        eprintln!(
            "error: {} has no outcome lines (made by an older mtg-sim?)",
            fuzz_source.display()
        );
        std::process::exit(1);
    }
    // `--fuzz-from` and `--report`: the report's cards (a partial sweep) replace theirs.
    let mut merged = 0;
    if fuzz_from.is_some() && report_given {
        let t = std::fs::read_to_string(&report).unwrap_or_else(|e| {
            eprintln!("error: can't read {}: {e}", report.display());
            std::process::exit(1)
        });
        merged = merge_partial(&mut fuzz, &t, &names);
    }
    let passing: HashSet<String> = std::fs::read_to_string(&passing)
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| l.trim().to_lowercase())
        .collect();
    let mut manual: HashMap<String, Vec<String>> = HashMap::new();
    for (c, p) in mtg_engine::cards::manual_problems(&root.join("crates/mtg-engine/tests/cards")) {
        manual.entry(c.to_lowercase()).or_default().push(p);
    }

    let mut rows: Vec<Row> = Vec::new();
    // `--gain`: unexercised structure -> (its kind, the cards it alone keeps from verified).
    let mut gains: HashMap<u64, (&'static str, Vec<String>)> = HashMap::new();
    // `--gain-tsv`: (structure, card) -> the ability's text.
    let mut gain_texts: HashMap<(u64, String), String> = HashMap::new();
    let mut seen = BTreeSet::new();
    for c in mtg_data::cards().iter() {
        if !listed(c) || !seen.insert(c.name.clone()) {
            continue;
        }
        // `--card` takes the card's name or one of its faces' names.
        if card.as_ref().is_some_and(|n| {
            *n != c.name.to_lowercase()
                && !c
                    .card_faces
                    .iter()
                    .flatten()
                    .any(|f| f.name.to_lowercase() == *n)
        }) {
            continue;
        }
        let def = CardDef::from_scryfall(c);
        let e = evidence(&def, &passing, &manual, &exercised, &fuzz);
        let tier = classify(&e);
        if gain.is_some()
            && e.unexercised == 1
            && tier.failed.len() == 1
            && tier.failed[0].check == check::STRUCTURE
        {
            if let Some((h, kind, text)) = unexercised_structure(&def, &exercised) {
                gain_texts.insert((h, def.name.to_string()), text);
                gains
                    .entry(h)
                    .or_insert((kind, vec![]))
                    .1
                    .push(def.name.to_string());
            }
        }
        if card.is_some() {
            println!("{}: {}", def.name, tier.tier);
            for f in &tier.failed {
                println!("  fails {f}");
            }
            let n = notes(&e);
            if !n.is_empty() {
                println!("  {n}");
            }
        }
        rows.push(Row {
            name: def.name.to_string(),
            notes: notes(&e),
            tier,
        });
    }
    if card.is_some() {
        if rows.is_empty() {
            eprintln!("no such card among the listed cards");
            std::process::exit(1);
        }
        return;
    }
    rows.sort_by(|a, b| a.name.cmp(&b.name));
    summary(&rows);
    if let Some(n) = gain {
        let mut ranked: Vec<(u64, (&str, Vec<String>))> = gains.into_iter().collect();
        ranked.sort_by(|a, b| b.1 .1.len().cmp(&a.1 .1.len()).then(a.0.cmp(&b.0)));
        let total: usize = ranked.iter().take(n).map(|r| r.1 .1.len()).sum();
        println!("top {n} structures by verified gain (total gain {total}):");
        for (h, (kind, cards)) in ranked.iter().take(n) {
            let shown: Vec<&str> = cards.iter().take(4).map(String::as_str).collect();
            println!(
                "  {:>4}  {h:016x}  {kind:<11} {}",
                cards.len(),
                shown.join(" | ")
            );
        }
        if let Some(path) = &gain_tsv {
            let mut tsv = String::from("gain\tstructure\tkind\tcard\ttext\n");
            for (h, (kind, cards)) in &ranked {
                for c in cards {
                    let text = gain_texts.get(&(*h, c.clone())).map_or("", String::as_str);
                    tsv.push_str(&format!(
                        "{}\t{h:016x}\t{kind}\t{c}\t{}\n",
                        cards.len(),
                        text.replace(['\n', '\t'], " / ")
                    ));
                }
            }
            std::fs::write(path, tsv).expect("write --gain-tsv");
        }
    }
    if let Some(path) = out {
        let sweep = match &fuzz_from {
            Some(_) if merged > 0 => format!(
                "sweep results of {} cards carried over from the previous tier file (--fuzz-from) and of {merged} cards from the every-card report {}",
                fuzz.len() - merged,
                report.strip_prefix(&root).unwrap_or(&report).display()
            ),
            Some(_) => format!(
                "sweep results of {} cards carried over from the previous tier file (--fuzz-from)",
                fuzz.len()
            ),
            None => format!("every-card report of {} cards", fuzz.len()),
        };
        let inputs = format!(
            "{} structure log files, {sweep}, {} round-trip-passing cards",
            std::fs::read_dir(&logs).map_or(0, |d| d.count()),
            passing.len()
        );
        let report_line = |n: usize, how: &str| {
            format!(
                "{n} cards, every-card report {} written {}{how}",
                report.strip_prefix(&root).unwrap_or(&report).display(),
                modified_date(&report)
            )
        };
        let swept = match &fuzz_from {
            Some(old) => merged_swept_lines(
                &std::fs::read_to_string(old).unwrap_or_default(),
                fuzz.len() - merged,
                (merged > 0).then(|| {
                    report_line(
                        merged,
                        " (a partial sweep, merged over the carried-over results)",
                    )
                }),
            ),
            None => vec![report_line(fuzz.len(), "")],
        };
        std::fs::write(&path, render(&rows, &inputs, &swept)).expect("write the tier file");
        println!("wrote {}", path.display());
    }
}

/// A file's modification date as YYYY-MM-DD (UTC), or "on an unknown date".
fn modified_date(path: &std::path::Path) -> String {
    let Some(secs) = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
    else {
        return "on an unknown date".into();
    };
    // Days since 1970-01-01 to a civil date (Howard Hinnant's algorithm).
    let z = secs.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

fn evidence(
    def: &CardDef,
    passing: &HashSet<String>,
    manual: &HashMap<String, Vec<String>>,
    exercised: &HashMap<u64, Vec<(String, String)>>,
    fuzz: &HashMap<String, FuzzOutcome>,
) -> Evidence {
    let unsupported: Vec<String> = def
        .unsupported_text()
        .into_iter()
        .map(str::to_string)
        .collect();
    let key = def.name.to_lowercase();
    if !unsupported.is_empty() {
        return Evidence {
            unsupported,
            round_trip: false,
            manual_problems: vec![],
            structures: 0,
            unexercised: 0,
            fuzz: FuzzOutcome::Missing,
        };
    }
    // A card with hand-written abilities isn't in the passing list (`roundtrip` doesn't
    // check those): it passes when all but its hand-written blocks render back.
    let round_trip = (passing.contains(&key) || !def.manual_text().is_empty())
        && mtg_engine::card_tiers::round_trip_passes(def);
    let mut names: Vec<&str> = vec![def.name.as_str()];
    names.extend(def.faces.iter().map(|f| f.chars.name.as_str()));
    let mut hashes: BTreeSet<u64> = BTreeSet::new();
    for f in &def.faces {
        for a in &f.chars.abilities {
            hashes.insert(structure::hash(&structure::fingerprint(a, &names)));
        }
    }
    let unexercised = hashes.iter().filter(|h| !exercised.contains_key(h)).count();
    Evidence {
        unsupported,
        round_trip,
        manual_problems: if def.manual_text().is_empty() {
            vec![]
        } else {
            manual.get(&key).cloned().unwrap_or_default()
        },
        structures: hashes.len(),
        unexercised,
        fuzz: fuzz.get(&key).cloned().unwrap_or(FuzzOutcome::Missing),
    }
}

/// The card's unexercised ability structure, its kind and the ability's text (for
/// `--gain`), when it has exactly one (a card with several gains from none of them alone).
fn unexercised_structure(
    def: &CardDef,
    exercised: &HashMap<u64, Vec<(String, String)>>,
) -> Option<(u64, &'static str, String)> {
    let mut names: Vec<&str> = vec![def.name.as_str()];
    names.extend(def.faces.iter().map(|f| f.chars.name.as_str()));
    let mut unexercised = def
        .faces
        .iter()
        .flat_map(|f| f.chars.abilities.iter())
        .map(|a| {
            (
                structure::hash(&structure::fingerprint(a, &names)),
                structure::kind_label(a),
                a.text.clone(),
            )
        })
        .filter(|(h, _, _)| !exercised.contains_key(h));
    let first = unexercised.next()?;
    unexercised.all(|(h, _, _)| h == first.0).then_some(first)
}

/// Prints the count in each tier and how many cards fail each check.
pub fn summary(rows: &[Row]) {
    let total = rows.len();
    let pct = |a: usize| 100.0 * a as f64 / total.max(1) as f64;
    println!("{total} cards");
    for t in Tier::ALL.iter().rev() {
        let n = rows.iter().filter(|r| r.tier.tier == *t).count();
        println!("  {:<12} {n:>6} ({:.1}%)", t.name(), pct(n));
    }
    let mut fails: BTreeMap<&str, usize> = BTreeMap::new();
    for r in rows {
        for f in &r.tier.failed {
            *fails.entry(check_name(&f.check)).or_default() += 1;
        }
    }
    println!("failed checks:");
    for c in check::ALL {
        println!("  {c:<13} {:>6}", fails.get(c).copied().unwrap_or(0));
    }
}

fn check_name(c: &str) -> &str {
    check::ALL.into_iter().find(|k| *k == c).unwrap_or("other")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_sweep_to_the_same_report_path_keeps_the_earlier_sweeps_line() {
        let part = |n: usize, date: &str| {
            format!("{n} cards, every-card report target/every-card-partial.tsv written {date} (a partial sweep, merged over the carried-over results)")
        };
        let old = format!(
            "# Inputs: x\n{SWEPT}32675 cards, every-card report target/every-card.tsv written 2026-12-10\n{SWEPT}{}\nname\ttier\tfailed\tnotes\n",
            part(2424, "2026-12-11")
        );
        // Another partial sweep written to the same path: both sweeps' lines stay.
        let lines = merged_swept_lines(&old, 32073, Some(part(3, "2026-12-11")));
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[1], part(2424, "2026-12-11"));
        assert_eq!(lines[2], part(3, "2026-12-11"));
        // The same report merged again: its line isn't repeated.
        let again = old.replace(&part(2424, "2026-12-11"), &part(3, "2026-12-11"));
        let lines = merged_swept_lines(&again, 32073, Some(part(3, "2026-12-11")));
        assert_eq!(lines.len(), 2);
        // No line to carry over: say so.
        let lines = merged_swept_lines("name\ttier\tfailed\tnotes\n", 10, None);
        assert_eq!(
            lines,
            vec!["10 cards carried over from an earlier tier file that doesn't record when they were swept".to_string()]
        );
    }

    #[test]
    fn the_report_outcome_lines_parse() {
        let text = "index\tcard\tnot used\tability\n\
            3\tA Card\tnever cast: never legal to cast\t\n\
            failure\tB Card (--from 4 --game 1)\tpanic: x\n\
            # outcome<TAB>...\n\
            outcome\t3\tA Card\tnot cast: never cast: never legal to cast\t\n\
            outcome\t4\tB Card\tcast\tpanic,slow\n\
            outcome\t5\tC Card\texempt: no mana cost\t\n";
        let r = parse_report(text);
        assert_eq!(r.len(), 3);
        assert_eq!(
            r["a card"],
            FuzzOutcome::Swept {
                cast: false,
                exempt: None,
                not_cast: Some("never cast: never legal to cast".into()),
                failures: vec![],
            }
        );
        let FuzzOutcome::Swept { cast, failures, .. } = &r["b card"] else {
            panic!()
        };
        assert!(cast);
        assert_eq!(failures, &vec!["panic".to_string(), "slow".to_string()]);
        let FuzzOutcome::Swept { exempt, .. } = &r["c card"] else {
            panic!()
        };
        assert_eq!(exempt.as_deref(), Some("no mana cost"));
    }

    #[test]
    fn a_partial_report_merges_over_carried_over_results() {
        let clean = |cast| FuzzOutcome::Swept {
            cast,
            exempt: None,
            not_cast: None,
            failures: vec![],
        };
        let mut fuzz: HashMap<String, FuzzOutcome> = [
            ("old card".to_string(), clean(true)),
            ("bystander".to_string(), clean(true)),
        ]
        .into_iter()
        .collect();
        let names: HashMap<String, String> = ["old card", "new card", "bystander", "unswept"]
            .into_iter()
            .map(|n| (n.to_string(), n.to_string()))
            .collect();
        let text = "failure\tNew Card (--from 7 --game 0)\trules: Bystander #3 is wrong\n\
            outcome\t7\tNew Card\tcast\trules\n\
            outcome\t2\tOld Card\tnot cast: never legal to cast\t\n";
        assert_eq!(merge_partial(&mut fuzz, text, &names), 2);
        // The report's results replace the carried-over ones.
        assert!(matches!(
            &fuzz["old card"],
            FuzzOutcome::Swept { cast: false, .. }
        ));
        let FuzzOutcome::Swept { failures, .. } = &fuzz["new card"] else {
            panic!()
        };
        assert_eq!(failures, &vec!["rules".to_string()]);
        // A failed game in the new report charges a carried-over card it names.
        let FuzzOutcome::Swept { failures, .. } = &fuzz["bystander"] else {
            panic!()
        };
        assert_eq!(failures, &vec!["rules in a game of New Card".to_string()]);
        // A card in neither has no result: it counts as not swept, never as clean.
        assert!(!fuzz.contains_key("unswept"));
    }

    #[test]
    fn a_card_a_failed_game_names_as_an_object_is_not_fuzz_clean() {
        let names: HashMap<String, String> = [
            ("sight beyond sight", "sight beyond sight"),
            ("sight", "sight"),
            ("maelstrom nexus", "maelstrom nexus"),
            (
                "delver of secrets",
                "delver of secrets // insectile aberration",
            ),
            (
                "insectile aberration",
                "delver of secrets // insectile aberration",
            ),
            ("grizzly bears", "grizzly bears"),
        ]
        .into_iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
        assert_eq!(
            named_in(
                "as Cleanup ended: Insectile Aberration #12 and Sight Beyond Sight #N",
                &names
            ),
            vec![
                "delver of secrets // insectile aberration".to_string(),
                "sight beyond sight".to_string()
            ]
        );
        assert!(named_in("slow: stopped on turn N", &names).is_empty());
        let text = "failure\tMaelstrom Nexus (--from 15350 --game 0)\trules: Sight Beyond Sight #N is listed in Library(PlayerId(N)) but has become a new object\n\
            outcome\t15350\tMaelstrom Nexus\tcast\trules\n\
            outcome\t20000\tSight Beyond Sight\tcast\t\n\
            outcome\t9000\tGrizzly Bears\tcast\t\n";
        let mut fuzz = parse_report(text);
        charge_named(text, &names, &mut fuzz);
        let failures = |k: &str| match &fuzz[k] {
            FuzzOutcome::Swept { failures, .. } => failures.clone(),
            FuzzOutcome::Missing => panic!(),
        };
        assert_eq!(failures("maelstrom nexus"), vec!["rules".to_string()]);
        assert_eq!(
            failures("sight beyond sight"),
            vec!["rules in a game of Maelstrom Nexus".to_string()]
        );
        assert!(failures("grizzly bears").is_empty());
        let t = classify(&Evidence {
            unsupported: vec![],
            round_trip: true,
            manual_problems: vec![],
            structures: 1,
            unexercised: 0,
            fuzz: fuzz["sight beyond sight"].clone(),
        });
        assert_eq!(t.tier, Tier::RoundTrip);
        assert_eq!(
            t.failed_text(),
            "fuzz-clean (rules in a game of Maelstrom Nexus)"
        );
    }

    #[test]
    fn the_tier_file_reads_back() {
        let e = Evidence {
            unsupported: vec![],
            round_trip: true,
            manual_problems: vec![],
            structures: 3,
            unexercised: 1,
            fuzz: FuzzOutcome::Swept {
                cast: false,
                exempt: Some("no mana cost".into()),
                not_cast: None,
                failures: vec![],
            },
        };
        let rows = vec![Row {
            name: "A Card".into(),
            tier: classify(&e),
            notes: notes(&e),
        }];
        let text = render(&rows, "test", &[]);
        assert!(text.contains(
            "A Card\tround-trip\tstructure (1 of 3 unexercised)\tfuzz-cast exempt: no mana cost\n"
        ));
        let table = mtg_engine::card_tiers::TierTable::parse(&text);
        assert_eq!(table.recorded("A Card"), Some(&rows[0].tier));
    }

    #[test]
    fn the_sweep_results_carry_over_from_a_tier_file() {
        let outcomes = [
            FuzzOutcome::Missing,
            FuzzOutcome::Swept {
                cast: true,
                exempt: None,
                not_cast: None,
                failures: vec![],
            },
            FuzzOutcome::Swept {
                cast: false,
                exempt: Some("no mana cost".into()),
                not_cast: None,
                failures: vec![],
            },
            FuzzOutcome::Swept {
                cast: false,
                exempt: None,
                not_cast: Some("never drawn".into()),
                failures: vec!["rules in a game of Akroma, Vision of Ixidor".into()],
            },
        ];
        let rows: Vec<Row> = outcomes
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let e = Evidence {
                    unsupported: vec![],
                    round_trip: true,
                    manual_problems: vec![],
                    structures: 2,
                    unexercised: 1,
                    fuzz: f.clone(),
                };
                Row {
                    name: format!("Card {i}"),
                    tier: classify(&e),
                    notes: notes(&e),
                }
            })
            .collect();
        let text = render(&rows, "test", &[]);
        let back = fuzz_from_tiers(&text);
        for (i, f) in outcomes.iter().enumerate() {
            let got = back
                .get(&format!("card {i}"))
                .cloned()
                .unwrap_or(FuzzOutcome::Missing);
            // The rendered checks are what matter: the recomputed row renders the same.
            let e = Evidence {
                unsupported: vec![],
                round_trip: true,
                manual_problems: vec![],
                structures: 2,
                unexercised: 1,
                fuzz: got,
            };
            assert_eq!(classify(&e), rows[i].tier, "{f:?}");
            assert_eq!(notes(&e), rows[i].notes, "{f:?}");
        }
    }
}

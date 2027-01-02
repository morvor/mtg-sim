//! `roundtrip --probe`: which round-trip mismatches are likely misreadings of the card
//! rather than other wordings, the likeliest first (docs/ROUNDTRIP.md, "The probe";
//! docs/agents/items/roundtrip-probe-1.md).
//!
//! * `roundtrip --probe [--limit N] [--write PATH]`: ranks the cards with hits, prints the
//!   first N (default 20), and writes them all to PATH as a TSV, a line per hit.
//! * `roundtrip --probe --card NAME`: one card, with its differences.
//! * `roundtrip --probe --known`: the probe's recall on the bugs the round trip has found
//!   (`known_bugs.tsv`), and where each would rank among today's hits.
//! * `roundtrip --probe --sample N [--seed S]`: its hits on N random cards that pass the
//!   round trip, which are false positives as far as anyone knows.
//!
//! What it looks at:
//!
//! * the text level ([`text`]): the rendering aligned with the Oracle text ([`align`]), and
//!   each difference classified by what it touches;
//! * the compiled ability, for what the round trip can't see and so also on passing cards:
//!   pronouns, "that [noun]" and "another" bound to the wrong object ([`referent`]) and the
//!   zone an ability functions from ([`crate::referent_sweep::text_zone`]).

mod align;
pub mod known;
mod referent;
mod text;

use align::{align, Op};
use mtg_engine::card::CardDef;
use mtg_engine::oracle::render::compare::{check_card, normalize_unit, tokens_match, CardCheck};
use rand::seq::SliceRandom;
use rand::SeedableRng;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// What a hit is about, the kinds that found most bugs first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// The object itself for another object, or the reverse.
    Referent,
    /// A pronoun the round trip accepts, bound to something other than the nearest object.
    Pronoun,
    /// "Other", "another".
    Other,
    /// A phrase, or a word with rules weight ("unless", "reveal", "may").
    Clause,
    /// "You", "your", "opponent", "player".
    Player,
    /// A number, X, "each" for "a".
    Quantity,
    /// Any other word that isn't grammar: a type, a keyword, a color.
    Quality,
    /// The zone the ability functions from.
    Zone,
    /// The same words in another place.
    Scope,
    /// An ability with next to nothing of it in the rendering.
    Missing,
    /// A node of the compiled ability the renderer can't word.
    Gap,
}

/// One difference the probe finds worth reading.
#[derive(Clone, Debug)]
pub struct Hit {
    /// Which ability of the card (from 1, in the order of its text; 0: not known).
    ability: usize,
    kind: Kind,
    /// How much this kind of difference says by itself (0 to 10).
    weight: f64,
    /// The word or rule that made it a hit.
    word: String,
    /// The text's words, what only it has in brackets.
    text: String,
    /// What the compiled ability has there.
    ast: String,
    /// The difference without its context: one that many cards have is a habit of the
    /// renderer's.
    idiom: String,
}

impl Hit {
    fn new(kind: Kind, weight: f64, text: String, ast: String) -> Hit {
        Hit {
            ability: 0,
            kind,
            weight,
            word: String::new(),
            text,
            ast,
            idiom: String::new(),
        }
    }
}

/// An aligned ability in words, `[-...]` only in the text and `[+...]` only in the rendering.
fn show(ops: &[Op]) -> String {
    let mut runs: Vec<(char, Vec<&str>)> = Vec::new();
    for o in ops {
        let (m, t) = match o {
            Op::Same(t, _) => (' ', t),
            Op::Oracle(t) => ('-', t),
            Op::Rendered(t) => ('+', t),
        };
        match runs.last_mut() {
            Some((k, v)) if *k == m => v.push(t),
            _ => runs.push((m, vec![t])),
        }
    }
    runs.iter()
        .map(|(m, v)| match m {
            ' ' => v.join(" "),
            _ => format!("[{m}{}]", v.join(" ")),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Each Oracle ability of the card aligned with what of the rendering says it, and whether
/// the round trip matched the two; then the rendered abilities that match none.
fn aligned(r: &CardCheck) -> Vec<(bool, Vec<Op>)> {
    let mut out = Vec::new();
    let mut extra = Vec::new();
    for (oracle, rendered) in &r.faces {
        let o: Vec<Vec<String>> = oracle.iter().map(|u| normalize_unit(u)).collect();
        let mut left: Vec<Vec<String>> = rendered.iter().map(|u| normalize_unit(u)).collect();
        let matched: Vec<Option<Vec<String>>> = o
            .iter()
            .map(|x| {
                let p = left.iter().position(|y| tokens_match(x, y))?;
                Some(left.remove(p))
            })
            .collect();
        let mut parts = vec![Vec::new(); o.len()];
        for y in left {
            let same = |i: usize| {
                align(&o[i], &y)
                    .iter()
                    .filter(|p| matches!(p, Op::Same(..)))
                    .count()
            };
            let best = (0..o.len())
                .filter(|i| matched[*i].is_none())
                .max_by_key(|&i| (1000 * same(i) / o[i].len().max(1), std::cmp::Reverse(i)));
            match best {
                Some(i) => parts[i].extend(y),
                None => extra.push((false, align(&[], &y))),
            }
        }
        for ((x, m), p) in o.iter().zip(matched).zip(parts) {
            out.push(match m {
                Some(m) => (true, align(x, &m)),
                None => (false, align(x, &p)),
            });
        }
    }
    out.extend(extra);
    out
}

/// A card with what the probe finds in it.
struct Probed {
    name: String,
    pass: bool,
    hits: Vec<Hit>,
    noise: f64,
    diffs: Vec<String>,
}

fn probe(def: &CardDef) -> Probed {
    let check = check_card(def);
    let mut p = Probed {
        name: check.name.clone(),
        pass: check.pass,
        hits: Vec::new(),
        noise: 0.0,
        diffs: Vec::new(),
    };
    // Which abilities refer to another object, by their words.
    let refers: Vec<(Vec<String>, bool)> = def
        .faces
        .iter()
        .flat_map(|f| &f.chars.abilities)
        .map(|a| {
            let kind = crate::forge_compare::tree::to_node(&a.kind);
            (normalize_unit(&a.text), referent::refers_elsewhere(&kind))
        })
        .collect();
    let flavor = flavor_words(def);
    for (i, (matched, ops)) in aligned(&check).iter().enumerate() {
        let ops = &without(ops, &flavor);
        let said: Vec<&String> = ops
            .iter()
            .filter_map(|o| match o {
                Op::Same(t, _) | Op::Oracle(t) => Some(t),
                Op::Rendered(_) => None,
            })
            .collect();
        let elsewhere = refers
            .iter()
            .find(|(w, _)| w.iter().eq(said.iter().copied()))
            .map_or_else(|| refers.iter().any(|(_, r)| *r), |(_, r)| *r);
        let mut hits = referent::pronouns(ops, elsewhere);
        if !matched && !check.pass {
            let (h, noise) = text::classify(ops);
            hits.extend(h);
            p.noise += noise;
            p.diffs.push(show(ops));
        }
        p.hits.extend(hits.into_iter().map(|h| Hit {
            ability: i + 1,
            ..h
        }));
    }
    for g in &check.gaps {
        let mut h = Hit::new(Kind::Gap, 4.0, String::new(), g.chars().take(120).collect());
        h.word = "not worded".into();
        p.hits.push(h);
    }
    p.hits.extend(referent::that_noun(def));
    p.hits.extend(referent::another(def));
    p.hits.extend(referent::plural(def));
    p.hits.extend(zones(def));
    p
}

/// The ability words and flavor words of a card's text, which carry no rules meaning
/// (CR 207.2c-d): what stands before a dash at the start of a line or a mode.
fn flavor_words(def: &CardDef) -> Vec<Vec<String>> {
    def.faces
        .iter()
        .flat_map(|f| f.chars.rules_text.lines())
        .flat_map(|l| l.split('•'))
        .filter_map(|l| l.split_once(" — "))
        .map(|(w, _)| normalize_unit(w))
        .filter(|w| !w.is_empty() && w.len() <= 8)
        .collect()
}

/// The alignment without flavor words only the text has.
fn without(ops: &[Op], flavor: &[Vec<String>]) -> Vec<Op> {
    let mut out = ops.to_vec();
    for f in flavor {
        let at = out.windows(f.len()).position(|w| {
            w.iter()
                .zip(f)
                .all(|(o, t)| matches!(o, Op::Oracle(x) if x == t))
        });
        if let Some(at) = at {
            out.drain(at..at + f.len());
        }
    }
    out
}

/// Abilities that function from a zone other than the one their text names (CR 113.6).
fn zones(def: &CardDef) -> Vec<Hit> {
    crate::referent_sweep::rows_of(def)
        .into_iter()
        .filter(|r| r.class == "zone" && r.flag.starts_with("text-"))
        // "The number of charge counters on ~ from your hand"; "if ~ is in the command zone
        // or on the battlefield"; "discard ~ ... return ~ from your graveyard".
        .filter(|r| {
            !r.text.contains(" on ~ from ")
                && !(r.flag.ends_with("ast-Anywhere")
                    && ["or on the battlefield", "to discard ~", "you discard ~"]
                        .iter()
                        .any(|t| r.text.contains(t)))
        })
        // A trigger looks back from the battlefield (haunt's, a dying Aura's).
        .filter(|r| {
            let t = &r.text;
            let own = ["it haunts dies", "When enchanted ", "Whenever enchanted "];
            !(r.flag.ends_with("ast-Battlefield")
                && (own.iter().any(|w| t.contains(w)) || t.starts_with("When ~ dies")))
                // Only the object's own zone, not another card's or one it gives.
                && (!r.flag.starts_with("text-Graveyard")
                    || own_zone(t, "graveyard") && !t.contains("\""))
        })
        .map(|r| {
            let mut h = Hit::new(Kind::Zone, 8.0, r.text.replace('\n', " "), r.zone.clone());
            h.word = r.flag;
            h
        })
        .collect()
}

/// Whether a text puts the object itself in a zone ("return ~ from your graveyard").
fn own_zone(text: &str, zone: &str) -> bool {
    ["from your", "is in your", "from its owner's"]
        .iter()
        .any(|p| text.contains(&format!("~ {p} {zone}")))
}

/// How many cards have each idiom.
type Idioms = HashMap<String, usize>;

impl Probed {
    /// A hit's weight here: less, the more other cards have the same difference.
    fn weight(&self, h: &Hit, idioms: &Idioms, in_pool: bool) -> f64 {
        let n = idioms.get(&h.idiom).copied().unwrap_or(0);
        let others = if in_pool { n.saturating_sub(1) } else { n };
        h.weight / (1.0 + others as f64).sqrt()
    }

    /// The hits by weight, and the card's score: its heaviest hit (a little more when
    /// there are others), less when much else differs too.
    fn ranked(&self, idioms: &Idioms, in_pool: bool) -> (f64, Vec<(f64, &Hit)>) {
        let mut v: Vec<(f64, &Hit)> = self
            .hits
            .iter()
            .map(|h| (self.weight(h, idioms, in_pool), h))
            .collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        let score = match v.as_slice() {
            [] => 0.0,
            [a] => a.0,
            [a, b, ..] => a.0 + 0.1 * b.0,
        };
        (score / (1.0 + 0.04 * self.noise), v)
    }

    fn print(&self, idioms: &Idioms, in_pool: bool) {
        let (score, hits) = self.ranked(idioms, in_pool);
        let pass = if self.pass {
            " (passes the round trip)"
        } else {
            ""
        };
        println!("{score:5.2} {}{pass}", self.name);
        for d in &self.diffs {
            println!("      {d}");
        }
        for (w, h) in hits.iter().take(5) {
            println!(
                "   {w:4.1} {:?}: {} | {} | {}",
                h.kind, h.word, h.text, h.ast
            );
        }
    }
}

/// Every counted, fully supported card, probed.
fn probe_all() -> Vec<Probed> {
    let mut seen = BTreeSet::new();
    let cards: Vec<_> = mtg_data::cards()
        .iter()
        .filter(|c| super::roundtrip::counted(c) && seen.insert(c.name.clone()))
        .collect();
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get());
    std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|k| {
                let cards = &cards;
                s.spawn(move || {
                    cards
                        .iter()
                        .skip(k)
                        .step_by(threads)
                        .map(|c| CardDef::from_scryfall(c))
                        .filter(|d| d.is_fully_supported())
                        .map(|d| probe(&d))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().expect("probe thread"))
            .collect()
    })
}

fn idioms(cards: &[Probed]) -> Idioms {
    let mut n = Idioms::new();
    for p in cards {
        let own: BTreeSet<&str> = p.hits.iter().map(|h| h.idiom.as_str()).collect();
        for i in own.into_iter().filter(|i| !i.is_empty()) {
            *n.entry(i.to_string()).or_default() += 1;
        }
    }
    n
}

/// The roundtrip item whose notes name each card (its mismatch was read then).
fn read_before(names: &[&str]) -> BTreeMap<String, String> {
    let dir = super::repo_root().join("docs/agents/items");
    let mut docs: Vec<(String, String)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().into_string().ok()?;
            let item = n.strip_prefix("roundtrip-")?.strip_suffix(".md")?;
            if item.starts_with("probe") {
                return None;
            }
            let text = std::fs::read_to_string(e.path()).ok()?;
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            Some((item.to_string(), text))
        })
        .collect();
    docs.sort();
    let mut out = BTreeMap::new();
    for name in names {
        let front = name.split(" // ").next().unwrap_or(name);
        // The notes shorten "Alania, Divergent Storm" to "Alania".
        let short = front.split(", ").next().unwrap_or(front);
        let named = |text: &str, n: &str| {
            text.match_indices(n).any(|(i, _)| {
                let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric());
                !word(text[..i].chars().next_back()) && !word(text[i + n.len()..].chars().next())
            })
        };
        let full = docs.iter().rev().find(|(_, t)| named(t, front));
        let by_short = || {
            docs.iter().rev().find(|(_, t)| {
                short != front
                    && t.split_once("## Remaining")
                        .is_some_and(|(_, t)| named(t, short))
            })
        };
        if let Some((item, _)) = full.or_else(by_short) {
            out.insert(name.to_string(), item.clone());
        }
    }
    out
}

/// The score from which a card counts as flagged.
const FLAGGED: f64 = 4.0;

struct Options {
    card: Option<String>,
    known: bool,
    sample: Option<usize>,
    seed: u64,
    limit: usize,
    write: Option<String>,
}

fn parse(args: &[String]) -> Options {
    let mut o = Options {
        card: None,
        known: false,
        sample: None,
        seed: 1,
        limit: 20,
        write: None,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--card" => o.card = it.next().map(|s| s.to_lowercase()),
            "--known" => o.known = true,
            "--sample" => o.sample = it.next().and_then(|s| s.parse().ok()),
            "--seed" => o.seed = it.next().and_then(|s| s.parse().ok()).unwrap_or(1),
            "--limit" => o.limit = it.next().and_then(|s| s.parse().ok()).unwrap_or(20),
            "--write" => o.write = it.next().cloned(),
            _ => {}
        }
    }
    o
}

pub fn run(args: &[String]) {
    let o = parse(args);
    let cards = probe_all();
    let idioms = idioms(&cards);
    if let Some(name) = &o.card {
        match cards.iter().find(|p| p.name.to_lowercase() == *name) {
            Some(p) => p.print(&idioms, true),
            None => println!("no fully supported card by that name"),
        }
        return;
    }
    let mut ranked: Vec<(f64, &Probed)> = cards
        .iter()
        .map(|p| (p.ranked(&idioms, true).0, p))
        .collect();
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));
    let mismatching = ranked.iter().filter(|(_, p)| !p.pass).count();
    let flagged = |pass: bool| {
        ranked
            .iter()
            .filter(|(s, p)| *s >= FLAGGED && p.pass == pass)
            .count()
    };
    println!(
        "Probe: {} cards, {mismatching} mismatching; flagged (score {FLAGGED} or more): {} mismatching, {} passing",
        cards.len(),
        flagged(false),
        flagged(true),
    );
    if o.known {
        recall(&ranked, &idioms);
        return;
    }
    if let Some(n) = o.sample {
        let mut passing: Vec<&(f64, &Probed)> = ranked.iter().filter(|(_, p)| p.pass).collect();
        passing.sort_by(|a, b| a.1.name.cmp(&b.1.name));
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(o.seed);
        passing.shuffle(&mut rng);
        passing.truncate(n);
        let hits = passing.iter().filter(|(s, _)| *s >= FLAGGED).count();
        println!(
            "{hits} of {} random passing cards flagged (seed {})",
            passing.len(),
            o.seed
        );
        for (_, p) in passing.iter().filter(|(s, _)| *s >= FLAGGED) {
            p.print(&idioms, true);
        }
        return;
    }
    for (_, p) in ranked.iter().take(o.limit) {
        p.print(&idioms, true);
    }
    if let Some(path) = &o.write {
        write(path, &ranked, &idioms);
    }
}

fn write(path: &str, ranked: &[(f64, &Probed)], idioms: &Idioms) {
    let ranked: Vec<_> = ranked.iter().filter(|(s, _)| *s >= FLAGGED).collect();
    let names: Vec<&str> = ranked.iter().map(|(_, p)| p.name.as_str()).collect();
    let read = read_before(&names);
    let mut out = String::from(
        "# Generated by `mtg-tools roundtrip --probe --write PATH` (docs/ROUNDTRIP.md, \"The probe\").\n\
         rank\tscore\tcard\tround trip\tread in\tability\tkind\twhat\ttext\tcompiled\n",
    );
    for (i, (score, p)) in ranked.iter().enumerate() {
        let (_, hits) = p.ranked(idioms, true);
        for (w, h) in hits.iter().take(4) {
            if *w < 2.0 {
                break;
            }
            let cell = |s: &str| s.replace(['\t', '\n'], " ");
            out.push_str(&format!(
                "{}\t{score:.2}\t{}\t{}\t{}\t{}\t{:?}\t{}\t{}\t{}\n",
                i + 1,
                p.name,
                if p.pass { "passes" } else { "mismatch" },
                read.get(&p.name).map_or("", |s| s.as_str()),
                h.ability,
                h.kind,
                cell(&h.word),
                cell(&h.text),
                cell(&h.ast),
            ));
        }
    }
    std::fs::write(super::repo_root().join(path), out).expect("write hits");
    println!(
        "wrote {path}: {} cards, {} of them read in an earlier item",
        ranked.len(),
        read.len()
    );
}

/// What the probe finds of the known bugs.
fn recall(ranked: &[(f64, &Probed)], idioms: &Idioms) {
    // Per row of the bug table: the best score of its lines (`None`: not in the ability).
    let mut rows: BTreeMap<usize, Option<f64>> = BTreeMap::new();
    let mut bad = 0;
    for k in known::all() {
        match k.misread() {
            None => {
                println!(
                    "{:2}. {}: not in the compiled ability: {}",
                    k.row,
                    k.card,
                    k.why()
                );
                rows.entry(k.row).or_insert(None);
            }
            Some(Err(e)) => {
                println!("{:2}. {}: ERROR: {e}", k.row, k.card);
                bad += 1;
            }
            Some(Ok(def)) => {
                let p = probe(&def);
                let (s, _) = p.ranked(idioms, false);
                let rank = ranked.iter().filter(|(t, _)| *t > s).count() + 1;
                print!("{:2}. rank {rank}: ", k.row);
                p.print(idioms, false);
                let best = rows.entry(k.row).or_insert(None);
                *best = Some(best.unwrap_or(0.0).max(s));
            }
        }
    }
    let seen: Vec<f64> = rows.values().flatten().copied().collect();
    let found = seen.iter().filter(|s| **s >= FLAGGED).count();
    println!(
        "\n{} bugs: {} not in the compiled ability; {found} of the other {} flagged ({:.0}%){}",
        rows.len(),
        rows.len() - seen.len(),
        seen.len(),
        100.0 * found as f64 / seen.len().max(1) as f64,
        if bad > 0 {
            format!("; {bad} lines couldn't be made")
        } else {
            String::new()
        }
    );
    for n in [100, 250, 500, 1000] {
        let at = ranked.get(n - 1).map_or(0.0, |r| r.0);
        println!(
            "  would rank among the first {n}: {}",
            seen.iter().filter(|s| **s >= at && **s > 0.0).count()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(name: &str) -> CardDef {
        let c = mtg_data::cards()
            .iter()
            .find(|c| c.name == name)
            .expect("card");
        CardDef::from_scryfall(c)
    }

    fn classified(oracle: &str, rendered: &str) -> Vec<(Kind, String)> {
        let ops = align(&normalize_unit(oracle), &normalize_unit(rendered));
        text::classify(&ops)
            .0
            .into_iter()
            .map(|h| (h.kind, h.word))
            .collect()
    }

    fn has(hits: &[(Kind, String)], kind: Kind) -> bool {
        hits.iter().any(|(k, _)| *k == kind)
    }

    /// Every bug of the table can be recreated, and the probe finds as many as when it was
    /// tuned (without the damping by what other cards have, which needs the whole pool).
    #[test]
    fn the_known_bugs_are_found() {
        let mut found: BTreeMap<usize, bool> = BTreeMap::new();
        for k in known::all() {
            let Some(def) = k.misread() else { continue };
            let def = def.unwrap_or_else(|e| panic!("{}: {e}", k.card));
            let (score, _) = probe(&def).ranked(&Idioms::new(), false);
            *found.entry(k.row).or_default() |= score >= FLAGGED;
        }
        let n = found.values().filter(|f| **f).count();
        assert_eq!(found.len(), KNOWN_IN_ABILITY);
        assert!(n >= KNOWN_FOUND, "{n} of {} found", found.len());
    }

    const KNOWN_IN_ABILITY: usize = 87;
    const KNOWN_FOUND: usize = 68;

    #[test]
    fn words_with_rules_weight_are_hits() {
        let h = classified(
            "Destroy target creature unless its controller pays {2}.",
            "Destroy target creature.",
        );
        assert!(has(&h, Kind::Clause), "{h:?}");
        let h = classified(
            "Exile another target creature you control.",
            "Exile target creature you control.",
        );
        assert!(has(&h, Kind::Other), "{h:?}");
        let h = classified(
            "Each opponent loses 3 life and you gain 2 life.",
            "Each opponent loses 3 life and you gain 4 life.",
        );
        assert!(has(&h, Kind::Quantity), "{h:?}");
    }

    #[test]
    fn grammar_alone_is_no_hit() {
        assert_eq!(classified("Draw a card.", "Draw a card."), []);
        let h = classified(
            "Draw cards equal to the number of Elves you control.",
            "Draw a card for each Elf you control.",
        );
        assert!(!has(&h, Kind::Clause) && !has(&h, Kind::Quality), "{h:?}");
    }

    #[test]
    fn flavor_words_are_no_difference() {
        let def = card("Jumbo Cactuar");
        assert_eq!(flavor_words(&def), [normalize_unit("10,000 Needles")]);
        assert!(probe(&def).hits.iter().all(|h| !h.text.contains("needle")));
    }

    /// "Another" of a trigger about another object, compiled as other than the source.
    #[test]
    fn another_than_the_source_is_a_hit() {
        for name in [
            "Puca's Covenant",
            "Illicit Masquerade",
            "Colfenor, the Last Yew",
        ] {
            assert!(referent::another(&card(name)).is_empty(), "{name}");
            let k = known::all()
                .into_iter()
                .find(|k| k.card == name)
                .expect("known bug");
            let wrong = k.misread().expect("in the ability").expect("made");
            assert_eq!(referent::another(&wrong).len(), 1, "{name}");
        }
    }
}

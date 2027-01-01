//! `card-votes [--forge PATH] [--mtgish PATH] [--parun PATH] [--phase FILE] [--summary]
//! [--card NAME [--dump]] [--examples CLASS[:N]] [--rank N] [--report OUT.tsv] [--all-tokens] [--known]`:
//! other programs' structured cards beside our compiled ones (item card-votes-1).
//!
//! Every source is read at run time from a checkout (or a downloaded file) outside this
//! repository; nothing of theirs is copied here. Each card is reduced to facets ([`facet`])
//! on every side, and only the facets on which two unrelated sources disagree with us are
//! reported ([`vote`]). How to run it, the sources' licences and the voting groups:
//! docs/card-votes/README.md.
//!
//! * `--card NAME`: that card's leads; with `--dump`, every side's facets.
//! * `--examples CLASS[:N]`: N leads (default 20) of a facet class (`who`, `flt`, ...).
//! * `--rank N`: leads of rank 1..N only (default 2).
//! * `--all-tokens`: also what only we read although the ability has words for it (a
//!   qualifier of the wrong noun): three times as many leads;
//! * `--known`: the check's power: the old misreadings of docs/ROUNDTRIP.md's table
//!   (`roundtrip_probe/known_bugs.tsv`) recreated, and how many the vote would have found.

mod facet;
mod forge;
mod mtgish;
mod ours;
mod parun;
mod phase;
mod vote;

use facet::Face;
use mtg_engine::card::CardDef;
use mtg_engine::card_tiers::TierTable;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use vote::{Lead, Stats};

#[derive(Default)]
struct Opts {
    forge: Option<String>,
    mtgish: Option<String>,
    parun: Option<String>,
    phase: Option<String>,
    card: Option<String>,
    report: Option<String>,
    summary: bool,
    dump: bool,
    known: bool,
    examples: Vec<(String, usize)>,
    rank: u8,
}

fn parse(args: &[String]) -> Opts {
    let mut o = Opts {
        rank: 2,
        ..Opts::default()
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut next = || it.next().cloned().unwrap_or_default();
        match a.as_str() {
            "--forge" => o.forge = Some(next()),
            "--mtgish" => o.mtgish = Some(next()),
            "--parun" => o.parun = Some(next()),
            "--phase" => o.phase = Some(next()),
            "--card" => o.card = Some(next().to_lowercase()),
            "--report" => o.report = Some(next()),
            "--rank" => o.rank = next().parse().unwrap_or(2),
            "--summary" => o.summary = true,
            "--dump" => o.dump = true,
            "--known" => o.known = true,
            "--all-tokens" => vote::ALL_TOKENS.store(true, std::sync::atomic::Ordering::Relaxed),
            "--examples" => {
                let v = next();
                o.examples.push(match v.split_once(':') {
                    Some((c, n)) => (c.to_string(), n.parse().unwrap_or(20)),
                    None => (v, 20),
                });
            }
            other => {
                eprintln!("card-votes: unknown argument {other}");
                std::process::exit(2);
            }
        }
    }
    o
}

/// Every source's faces, by lower-case face name, with their Oracle text if they give one.
type Cards = HashMap<String, (Face, Option<String>)>;

struct Sources(BTreeMap<&'static str, Cards>);

impl Sources {
    fn load(o: &Opts) -> Sources {
        let mut m: BTreeMap<&'static str, Cards> = BTreeMap::new();
        let with_text = |v: HashMap<String, Vec<(Face, String)>>| -> Cards {
            v.into_values()
                .flatten()
                .map(|(f, t)| (f.name.to_lowercase(), (f, Some(t))))
                .collect()
        };
        if let Some(p) = &o.forge {
            m.insert("forge", with_text(forge::load(p)));
        }
        if let Some(p) = &o.mtgish {
            let v = mtgish::load(p)
                .into_values()
                .flatten()
                .map(|f| (f.name.to_lowercase(), (f, None)))
                .collect();
            m.insert("mtgish", v);
        }
        if let Some(p) = &o.parun {
            m.insert("parun", with_text(parun::load(p)));
        }
        if let Some(p) = &o.phase {
            let v = phase::load(p)
                .into_values()
                .map(|(f, t)| (f.name.to_lowercase(), (f, Some(t))))
                .collect();
            m.insert("phase", v);
        }
        Sources(m)
    }

    /// The sources' readings of a face whose text is ours; the names of those whose text
    /// isn't go to `stale`.
    fn of<'a>(
        &'a self,
        face: &str,
        text: &str,
        stale: &mut Vec<&'static str>,
    ) -> BTreeMap<&'static str, &'a Face> {
        let mut out = BTreeMap::new();
        for (s, cards) in &self.0 {
            let Some((f, t)) = cards.get(&face.to_lowercase()) else {
                continue;
            };
            if t.as_ref()
                .is_some_and(|t| norm(t, face) != norm(text, face))
            {
                stale.push(s);
                continue;
            }
            out.insert(*s, f);
        }
        out
    }
}

/// An Oracle text without what the sources write differently: case, line breaks, reminder
/// text, punctuation and the card's own name.
fn norm(t: &str, name: &str) -> String {
    let mut s = String::new();
    let mut depth = 0;
    for c in t.replace("\\n", "\n").chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ if depth > 0 => {}
            _ => s.push(c),
        }
    }
    let short = name.split(", ").next().unwrap_or(name);
    let s = s
        .replace("CARDNAME", "~")
        .replace("NICKNAME", "~")
        .replace(name, "~")
        .replace(short, "~")
        .to_lowercase();
    // Texts from before "this creature" replaced the name there, and "enters" "enters the
    // battlefield".
    let mut out: Vec<&str> = Vec::new();
    for w in s.split_whitespace() {
        let n = out.len();
        let bare = w.trim_end_matches([',', '.', ':', ';', '"']);
        let noun = bare.trim_end_matches("'s");
        if n > 0
            && out[n - 1].trim_start_matches('"') == "this"
            && (matches!(
                noun,
                "creature"
                    | "card"
                    | "artifact"
                    | "enchantment"
                    | "land"
                    | "aura"
                    | "equipment"
                    | "vehicle"
                    | "permanent"
                    | "spell"
                    | "saga"
                    | "planeswalker"
                    | "token"
                    | "siege"
                    | "class"
                    | "case"
                    | "spacecraft"
                    | "room"
                    | "battle"
                    | "mount"
            ))
        {
            out[n - 1] = "~";
            if noun.len() < bare.len() {
                out.push("s");
            }
            continue;
        }
        if n > 1 && bare == "battlefield" && out[n - 1] == "the" && out[n - 2].starts_with("enter")
        {
            out.pop();
            continue;
        }
        out.push(w);
    }
    out.concat()
        .chars()
        .filter(|c| c.is_alphanumeric() || "~{}+/-".contains(*c))
        .collect()
}

/// The Oracle text of each face.
fn texts(c: &mtg_data::scryfall::ScryfallCard) -> Vec<String> {
    c.faces()
        .iter()
        .map(|f| f.oracle_text.clone().unwrap_or_default())
        .collect()
}

struct Row {
    card: String,
    tier: String,
    lead: Lead,
}

pub fn run(args: &[String]) {
    let o = parse(args);
    let t0 = std::time::Instant::now();
    let src = Sources::load(&o);
    if src.0.is_empty() {
        eprintln!("usage: mtg-tools card-votes [--forge <checkout>] [--mtgish <data/mtgish.lines.json>] [--parun <checkout>] [--phase <card-data.json>] [--summary] [--card NAME [--dump]] [--examples CLASS[:N]] [--rank N] [--report OUT.tsv] [--all-tokens] [--known]");
        std::process::exit(2);
    }
    if o.known {
        known(&src);
        return;
    }
    let tiers = TierTable::global();
    let mut st = Stats::default();
    let mut rows: Vec<Row> = Vec::new();
    let mut seen = HashSet::new();
    let (mut cards, mut faces) = (0, 0);
    let mut per: BTreeMap<&'static str, (usize, usize)> = BTreeMap::new();
    let mut voters = [0usize; 5];
    for c in mtg_data::cards().iter() {
        if !crate::roundtrip::counted(c) || !seen.insert(c.name.to_lowercase()) {
            continue;
        }
        if let Some(want) = &o.card {
            if c.name.to_lowercase() != *want
                && c.name.to_lowercase().split(" // ").next() != Some(want)
            {
                continue;
            }
        }
        cards += 1;
        let def = CardDef::from_scryfall(c);
        let tier = tiers
            .recorded(&c.name)
            .map(|t| t.tier.name().to_string())
            .unwrap_or_else(|| "?".into());
        for (face, text) in ours::read(&def).iter().zip(&texts(c)) {
            faces += 1;
            let mut stale = Vec::new();
            let theirs = src.of(&face.name, text, &mut stale);
            for s in theirs.keys() {
                per.entry(s).or_default().0 += 1;
            }
            for s in &stale {
                per.entry(s).or_default().1 += 1;
            }
            voters[theirs.len()] += 1;
            if o.dump {
                println!("== {} [{tier}]\n{}\n-- ours", face.name, text);
                print!("{}", facet::dump(face));
                for (s, g) in &theirs {
                    println!("-- {s}  aligned {:?}", vote::align(face, g));
                    print!("{}", facet::dump(g));
                }
                if !stale.is_empty() {
                    println!("-- other Oracle text: {stale:?}");
                }
            }
            for lead in vote::leads(face, &theirs, &mut st) {
                rows.push(Row {
                    card: c.name.clone(),
                    tier: tier.clone(),
                    lead,
                });
            }
        }
    }
    rows.retain(|r| r.lead.rank <= o.rank);
    rows.sort_by_key(|r| (r.lead.rank, r.tier == "verified"));
    if o.card.is_some() {
        for r in &rows {
            println!("{}", show(r));
        }
    }
    for (c, n) in &o.examples {
        for r in rows
            .iter()
            .filter(|r| vote::class(&r.lead.facet) == c)
            .take(*n)
        {
            println!("{}", show(r));
        }
    }
    if let Some(p) = &o.report {
        let mut s = String::from(
            "rank\ttier\tcard\tface\tability\tfacet\tshared\tours\tforge\tmtgish\tparun\tphase\ttext\n",
        );
        for r in &rows {
            s.push_str(&tsv(r));
        }
        std::fs::write(p, s).unwrap_or_else(|e| panic!("writing {p}: {e}"));
        println!("{} leads -> {p}", rows.len());
    }
    if o.summary {
        println!("{cards} cards, {faces} faces, {:.1?}", t0.elapsed());
        println!("faces by number of sources: {voters:?}");
        for (s, (n, stale)) in &per {
            println!(
                "{s:8} {n} faces compared ({stale} left out: other Oracle text); abilities {} aligned, {} not; facets {} compared, {} differ",
                st.aligned.get(s).unwrap_or(&0),
                st.unaligned.get(s).unwrap_or(&0),
                st.compared.get(s).unwrap_or(&0),
                st.differ.get(s).unwrap_or(&0),
            );
        }
        let mut by: BTreeMap<&str, [usize; 4]> = BTreeMap::new();
        for r in &rows {
            by.entry(vote::class(&r.lead.facet)).or_default()[r.lead.rank as usize] += 1;
        }
        println!("class      differences forge/mtgish/parun/phase   leads rank 1/2/3");
        for (c, d) in &st.per_class {
            let g = |s| d.get(s).copied().unwrap_or(0);
            let n = by.get(c.as_str()).copied().unwrap_or_default();
            println!(
                "{c:8} {:6} {:6} {:6} {:6}   {:5} {:5} {:5}",
                g("forge"),
                g("mtgish"),
                g("parun"),
                g("phase"),
                n[1],
                n[2],
                n[3]
            );
        }
        let n = by.get("count").copied().unwrap_or_default();
        println!("count {:33}   {:5} {:5} {:5}", "", n[1], n[2], n[3]);
        let t = |k: u8| rows.iter().filter(|r| r.lead.rank == k).count();
        println!("leads: rank 1 {}, rank 2 {}, rank 3 {}", t(1), t(2), t(3));
    }
}

fn says(l: &Lead, s: &str) -> String {
    match l.says.get(s) {
        None => String::new(),
        Some((v, None)) => format!("({v})"),
        Some((v, Some(d))) if d.missing.is_empty() && d.extra.is_empty() => format!("={v}"),
        Some((v, _)) => v.clone(),
    }
}

fn shared(l: &Lead) -> String {
    l.shared.iter().cloned().collect::<Vec<_>>().join(" ")
}

fn show(r: &Row) -> String {
    let l = &r.lead;
    let mut s = format!(
        "#{} {} [{}] {}: {}\n    {}\n    ours: {}",
        l.rank,
        l.face,
        r.tier,
        l.facet,
        shared(l),
        l.text.replace('\n', " / "),
        l.ours
    );
    for (k, _) in vote::SOURCES {
        s.push_str(&format!(" | {k}: {}", says(l, k)));
    }
    s
}

fn tsv(r: &Row) -> String {
    let l = &r.lead;
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
        l.rank,
        r.tier,
        r.card,
        l.face,
        l.idx.map(|i| i.to_string()).unwrap_or_default(),
        l.facet,
        shared(l),
        l.ours,
        says(l, "forge"),
        says(l, "mtgish"),
        says(l, "parun"),
        says(l, "phase"),
        l.text.replace(['\n', '\t'], " / ")
    )
}

/// The power check: each known old misreading put back, and whether the vote reports it.
fn known(src: &Sources) {
    let (mut tried, mut found, mut differs) = (0, 0, 0);
    let mut why: BTreeMap<(usize, &str), String> = BTreeMap::new();
    let mut rows: BTreeMap<(usize, &str), (bool, bool, String)> = BTreeMap::new();
    for k in crate::roundtrip_probe::known::all() {
        let bad = match k.misread() {
            None => continue,
            Some(Err(e)) => {
                println!("row {} {}: {e}", k.row, k.card);
                continue;
            }
            Some(Ok(d)) => d,
        };
        let Some(c) = mtg_data::cards().iter().find(|c| c.name == k.card) else {
            continue;
        };
        let good = CardDef::from_scryfall(c);
        let mut st = Stats::default();
        let keys = |def: &CardDef, st: &mut Stats| {
            let mut v: HashSet<(String, String, String)> = HashSet::new();
            for (face, text) in ours::read(def).iter().zip(&texts(c)) {
                let theirs = src.of(&face.name, text, &mut Vec::new());
                for l in vote::leads(face, &theirs, st) {
                    if l.rank <= 2 {
                        v.insert((l.face.clone(), l.facet.clone(), l.ours.clone()));
                    }
                }
            }
            v
        };
        let was = keys(&good, &mut st);
        let now = keys(&bad, &mut st);
        let new: Vec<String> = now
            .difference(&was)
            .map(|(_, f, o)| format!("{f}={o}"))
            .collect();
        let changed = ours::read(&good)
            .iter()
            .zip(ours::read(&bad).iter())
            .any(|(a, b)| facet::dump(a) != facet::dump(b));
        // What the misreading changed, and what the sources say there.
        let mut w = Vec::new();
        for ((a, b), text) in ours::read(&good)
            .iter()
            .zip(&ours::read(&bad))
            .zip(&texts(c))
        {
            let theirs = src.of(&b.name, text, &mut Vec::new());
            for (x, y) in a.abs.iter().zip(&b.abs) {
                let keys: BTreeSet<&String> = x.f.keys().chain(y.f.keys()).collect();
                for key in keys.into_iter().filter(|k| x.get(k) != y.get(k)) {
                    let i = b.abs.iter().position(|z| std::ptr::eq(z, y)).unwrap();
                    let say: Vec<String> = theirs
                        .iter()
                        .map(|(s, f)| match vote::align(b, f)[i] {
                            None => format!("{s}:unaligned"),
                            Some(j) => {
                                let t = f.abs[j].get(key).map(facet::fmt_set);
                                format!("{s}:{}", t.unwrap_or_else(|| "-".into()))
                            }
                        })
                        .collect();
                    let f = |z: &facet::Ab| z.get(key).map(facet::fmt_set).unwrap_or_default();
                    w.push(format!("{key} {}=>{} [{}]", f(x), f(y), say.join(" ")));
                }
            }
        }
        why.entry((k.row, k.card)).or_insert_with(|| w.join("; "));
        let e = rows
            .entry((k.row, k.card))
            .or_insert((false, false, String::new()));
        e.0 |= !new.is_empty();
        e.1 |= changed;
        if e.2.is_empty() {
            e.2 = new.join("; ");
        }
    }
    for ((row, card), (hit, changed, what)) in &rows {
        tried += 1;
        found += *hit as usize;
        differs += *changed as usize;
        let s = match (hit, changed) {
            (true, _) => "found",
            (false, true) => "MISSED",
            _ => "not in the facets",
        };
        let what = if *hit { what } else { &why[&(*row, *card)] };
        println!("row {row:3} {card}: {s} {what}");
    }
    println!(
        "{tried} known misreadings recreated: {found} found by the vote; {differs} change a facet"
    );
}

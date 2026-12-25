//! `roundtrip --mutate`: which misreadings the round trip would miss (docs/ROUNDTRIP.md, "The
//! mutations").
//!
//! Each card that passes the round trip has its compiled abilities changed one node at a time
//! ([`mutations`]), and each changed card is compared with the real text again. A change that
//! still passes is a *survivor*: a misreading of that form would go unseen. Survivors of the
//! kinds listed in `kinds.tsv` are explained there (the change means the same, or the text
//! can't show it); the others are reported, by kind.
//!
//! * `roundtrip --mutate [--card NAME | --names FILE] [--sample N] [--seed S] [--minutes M]
//!   [--jobs N] [--limit N] [--explained] [--write PATH]`: every card that passes, in the pool's
//!   order, or only those named; with `--seed`, in an order drawn from it; with `--sample`, N of
//!   them. After M minutes no new card is started, and the report says how many weren't. Prints
//!   the N largest kinds (default 60) and writes every survivor to PATH, a line each;
//!   `--explained` includes those of `kinds.tsv`.
//! * `roundtrip --mutate --card NAME --set PATH JSON`: the card with the node at PATH (as the
//!   report writes it) replaced by JSON, both sides printed.

mod mutations;
#[cfg(test)]
mod tests;

use crate::roundtrip::{counted, print_card};
use mtg_engine::ability::AbilityDef;
use mtg_engine::card::CardDef;
use mtg_engine::oracle::render::compare::{check_card, CardCheck};
use rand::seq::SliceRandom;
use rand::SeedableRng;
use regex::Regex;
use serde_json::Value as J;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ops::Range;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const KINDS: &str = include_str!("kinds.tsv");

/// Fields that name or connect things and say nothing a card would: they aren't changed.
/// (Another variable of the ability can stand for a variable, `mutations`.)
const BOOKKEEPING: &[&str] = &["text", "link", "uid", "scryfall_name", "store", "var"];

/// The keys and indices from the ability down to a node.
type Path = Vec<String>;

/// A kind of survivor with its explanation.
struct Explained {
    why: &'static str,
    at: Regex,
    change: Regex,
    /// Only when the rendering differs (`Some(true)`) or doesn't.
    accepted: Option<bool>,
    same: bool,
}

fn explained_kinds() -> Vec<Explained> {
    KINDS
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert!(f.len() == 5 && !f[4].is_empty(), "kinds.tsv: {l}");
            Explained {
                why: f[4],
                at: Regex::new(f[0]).expect("kinds.tsv: regex"),
                change: Regex::new(&format!("^(?:{})$", f[1])).expect("kinds.tsv: regex"),
                accepted: match f[2] {
                    "accepted" => Some(true),
                    "not rendered" => Some(false),
                    "any" => None,
                    h => panic!("kinds.tsv: how {h}"),
                },
                same: match f[3] {
                    "same" => true,
                    "unsaid" => false,
                    c => panic!("kinds.tsv: class {c}"),
                },
            }
        })
        .collect()
}

/// A changed form that still passes.
struct Survivor {
    card: String,
    ability: String,
    /// Face, ability and the way down to the node, for `--set`.
    path: String,
    from: J,
    to: J,
    /// The unit it renders as, when that isn't what the right form renders as: the comparison
    /// lets the difference through. Otherwise the renderer doesn't say the difference.
    reads: Option<String>,
    /// The row of `kinds.tsv` that explains it.
    explained: Option<usize>,
}

/// The path without its indices: "Triggered.body.effect.Seq.Move.to".
fn fields(path: &str) -> String {
    path.split('.')
        .filter(|p| !p.bytes().all(|b| b.is_ascii_digit()))
        .collect::<Vec<_>>()
        .join(".")
}

/// A form by its outermost name.
fn head(j: &J) -> String {
    // (A type, a zone, whose something is, a negated quality and a named hook say more than
    // their variant.)
    for v in ["Type", "InZone", "ControlledBy", "OwnedBy", "Not", "Custom"] {
        if let Some(x) = j.get(v).filter(|x| *x != &J::Null && !x.is_array()) {
            let x: String = head(x).chars().take(50).collect();
            return format!("{v}:{}", x.replace(['\t', '\n'], " "));
        }
    }
    match j {
        J::Object(m) if m.len() == 1 => m.keys().next().cloned().unwrap_or_default(),
        J::Object(_) => "{..}".into(),
        J::Array(_) => "[..]".into(),
        J::Number(_) => "number".into(),
        _ => j.to_string().replace('"', ""),
    }
}

/// What changed, in a word or two: "Creature -> Land", "without Subtype", "with Tapped".
fn change(from: &J, to: &J) -> String {
    let qualities = |j: &J| match j.get("And") {
        Some(J::Array(all)) => all.clone(),
        _ => vec![j.clone()],
    };
    if let Some((more, others)) = qualities(to).split_last() {
        if to.get("And").is_some() && *others == qualities(from) {
            return format!("with {}", head(more));
        }
    }
    if let (J::Array(a), J::Array(b)) = (from, to) {
        if let Some(i) = (0..a.len()).find(|i| b.get(*i) != a.get(*i)) {
            return if a.len() > b.len() {
                format!("without {}", head(&a[i]))
            } else {
                format!("{} after {}", head(&a[i]), head(&b[i]))
            };
        }
    }
    format!("{} -> {}", head(from), head(to))
}

impl Survivor {
    /// What the report groups it with.
    fn kind(&self) -> String {
        let f = fields(&self.path);
        let f: Vec<&str> = f.split('.').collect();
        format!(
            "{}: {} ({})",
            f[f.len().saturating_sub(2)..].join("."),
            change(&self.from, &self.to),
            match self.reads {
                Some(_) => "accepted",
                None => "not rendered",
            }
        )
    }
}

/// The parameters in the name of a hook ("draw_rules:first:3"), its numbers and pieces of
/// JSON, each with its place in the name.
fn parameters(name: &str) -> Vec<(Range<usize>, J)> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(c) = name[i..].chars().next() {
        let found = match c {
            '{' | '[' | '"' => {
                let mut read = serde_json::Deserializer::from_str(&name[i..]).into_iter::<J>();
                let j = read.next().and_then(Result::ok);
                j.map(|j| (read.byte_offset(), j))
            }
            // (The digit of a word is none: "combat4:".)
            '0'..='9' if !name[..i].ends_with(char::is_alphanumeric) => {
                let digits = name[i..].bytes().take_while(u8::is_ascii_digit).count();
                let n = name[i..i + digits].parse::<i64>();
                n.ok().map(|n| (digits, J::from(n)))
            }
            _ => None,
        };
        let len = found.as_ref().map_or(c.len_utf8(), |(len, _)| *len);
        out.extend(found.map(|(_, j)| (i..i + len, j)));
        i += len;
    }
    out
}

fn walk(j: &J, path: &mut Path, f: &mut dyn FnMut(&J, &Path)) {
    f(j, path);
    let hook = path.last().is_some_and(|k| k == "Custom");
    let mut down = |k: String, x: &J| {
        path.push(k);
        walk(x, path, f);
        path.pop();
    };
    match j {
        J::Array(v) => v
            .iter()
            .enumerate()
            .for_each(|(i, x)| down(i.to_string(), x)),
        J::Object(m) => m.iter().for_each(|(k, x)| down(k.clone(), x)),
        J::String(name) if hook => parameters(name)
            .iter()
            .enumerate()
            .for_each(|(i, (_, x))| down(i.to_string(), x)),
        _ => {}
    }
}

/// Puts `to` in the place of the node at `path`; `None` if there is no such node.
fn replace(j: &mut J, path: &[String], to: J) -> Option<()> {
    let Some((p, rest)) = path.split_first() else {
        *j = to;
        return Some(());
    };
    match j {
        J::Array(v) => replace(v.get_mut(p.parse::<usize>().ok()?)?, rest, to),
        J::Object(m) => replace(m.get_mut(p)?, rest, to),
        J::String(name) => {
            let (at, mut x) = parameters(name).into_iter().nth(p.parse().ok()?)?;
            replace(&mut x, rest, to)?;
            name.replace_range(at, &x.to_string());
            Some(())
        }
        _ => None,
    }
}

/// The variables an ability uses.
fn variables(j: &J) -> BTreeSet<u64> {
    let mut vars = BTreeSet::new();
    walk(j, &mut vec![], &mut |j, _| {
        for k in ["Var", "var"] {
            vars.extend(j.get(k).and_then(J::as_u64));
        }
    });
    vars
}

fn with_ability(def: &CardDef, face: usize, i: usize, a: AbilityDef) -> CardDef {
    let mut d = def.clone();
    d.faces[face].chars.abilities[i] = Arc::new(a);
    d
}

/// The rendered units of a check that the check of the right form doesn't have.
fn new_units(right: &CardCheck, changed: &CardCheck) -> Option<String> {
    let units =
        |r: &CardCheck| -> Vec<String> { r.faces.iter().flat_map(|(_, m)| m.clone()).collect() };
    let (right, changed) = (units(right), units(changed));
    if right == changed {
        return None;
    }
    let new: Vec<&str> = changed
        .iter()
        .filter(|u| !right.contains(u))
        .map(String::as_str)
        .collect();
    Some(new.join(" / "))
}

/// How many changed forms of the card there are, and those that still pass; `None` if the card
/// isn't one that passes itself.
fn of_card(def: &CardDef, kinds: &[Explained]) -> Option<(usize, Vec<Survivor>)> {
    if !def.is_fully_supported() {
        return None;
    }
    let right = check_card(def);
    if !right.pass {
        return None;
    }
    let mut out = Vec::new();
    let mut tried = 0;
    for (fi, face) in def.faces.iter().enumerate() {
        for (ai, ability) in face.chars.abilities.iter().enumerate() {
            let Ok(full) = serde_json::to_value(ability.as_ref()) else {
                continue;
            };
            let vars = variables(&full);
            let mut all: Vec<(Path, J, J)> = Vec::new();
            walk(&full, &mut vec![], &mut |j, p| {
                let ours = p.first().is_some_and(|k| k == "kind");
                let number = p.last().is_some_and(|k| k == "Var");
                if ours && !number && !p.iter().any(|k| BOOKKEEPING.contains(&k.as_str())) {
                    let mut changed = mutations::of_node(j, &vars);
                    // (A number in the name of a hook stays one.)
                    if j.is_number() && p.iter().rev().nth(1).is_some_and(|k| k == "Custom") {
                        changed.retain(J::is_number);
                    }
                    // (A kind of counter is any string.)
                    if p.last().is_some_and(|k| k == "HasCounter" || k == "kind") && !j.is_object()
                    {
                        changed.retain(|c| c.is_null() || c == "+1/+1" || c.is_object());
                    }
                    all.extend(changed.into_iter().map(|m| (p.clone(), j.clone(), m)));
                }
            });
            let mut seen = HashSet::from([mutations::canonical(&full).to_string()]);
            for (path, from, to) in all {
                let mut j = full.clone();
                if replace(&mut j, &path, to.clone()).is_none() {
                    continue;
                }
                let Ok(a) = serde_json::from_value::<AbilityDef>(j) else {
                    continue;
                };
                let Ok(back) = serde_json::to_value(&a) else {
                    continue;
                };
                if !seen.insert(mutations::canonical(&back).to_string()) {
                    continue;
                }
                tried += 1;
                let changed = with_ability(def, fi, ai, a);
                // (A form the compiler never makes can be one the renderer can't take.)
                let Ok(r) = catch_unwind(AssertUnwindSafe(|| check_card(&changed))) else {
                    continue;
                };
                if !r.pass {
                    continue;
                }
                let path = format!("{fi}.{ai}.{}", path.join("."));
                let reads = new_units(&right, &r);
                let (at, what) = (fields(&path), change(&from, &to));
                out.push(Survivor {
                    card: def.name.to_string(),
                    ability: ability.text.replace(['\n', '\t'], " / "),
                    explained: kinds.iter().position(|k| {
                        k.at.is_match(&at)
                            && k.change.is_match(&what)
                            && k.accepted.is_none_or(|a| a == reads.is_some())
                    }),
                    reads,
                    path,
                    from,
                    to,
                });
            }
        }
    }
    Some((tried, out))
}

struct Options {
    card: Option<String>,
    names: Option<BTreeSet<String>>,
    sample: Option<usize>,
    seed: Option<u64>,
    minutes: Option<u64>,
    jobs: usize,
    limit: usize,
    explained: bool,
    write: Option<String>,
    set: Vec<(String, String)>,
}

/// The number after an option.
fn number<T: std::str::FromStr>(option: &str, s: &str) -> T {
    s.parse()
        .unwrap_or_else(|_| panic!("{option} wants a number, not {s:?}"))
}

fn parse(args: &[String]) -> Options {
    let mut o = Options {
        card: None,
        names: None,
        sample: None,
        seed: None,
        minutes: None,
        jobs: 2,
        limit: 60,
        explained: false,
        write: None,
        set: Vec::new(),
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut next = || it.next().cloned().unwrap_or_default();
        match a.as_str() {
            "--card" => o.card = Some(next().to_lowercase()),
            "--names" => {
                let p = next();
                let t = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"));
                o.names = Some(t.lines().map(|l| l.trim().to_lowercase()).collect());
            }
            "--sample" => o.sample = Some(number(a, &next())),
            "--seed" => o.seed = Some(number(a, &next())),
            "--minutes" => o.minutes = Some(number(a, &next())),
            "--jobs" => o.jobs = number::<usize>(a, &next()).max(1),
            "--limit" => o.limit = number(a, &next()),
            "--write" => o.write = Some(next()),
            "--set" => o.set.push((next(), next())),
            "--explained" => o.explained = true,
            "roundtrip" | "--mutate" => {}
            _ => panic!("roundtrip --mutate has no option {a}"),
        }
    }
    assert!(
        o.set.is_empty() || o.card.is_some(),
        "--set wants the --card to change"
    );
    o
}

/// The names given that aren't cards of the pool.
fn unknown(o: &Options) -> Vec<&str> {
    let pool: HashSet<String> = mtg_data::cards()
        .iter()
        .filter(|c| counted(c))
        .map(|c| c.name.to_lowercase())
        .collect();
    let names = o.names.iter().flatten().chain(&o.card);
    names
        .filter(|n| !n.is_empty() && !pool.contains(*n))
        .map(String::as_str)
        .collect()
}

/// The pool's cards the options name, in the order to go through them.
fn chosen(o: &Options) -> Vec<&'static mtg_data::scryfall::ScryfallCard> {
    let mut seen = BTreeSet::new();
    let mut cards: Vec<_> = mtg_data::cards()
        .iter()
        .filter(|c| counted(c) && seen.insert(c.name.as_str()))
        .filter(|c| {
            let n = c.name.to_lowercase();
            o.card.as_ref().is_none_or(|x| *x == n)
                && o.names.as_ref().is_none_or(|x| x.contains(&n))
        })
        .collect();
    if o.seed.is_some() || o.sample.is_some() {
        cards.shuffle(&mut rand_chacha::ChaCha8Rng::seed_from_u64(
            o.seed.unwrap_or(0),
        ));
    }
    cards
}

/// One card's node replaced (`--set`).
fn show(o: &Options) {
    for c in chosen(o) {
        let mut def = CardDef::from_scryfall(c);
        for (path, to) in &o.set {
            let p: Path = path.split('.').map(String::from).collect();
            let at = |i: usize| p.get(i).and_then(|x| x.parse::<usize>().ok());
            let (Some(fi), Some(ai)) = (at(0), at(1)) else {
                panic!("a path starts with the face and the ability: {path}");
            };
            let face = def.faces.get(fi);
            let Some(ability) = face.and_then(|f| f.chars.abilities.get(ai)) else {
                panic!("{} has no ability {fi}.{ai}", c.name);
            };
            let mut j = serde_json::to_value(ability.as_ref()).expect("an ability is JSON");
            let to = serde_json::from_str(to).unwrap_or_else(|_| J::String(to.clone()));
            replace(&mut j, &p[2..], to).unwrap_or_else(|| panic!("no node {path}"));
            let a = serde_json::from_value(j).expect("still an ability");
            def = with_ability(&def, fi, ai, a);
        }
        print_card(&check_card(&def));
    }
}

/// What the changes of the cards came to.
#[derive(Default)]
struct Totals {
    cards: usize,
    tried: usize,
    survivors: Vec<Survivor>,
    /// Named cards that don't pass the round trip themselves.
    failing: Vec<&'static str>,
    /// How many cards there was no time to look at.
    left: usize,
}

/// Goes through the cards until there are `sample` that pass, none is left or time is up.
fn mutate_all(o: &Options, kinds: &[Explained]) -> Totals {
    let cards = chosen(o);
    let until = o
        .minutes
        .map(|m| Instant::now() + Duration::from_secs(60 * m));
    let (next, passing) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let enough = |n: usize| o.sample.is_some_and(|s| n >= s);
    let work = || {
        let mut done = Vec::new();
        while !until.is_some_and(|u| Instant::now() >= u)
            && !enough(passing.load(Ordering::Relaxed))
        {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let Some(c) = cards.get(i) else { break };
            if i % 2000 == 0 && i > 0 {
                eprintln!("{i} of {}", cards.len());
            }
            let r = of_card(&CardDef::from_scryfall(c), kinds);
            passing.fetch_add(r.is_some().into(), Ordering::Relaxed);
            done.push((i, r));
        }
        done
    };
    // Panics of the renderer are counted out in `of_card`; their messages say nothing here.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut done: Vec<(usize, Option<(usize, Vec<Survivor>)>)> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..o.jobs)
            .map(|_| {
                std::thread::Builder::new()
                    .stack_size(64 << 20)
                    .spawn_scoped(s, work)
                    .expect("thread")
            })
            .collect();
        threads
            .into_iter()
            .flat_map(|t| t.join().expect("a worker"))
            .collect()
    });
    std::panic::set_hook(hook);
    // The threads can go through some cards more than the sample: the first ones count,
    // whichever thread was done first.
    done.sort_by_key(|(i, _)| *i);
    let left = cards.len() - done.len();
    let mut all = Totals::default();
    for (i, r) in done {
        if enough(all.cards) {
            break;
        }
        match r {
            Some((tried, s)) => {
                all.cards += 1;
                all.tried += tried;
                all.survivors.extend(s);
            }
            None if o.card.is_some() || o.names.is_some() => all.failing.push(&cards[i].name),
            None => {}
        }
    }
    if !enough(all.cards) {
        all.left = left;
    }
    all.survivors
        .sort_by(|a, b| (&a.card, &a.path).cmp(&(&b.card, &b.path)));
    all
}

pub fn run(args: &[String]) {
    let o = parse(args);
    for n in unknown(&o) {
        println!("not a card of the pool: {n}");
    }
    if !o.set.is_empty() {
        return show(&o);
    }
    let kinds = explained_kinds();
    let all = mutate_all(&o, &kinds);
    let count = |same: Option<bool>| {
        let is = |s: &&Survivor| s.explained.map(|i| kinds[i].same) == same;
        all.survivors.iter().filter(is).count()
    };
    println!(
        "{} cards that pass, {} changed forms: {} still pass; {} mean the same, {} the text can't show, {} are not explained",
        all.cards,
        all.tried,
        all.survivors.len(),
        count(Some(true)),
        count(Some(false)),
        count(None),
    );
    if !all.failing.is_empty() {
        println!(
            "not changed, since they don't pass: {}",
            all.failing.join("; ")
        );
    }
    if all.left > 0 {
        println!("no time to look at {} cards of the pool", all.left);
    }
    for (i, k) in kinds.iter().enumerate() {
        let n = all
            .survivors
            .iter()
            .filter(|s| s.explained == Some(i))
            .count();
        if n > 0 {
            let class = if k.same { "same" } else { "unsaid" };
            println!("{n:6} {class}: {}", k.why);
        }
    }
    let mut by: BTreeMap<String, Vec<&Survivor>> = BTreeMap::new();
    for s in &all.survivors {
        if o.explained || s.explained.is_none() {
            by.entry(s.kind()).or_default().push(s);
        }
    }
    let mut by: Vec<(String, Vec<&Survivor>)> = by.into_iter().collect();
    by.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(&b.0)));
    println!("{} kinds:", by.len());
    for (k, v) in by.iter().take(o.limit) {
        let cards: BTreeSet<&str> = v.iter().map(|s| s.card.as_str()).collect();
        let some: Vec<&str> = cards.iter().take(3).copied().collect();
        println!("{:6} {k}: {}", v.len(), some.join("; "));
    }
    if let Some(p) = &o.write {
        let mut t = String::from("kind\tcard\tpath\tfrom\tto\treads\tability\texplained\n");
        for (k, v) in &by {
            for s in v {
                t.push_str(&format!(
                    "{k}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                    s.card,
                    s.path,
                    s.from,
                    s.to,
                    s.reads.as_deref().unwrap_or("").replace(['\n', '\t'], " "),
                    s.ability,
                    s.explained.map_or("", |i| kinds[i].why),
                ));
            }
        }
        std::fs::write(p, t).unwrap_or_else(|e| panic!("{p}: {e}"));
        println!("wrote {p}");
    }
}

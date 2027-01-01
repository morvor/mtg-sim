//! Aligns each source's abilities with ours and counts who disagrees about what.
//!
//! A *lead* is a (face, ability, facet) about which at least two voting groups disagree with
//! us. It is never a verdict: whoever triages it decides from the Oracle text, the rulings
//! and the CR.

use super::facet::{Ab, Face};
use std::collections::{BTreeMap, BTreeSet};

/// The sources in printing order, each with its voting group. mtgish and Parun share one:
/// much of Parun's card data was translated from mtgish's (docs/card-votes/README.md).
pub const SOURCES: [(&str, &str); 4] = [
    ("forge", "F"),
    ("mtgish", "M"),
    ("parun", "M"),
    ("phase", "P"),
];

/// One source's reading of one facet, compared with ours.
#[derive(Clone, Debug)]
pub struct Diff {
    /// Tokens the source has and we don't.
    pub missing: BTreeSet<String>,
    /// Tokens we have and the source doesn't.
    pub extra: BTreeSet<String>,
}

impl Diff {
    fn is_empty(&self) -> bool {
        self.missing.is_empty() && self.extra.is_empty()
    }
}

#[derive(Clone, Debug)]
pub struct Lead {
    /// 1: two groups disagree with us the same way; 2: they only all differ from us;
    /// 3: a group's own members are divided.
    pub rank: u8,
    pub face: String,
    /// Our ability, or None for the face as a whole.
    pub idx: Option<usize>,
    pub text: String,
    pub facet: String,
    pub ours: String,
    /// Per source: what it says, and how it differs; a source without the facet or the
    /// ability is absent.
    pub says: BTreeMap<&'static str, (String, Option<Diff>)>,
    /// The tokens rank 1 rests on (`+x`: others have it, `-x`: only we have it).
    pub shared: BTreeSet<String>,
}

/// Facets whose absence on one side means "doesn't say", not "none".
fn says_nothing(key: &str) -> bool {
    !matches!(
        key,
        "flt" | "act" | "kw" | "lose" | "cost" | "cflt" | "pay" | "dur" | "eff" | "tgt" | "modes"
            | "mayby" | "payer" | "pt" | "under"
    )
}

/// Instructions each source splits or names in its own way: presence isn't compared.
const SOFT: &[&str] = &["look", "reveal", "types", "color", "grantability", "attach"];

fn open(a: &Ab, key: &str) -> bool {
    a.open.contains(key)
        || a.open.contains("*") && !matches!(key, "ev" | "tw" | "ts" | "to" | "cost" | "cflt")
        || key
            .split_once(':')
            .is_some_and(|(k, _)| k == "may" && a.open.contains("may"))
}

pub fn compare(ours: &Ab, theirs: &Ab, key: &str) -> Option<Diff> {
    let none = BTreeSet::new();
    if let Some((_, kind)) = key.split_once(':') {
        // About an instruction: only if both have it.
        if !matches!(key, "r:" | "d-ev") && !(ours.has("eff", kind) && theirs.has("eff", kind)) {
            return None;
        }
    }
    let (a, b) = (ours.get(key), theirs.get(key));
    if says_nothing(key) && (a.is_none() || b.is_none()) {
        return None;
    }
    let (a, b) = (a.unwrap_or(&none), b.unwrap_or(&none));
    if a.is_empty() && b.is_empty() {
        return None;
    }
    let mut d = Diff {
        missing: BTreeSet::new(),
        extra: BTreeSet::new(),
    };
    let soft = |x: &String| key == "eff" && SOFT.contains(&x.as_str());
    let kind_open = |ab: &Ab, x: &String| key == "eff" && ab.open.contains(&format!("eff:{x}"));
    if !open(ours, key) {
        d.missing = b
            .difference(a)
            .filter(|x| !soft(x) && !kind_open(ours, x))
            .cloned()
            .collect();
    }
    if !open(theirs, key) {
        d.extra = a
            .difference(b)
            .filter(|x| !soft(x) && !kind_open(theirs, x))
            .cloned()
            .collect();
    }
    if d.is_empty() && (open(ours, key) || open(theirs, key)) {
        return None;
    }
    Some(d)
}

fn words(s: &str) -> BTreeSet<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

fn jaccard(a: &BTreeSet<String>, b: &BTreeSet<String>) -> f64 {
    let n = a.intersection(b).count() as f64;
    let u = a.union(b).count() as f64;
    if u == 0.0 {
        0.0
    } else {
        n / u
    }
}

fn score(a: &Ab, b: &Ab, pos: f64) -> Option<f64> {
    let kind = |k: &str| if k == "replacement" { "static" } else { k }.to_string();
    if a.nested != b.nested || kind(a.kind) != kind(b.kind) {
        return None;
    }
    let none = BTreeSet::new();
    let (e, g) = (a.get("eff").unwrap_or(&none), b.get("eff").unwrap_or(&none));
    let mut s = 2.0 * jaccard(e, g);
    if !a.text.is_empty() && !b.text.is_empty() {
        s += 3.0 * jaccard(&words(&a.text), &words(&b.text));
    }
    for (key, w) in [("ev", 2.0), ("cost", 1.5), ("kw", 1.0), ("pt", 1.0), ("rev", 1.0)] {
        if let (Some(x), Some(y)) = (a.get(key), b.get(key)) {
            s += if x == y { w } else { w * (jaccard(x, y) - 0.5) };
        }
    }
    s += jaccard(a.get("flt").unwrap_or(&none), b.get("flt").unwrap_or(&none));
    s -= 0.4 * pos;
    (s >= 0.9).then_some(s)
}

/// For each of our abilities, the index of the source's.
pub fn align(ours: &Face, theirs: &Face) -> Vec<Option<usize>> {
    let (n, m) = (ours.abs.len(), theirs.abs.len());
    let mut all = Vec::new();
    // Positions among the abilities of the same kind.
    let pos = |f: &Face, i: usize| {
        let k = f.abs[i].kind;
        f.abs[..i].iter().filter(|a| a.kind == k).count() as f64
    };
    for i in 0..n {
        for j in 0..m {
            let d = (pos(ours, i) - pos(theirs, j)).abs();
            if let Some(s) = score(&ours.abs[i], &theirs.abs[j], d) {
                all.push((s, i, j));
            }
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    let mut out = vec![None; n];
    let mut used = vec![false; m];
    for (_, i, j) in all {
        if out[i].is_none() && !used[j] {
            out[i] = Some(j);
            used[j] = true;
        }
    }
    out
}

fn fmt(a: Option<&BTreeSet<String>>, open: bool) -> String {
    let mut s = a.map(super::facet::fmt_set).unwrap_or_else(|| "-".into());
    if open {
        s.push('~');
    }
    s
}

pub struct Stats {
    pub aligned: BTreeMap<&'static str, usize>,
    pub unaligned: BTreeMap<&'static str, usize>,
    /// Facets compared, and how many of them differed, per source.
    pub compared: BTreeMap<&'static str, usize>,
    pub differ: BTreeMap<&'static str, usize>,
    /// The same per facet class and source.
    pub per_class: BTreeMap<String, BTreeMap<&'static str, usize>>,
}

impl Default for Stats {
    fn default() -> Stats {
        Stats {
            aligned: BTreeMap::new(),
            unaligned: BTreeMap::new(),
            compared: BTreeMap::new(),
            differ: BTreeMap::new(),
            per_class: BTreeMap::new(),
        }
    }
}

/// `who:draw` is of class `who`.
pub fn class(facet: &str) -> &str {
    facet.split(':').next().unwrap_or(facet)
}

/// The leads of one face.
pub fn leads(ours: &Face, theirs: &BTreeMap<&'static str, &Face>, st: &mut Stats) -> Vec<Lead> {
    let mut out = Vec::new();
    let maps: BTreeMap<&'static str, Vec<Option<usize>>> = theirs
        .iter()
        .map(|(s, f)| (*s, align(ours, f)))
        .collect();
    for (i, a) in ours.abs.iter().enumerate() {
        let mut keys: BTreeSet<&String> = a.f.keys().collect();
        let mut pair: BTreeMap<&'static str, &Ab> = BTreeMap::new();
        for (s, m) in &maps {
            match m[i] {
                Some(j) => {
                    *st.aligned.entry(s).or_default() += 1;
                    let b = &theirs[s].abs[j];
                    keys.extend(b.f.keys());
                    pair.insert(s, b);
                }
                None => *st.unaligned.entry(s).or_default() += 1,
            }
        }
        for key in keys {
            if key == "?" {
                continue;
            }
            let mut says = BTreeMap::new();
            for (s, b) in &pair {
                let d = compare(a, b, key);
                if let Some(d) = &d {
                    *st.compared.entry(s).or_default() += 1;
                    if !d.is_empty() {
                        *st.differ.entry(s).or_default() += 1;
                        *st.per_class
                            .entry(class(key).to_string())
                            .or_default()
                            .entry(s)
                            .or_default() += 1;
                    }
                }
                says.insert(*s, (fmt(b.get(key), open(b, key)), d));
            }
            if let Some((rank, shared)) = judge(&says) {
                out.push(Lead {
                    rank,
                    face: ours.name.clone(),
                    idx: Some(i),
                    text: a.text.clone(),
                    facet: key.clone(),
                    ours: fmt(a.get(key), open(a, key)),
                    says,
                    shared,
                });
            }
        }
    }
    // The number of abilities of each kind.
    for kind in ["triggered", "activated"] {
        let count = |f: &Face| f.abs.iter().filter(|a| a.kind == kind && !a.nested).count();
        let n = count(ours);
        let mut says = BTreeMap::new();
        for (s, f) in theirs {
            let m = count(f);
            let one = |b: bool| {
                if b {
                    [kind.to_string()].into()
                } else {
                    BTreeSet::new()
                }
            };
            says.insert(
                *s,
                (
                    m.to_string(),
                    Some(Diff {
                        missing: one(m > n),
                        extra: one(m < n),
                    }),
                ),
            );
        }
        if let Some((rank, shared)) = judge(&says) {
            out.push(Lead {
                rank,
                face: ours.name.clone(),
                idx: None,
                text: String::new(),
                facet: format!("count:{kind}"),
                ours: n.to_string(),
                says,
                shared,
            });
        }
    }
    out
}

fn group(s: &str) -> &'static str {
    SOURCES.iter().find(|x| x.0 == s).unwrap().1
}

fn judge(says: &BTreeMap<&'static str, (String, Option<Diff>)>) -> Option<(u8, BTreeSet<String>)> {
    // Per token: the groups that disagree, and those with a member that agrees with us.
    let mut tokens: BTreeSet<String> = BTreeSet::new();
    for (_, d) in says.values() {
        if let Some(d) = d {
            tokens.extend(d.missing.iter().map(|x| format!("+{x}")));
            tokens.extend(d.extra.iter().map(|x| format!("-{x}")));
        }
    }
    let has = |d: &Diff, t: &str| match t.split_at(1) {
        ("+", x) => d.missing.contains(x),
        (_, x) => d.extra.contains(x),
    };
    let (mut shared, mut split) = (BTreeSet::new(), BTreeSet::new());
    for t in &tokens {
        let mut yes: BTreeSet<&str> = BTreeSet::new();
        let mut no: BTreeSet<&str> = BTreeSet::new();
        for (s, (_, d)) in says {
            if let Some(d) = d {
                if has(d, t) {
                    yes.insert(group(s));
                } else {
                    no.insert(group(s));
                }
            }
        }
        if yes.difference(&no).count() >= 2 {
            shared.insert(t.clone());
        } else if yes.len() >= 2 {
            split.insert(t.clone());
        }
    }
    if !shared.is_empty() {
        return Some((1, shared));
    }
    let mut yes: BTreeSet<&str> = BTreeSet::new();
    let mut no: BTreeSet<&str> = BTreeSet::new();
    for (s, (_, d)) in says {
        if let Some(d) = d {
            if d.is_empty() {
                no.insert(group(s));
            } else {
                yes.insert(group(s));
            }
        }
    }
    if yes.difference(&no).count() >= 2 {
        return Some((2, BTreeSet::new()));
    }
    (!split.is_empty()).then_some((3, split))
}

//! Aligns each source's abilities with ours and counts who disagrees about what.
//!
//! A *lead* is a (face, ability, facet) about which at least two voting groups disagree with
//! us. It is never a verdict: whoever triages it decides from the Oracle text, the rulings
//! and the CR.

use super::facet::{Ab, Face};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

/// What `--without` can turn off: the mapping rules (what each leaves alone is a difference
/// between the sources' formats, by its comment where it's applied, not a reading), and the
/// two abstentions: `open`, where a reader met something it doesn't know, and `unaligned`, an
/// ability that nothing of a source's is compared with.
pub const RULES: [&str; 23] = [
    "absent",
    "dur-words",
    "if-words",
    "may-words",
    "tgt-none",
    "paid-with",
    "obj-same",
    "who-each",
    "open-yes-no",
    "may-both",
    "event-part",
    "soft",
    "words",
    "no-words",
    "two-names",
    "tgt-other",
    "flt-told",
    "subtype-creature",
    "loop-player",
    "ctrl-own",
    "one-phrase",
    "open",
    "unaligned",
];

/// What is turned off for this run (`--without NAME`).
static OFF: OnceLock<BTreeSet<String>> = OnceLock::new();

/// Turns rules off, once, before anything is compared.
pub fn without(rules: &[String]) {
    let _ = OFF.set(rules.iter().cloned().collect());
}

/// Whether a mapping rule is in force.
fn on(rule: &str) -> bool {
    !OFF.get().is_some_and(|off| off.contains(rule))
}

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
        "flt"
            | "act"
            | "kw"
            | "lose"
            | "cost"
            | "cflt"
            | "pay"
            | "dur"
            | "eff"
            | "tgt"
            | "modes"
            | "pt"
            | "under"
    )
}

/// Instructions each source splits or names in its own way: presence isn't compared.
const SOFT: &[&str] = &[
    "look",
    "reveal",
    "types",
    "color",
    "grantability",
    "attach",
    "altcost",
    "cantactivate",
    "extrablocks",
    "cantsacrifice",
];

/// Whether a reader met something it doesn't know there.
fn open(a: &Ab, key: &str) -> bool {
    let all = a.open.contains("*") && !matches!(key, "ev" | "tw" | "ts" | "to" | "cost" | "cflt");
    let may = key.starts_with("may:") && a.open.contains("may");
    (a.open.contains(key) || all || may) && on("open")
}

/// Whether an optional instruction or a condition we read is left alone: the ability has words
/// for one ("may", "if", "unless"), and a source reads one there too. Then the ability has
/// instructions of both kinds, or says one twice, and each source puts it where its format has
/// it. Where no source reads one, the lead stands.
fn by_the_words<'a>(ours: &Ab, mut theirs: impl Iterator<Item = &'a Ab>, key: &str) -> bool {
    const MAY: &[&str] = &[
        "may ",
        "if ",
        "unless",
        "instead",
        "otherwise",
        "who ",
        "up to",
        "for each",
    ];
    const IF: &[&str] = &[
        "if ",
        "as long as",
        "during ",
        "once ",
        "unless",
        "while ",
        "first ",
    ];
    let words = if key.starts_with("may:") && on("may-words") {
        MAY
    } else if matches!(key, "sif" | "iif") && on("if-words") {
        IF
    } else {
        return false;
    };
    let text = ours.text.to_lowercase();
    let yes = |ab: &Ab| ab.get(key).is_some_and(|s| s.contains("yes"));
    yes(ours) && words.iter().any(|w| text.contains(w)) && theirs.any(yes)
}

/// Whether one of our instructions is what a source pays ("discard1", "sac1", "counters-1"):
/// mana never is.
fn instructed(ours: &Ab, paid: &str) -> bool {
    [
        ("discard", "discard"),
        ("exile", "exile"),
        ("sac", "sacrifice"),
        ("counters-", "counters-"),
    ]
    .iter()
    .any(|(p, eff)| paid.starts_with(p) && ours.has("eff", eff))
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
    if says_nothing(key) && (a.is_none() || b.is_none()) && on("absent") {
        return None;
    }
    let (a, b) = (a.unwrap_or(&none), b.unwrap_or(&none));
    if a.is_empty() && b.is_empty() {
        return None;
    }
    // A duration, a condition only we have, where the text has the words for one: the
    // source has it somewhere this comparison doesn't look.
    let text = ours.text.to_lowercase();
    let says = |ws: &[&str]| ws.iter().any(|w| text.contains(w));
    if key == "dur" && b.is_empty() && says(&["until", "turn", "combat"]) && on("dur-words") {
        return None;
    }
    // A target of an instruction the source has as an ability of its own ("when you do").
    if key == "tgt" && b.is_empty() && says(&["target", "fateseal"]) && on("tgt-none") {
        return None;
    }
    // What a payment is made with: where both say so, or the source says so and nothing we
    // read is that payment ("you may discard a card. If you do, ..." is an instruction or a
    // cost).
    if key == "cflt"
        && (b.is_empty() || a.is_empty() && ours.get("pay").is_none())
        && on("paid-with")
    {
        return None;
    }
    if key == "pay"
        && (b.is_empty() || a.is_empty() && b.iter().all(|x| instructed(ours, x)))
        && on("paid-with")
    {
        return None;
    }
    if key.starts_with("obj:") && on("obj-same") {
        // "Target creature and each other creature with that name", "those creatures": each
        // source splits the objects its own way. Only different ones matter.
        let thing = |s: &BTreeSet<String>| -> BTreeSet<String> {
            s.iter()
                .map(|x| match x.as_str() {
                    "each" | "some" | "chosen" | "p:target" | "p:opp" | "p:all" | "p:iter" => {
                        "target"
                    }
                    x => x,
                })
                .map(str::to_string)
                .collect()
        };
        if !thing(a).is_disjoint(&thing(b)) {
            return Some(Diff {
                missing: BTreeSet::new(),
                extra: BTreeSet::new(),
            });
        }
    }
    if key.starts_with("amt:") && open(ours, key) {
        return None;
    }
    // Rules for one phrase each, here and below.
    let phrase = on("one-phrase");
    if key.starts_with("may:") && says(&["additional combat"]) && phrase {
        return None;
    }
    if key == "act" && says(&["boast", "exhaust"]) && phrase {
        return None;
    }
    // "You and target opponent each ...": two instructions, or one for both.
    if key.starts_with("who:")
        && on("who-each")
        && (a.len() > 1 && !b.is_empty() && b.is_subset(a)
            || b.contains("?")
            || b.contains("each") && says(&["you and ", "choose an opponent", "that player"]))
    {
        return None;
    }
    if (matches!(key, "sif" | "iif" | "modes" | "rev") || key.starts_with("may:"))
        && on("open-yes-no")
        && (open(ours, key) || open(theirs, key))
    {
        return None;
    }
    // Done twice, once each way ("instead"): which one is meant isn't told apart.
    if key.starts_with("may:") && (a.len() > 1 || b.len() > 1) && on("may-both") {
        return None;
    }
    // "Enters or dies" as two triggers: the other one is elsewhere in the source.
    let part = |x: &BTreeSet<String>, y: &BTreeSet<String>| {
        !x.is_empty() && x.is_subset(y) && x.len() < y.len()
    };
    if (matches!(key, "ev" | "ts") && part(b, a) || key == "ev" && part(a, b)) && on("event-part") {
        return None;
    }
    let mut d = Diff {
        missing: BTreeSet::new(),
        extra: BTreeSet::new(),
    };
    let soft = |x: &String| key == "eff" && SOFT.contains(&x.as_str()) && on("soft");
    let kind_open = |ab: &Ab, x: &String| key == "eff" && open(ab, &format!("eff:{x}"));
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
    // What only one side reads, of an ability whose words say so or don't.
    if matches!(key, "flt" | "eff" | "pay" | "cost" | "act" | "kw" | "lose") && !text.is_empty() {
        if on("words") {
            d.extra.retain(|x| !evidence(key, x, &text));
        }
        if on("no-words") {
            d.missing.retain(|x| evidence(key, x, &text));
        }
    }
    if key == "act" && says(&["for the first time each turn"]) && phrase {
        d.missing.remove("perturn1");
    }
    if matches!(key, "pay" | "cost") && says(&["one or more", "any number", "all "]) && phrase {
        d.missing.retain(|x| !x.starts_with("counters"));
    }
    if key == "kw" && says(&["the same is true"]) && phrase {
        d.missing.clear();
    }
    if key == "eff" && on("two-names") {
        // Two names for one instruction.
        for (x, y) in [
            ("grant", "playerkw"),
            ("movecounters", "counters+"),
            ("setlife", "gainlife"),
            ("counters-", "counters+"),
        ] {
            if d.missing.contains(x) && a.contains(y) {
                d.missing.remove(x);
            }
        }
    }
    if key == "tgt" {
        // "Two target players", "another target creature": told by how many there are.
        if says(&["other", "two target", "second", "for each color", "of each"]) && on("tgt-other")
        {
            d.extra.remove("other");
            d.missing.remove("other");
        }
        if d.missing.contains("any") && a.contains("planeswalker") && phrase {
            d.missing.remove("any");
        }
    }
    if key == "flt" && on("flt-told") {
        // Only creatures attack and block, only lands are played.
        let evs = |x: &Ab| {
            x.get("ev").is_some_and(|s| {
                (s.iter()).any(|e| matches!(e.as_str(), "attacks" | "blocks" | "blocked"))
            })
        };
        if evs(ours) && says(&["attack with", "attacks", "blocks a creature"]) || says(&["block"]) {
            d.missing.remove("creature");
        }
        if ours.has("ev", "playland") {
            d.missing.remove("land");
        }
        // "If its power is 4 or greater", "if you have more life": a measure or a test.
        for (q, c) in [
            ("q:power", "power"),
            ("q:toughness", "toughness"),
            ("q:mv", "mv"),
        ] {
            if a.iter().any(|x| x.starts_with(c)) {
                d.missing.remove(q);
            }
        }
        if a.contains("p-life") {
            d.missing.remove("q:life");
        }
        d.missing.remove("p-controls");
        // "Controls more lands than you": one comparison of two players.
        if a.contains("p-controls") || b.contains("p-controls") {
            d.missing.retain(|x| !x.starts_with("ctrl:"));
            d.extra.retain(|x| !x.starts_with("ctrl:"));
        }
        // The kind of permanent the enchanted one is.
        if says(&["enchanted ", "equipped "]) {
            for x in ["creature", "land", "artifact"] {
                d.missing.remove(x);
            }
        }
    }
    // "Zombies you control" are creatures or not ("Zombie creatures"): the same unless a
    // noncreature can have the type.
    if matches!(key, "flt" | "tgt" | "ts" | "cflt")
        && (a.iter().chain(b)).any(|x| subtype(x))
        && on("subtype-creature")
    {
        d.missing.remove("creature");
        d.extra.remove("creature");
    }
    // "For each opponent, ... target creature that player controls", "each player shuffles
    // their graveyard": which player's is told by the loop.
    if matches!(key, "flt" | "tgt") && a.iter().any(|x| x.ends_with(":iter")) && on("loop-player") {
        for s in [&mut d.missing, &mut d.extra] {
            s.retain(|x| !x.starts_with("ctrl:") && !x.starts_with("own:"));
        }
    }
    // Who controls a card outside the battlefield is who owns it.
    let elsewhere = says(&["graveyard", "hand", "librar", "exile", "command zone"]);
    for w in ["you", "opp", "target", "iter", "that-player"] {
        if !elsewhere || !on("ctrl-own") {
            break;
        }
        let (c, o) = (format!("ctrl:{w}"), format!("own:{w}"));
        for (x, y) in [(&c, &o), (&o, &c)] {
            if d.missing.contains(x) && a.contains(y) {
                d.missing.remove(x);
                d.extra.remove(y);
            }
            if d.extra.contains(x) && b.contains(y) {
                d.extra.remove(x);
                d.missing.remove(y);
            }
        }
    }
    if d.is_empty() && (open(ours, key) || open(theirs, key)) {
        return None;
    }
    Some(d)
}

/// A creature type or other subtype, as opposed to the other words of a filter.
fn subtype(x: &str) -> bool {
    const OTHER: &[&str] = &[
        "creature",
        "land",
        "artifact",
        "enchantment",
        "planeswalker",
        "battle",
        "instant",
        "sorcery",
        "kindred",
        "permanent",
        "white",
        "blue",
        "black",
        "red",
        "green",
        "colorless",
        "multicolored",
        "monocolored",
        "legendary",
        "basic",
        "snow",
        "world",
        "self",
        "other",
        "attached",
        "token",
        "tapped",
        "untapped",
        "attacking",
        "blocking",
        "blocked",
        "unblocked",
        "historic",
        "commander",
        "modified",
        "enchanted",
        "equipped",
        "facedown",
        "named",
        "chosen",
        "counter",
        "entered",
        "any",
        "player",
        "turn",
        "shares",
    ];
    x.chars().all(char::is_alphabetic) && !OTHER.contains(&x)
}

/// Whether the words of the ability speak of what a token says. A token is a reading of some
/// words: one whose words are there is at most scoped differently by the sources, one whose
/// words aren't there is a slip of whoever has it.
fn evidence(key: &str, token: &str, text: &str) -> bool {
    let any = |ws: &[&str]| ws.iter().any(|w| text.contains(w));
    let t = token.trim_start_matches('!');
    match key {
        "eff" => match t {
            "counters+" | "counters-" | "ecounters" | "movecounters" | "pcounters" => {
                any(&["counter", "{e}"])
            }
            "counter" => any(&["counter"]),
            "gainlife" | "loselife" | "setlife" => any(&["life"]),
            "tobf" | "etapped" => any(&["battlefield", "enter"]),
            "tohand" => any(&["hand"]),
            "tolib" | "shuffleinto" => any(&["library", "libraries"]),
            "togy" => any(&["graveyard"]),
            "cantattack" | "cantblock" | "mustattack" | "mustblock" | "unblockable"
            | "cantuntap" | "cantgainlife" => any(&["can't", "attack", "block", "untap"]),
            "grant" | "playerkw" | "grantability" => any(&["gain", "has", "have", "with"]),
            "pump" => any(&["gets", "get "]),
            "setpt" => any(&["/", "power"]),
            "token" | "copytoken" => any(&["token", "populate"]),
            "loseall" => any(&["lose"]),
            "cantcounter" => any(&["countered"]),
            "color" | "types" => any(&["becomes", "become", "it's", "they're", "is "]),
            "becomecopy" | "copyspell" => any(&["copy", "copies"]),
            "extraturn" | "extracombat" => any(&["additional", "extra"]),
            "play" => any(&["play", "cast"]),
            _ => text
                .replace(|c: char| !c.is_alphanumeric(), "")
                .contains(&t.chars().take(5).collect::<String>()),
        },
        "pay" | "cost" => {
            let head: String = t.chars().take_while(|c| c.is_alphabetic()).collect();
            match head.as_str() {
                "sac" => any(&["sacrifice"]),
                "counters" => any(&["counter"]),
                "mana" | "tap" | "untap" => true,
                h => any(&[h]),
            }
        }
        "act" => match t {
            "if" => any(&["only", "if "]),
            _ => true,
        },
        _ => {
            let (k, w) = t.split_once(':').unwrap_or(("", t));
            match (k, w) {
                ("ctrl", "you") | ("own", "you") => any(&["you", "your"]),
                ("ctrl", "opp") | ("own", "opp") => any(&["opponent", "don't control"]),
                ("ctrl" | "own", _) => any(&["player", "controller", "owner", "opponent", "they"]),
                ("q", "mv") => any(&["mana value"]),
                ("q", "counters") => any(&["counter"]),
                ("q", "") => true,
                ("q", w) => any(&[w]),
                ("kw", w) => text.replace([' ', '-'], "").contains(w),
                ("turn", "you") => any(&["your turn"]),
                ("turn", "opp") => any(&["opponent"]),
                ("turn", "notyou") => any(&["other than your", "n't your turn", "not your turn"]),
                ("", w) => {
                    let w: String = w.chars().take_while(|c| c.is_alphabetic()).collect();
                    let stem = w.strip_suffix('y').unwrap_or(&w);
                    match w.as_str() {
                        "mv" => any(&["mana value"]),
                        "turn" | "entered" | "any" | "p" | "shares" | "chosen" => true,
                        "outlaw" => any(&["outlaw"]),
                        "dwarf" | "elf" | "wolf" | "werewolf" => any(&[&w, &w[..w.len() - 1]]),
                        _ => any(&[stem]),
                    }
                }
                _ => true,
            }
        }
    }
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
    for (key, w) in [
        ("ev", 2.0),
        ("cost", 1.5),
        ("kw", 1.0),
        ("pt", 1.0),
        ("rev", 1.0),
    ] {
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
    let maps: BTreeMap<&'static str, Vec<Option<usize>>> =
        theirs.iter().map(|(s, f)| (*s, align(ours, f))).collect();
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
        // An ability of ours that a source has nothing like: not compared, but it can be told.
        if !on("unaligned") {
            let says = (theirs.keys())
                .map(|s| {
                    let mut d = Diff {
                        missing: BTreeSet::new(),
                        extra: BTreeSet::new(),
                    };
                    if !pair.contains_key(s) {
                        d.extra.insert(a.kind.to_string());
                    }
                    (*s, (String::new(), Some(d)))
                })
                .collect();
            if let Some((rank, shared)) = judge(&says) {
                out.push(Lead {
                    rank,
                    face: ours.name.clone(),
                    idx: Some(i),
                    text: a.text.clone(),
                    facet: "ability".into(),
                    ours: a.kind.into(),
                    says,
                    shared,
                });
            }
        }
        for key in keys {
            if key == "?" {
                continue;
            }
            let mut says = BTreeMap::new();
            let split = by_the_words(a, pair.values().copied(), key);
            for (s, b) in &pair {
                let d = if split { None } else { compare(a, b, key) };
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
        let count = |f: &Face| {
            f.abs
                .iter()
                .filter(|a| a.kind == kind && !a.nested && !a.has("ev", "chapter"))
                .count()
        };
        let n = count(ours);
        // Abilities each source writes its own way: one for each mode chosen as it enters,
        // one for a whole Case, backup, a cost with "or".
        let odd = ours.abs.iter().any(|a| {
            let t = a.text.to_lowercase();
            [
                "solved",
                "max speed",
                "~ gains",
                "{t} or {",
                "enters, choose",
                "level ",
                "backup",
                "haunt",
            ]
            .iter()
            .any(|w| t.contains(w))
        });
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
        if let (false, Some((rank, shared))) = (odd, judge(&says)) {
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

#[cfg(test)]
mod tests {
    use super::super::facet::{turn, Feat};
    use super::*;

    const DIES: &str = "Whenever another creature you control dies, draw a card.";
    const OURS: [&str; 2] = ["creature", "ctrl:you"];
    const ANOTHER: [&str; 3] = ["creature", "ctrl:you", "other"];
    const ARTIFACT: [&str; 3] = ["artifact", "creature", "ctrl:you"];

    fn face(text: &str, flt: Feat) -> Face {
        let mut ab = Ab::new("triggered", false, text);
        ab.add("ev", "dies");
        ab.add("eff", "draw");
        ab.feat("flt", flt);
        Face::new("A card", vec![ab])
    }

    fn found(text: &str, ours: Feat, theirs: &[(&'static str, Feat)]) -> Option<(u8, String)> {
        let faces: Vec<_> = theirs
            .iter()
            .map(|(s, f)| (*s, face(text, f.clone())))
            .collect();
        let by = faces.iter().map(|(s, f)| (*s, f)).collect();
        let l = leads(&face(text, ours), &by, &mut Stats::default()).pop()?;
        let shared: Vec<String> = l.shared.into_iter().collect();
        Some((l.rank, shared.join(" ")))
    }

    fn flt(tokens: &[&str]) -> Feat {
        let mut f = Feat::none();
        for t in tokens {
            f.add(*t);
        }
        f
    }

    fn rank(theirs: &[(&'static str, &[&str])]) -> Option<u8> {
        let theirs: Vec<_> = theirs.iter().map(|(s, f)| (*s, flt(f))).collect();
        found(DIES, flt(&OURS), &theirs).map(|x| x.0)
    }

    #[test]
    fn two_unrelated_sources_make_a_lead_and_one_doesnt() {
        assert_eq!(rank(&[("forge", &ANOTHER), ("phase", &ANOTHER)]), Some(1));
        assert_eq!(rank(&[("forge", &ANOTHER), ("parun", &ANOTHER)]), Some(1));
        assert_eq!(rank(&[("forge", &ANOTHER), ("phase", &OURS)]), None);
        assert_eq!(rank(&[("forge", &ANOTHER)]), None);
    }

    #[test]
    fn mtgish_and_parun_have_one_vote() {
        assert_eq!(rank(&[("mtgish", &ANOTHER), ("parun", &ANOTHER)]), None);
        // Divided, they have none, but the lead can still be asked for.
        let divided: [(&'static str, &[&str]); 3] =
            [("forge", &ANOTHER), ("mtgish", &ANOTHER), ("parun", &OURS)];
        assert_eq!(rank(&divided), Some(3));
    }

    #[test]
    fn a_source_that_doesnt_know_only_says_what_it_has() {
        let text = "Whenever a creature you control dies, draw a card.";
        let with = |phase: Feat| {
            let theirs = [("forge", flt(&OURS)), ("phase", phase)];
            found(text, flt(&ANOTHER), &theirs)
        };
        let mut unsure = flt(&OURS);
        unsure.open = true;
        assert_eq!(with(flt(&OURS)), Some((1, "-other".into())));
        assert_eq!(with(unsure), None);
    }

    #[test]
    fn two_that_differ_from_us_and_each_other_are_of_rank_two() {
        let text = "Whenever another artifact creature you control dies, draw a card.";
        let theirs = [("forge", flt(&ANOTHER)), ("phase", flt(&ARTIFACT))];
        let (rank, shared) = found(text, flt(&OURS), &theirs).unwrap();
        assert_eq!((rank, shared.as_str()), (2, ""));
    }

    #[test]
    fn whose_turn_a_condition_means_is_told_apart() {
        let text = "During turns other than yours, draw a card.";
        let others = || turn("you").another_turn();
        assert_eq!(others(), turn("notyou"));
        let theirs = [("forge", others()), ("phase", others())];
        assert_eq!(found(text, others(), &theirs), None);
        let said = "+turn:notyou -turn:opp".into();
        assert_eq!(found(text, turn("opp"), &theirs), Some((1, said)));
    }
}

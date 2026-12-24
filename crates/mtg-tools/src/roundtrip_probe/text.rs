//! What a difference between the Oracle text and the rendering touches: a referent, a word
//! with rules weight, a quality, a number, the place of a condition, or only wording.

use super::align::Op;
use super::{Hit, Kind};

/// A word that carries no rules weight by itself: a difference made only of these is a
/// difference in wording.
const LIGHT: &[&str] = &[
    "a",
    "each",
    "of",
    "the",
    "to",
    "from",
    "in",
    "on",
    "with",
    "for",
    "that",
    "have",
    "do",
    "be",
    "is",
    "was",
    "this",
    "way",
    "where",
    "as",
    "at",
    "by",
    "or",
    "and",
    "then",
    "x",
    "equal",
    "number",
    "there",
    "total",
    "amount",
    "among",
    "it",
    "thatit",
    "that-object",
    "them",
    "they",
    "those",
    "itself",
    "~",
    "~it",
    "\"",
    "get",
    "gain",
    "become",
    "put",
    "whose",
    "who",
    "which",
    "many",
    "much",
    "any",
    "card",
    "also",
    "still",
    "so",
    "but",
    "would",
    "when",
    "while",
    "long",
    "following",
    "same",
    "result",
    "case",
    "s",
    "+",
    "one",
    "such",
    "though",
    "choice",
    "kind",
    "chosen",
    "choose",
    "both",
    "either",
    "been",
    "had",
];

/// A word whose loss (or invention) usually changes what a card does, the weight of that,
/// and the words that say the same thing: with one of those on the other side of the
/// difference it's probably only wording.
const HEAVY: &[(&str, f64, &[&str])] = &[
    ("unless", 10.0, &["if", "not"]),
    ("instead", 9.0, &["otherwise", "not"]),
    ("reveal", 8.0, &["revealed"]),
    ("may", 8.0, &["can", "up", "if", "optional"]),
    ("can't", 9.0, &["not", "cannot", "don't"]),
    (
        "not",
        6.0,
        &[
            "non", "can't", "without", "no", "unless", "isn't", "didn't", "fewer", "other", "less",
        ],
    ),
    ("only", 6.0, &["single", "exactly", "1"]),
    ("except", 5.0, &["other", "but", "not"]),
    ("until", 7.0, &["as", "this", "for", "during"]),
    ("next", 7.0, &["following"]),
    ("first", 6.0, &["1"]),
    ("random", 9.0, &[]),
    ("exactly", 8.0, &["equal"]),
    ("up", 8.0, &["any", "may"]),
    ("own", 7.0, &["owner"]),
    ("control", 7.0, &["controller", "your"]),
    (
        "if",
        6.0,
        &[
            "when",
            "as",
            "unless",
            "while",
            "whether",
            "such",
            "otherwise",
            "instead",
        ],
    ),
    ("shuffle", 8.0, &["random"]),
    ("tapped", 7.0, &["untap"]),
    ("untapped", 7.0, &["tapped"]),
    ("token", 6.0, &[]),
    ("nontoken", 8.0, &["token"]),
    ("target", 8.0, &["chosen", "it"]),
    ("additional", 6.0, &["more", "extra", "other", "plus"]),
    ("combat", 7.0, &["attacking", "attack", "blocking"]),
    ("activate", 6.0, &["activated", "activation"]),
    ("copy", 6.0, &["copied"]),
    ("destroy", 7.0, &["destroyed", "die"]),
    ("exile", 7.0, &["exiled"]),
    ("sacrifice", 7.0, &["sacrificed"]),
    ("discard", 7.0, &["discarded"]),
    ("draw", 7.0, &["drawn", "drew"]),
    ("graveyard", 7.0, &["dy", "die", "destroyed", "milled"]),
    ("hand", 7.0, &["draw"]),
    ("library", 7.0, &["top", "bottom", "search", "mill"]),
    ("exiled", 5.0, &["exile", "it", "thatit"]),
    ("battlefield", 5.0, &["enter", "permanent", "creature"]),
    ("stack", 6.0, &["spell"]),
];

fn is_self(t: &str) -> bool {
    matches!(t, "~" | "~it" | "itself")
}

fn is_other_object(t: &str) -> bool {
    matches!(t, "it" | "thatit" | "that-object")
}

fn is_object(t: &str) -> bool {
    is_self(t) || is_other_object(t)
}

fn is_number(t: &str) -> bool {
    t.parse::<u32>().is_ok()
        || t.starts_with(['+', '-']) && t.len() > 1 && t.contains(|c: char| c.is_ascii_digit())
}

/// One word for the forms of a word, so that a form on each side isn't a difference.
fn canon(t: &str) -> String {
    let t = t.trim_end_matches("'s");
    match t {
        "dies" | "dy" | "died" => "die".into(),
        "drawn" | "drew" => "draw".into(),
        "less" | "fewer" | "lesser" => "less".into(),
        "greater" | "more" => "more".into(),
        "cannot" => "can't".into(),
        "isn't" | "don't" | "didn't" | "wasn't" | "doesn't" | "no" => "not".into(),
        "you" | "your" => "you".into(),
        "controller" | "controlled" => "control".into(),
        "owner" | "owned" => "own".into(),
        _ => {
            for suf in ["ed", "ing", "e"] {
                if let Some(s) = t.strip_suffix(suf).filter(|s| s.len() > 3) {
                    return s.trim_end_matches('e').to_string();
                }
            }
            t.to_string()
        }
    }
}

/// A run of steps in one of the texts only, with the words before and after it. Two runs
/// with one pronoun between them are one ("[-~] it [+that creature]": which of the two the
/// alignment kept says nothing).
struct Region {
    dropped: Vec<String>,
    added: Vec<String>,
    before: String,
    after: String,
}

fn regions(ops: &[Op]) -> Vec<Region> {
    let mut out = Vec::new();
    let mut i = 0;
    let ctx = |r: std::ops::Range<usize>| {
        ops[r]
            .iter()
            .filter_map(|o| match o {
                Op::Same(t, _) => Some(t.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    while i < ops.len() {
        if matches!(ops[i], Op::Same(..)) {
            i += 1;
            continue;
        }
        let s = i;
        let (mut dropped, mut added) = (Vec::new(), Vec::new());
        while i < ops.len() {
            match &ops[i] {
                Op::Oracle(t) => dropped.push(t.clone()),
                Op::Rendered(t) => added.push(t.clone()),
                Op::Same(t, u) => {
                    let joins = (is_self(t) || is_other_object(t))
                        && match ops.get(i + 1) {
                            Some(Op::Oracle(n)) => dropped.is_empty() && is_object(n),
                            Some(Op::Rendered(n)) => added.is_empty() && is_object(n),
                            _ => false,
                        };
                    if !joins {
                        break;
                    }
                    dropped.push(t.clone());
                    added.push(u.clone());
                }
            }
            i += 1;
        }
        out.push(Region {
            dropped,
            added,
            before: ctx(s.saturating_sub(4)..s),
            after: ctx(i..(i + 3).min(ops.len())),
        });
    }
    out
}

/// The words of `side` left after pairing each with one of the same form on the other
/// side, anywhere in the ability (a word that moved isn't lost).
fn net(side: &[&String], other: &[&String]) -> Vec<bool> {
    let mut left: Vec<String> = other.iter().map(|t| canon(t)).collect();
    side.iter()
        .map(|t| match left.iter().position(|x| *x == canon(t)) {
            Some(p) => {
                left.swap_remove(p);
                false
            }
            None => true,
        })
        .collect()
}

/// The hits in one aligned ability, and how much of it differs besides them (the more, the
/// likelier another wording).
pub fn classify(ops: &[Op]) -> (Vec<Hit>, f64) {
    let rs = regions(ops);
    let all_d: Vec<&String> = rs.iter().flat_map(|r| &r.dropped).collect();
    let all_a: Vec<&String> = rs.iter().flat_map(|r| &r.added).collect();
    let nd = net(&all_d, &all_a);
    let na = net(&all_a, &all_d);
    let same = ops.iter().filter(|o| matches!(o, Op::Same(..))).count();
    if !all_d.is_empty() && same * 4 < same + all_d.len() {
        // Nothing much of the ability is in the rendering: a renderer gap, or an ability
        // left out.
        let mut h = Hit::new(Kind::Missing, 7.0, words(&all_d), words(&all_a));
        h.word = "ability left out".into();
        return (vec![h], 0.0);
    }
    let elsewhere = |list: &[&str], side: &[&String]| {
        side.iter()
            .any(|t| list.contains(&t.as_str()) || list.contains(&canon(t).as_str()))
    };
    let mut hits = Vec::new();
    let mut light = 0;
    let (mut di, mut ai) = (0, 0);
    for r in &rs {
        let d: Vec<(&str, bool)> = r
            .dropped
            .iter()
            .zip(&nd[di..])
            .map(|(t, n)| (t.as_str(), *n))
            .collect();
        let a: Vec<(&str, bool)> = r
            .added
            .iter()
            .zip(&na[ai..])
            .map(|(t, n)| (t.as_str(), *n))
            .collect();
        di += r.dropped.len();
        ai += r.added.len();
        let d_text = words(&r.dropped.iter().collect::<Vec<_>>());
        let a_text = words(&r.added.iter().collect::<Vec<_>>());
        let span = format!("{} [{d_text}] {}", r.before, r.after)
            .trim()
            .to_string();
        let next = r.after.split(' ').next().unwrap_or("").to_string();
        let mut hit = |kind, w: f64, word: &str| {
            let mut h = Hit::new(kind, w, span.clone(), a_text.clone());
            h.word = word.to_string();
            h.idiom = format!("{word}|{d_text}|{a_text}|{next}");
            hits.push(h);
        };
        let has = |v: &[(&str, bool)], f: &dyn Fn(&str) -> bool| v.iter().any(|(t, _)| f(t));
        let is = |v: &[(&str, bool)], w: &str| v.iter().any(|(t, _)| *t == w);
        let net_has =
            |v: &[(&str, bool)], f: &dyn Fn(&str) -> bool| v.iter().any(|(t, n)| *n && f(t));

        // Which object: "it" where the ability has the object itself, or the reverse.
        let names_self = |t: &str| t == "~" || t == "~it";
        if has(&d, &is_other_object) && has(&a, &names_self) && !has(&d, &is_self) {
            hit(Kind::Referent, 10.0, "it -> ~");
        } else if has(&d, &names_self) && has(&a, &is_other_object) && !has(&a, &is_self) {
            hit(Kind::Referent, 8.0, "~ -> it");
        } else if is(&d, "thatit") && is(&a, "itself") {
            hit(Kind::Referent, 9.0, "that -> itself");
        } else if d.len() == a.len()
            && d.iter()
                .zip(&a)
                .any(|((d, _), (a, _))| (is_self(d) || *d == "it") && *a == "that-object")
        {
            // (`that-object`: another object, where the text's last one is ~.)
            hit(Kind::Referent, 8.0, "it -> another object");
        } else if d_text == "it"
            && a.len() > 1
            && has(&a, &|t| matches!(t, "enchanted" | "equipped"))
        {
            hit(Kind::Referent, 5.0, "it -> the attached permanent");
        }

        // Which player: "your" where the ability has any player's, or the reverse.
        let you = |t: &str| matches!(t, "you" | "your");
        let player = |t: &str| matches!(t, "player" | "opponent");
        let someone = |t: &str| player(t) || matches!(t, "it" | "a" | "each" | "thatit");
        if net_has(&d, &you) && !has(&a, &you) {
            let w = if has(&a, &someone) { 8.0 } else { 6.5 };
            hit(Kind::Player, w, "you left out");
        } else if net_has(&a, &you) && !has(&d, &you) {
            let w = if has(&d, &someone) { 8.0 } else { 4.0 };
            hit(Kind::Player, w, "you added");
        } else if net_has(&d, &player) {
            hit(Kind::Player, 5.5, "player left out");
        }

        // A whole phrase the rendering doesn't have, with nothing in its place.
        let lost = d.iter().filter(|(_, n)| *n).count();
        if a.is_empty() && lost >= 3 && lost * 4 >= d.len() * 3 {
            hit(Kind::Clause, 8.5, "phrase left out");
        }

        // Words.
        for (side, other_side, left_out) in [(&d, &all_a, true), (&a, &all_d, false)] {
            for (i, (t, n)) in side.iter().enumerate() {
                if !*n {
                    continue;
                }
                let t = *t;
                let f = if left_out { 1.0 } else { 0.8 };
                let word = format!("{t} {}", if left_out { "left out" } else { "added" });
                if t == "other" {
                    hit(
                        Kind::Other,
                        f * other_weight(r, i, left_out, other_side),
                        &word,
                    );
                } else if let Some((_, w, syn)) = HEAVY.iter().find(|(h, ..)| *h == t) {
                    let face = t == "up" && i > 0 && side[i - 1].0 == "face";
                    // ("If that target is a creature": "if it is a creature".)
                    let that_target = t == "target" && i > 0 && side[i - 1].0 == "that";
                    let w = if elsewhere(syn, other_side) || face || that_target {
                        w * 0.35
                    } else {
                        *w
                    };
                    hit(Kind::Clause, w * f, &word);
                } else if is_number(t) {
                    let syn = elsewhere(&["x", "a", "single", "many"], other_side);
                    hit(Kind::Quantity, if syn { 1.5 } else { 6.0 * f }, &word);
                } else if you(t) || player(t) {
                } else if LIGHT.contains(&t) {
                    light += 1;
                } else {
                    let neg = t.strip_prefix("non-").or_else(|| t.strip_prefix("non"));
                    let syn = neg.is_some_and(|q| elsewhere(&[q, "not"], other_side));
                    hit(Kind::Quality, if syn { 1.0 } else { 5.5 * f }, &word);
                }
            }
        }
        if is(&d, "each") && is(&a, "a") || is(&d, "a") && is(&a, "each") {
            hit(Kind::Quantity, 7.0, "each / a");
        }
        if is(&d, "x") && !is(&a, "x") && (is(&a, "any") || !elsewhere(&["x", "number"], &all_a)) {
            hit(Kind::Quantity, 7.5, "x left out");
        }
        // Something added that says what kind of object.
        if d.is_empty() && matches!(a_text.as_str(), "card" | "spell" | "permanent" | "token") {
            hit(Kind::Quality, 5.0, &format!("{a_text} added"));
        }
        // A phrase that is elsewhere in the rendering: another place can be another scope.
        if a.is_empty() && lost == 0 && !d.is_empty() {
            const SCOPE: &[&str] = &["if", "unless", "until", "instead", "shuffle", "may", "next"];
            let w = if d.iter().any(|(t, _)| SCOPE.contains(t)) {
                4.0
            } else if d.len() >= 3 {
                3.0
            } else {
                1.0
            };
            hit(Kind::Scope, w, "phrase moved");
        }
    }
    let noise = 3.0 * (rs.len().saturating_sub(1)) as f64 + 0.5 * light as f64;
    (hits, noise)
}

/// The weight of an "other" only one side has.
fn other_weight(r: &Region, i: usize, left_out: bool, other_side: &[&String]) -> f64 {
    let side = if left_out { &r.dropped } else { &r.added };
    let next = side
        .get(i + 1)
        .map_or_else(|| r.after.split(' ').next().unwrap_or(""), |s| s.as_str());
    let before = |w: &str| i > 0 && side[i - 1] == w;
    // "Draw another card": one more, not one other than something.
    if left_out && matches!(next, "card" | "counter" | "poison" | "+1/+1") {
        return 2.5;
    }
    // "The other creature", "each other": the one of two that isn't named.
    if before("the") || before("each") && r.after.is_empty() || r.before.ends_with("fight") {
        return 2.5;
    }
    // "Loses all other abilities" for "loses all abilities and has ...".
    if next == "ability" {
        return 2.5;
    }
    let says_so = |t: &&String| {
        matches!(t.as_str(), "not" | "except" | "than" | "different") || t.starts_with("non")
    };
    if other_side.iter().any(says_so) {
        return 3.0;
    }
    9.0
}

fn words(v: &[&String]) -> String {
    v.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(" ")
}

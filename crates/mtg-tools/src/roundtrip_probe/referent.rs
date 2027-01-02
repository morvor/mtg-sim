//! Words for objects the round trip can't tell apart: it reads "that creature", "it" and
//! "them" alike, accepts the object itself (`~it`) or another object (`it`) for the text's
//! "it", and doesn't know what "another" is other than, so an ability the parser bound to the
//! wrong object can still pass.
//!
//! * [`pronouns`] uses the alignment, which says what the rendering has for each "it" of the
//!   text, and looks for the nearest thing the text names before it;
//! * [`that_noun`] checks "that land", "that spell", ...: something the ability refers to
//!   must be able to be one;
//! * [`another`] looks for "another [type]" as other than a source that can't be one;
//! * [`plural`] looks for "they" and "those creatures" as only the last of several targets.

use super::align::Op;
use super::{Hit, Kind};
use crate::forge_compare::tree::{to_node, Node};
use mtg_engine::card::CardDef;
use regex::Regex;
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// The nouns that name an object.
const NOUNS: &[&str] = &[
    "creature",
    "permanent",
    "card",
    "artifact",
    "enchantment",
    "land",
    "planeswalker",
    "spell",
    "token",
    "equipment",
    "aura",
    "vehicle",
    "battle",
    "artifact-creature",
    "enchantment-creature",
    "land-creature",
];

/// What starts a noun phrase that names a new object.
const DETERMINERS: &[&str] = &["a", "target", "other", "1", "each", "2", "3", "x"];

/// Words before a determiner whose object isn't what the next pronoun means ("becomes the
/// target of a spell", "sacrifice a creature. If you do, it gets ...").
const BACKGROUND: &[&str] = &["of", "sacrifice", "discard", "attack", "block", "for"];

/// Verbs of an instruction to the pronoun ("it gains", "it deals"). (Not "it is", "it has"
/// and "it attacks", which describe what was just said: "if it's a land card".)
const VERBS: &[&str] = &[
    "deal", "gain", "get", "can't", "do", "lose", "become", "fight", "phase", "enter",
];

/// Words before `~` that make it part of another noun phrase ("a card exiled with ~").
const PREPOSITIONS: &[&str] = &["with", "named", "from", "of", "than", "by", "exert"];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Who {
    Itself,
    Other,
    /// The object itself as what a trigger is about: "it" can be either.
    Subject,
}

/// The pronouns of an aligned ability whose compiled referent isn't the nearest object the
/// text names before them. `elsewhere`: the ability refers to an object besides itself.
pub fn pronouns(ops: &[Op], elsewhere: bool) -> Vec<Hit> {
    let mut hits = Vec::new();
    // The Oracle words, and what the rendering has for each.
    let words: Vec<(&str, Option<&str>)> = ops
        .iter()
        .filter_map(|o| match o {
            Op::Same(o, r) => Some((o.as_str(), Some(r.as_str()))),
            Op::Oracle(o) => Some((o.as_str(), None)),
            Op::Rendered(_) => None,
        })
        .collect();
    let word = |i: usize| words.get(i).map_or("", |x| x.0);
    let mut last: Option<(usize, Who)> = None;
    for (i, (w, r)) in words.iter().enumerate() {
        let before = if i > 0 { word(i - 1) } else { "" };
        match *w {
            // A quoted ability is another object's.
            "\"" => last = None,
            "~" if matches!(before, "when" | "whenever") => last = Some((i, Who::Subject)),
            // ("If ~ was kicked, they get ...".)
            "~" if before == "if" || PREPOSITIONS.contains(&before) => {}
            "~" => last = Some((i, Who::Itself)),
            "thatit" => last = Some((i, Who::Other)),
            "it" => {
                let who = match r {
                    Some("~" | "~it") => Who::Itself,
                    Some("it" | "thatit" | "that-object") => Who::Other,
                    _ => continue,
                };
                let next = word(i + 1);
                // ("Exert ~ as it attacks", "when ~ enters, if it was kicked": not named
                // again, and the renderer's "it" can be the object itself there.)
                if !VERBS.contains(&next) {
                    if who == Who::Itself {
                        last = Some((i, who));
                    }
                    continue;
                }
                let differs = |n: Who| n != who && n != Who::Subject;
                if let Some((at, _)) = last
                    .filter(|(_, n)| differs(*n))
                    .filter(|_| who == Who::Itself || elsewhere)
                {
                    let text = (at.saturating_sub(3)..(i + 5).min(words.len()))
                        .map(word)
                        .collect::<Vec<_>>()
                        .join(" ");
                    let (weight, ast) = match who {
                        Who::Other => (8.0, "another object"),
                        _ => (7.0, "~"),
                    };
                    let mut h = Hit::new(Kind::Pronoun, weight, text, ast.into());
                    h.word = format!("it {next}");
                    h.idiom = format!("{}|{ast}|{}", h.word, word(at + 1));
                    hits.push(h);
                }
                last = Some((i, who));
            }
            n if NOUNS.contains(&n) => {
                let from = i.saturating_sub(4);
                let named = |k: usize| {
                    DETERMINERS.contains(&word(k)) && !(k > 0 && BACKGROUND.contains(&word(k - 1)))
                };
                if (from..i).any(named) {
                    last = Some((i, Who::Other));
                }
            }
            _ => {}
        }
    }
    hits
}

/// Whether an ability's effect refers to an object other than the one it's on.
pub fn refers_elsewhere(kind: &Node) -> bool {
    let about_itself = kind
        .payload()
        .and_then(|a| a.field("trigger"))
        .is_some_and(|t| {
            let mut this = false;
            t.walk(&mut |x| {
                this |= matches!(
                    x,
                    Node::Variant {
                        variant: "This" | "IsThis" | "Source",
                        ..
                    }
                );
                true
            });
            this
        });
    let mut found = false;
    kind.walk(&mut |x| {
        if let Node::Variant {
            ty: "Sel", variant, ..
        } = x
        {
            found |= match *variant {
                "This" | "None" | "Players" | "TriggerPlayer" => false,
                "TriggerObject" | "TriggerLki" | "TriggerSpell" => !about_itself,
                _ => true,
            };
        }
        true
    });
    found
}

/// What the objects matching a compiled filter, or a trigger's event, can be called.
fn nouns_of(n: &Node) -> BTreeSet<&'static str> {
    let mut out = BTreeSet::new();
    n.walk(&mut |x| {
        if let Node::Variant {
            variant, payload, ..
        } = x
        {
            match *variant {
                "Not" => return false,
                "Type" => {
                    if let Node::Variant { variant: t, .. } = payload.as_ref() {
                        let t = t.to_lowercase();
                        out.extend(NOUNS.iter().filter(|w| **w == t));
                    }
                }
                "Card" | "InZone" => {
                    out.insert("card");
                }
                v if v.contains("Spell") => {
                    out.insert("spell");
                }
                _ => {}
            }
        }
        true
    });
    out
}

/// "that land", "that spell", ... of an ability in which nothing referred to can be called
/// that: every object its effect refers to is a target or the triggering object, and each
/// of those is of another kind.
pub fn that_noun(def: &CardDef) -> Vec<Hit> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        Regex::new(r"\bthat (creature|card|artifact|enchantment|land|planeswalker|spell)\b")
            .unwrap()
    });
    let mut hits = Vec::new();
    for a in def.faces.iter().flat_map(|f| &f.chars.abilities) {
        let text = a.text.to_lowercase();
        if !r.is_match(&text) {
            continue;
        }
        let kind = to_node(&a.kind);
        let Some(called) = referents(&kind) else {
            continue;
        };
        for m in r.captures_iter(&text) {
            let noun = m.get(1).map_or("", |x| x.as_str());
            if called.contains(noun) {
                continue;
            }
            let (s, e) = (m.get(0).unwrap().start(), m.get(0).unwrap().end());
            let ctx = |t: &str, n: usize, back: bool| {
                let w: Vec<&str> = t.split_whitespace().collect();
                let r = if back {
                    w.len().saturating_sub(n)..w.len()
                } else {
                    0..n.min(w.len())
                };
                w[r].join(" ")
            };
            let mut h = Hit::new(
                Kind::Referent,
                9.0,
                format!(
                    "{} [{}] {}",
                    ctx(&text[..s], 5, true),
                    &text[s..e],
                    ctx(&text[e..], 4, false)
                ),
                format!(
                    "refers only to: {}",
                    called.iter().copied().collect::<Vec<_>>().join(", ")
                ),
            );
            h.word = format!("that {noun}");
            h.idiom = h.word.clone();
            hits.push(h);
            break;
        }
    }
    hits
}

/// What the objects an ability's effect refers to can be called, or `None` if it refers to
/// one that can't be told from the ability (a stored or linked object, a custom behavior)
/// or to none.
fn referents(kind: &Node) -> Option<BTreeSet<&'static str>> {
    let ability = match kind {
        Node::Variant {
            variant: "Triggered" | "Activated" | "Spell",
            payload,
            ..
        } => payload,
        _ => return None,
    };
    let body = ability.field("body")?;
    let targets: Vec<&Node> = match body.field("targets")? {
        Node::Seq(v) => v.iter().collect(),
        _ => return None,
    };
    let mut out = BTreeSet::new();
    let (mut known, mut any) = (true, false);
    body.walk(&mut |x| {
        let Node::Variant {
            ty,
            variant,
            payload,
        } = x
        else {
            return true;
        };
        if variant.contains("Custom") || variant.contains("Procedure") {
            known = false;
        }
        if *ty != "Sel" {
            return true;
        }
        match *variant {
            "This" | "None" | "Players" | "TriggerPlayer" | "All" | "TopOfLibrary" => {}
            "Target" => {
                let slot = match payload.as_ref() {
                    Node::Int(i) => targets.get(*i as usize),
                    _ => None,
                };
                match slot.and_then(|t| t.field("what")) {
                    Some(Node::Variant {
                        variant: "AnyTarget",
                        ..
                    }) => {
                        any = true;
                        out.extend(["creature", "planeswalker"]);
                    }
                    Some(Node::Variant {
                        variant: "Player", ..
                    }) => {}
                    Some(w) => {
                        any = true;
                        let n = nouns_of(w);
                        known &= !n.is_empty();
                        // (An object that has moved is "that card".)
                        out.extend(n);
                        out.insert("card");
                    }
                    None => known = false,
                }
            }
            "TriggerObject" | "TriggerLki" | "TriggerSpell" => {
                any = true;
                let n = ability.field("trigger").map(nouns_of).unwrap_or_default();
                known &= !n.is_empty();
                out.extend(n);
                out.insert("card");
            }
            _ => known = false,
        }
        true
    });
    (known && any).then_some(out)
}

/// "Another [type]" and "other [type]s" compiled as other than the object the ability is
/// on, where that can't be what they mean: the object has none of the types they name, or
/// the ability works on the battlefield and they are cards in a graveyard. (What they set
/// apart is then something else the ability mentions.)
pub fn another(def: &CardDef) -> Vec<Hit> {
    let mut hits = Vec::new();
    for f in &def.faces {
        let own = format!("{:?}", f.chars.card_types).to_lowercase();
        for a in &f.chars.abilities {
            let kind = to_node(&a.kind);
            // Only an ability about an object of its own: a trigger, or one with targets.
            let about = kind
                .payload()
                .is_some_and(|x| x.field("trigger").is_some_and(|t| !nouns_of(t).is_empty()));
            let on_battlefield = kind
                .payload()
                .and_then(|x| x.field("zone"))
                .is_some_and(|z| matches!(z.variant(), Some((_, "Battlefield"))));
            if !about {
                continue;
            }
            let mut found: Option<&'static str> = None;
            kind.walk(&mut |x| {
                let Node::Variant {
                    ty: "Filter",
                    variant: "And",
                    payload,
                } = x
                else {
                    return true;
                };
                let Node::Seq(v) = payload.as_ref() else {
                    return true;
                };
                if !v.iter().any(|y| {
                    matches!(
                        y,
                        Node::Variant {
                            variant: "Other",
                            ..
                        }
                    )
                }) {
                    return true;
                }
                let types: BTreeSet<_> = v
                    .iter()
                    .filter(|y| {
                        matches!(
                            y,
                            Node::Variant {
                                variant: "Type" | "Or",
                                ..
                            }
                        )
                    })
                    .flat_map(nouns_of)
                    .collect();
                let mut graveyard = false;
                for y in v {
                    y.walk(&mut |z| {
                        graveyard |= matches!(
                            z,
                            Node::Variant {
                                variant: "Graveyard",
                                ..
                            }
                        );
                        true
                    });
                }
                if !types.is_empty() && !types.iter().any(|t| own.contains(t)) {
                    found = Some("other than the object itself, which isn't one");
                } else if graveyard && on_battlefield {
                    found = Some("other than the object itself, which isn't in a graveyard");
                }
                true
            });
            if let Some(ast) = found {
                let mut h = Hit::new(Kind::Other, 8.0, a.text.replace('\n', " "), ast.into());
                h.word = "another".into();
                hits.push(h);
            }
        }
    }
    hits
}

/// "They", "them" and "those creatures" of an ability with several targets named one by
/// one, where an instruction after the first is about only the last of them.
pub fn plural(def: &CardDef) -> Vec<Hit> {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = R.get_or_init(|| {
        Regex::new(r"(?i)\b(they|them|those (creatures|permanents|cards|lands|artifacts))\b")
            .unwrap()
    });
    let mut hits = Vec::new();
    for a in def.faces.iter().flat_map(|f| &f.chars.abilities) {
        let Some(m) = r.find(&a.text) else { continue };
        to_node(&a.kind).walk(&mut |x| {
            let Some(Node::Seq(targets)) = x.field("targets") else {
                return true;
            };
            let object = |t: &Node| {
                t.field("what")
                    .is_some_and(|w| matches!(w.variant(), Some((_, "Object"))))
            };
            let single = |t: &Node| {
                t.field("max")
                    .and_then(Node::payload)
                    .is_some_and(|n| n.as_int() == Some(1))
            };
            let Some(effect) = x.field("effect") else {
                return true;
            };
            if targets.len() < 2 || !targets.iter().all(|t| object(t) && single(t)) {
                return true;
            }
            let steps: Vec<BTreeSet<i64>> = match effect.payload() {
                Some(Node::Seq(v)) => v.iter().map(slots).collect(),
                _ => return true,
            };
            let last = targets.len() as i64 - 1;
            let about_last = steps.last().is_some_and(|s| s.iter().copied().eq([last]));
            // (Every target is named before: the last step isn't the last target's own.)
            let named = steps[..steps.len().saturating_sub(1)]
                .iter()
                .any(|s| s.contains(&last));
            if about_last && named {
                let mut h = Hit::new(
                    Kind::Pronoun,
                    8.0,
                    a.text.replace('\n', " "),
                    format!("only target {} of {}", last + 1, targets.len()),
                );
                h.word = m.as_str().to_string();
                hits.push(h);
            }
            true
        });
    }
    hits
}

/// The target slots an instruction names.
fn slots(n: &Node) -> BTreeSet<i64> {
    let mut out = BTreeSet::new();
    n.walk(&mut |x| {
        if let Node::Variant {
            ty: "Sel",
            variant: "Target",
            payload,
        } = x
        {
            out.extend(payload.as_int());
        }
        true
    });
    out
}

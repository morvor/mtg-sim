//! Comparing the text of an ability or option as a scenario words it with the engine's:
//! sources quote the beginning of a rule text in their own wording ("{this}" for the
//! object itself, an older Oracle text).

use mtg_engine::ability::{AbilityDef, AbilityKind};
use mtg_engine::game::Game;
use mtg_engine::object::{ObjKind, StackKind, Zone};
use mtg_engine::types::ObjectId;

/// What an object calls itself, in the wordings met.
const SELF: &[&str] = &[
    "{this}",
    "{source}",
    "this creature",
    "this artifact",
    "this enchantment",
    "this land",
    "this permanent",
    "this aura",
    "this equipment",
    "this vehicle",
    "this saga",
    "this planeswalker",
    "this token",
    "this spell",
    "this card",
    "this class",
    "this case",
    "this room",
    "this spacecraft",
];

/// `s` in lower case, without reminder text, with `~` for the object itself (named `names`)
/// and one space between words.
pub fn plain(s: &str, names: &[&str]) -> String {
    let mut out = String::new();
    let mut depth = 0;
    let s = unmarked(s);
    for c in s.chars() {
        match c {
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            _ if depth > 0 => {}
            '\u{2212}' | '\u{2013}' | '\u{2014}' => out.push('-'),
            '\u{2019}' => out.push('\''),
            '[' | ']' | '"' | '\u{2022}' => {}
            _ => out.extend(c.to_lowercase()),
        }
    }
    for n in names.iter().filter(|n| !n.is_empty()) {
        let n = n.to_lowercase();
        out = out.replace(&n, "~");
        // A legendary object's short name.
        if let Some((short, _)) = n.split_once(',') {
            out = out.replace(short, "~");
        }
    }
    for w in SELF {
        out = out.replace(w, "~");
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Text as sources that show it in HTML write it, without the markup.
fn unmarked(s: &str) -> String {
    if !s.contains(['&', '<']) {
        return s.to_string();
    }
    let mut s = s
        .replace("&mdash;", "\u{2014}")
        .replace("&ndash;", "\u{2013}");
    s = s
        .replace("&bull;", "")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&");
    for tag in ["<i>", "</i>", "<b>", "</b>", "<br>", "<br/>"] {
        s = s.replace(tag, "");
    }
    s
}

/// How well `want`, the beginning of a text, fits `have` (both [`plain`]): 0 if it
/// doesn't, otherwise more for a closer fit.
pub fn fit(want: &str, have: &str) -> u32 {
    if want.is_empty() || have.is_empty() {
        return 0;
    }
    if have == want {
        return 100;
    }
    if have.starts_with(want) {
        return 90;
    }
    // "Equip" for "equip {2}" fits above; the other way round, the source quotes more.
    if want.starts_with(have) {
        return 80;
    }
    // An activated ability by its cost.
    if let (Some((a, x)), Some((b, y))) = (want.split_once(':'), have.split_once(':')) {
        if cost_key(a) == cost_key(b) {
            let common = common_words(x, y);
            return 40 + common.min(30);
        }
        return 0;
    }
    // The same beginning, worded a little differently after it.
    let words = want.split(' ').count() as u32;
    let common = common_words(want, have);
    if common >= 4 && common * 3 >= words * 2 {
        return 20 + common.min(15);
    }
    if have.contains(want) && want.len() >= 4 {
        return 15;
    }
    0
}

fn cost_key(c: &str) -> String {
    c.chars()
        .filter(|c| c.is_alphanumeric() || "+-~".contains(*c))
        .collect()
}

/// How many words two texts begin with in common.
fn common_words(a: &str, b: &str) -> u32 {
    let clean = |w: &str| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
    a.split_whitespace()
        .zip(b.split_whitespace())
        .take_while(|(x, y)| clean(x) == clean(y))
        .count() as u32
}

/// The best fit of `want` among `texts` (each with the names of its object): its index.
pub fn best<'a>(want: &str, texts: impl Iterator<Item = (String, Vec<&'a str>)>) -> Option<usize> {
    let mut found: Option<(u32, usize)> = None;
    for (i, (t, names)) in texts.enumerate() {
        let f = fit(&plain(want, &names), &plain(&t, &names));
        if f > 0 && found.is_none_or(|(b, _)| f > b) {
            found = Some((f, i));
        }
    }
    found.map(|(_, i)| i)
}

/// An ability's text.
pub fn ability(a: &AbilityDef) -> String {
    texts(a).into_iter().next().unwrap_or_default()
}

/// The ways sources write an ability: its text, a keyword with its cost ("Equip {2}"), the
/// ability a keyword means by its cost ("{2}: ...").
pub fn texts(a: &AbilityDef) -> Vec<String> {
    let mut out = Vec::new();
    let (name, cost) = match &a.kind {
        AbilityKind::Keyword(k) => {
            let name = match &k.text {
                Some(t) if !t.is_empty() => t.to_string(),
                _ => k.kind.name().to_string(),
            };
            (name, k.cost.as_ref())
        }
        AbilityKind::Activated(x) => (a.text.to_string(), Some(&x.cost)),
        _ => (String::new(), None),
    };
    let costed = a.text.contains('{');
    if !a.text.is_empty() && (costed || cost.is_none_or(|c| c.mana.is_none())) {
        out.push(a.text.to_string());
    }
    if let Some(m) = cost.and_then(|c| c.mana.as_ref()).filter(|_| !costed) {
        out.push(format!("{name} {m}"));
        out.push(format!("{m}: {name}"));
    }
    if out.is_empty() {
        out.push(name);
    }
    out
}

/// The closest [`fit`] of `want` among an ability's ways of being written.
pub fn ability_fit(want: &str, a: &AbilityDef, name: &str) -> u32 {
    let w = plain(want, &[name]);
    texts(a)
        .iter()
        .map(|t| fit(&w, &plain(t, &[name])))
        .max()
        .unwrap_or(0)
}

/// `want` as a line of the card's printed text goes on after an ability word ("Parley —").
pub fn after_ability_word(want: &str, printed: &str) -> Option<String> {
    let w = plain(want, &[]);
    let word = w
        .split(" -")
        .next()
        .unwrap_or(&w)
        .trim_end_matches('-')
        .trim()
        .to_string();
    if word.is_empty() || word.contains(['{', ':']) {
        return None;
    }
    printed.lines().find_map(|l| {
        let (a, rest) = l.split_once(" \u{2014} ")?;
        (a.to_lowercase() == word).then(|| rest.to_string())
    })
}

/// The Oracle text of an object's card (or what's printed on a token), all faces.
pub fn printed(g: &Game, id: ObjectId) -> String {
    match &g.obj(id).card {
        Some(c) => c
            .faces
            .iter()
            .map(|f| f.chars.rules_text.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
        None => String::new(),
    }
}

/// Whether `want` is what a spell was cast as: "Cast Shock", the card of a face-down spell
/// (its caster knows it).
pub fn is_spell(g: &Game, id: ObjectId, want: &str) -> bool {
    let o = g.obj(id);
    let n = want.strip_prefix("Cast ").unwrap_or(want);
    let n = n.strip_prefix("fused ").unwrap_or(n);
    let card = |c: &std::sync::Arc<mtg_engine::card::CardDef>| c.name.eq_ignore_ascii_case(n);
    o.zone == Zone::Stack
        && o.kind != ObjKind::StackAbility
        && (o.chars.has_name(n)
            || o.chars.name.eq_ignore_ascii_case(n)
            || (o.face_down && o.card.as_ref().is_some_and(card)))
}

/// Whether an ability on the stack that has no text of its own (a delayed triggered ability,
/// one a keyword means) comes from printed text `want` is from: "At the beginning", "Paradigm".
pub fn printed_for(g: &Game, id: ObjectId, want: &str) -> bool {
    let Some(
        StackKind::Activated { source, ability: a } | StackKind::Triggered { source, ability: a },
    ) = g.obj(id).stack.as_ref().map(|s| &s.kind)
    else {
        return false;
    };
    let name = g.obj(*source).chars.name.to_string();
    let w = plain(want, &[&name]);
    matches!(ability(a).as_str(), "" | "delayed trigger")
        && !w.is_empty()
        && plain(&printed(g, *source), &[&name]).contains(&w)
}

/// The text a scenario names an object on the stack by: "Cast Shock", or the ability's.
pub fn stack_object(g: &Game, id: ObjectId) -> (String, String) {
    let o = g.obj(id);
    match o.stack.as_ref().map(|s| &s.kind) {
        Some(StackKind::Activated { source, ability: a })
        | Some(StackKind::Triggered { source, ability: a }) => {
            (ability(a), g.obj(*source).chars.name.to_string())
        }
        _ => (format!("Cast {}", o.chars.name), o.chars.name.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wordings_of_the_same_ability_fit() {
        let f = |a: &str, b: &str, n: &str| fit(&plain(a, &[n]), &plain(b, &[n]));
        assert_eq!(
            f(
                "{T}: {this} deals 1 damage to any target",
                "{T}: This creature deals 1 damage to any target. (Reminder.)",
                "Some Pinger"
            ),
            90
        );
        assert_eq!(f("Equip", "Equip {2}", "Some Sword"), 90);
        assert!(
            f(
                "{1}, Sacrifice {this}: Draw",
                "{1}, Sacrifice Foo: You draw a card",
                "Foo, Bar"
            ) > 0
        );
        assert_eq!(f("{T}: Add {G}", "{T}, Pay 1 life: Add {G}", "X"), 0);
        assert_eq!(f("+1: Draw", "\u{2212}1: Draw a card", "X"), 0);
        assert!(f("-1: Draw", "[\u{2212}1]: Draw a card", "X") >= 90);
    }
}

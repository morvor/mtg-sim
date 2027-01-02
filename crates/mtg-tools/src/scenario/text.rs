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
    // "Equip" for "equip {2}" fits above; the other way round, the source quotes more (but
    // "b" isn't the beginning of "blue").
    let word = |c: char| c.is_alphanumeric();
    let whole = |rest: &str| !(have.ends_with(word) && rest.starts_with(word));
    if want.strip_prefix(have).is_some_and(whole) {
        return 80;
    }
    // An activated ability by its cost, what it does worded a little differently.
    if let (Some((a, x)), Some((b, y))) = (want.split_once(':'), have.split_once(':')) {
        if cost_key(a) == cost_key(b) && alike(x, y) {
            return 40 + common_words(x, y).min(30);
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

/// Whether `x`, the beginning of what an ability does, may be `y` worded differently, and not
/// what another ability with the same cost does ("add {r}" for "add {b}", "draw a card" for
/// either): it begins with something `y` says too, and the mana it names is what `y` names.
fn alike(x: &str, y: &str) -> bool {
    let words = |s: &str| -> Vec<String> {
        s.split_whitespace()
            .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric() && c != '~'))
            .filter(|w| !w.is_empty())
            .map(str::to_string)
            .collect()
    };
    let symbols = |s: &str| -> Vec<String> {
        s.split('{')
            .skip(1)
            .filter_map(|r| r.split_once('}').map(|(m, _)| m.to_string()))
            .collect()
    };
    let (own, mana) = (words(y), symbols(y));
    // ("Destroy target permanent" has no more than "target" in common with "exile target".)
    let says =
        |w: &&String| !["target", "a", "an", "the", "this", "that", "~"].contains(&w.as_str());
    let first: Vec<String> = words(x).into_iter().take(2).collect();
    let begins = match first.iter().find(says) {
        Some(_) => first.iter().filter(says).any(|w| own.contains(w)),
        None => first.iter().any(|w| own.contains(w)),
    };
    let named = mana.is_empty() || symbols(x).iter().all(|m| mana.contains(m));
    (x.trim().is_empty() || begins) && named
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
        out.extend(one_mana_each(&a.text));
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

/// "{T}: Add {G} or {U}. ..." as sources write it that make an ability for each: "{T}: Add
/// {G}. ..." and "{T}: Add {U}. ...".
fn one_mana_each(text: &str) -> Vec<String> {
    let Some((before, rest)) = text.split_once(": Add {") else {
        return vec![];
    };
    let rest = format!("{{{rest}");
    let end = rest.find('.').unwrap_or(rest.len());
    let (made, after) = rest.split_at(end);
    let one = |s: &str| s.starts_with('{') && s.ends_with('}') && s.matches('{').count() == 1;
    let each: Vec<&str> = made
        .split([',', ' '])
        .filter(|s| !s.is_empty() && *s != "or")
        .collect();
    if each.len() < 2 || !made.contains(" or ") || !each.iter().all(|s| one(s)) {
        return vec![];
    }
    each.iter()
        .map(|m| format!("{before}: Add {m}{after}"))
        .collect()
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
        // ("Psychic", of "Psychic Stimulus".)
        let a = a.to_lowercase();
        let begins = !w.contains('-') && a.starts_with(&format!("{word} "));
        (a == word || begins).then(|| rest.to_string())
    })
}

/// The Oracle text of an object's card (or what's printed on a token), all faces.
pub fn printed(g: &Game, id: ObjectId) -> String {
    let o = g.obj(id);
    // (A merged permanent is all its cards.)
    let all = std::iter::once(id).chain(o.merged_with.iter().copied());
    let faces = all.filter_map(|id| g.obj(id).card.as_ref());
    let faces = faces.flat_map(|c| &c.faces);
    let texts: Vec<String> = faces.map(|f| f.chars.rules_text.to_string()).collect();
    texts.join("\n")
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
/// one a keyword means), or whose text doesn't say when it triggers (a reflexive one), comes
/// from printed text `want` is from: "At the beginning", "Paradigm".
pub fn printed_for(g: &Game, id: ObjectId, want: &str) -> bool {
    let Some(
        StackKind::Activated { source, ability: a } | StackKind::Triggered { source, ability: a },
    ) = g.obj(id).stack.as_ref().map(|s| &s.kind)
    else {
        return false;
    };
    let name = g.obj(*source).chars.name.to_string();
    let w = plain(want, &[&name]);
    let t = plain(&ability(a), &[&name]);
    let when = |s: &str| ["when", "at the "].iter().any(|x| s.starts_with(x));
    // (With an ability word before it, "landfall - whenever".)
    let says_when = when(&t) || t.split_once(" - ").is_some_and(|(_, r)| when(r));
    let triggered = matches!(
        g.obj(id).stack.as_ref().map(|s| &s.kind),
        Some(StackKind::Triggered { .. })
    );
    // (A delayed one's "at the beginning of the next end step", printed after what it does.)
    let what = w
        .strip_prefix("at the beginning of the next end step, ")
        .unwrap_or(&w);
    let of = plain(&printed(g, *source), &[&name]);
    (matches!(t.as_str(), "" | "delayed trigger") || triggered && !says_when && when(&w))
        && !w.is_empty()
        && [w.as_str(), what].iter().any(|x| of.contains(x))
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
        // The same cost, and something else done.
        assert_eq!(f("{T}: Draw a card", "{T}: Add {R}.", "Mountain"), 0);
        assert_eq!(f("{T}: {this} deals", "{T}: Add {R}.", "Mountain"), 0);
        assert_eq!(f("{T}: Add {R}", "{T}: Add {B}.", "Swamp"), 0);
        let destroy = "{0}: Destroy target permanent.";
        assert_eq!(f(destroy, "{0}: Exile target permanent.", ""), 0);
        assert_eq!(
            f(
                destroy,
                "{0}: Return target permanent to its owner's hand.",
                ""
            ),
            0
        );
        assert!(f("{0}: Destroy target", destroy, "") >= 90);
        assert!(f("{T}:", "{T}: Add {B}.", "Swamp") >= 90);
        // An option, and one whose name another begins with.
        assert_eq!(f("Blue", "B", ""), 0);
        assert!(f("Plot for {2}", "Plot", "") > 0);
    }

    #[test]
    fn a_choice_of_mana_as_an_ability_for_each() {
        let coast = "{T}: Add {G} or {U}. This land deals 1 damage to you.";
        assert_eq!(
            one_mana_each(coast),
            [
                "{T}: Add {G}. This land deals 1 damage to you.",
                "{T}: Add {U}. This land deals 1 damage to you."
            ]
        );
        assert_eq!(one_mana_each("{T}: Add {R}, {G}, or {W}.").len(), 3);
        assert_eq!(one_mana_each("{T}: Add {G}{U}."), Vec::<String>::new());
        assert_eq!(one_mana_each("{T}: Add {G}."), Vec::<String>::new());
        assert_eq!(one_mana_each("{1}: Draw a card."), Vec::<String>::new());
    }
}

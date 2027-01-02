//! Arena's ability texts beside ours.
//!
//! The texts of `abilities.csv` are Arena's wording of (mostly) the Oracle text, with
//! `CARDNAME` for the object. Ours are the compiled abilities' blocks of normalized Oracle
//! text. Both become a [`key`]; two keys that differ may still be the same ability worded
//! differently ([`likeness`]).

use mtg_engine::ability::{Ability, AbilityKind};
use mtg_engine::card::Layout;
use mtg_engine::keyword_impls::derived_abilities;
use mtg_engine::keywords::{Keyword, KeywordKind};
use mtg_engine::object::Characteristics;
use mtg_engine::oracle::{self, CompileContext};
use mtg_engine::types::{CardType, CardTypeSet, TypeLine};
use regex::Regex;
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// A text reduced to what the comparison looks at: lowercase words, symbols and numbers,
/// without the ability word before it, the level that gives it (a Class's or a Station
/// card's, which each side writes its own way), a Case's "Solved" or a loyalty cost (not in
/// Arena's texts).
pub fn fold(text: &str) -> String {
    static LEVEL: OnceLock<Regex> = OnceLock::new();
    let level = LEVEL.get_or_init(|| {
        Regex::new(
            r"^((stationlevel|classlevel) \d+\+ |\d+\} |(\{[^}]*\})+ level \d |[+-]?(\d+|x) |triggered |solved )",
        )
        .unwrap()
    });
    let text = oracle::strip_ability_word(text).to_lowercase();
    let text = text.replace("once each turn", "once per turn");
    let text = text
        .split(|c: char| !(c.is_alphanumeric() || "{}~+-/'".contains(c)))
        .map(|w| w.trim_matches('\''))
        .filter(|w| !w.is_empty() && *w != "-")
        .collect::<Vec<_>>()
        .join(" ");
    level.replace(&text, "").replace("this token", "~")
}

/// The key of Arena's text of an ability on an object called `name`.
pub fn key(text: &str, name: &str, types: &TypeLine) -> String {
    let ctx = CompileContext {
        card_name: name,
        full_name: name,
        type_line: types,
        layout: Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: None,
        toughness: None,
    };
    fold(&oracle::normalize(&text.replace("CARDNAME", name), &ctx))
}

pub fn type_line(ch: &Characteristics) -> TypeLine {
    TypeLine {
        supertypes: ch.supertypes,
        card_types: ch.card_types,
        subtypes: ch.subtypes.iter().cloned().collect(),
    }
}

/// The keys of an object's abilities (a block compiled to several abilities is one; a list
/// of keywords is one each). The abilities a keyword stands for are the keyword's.
pub fn our_keys(abilities: &[Ability]) -> BTreeSet<String> {
    let keywords: Vec<&Keyword> = abilities.iter().filter_map(|a| a.keyword()).collect();
    let meant: BTreeSet<String> = (keywords.iter())
        .flat_map(|k| derived_abilities(k))
        .map(|a| a.text.clone())
        .collect();
    // Changeling's characteristic-defining ability.
    let of_keyword =
        |text: &str| (keywords.iter()).any(|k| text.starts_with(&format!("{} (", k.kind.name())));
    let mut out = BTreeSet::new();
    for a in abilities {
        match a.keyword() {
            Some(k) => {
                out.insert(keyword_key(k, &a.text));
            }
            None if meant.contains(&a.text) || of_keyword(&a.text) => {}
            None => {
                out.insert(fold(&a.text));
            }
        }
    }
    out
}

/// The key of a keyword ability: its part of the block it's in, which may be a list
/// ("Flying, ward {2}"), or its name for one an effect gave.
fn keyword_key(k: &Keyword, text: &str) -> String {
    let name = k.kind.name().to_lowercase();
    let lower = text.to_lowercase();
    let starts =
        |part: &str| (KeywordKind::ALL.iter()).any(|k| part.starts_with(&k.name().to_lowercase()));
    if text.contains('"') || !lower.split(", ").all(starts) {
        return fold(text);
    }
    // One given without its text ("has ward {1}").
    let mana = k.cost.as_ref().and_then(|c| c.mana.as_ref());
    if let (true, Some(m)) = (lower == name, mana) {
        return fold(&format!("{name} {m}").to_lowercase());
    }
    let part = lower.split(", ").find(|p| p.starts_with(&name));
    fold(part.unwrap_or(if lower.contains(&name) { &lower } else { &name }))
}

/// The key of one of an object's activated abilities, or of the keyword it comes from.
pub fn activated_key(abilities: &[Ability], it: &Ability) -> String {
    let of_keyword = abilities.iter().enumerate().find_map(|(i, a)| {
        let k = a.keyword()?;
        let derived = derived_abilities(k);
        if !derived.iter().any(|d| d.uid == it.uid) {
            return None;
        }
        // (What an Equip ability costs less for is an ability of its own here.)
        let next = abilities.get(i + 1).map(|a| fold(&a.text));
        let less = next.filter(|k| k.starts_with("this ability costs "));
        let key = keyword_key(k, &a.text);
        Some(less.map_or(key.clone(), |less| format!("{key} {less}")))
    });
    of_keyword.unwrap_or_else(|| fold(&it.text))
}

/// Whether Arena's text of an ability is a triggered one's: it says when, or it's a keyword
/// that stands for triggered abilities ("Impending 5", "Offspring {2}"). "When you next cast a
/// spell this turn" may also be all the text of the loyalty ability that says so.
pub fn triggers(text: &str) -> bool {
    let key = fold(text);
    if key.starts_with("when you next ") {
        return false;
    }
    if (["when ", "whenever ", "at the beginning "].iter()).any(|w| key.starts_with(w)) {
        return true;
    }
    if !(KeywordKind::ALL.iter()).any(|k| key.starts_with(&k.name().to_lowercase())) {
        return false;
    }
    let abilities = compile(text, "CARDNAME", &creature()).unwrap_or_default();
    let keywords = abilities.iter().filter_map(|a| a.keyword());
    let mut meant = keywords.flat_map(derived_abilities);
    meant.any(|a| matches!(a.kind, AbilityKind::Triggered(_)))
}

/// Whether it's an activated mana ability's.
pub fn makes_mana(text: &str) -> bool {
    let compiled = || compile(text, "CARDNAME", &creature());
    text.contains(": Add ") && compiled().is_some_and(|v| v.iter().all(|a| a.is_mana_ability()))
}

/// How much two keys have in common: shared words, of all their words.
pub fn likeness(a: &str, b: &str) -> f64 {
    let words = |s: &'_ str| -> Vec<String> {
        let mut v: Vec<String> = s.split(' ').map(str::to_string).collect();
        v.sort();
        v
    };
    let (a, b) = (words(a), words(b));
    let (mut i, mut j, mut same) = (0, 0, 0);
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => (i, j, same) = (i + 1, j + 1, same + 1),
        }
    }
    same as f64 / (a.len() + b.len() - same).max(1) as f64
}

/// Pairs what is left of two lists of keys once equal ones are gone: the pairs worded
/// differently, then those of `a` and of `b` with no counterpart.
#[allow(clippy::type_complexity)]
pub fn pair_up(
    a: &BTreeSet<String>,
    b: &BTreeSet<String>,
) -> (Vec<(String, String)>, Vec<String>, Vec<String>) {
    let mut left: Vec<&String> = a.difference(b).collect();
    let mut right: Vec<&String> = b.difference(a).collect();
    let mut pairs = Vec::new();
    loop {
        let best = left
            .iter()
            .enumerate()
            .flat_map(|(i, x)| {
                right
                    .iter()
                    .enumerate()
                    .map(move |(j, y)| (likeness(x, y), i, j))
            })
            .filter(|(l, ..)| *l >= 0.5)
            .max_by(|x, y| x.0.total_cmp(&y.0));
        let Some((_, i, j)) = best else { break };
        pairs.push((left.remove(i).clone(), right.remove(j).clone()));
    }
    let owned = |v: Vec<&String>| v.into_iter().cloned().collect();
    (pairs, owned(left), owned(right))
}

/// Arena's text compiled as an ability of an object with these types; `None` when our
/// compiler doesn't read all of it.
pub fn compile(text: &str, name: &str, types: &TypeLine) -> Option<Vec<Ability>> {
    // Markers of structures that aren't an ability's text.
    if text.contains("CLASSLEVEL") || text.contains("STATIONLEVEL") || text == "SagaChapter" {
        return None;
    }
    let ctx = CompileContext {
        card_name: name,
        full_name: name,
        type_line: types,
        layout: Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: None,
        toughness: None,
    };
    let text = text.replace("CARDNAME", name);
    let c = oracle::compile(&text, &ctx);
    (c.unsupported.is_empty() && !c.abilities.is_empty()).then_some(c.abilities)
}

/// The types of a plain creature.
pub fn creature() -> TypeLine {
    let mut card_types = CardTypeSet::default();
    card_types.insert(CardType::Creature);
    TypeLine {
        card_types,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arena_wording_meets_ours() {
        let def = mtg_engine::card::card("Elvish Visionary");
        let ch = &def.front().chars;
        let arena = key(
            "When CARDNAME enters, draw a card.",
            &ch.name,
            &type_line(ch),
        );
        assert_eq!(our_keys(&ch.abilities), BTreeSet::from([arena.clone()]));
        // Another effect is another ability; a rewording is the same one.
        let set = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>();
        let (pairs, a, b) = pair_up(
            &set(&["when ~ enters draw a card", "flying"]),
            &set(&["when ~ enters you may draw a card", "haste"]),
        );
        assert_eq!(pairs.len(), 1);
        assert_eq!((a, b), (vec!["flying".into()], vec!["haste".into()]));
        assert!(likeness("when ~ enters draw a card", "{t} add {g}") < 0.5);
        let once = |each| fold(&format!("This ability triggers only once {each} turn."));
        assert_eq!(once("each"), once("per"));
    }

    #[test]
    fn keyword_lists_are_one_key_each() {
        let def = mtg_engine::card::card("Serra Angel");
        let keys = our_keys(&def.front().chars.abilities);
        assert_eq!(keys.iter().collect::<Vec<_>>(), ["flying", "vigilance"]);
    }

    #[test]
    fn which_texts_are_of_triggered_abilities() {
        for text in [
            "When CARDNAME enters, draw a card.",
            "Landfall — Whenever a land you control enters, you gain 1 life.",
            "Impending 5—{1}{B}",
            "Offspring {2}",
            "Mobilize 2",
        ] {
            assert!(triggers(text), "{text}");
        }
        for text in [
            "{T}: CARDNAME deals 1 damage to any target.",
            "Equip {3}",
            "Forestcycling {2}",
            "Craft with artifact {2}{W}",
            "Flying",
            "When you next cast a creature spell this turn, copy it.",
        ] {
            assert!(!triggers(text), "{text}");
        }
    }

    #[test]
    fn which_texts_are_of_mana_abilities() {
        for text in [
            "{T}: Add {G} or {W}.",
            "{T}, Sacrifice CARDNAME: Add one mana of any color.",
        ] {
            assert!(makes_mana(text), "{text}");
        }
        for text in [
            "{T}: CARDNAME deals 1 damage to any target.",
            "When CARDNAME enters, add {G}.",
            "0: Add {R}.",
        ] {
            assert!(!makes_mana(text), "{text}");
        }
    }

    #[test]
    fn texts_compile_only_when_read_whole() {
        let bear = creature();
        assert!(compile("When CARDNAME dies, you gain 2 life.", "Bear", &bear).is_some());
        assert!(compile("Ward {2}", "Bear", &bear).is_some());
        for text in [
            "CARDNAME does something nobody has heard of.",
            "CLASSLEVEL [2+] [] [Creatures you control have flying.]",
            "SagaChapter",
        ] {
            assert!(compile(text, "Bear", &bear).is_none(), "{text}");
        }
    }
}

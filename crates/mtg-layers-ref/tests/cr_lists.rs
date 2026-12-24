//! The crate's copies of lists the CR gives, other than the subtypes (`subtype_lists.rs`):
//! each expected list is parsed here from the CR the tests load, so a CR update that changes
//! one fails its test.

use mtg_data::{comprehensive_rules, cr};
use mtg_layers_ref::engine::{KEYWORD_COUNTERS, KEYWORD_COUNTER_VARIANTS, PARTY};
use mtg_layers_ref::mana;
use mtg_layers_ref::model::{CardType, Color, Supertype, Zone};
use mtg_layers_ref::subtypes::BASIC_LAND_TYPES;
use serde::de::DeserializeOwned;
use std::collections::BTreeSet;
use std::fmt::Debug;

/// The text of a rule between `start` and the first `end` after it.
fn between(rule: &str, start: &str, end: &str) -> String {
    let text = &comprehensive_rules()
        .get(rule)
        .unwrap_or_else(|| panic!("no rule {rule}"))
        .text;
    text.split_once(start)
        .and_then(|(_, rest)| rest.split_once(end))
        .unwrap_or_else(|| panic!("{rule} has no {start:?} ... {end:?}: {text}"))
        .0
        .to_string()
}

/// The words of a list "a, b, and c" in a rule, between `start` and `end`.
fn listed(rule: &str, start: &str, end: &str) -> Vec<String> {
    let list = between(rule, start, end);
    let (init, last) = list
        .rsplit_once(", and ")
        .unwrap_or_else(|| panic!("{rule}: not a list: {list}"));
    let words: Vec<String> = init.split(", ").chain([last]).map(String::from).collect();
    for w in &words {
        assert!(
            !w.is_empty() && w.chars().all(|c| c.is_alphabetic() || c == ' '),
            "{rule}: {w:?} isn't a word of the list"
        );
    }
    words
}

/// Compares the CR's list with the crate's, both ways; neither may repeat a word.
fn assert_same(rule: &str, cr: &[String], ours: &[String]) {
    assert!(!cr.is_empty(), "{rule}: nothing parsed");
    let a: BTreeSet<&String> = cr.iter().collect();
    let b: BTreeSet<&String> = ours.iter().collect();
    assert_eq!(a.len(), cr.len(), "{rule} repeats a word: {cr:?}");
    assert_eq!(b.len(), ours.len(), "{rule}: the crate repeats a word");
    let missing: Vec<_> = a.difference(&b).collect();
    let extra: Vec<_> = b.difference(&a).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "{rule}: missing {missing:?}, extra {extra:?}"
    );
}

/// The names of an enum's variants in the JSON format, from the error an unknown one gives
/// ("unknown variant `?`, expected one of `basic`, `legendary`, ...").
fn variants<T: DeserializeOwned + Debug>() -> Vec<String> {
    let error = serde_json::from_str::<T>("\"?\"").unwrap_err().to_string();
    let (_, names) = error
        .split_once("expected one of ")
        .unwrap_or_else(|| panic!("no variants in {error:?}"));
    names
        .split('`')
        .skip(1)
        .step_by(2)
        .map(String::from)
        .collect()
}

#[test]
fn keyword_counters() {
    cr!("122.1b");
    let cr = listed(
        "122.1b",
        "The keywords that a keyword counter can be are ",
        ", as well as any variants",
    );
    assert_same("122.1b", &cr, &KEYWORD_COUNTERS.map(String::from));
}

/// "..., as well as any variants of those keywords": every "X is a variant of [keyword]" in
/// the sections of 702 on those keywords.
#[test]
fn variants_of_the_keyword_counters_keywords() {
    cr!("122.1b", "702.11d", "702.19c");
    let rules = comprehensive_rules();
    let mut cr = Vec::new();
    for keyword in KEYWORD_COUNTERS {
        let section = rules
            .all()
            .find(|r| r.id.starts_with("702.") && r.text.trim().eq_ignore_ascii_case(keyword))
            .unwrap_or_else(|| panic!("no section on {keyword}"));
        let lettered = |id: &str| {
            id.strip_prefix(section.id.as_str())
                .is_some_and(|x| x.starts_with(|c: char| c.is_ascii_lowercase()))
        };
        for rule in rules.all().filter(|r| lettered(&r.id)) {
            if let Some((name, _)) = rule.text.split_once(" is a variant of ") {
                let name = name.trim_matches(['\u{201c}', '\u{201d}', '"']);
                cr.push(format!("{}: {keyword}", name.to_lowercase()));
            }
        }
    }
    let ours = KEYWORD_COUNTER_VARIANTS.map(|(form, keyword)| format!("{form}: {keyword}"));
    assert_same("702", &cr, &ours);
}

#[test]
fn card_types_and_supertypes() {
    cr!("205.2a", "205.4a");
    let cr = listed("205.2a", "The card types are ", ".");
    assert_same("205.2a", &cr, &variants::<CardType>());
    let cr = listed("205.4a", "The supertypes are ", ".");
    assert_same("205.4a", &cr, &variants::<Supertype>());
}

#[test]
fn colors_and_their_mana_symbols() {
    cr!("105.1", "107.4a");
    let cr = listed("105.1", "There are five colors in the Magic game: ", ".");
    assert_same("105.1", &cr, &variants::<Color>());
    assert_same("105.1", &cr, &Color::ALL.map(|c| c.word().to_string()));
    let text = &comprehensive_rules().get("107.4a").unwrap().text;
    for c in Color::ALL {
        let symbol = ["{W}", "{U}", "{B}", "{R}", "{G}"]
            .into_iter()
            .find(|s| mana::colors(s).into_iter().eq([c]))
            .unwrap_or_else(|| panic!("no symbol for {c:?}"));
        assert!(
            text.contains(&format!("{symbol} is {}", c.word()))
                || text.contains(&format!("{symbol} {}", c.word())),
            "{symbol} isn't {c:?} in {text}"
        );
    }
}

#[test]
fn zones() {
    cr!("400.1");
    let cr = listed("400.1", "There are normally seven zones: ", ".");
    assert_same("400.1", &cr, &variants::<Zone>());
    assert_eq!(
        Zone::ALL.iter().collect::<BTreeSet<_>>().len(),
        cr.len(),
        "Zone::ALL"
    );
}

#[test]
fn basic_land_types_and_their_mana() {
    cr!("305.6");
    let cr = listed("305.6", "The basic land types are ", ".");
    assert_same("305.6", &cr, &BASIC_LAND_TYPES.map(|(t, _)| t.to_string()));
    // "For Plains, [mana symbol] is {W}; for Islands, {U}; ...; and for Forests, {G}."
    let symbols = between("305.6", "or the object has no text box. For ", ". See");
    let pairs: Vec<&str> = symbols.split("; ").collect();
    assert_eq!(pairs.len(), BASIC_LAND_TYPES.len(), "{symbols}");
    for (land, symbol) in BASIC_LAND_TYPES {
        assert!(
            pairs
                .iter()
                .any(|p| p.contains(land) && p.ends_with(symbol)),
            "{land}: {symbol} not in {symbols}"
        );
    }
}

#[test]
fn party_types() {
    cr!("700.8");
    // "... consists of up to one Cleric creature that player controls, up to one Rogue ..."
    let text = &comprehensive_rules().get("700.8").unwrap().text;
    let cr: Vec<String> = text
        .split("up to one ")
        .skip(1)
        .map(|s| s.split(' ').next().unwrap().to_string())
        .collect();
    assert_same("700.8", &cr, &PARTY.map(String::from));
}

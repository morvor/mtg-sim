//! CR 612.1–612.2: a text change does to a compiled ability what it does to its words. For every
//! card with a word such an effect can change, the ability with the word replaced is the ability
//! compiled from the text with the word replaced.

use mtg_data::cr;
use mtg_data::scryfall::ScryfallCard;
use mtg_engine::ability::*;
use mtg_engine::card::CardDef;
use mtg_engine::text_change::{change_ability_text, replace_words};
use mtg_engine::*;
use serde_json::Value as J;

/// The ability without what a text change isn't about: ids, links and display texts.
fn shape(v: &mut J) {
    match v {
        J::Object(m) => {
            for k in ["uid", "text", "link"] {
                m.remove(k);
            }
            // (Every type but one, in any order.)
            if let Some(J::Array(a)) = m.get_mut("exclude") {
                a.sort_by_key(J::to_string);
            }
            m.values_mut().for_each(shape);
        }
        J::Array(a) => a.iter_mut().for_each(shape),
        // A filter a custom effect's name carries, whatever the order of its fields.
        J::String(s) => {
            let at = s.find(":{").map(|i| i + 1);
            let json = at.and_then(|i| serde_json::from_str::<J>(&s[i..]).ok());
            if let (Some(i), Some(json)) = (at, json) {
                *v = J::Array(vec![J::String(s[..i].to_string()), json]);
            }
        }
        _ => {}
    }
}

fn shapes(abilities: &[Ability]) -> Vec<J> {
    let shape_of = |a: &Ability| {
        let mut v = serde_json::to_value(&**a).unwrap();
        shape(&mut v);
        v
    };
    abilities.iter().map(shape_of).collect()
}

/// The first place where two shapes differ.
fn difference(a: &J, b: &J, at: &str) -> Option<String> {
    let short = |v: &J| v.to_string().chars().take(160).collect::<String>();
    match (a, b) {
        (J::Object(x), J::Object(y)) if x.keys().eq(y.keys()) => x
            .iter()
            .find_map(|(k, v)| difference(v, &y[k], &format!("{at}.{k}"))),
        (J::Array(x), J::Array(y)) if x.len() == y.len() => {
            let mut both = x.iter().zip(y).enumerate();
            both.find_map(|(i, (v, w))| difference(v, w, &format!("{at}[{i}]")))
        }
        _ => (a != b).then(|| format!("{at}: changed {} / compiled {}", short(a), short(b))),
    }
}

fn replaced(card: &ScryfallCard, from: &str, to: &str) -> ScryfallCard {
    let mut card = card.clone();
    let change = |t: &mut Option<String>| {
        if let Some(t) = t {
            *t = replace_words(t, from, to);
        }
    };
    change(&mut card.oracle_text);
    for f in card.card_faces.iter_mut().flatten() {
        change(&mut f.oracle_text);
    }
    card
}

/// The differences for one word, as (card, difference).
pub fn differences(from: &str, to: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for card in mtg_data::cards().iter() {
        if !card.is_playable_card() || card.out_of_scope_reason().is_some() {
            continue;
        }
        let texts = card.faces().into_iter().filter_map(|f| f.oracle_text);
        let text = texts.collect::<Vec<_>>().join("\n");
        if replace_words(&text, from, to) == text {
            continue;
        }
        let (old, new) = (
            CardDef::from_scryfall(card),
            CardDef::from_scryfall(&replaced(card, from, to)),
        );
        for (i, (o, n)) in old.faces.iter().zip(&new.faces).enumerate() {
            let changed: Vec<Ability> = o
                .chars
                .abilities
                .iter()
                .map(|a| change_ability_text(a, from, to))
                .collect();
            let (a, b) = (
                J::Array(shapes(&changed)),
                J::Array(shapes(&n.chars.abilities)),
            );
            if a.to_string().contains("Unsupported") || b.to_string().contains("Unsupported") {
                continue;
            }
            if let Some(d) = difference(&a, &b, &format!("{i}")) {
                out.push((card.name.clone(), d));
            }
        }
    }
    out
}

/// Differences that are none of the text changes' making.
pub fn is_expected(card: &str, difference: &str) -> bool {
    // Names aren't changed (CR 612.2), nor are the words an ability is known by ("Khans" or
    // "Dragons", anchor words). The replaced text has them replaced.
    let names = ["Named: ", ".names[", ".Choose.kind.Word["];
    names.iter().any(|w| difference.contains(w))
        // Its own name is recognized no more in the replaced text.
        || ["Black Cat, Cunning Thief", "Green Goblin, Revenant"].contains(&card)
        // The color is that of the votes counted, and nobody votes for the replaced one.
        || card == "Council Guardian"
        // "Enchanted Forest": the Forest it's attached to, or what it's attached to.
        || difference.contains("\"AttachedToSource\"")
        // Digital-only.
        || difference.contains("\"conjure:")
}

fn check(words: &[(&str, &str)]) {
    cr!("612.1", "612.2");
    let all = words.iter().flat_map(|(from, to)| {
        let found = differences(from, to).into_iter();
        found.map(move |(card, d)| (format!("{card} ({from} to {to})"), card, d))
    });
    let unexpected: Vec<String> = all
        .filter(|(_, card, d)| !is_expected(card, d))
        .map(|(what, _, d)| format!("{what}: {d}"))
        .collect();
    assert!(unexpected.is_empty(), "{}", unexpected.join("\n"));
}

#[test]
fn a_changed_color_word_compiles_as_the_new_word_does() {
    check(&[("white", "blue"), ("black", "red"), ("green", "white")]);
}

#[test]
fn a_changed_basic_land_type_compiles_as_the_new_type_does() {
    check(&[
        ("Plains", "Island"),
        ("Swamp", "Mountain"),
        ("Forest", "Plains"),
    ]);
}

#[test]
fn a_changed_creature_type_compiles_as_the_new_type_does() {
    check(&[("Goblin", "Elf"), ("Zombie", "Bird"), ("Elf", "Dragon")]);
}

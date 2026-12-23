//! The subtype lists (`src/subtype_lists.rs`) against the text of CR 205.3 the tests load, and
//! what the layer system does with subtypes of those lists (205.1a, 205.3m, 702.73a).
//!
//! The expected lists are parsed here from the CR, independently of the crate's: a CR update
//! that changes one fails `each_list_is_the_one_in_the_rules` until the lists are regenerated:
//! `cargo test -p mtg-layers-ref --test subtype_lists -- --ignored --nocapture print_lists`.

mod common;
use common::*;
use mtg_data::{comprehensive_rules, cr, ruling};
use mtg_layers_ref::subtype_lists::*;
use mtg_layers_ref::subtypes::{correlated, kind, Kind};
use std::collections::BTreeSet;

/// The text of a rule without its cross references ("(see rule 303.4)").
fn rule_text(rule: &str) -> String {
    let text = &comprehensive_rules()
        .get(rule)
        .unwrap_or_else(|| panic!("no rule {rule}"))
        .text;
    let mut out = String::new();
    let mut rest = text.as_str();
    while let Some(start) = rest.find(" (see rule") {
        let len = rest[start..]
            .find(')')
            .unwrap_or_else(|| panic!("{rule}: unclosed cross reference"));
        out.push_str(&rest[..start]);
        rest = &rest[start + len + 1..];
    }
    out + rest
}

/// What follows `intro` in the rule, up to the end of the sentence.
fn after(rule: &str, intro: &str) -> String {
    let text = rule_text(rule);
    let (_, rest) = text
        .split_once(intro)
        .unwrap_or_else(|| panic!("{rule} has no {intro:?}: {text}"));
    let (sentence, _) = rest
        .split_once('.')
        .unwrap_or_else(|| panic!("{rule}: the list doesn't end"));
    sentence.to_string()
}

/// The subtypes a rule lists after `intro`: "A, B, and C".
fn listed(rule: &str, intro: &str) -> Vec<String> {
    let sentence = after(rule, intro);
    let (init, last) = sentence
        .rsplit_once(", and ")
        .unwrap_or_else(|| panic!("{rule}: not a list: {sentence}"));
    init.split(", ").chain([last]).map(String::from).collect()
}

/// The types of a CR 205.3 rule, in its order (205.3m: the two-word one first).
fn cr_types(rule: &str) -> Vec<String> {
    let types = match rule {
        "205.3g" => listed(rule, "The artifact types are "),
        "205.3h" => listed(rule, "The enchantment types are "),
        "205.3i" => listed(rule, "The land types are "),
        "205.3j" => listed(rule, "The planeswalker types are "),
        "205.3k" => listed(rule, "The spell types are "),
        "205.3m" => {
            let mut types = vec![after(rule, "One creature type is two words long: ")];
            types.extend(listed(rule, "All other creature types are one word long: "));
            types
        }
        "205.3n" => listed(rule, "The planar types are "),
        "205.3p" => vec![after(rule, "That dungeon type is ")],
        "205.3q" => vec![after(rule, "That battle type is ")],
        _ => panic!("{rule} lists no subtypes"),
    };
    assert!(!types.is_empty(), "{rule}: no types");
    for t in &types {
        // Every type is a capitalized word; only Time Lord and planar types have a space.
        assert!(
            t.starts_with(|c: char| c.is_uppercase())
                && t.chars()
                    .all(|c| c.is_alphabetic() || matches!(c, '-' | '\'' | '\u{2019}' | ' '))
                && (!t.contains(' ') || t == "Time Lord" || rule == "205.3n"),
            "{rule}: {t:?} isn't a subtype"
        );
    }
    types
}

/// The crate's lists: rule, constant, list, and a member the parsed list must have.
const LISTS: [(&str, &str, &[&str], &str); 8] = [
    ("205.3g", "ARTIFACT_TYPES", ARTIFACT_TYPES, "Equipment"),
    ("205.3h", "ENCHANTMENT_TYPES", ENCHANTMENT_TYPES, "Aura"),
    ("205.3i", "LAND_TYPES", LAND_TYPES, "Forest"),
    ("205.3j", "PLANESWALKER_TYPES", PLANESWALKER_TYPES, "Jace"),
    ("205.3k", "SPELL_TYPES", SPELL_TYPES, "Arcane"),
    ("205.3m", "CREATURE_TYPES", CREATURE_TYPES, "Time Lord"),
    ("205.3q", "BATTLE_TYPES", BATTLE_TYPES, "Siege"),
    ("205.3p", "DUNGEON_TYPES", DUNGEON_TYPES, "Undercity"),
];

#[test]
fn each_list_is_the_one_in_the_rules() {
    cr!("205.3g", "205.3h", "205.3i", "205.3j", "205.3k", "205.3m", "205.3p", "205.3q");
    let mut wrong = Vec::new();
    for (rule, name, list, known) in LISTS {
        let expected = cr_types(rule);
        assert!(
            expected.iter().any(|t| t == known),
            "{rule}: {known} not parsed"
        );
        let cr: BTreeSet<&str> = expected.iter().map(String::as_str).collect();
        let ours: BTreeSet<&str> = list.iter().copied().collect();
        assert_eq!(cr.len(), expected.len(), "{rule} lists a type twice");
        assert_eq!(ours.len(), list.len(), "{name} lists a type twice");
        if cr != ours {
            wrong.push(format!(
                "{name} ({rule}): missing {:?}, extra {:?}",
                cr.difference(&ours).collect::<Vec<_>>(),
                ours.difference(&cr).collect::<Vec<_>>(),
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Prints the lists as `src/subtype_lists.rs` has them (then `rustfmt`).
#[test]
#[ignore = "a generator, not a test"]
fn print_lists() {
    for (rule, name, _, _) in LISTS {
        let types: Vec<String> = cr_types(rule).iter().map(|t| format!("\"{t}\"")).collect();
        println!(
            "\n/// CR {rule}.\npub const {name}: &[&str] = &[{}];",
            types.join(", ")
        );
    }
}

/// Spacecraft is both an artifact type and a planar type; no other word is on two lists. This
/// crate has no planes, so a Spacecraft is an artifact's.
#[test]
fn spacecraft_is_the_only_word_on_two_lists() {
    cr!("205.3c", "205.3g", "205.3n");
    let mut seen = BTreeSet::new();
    let mut twice = Vec::new();
    for rule in LISTS.iter().map(|l| l.0).chain(["205.3n"]) {
        for t in cr_types(rule) {
            if !seen.insert(t.clone()) {
                twice.push(t);
            }
        }
    }
    assert_eq!(twice, ["Spacecraft"]);
    assert_eq!(kind("Spacecraft"), Kind::Artifact);
    assert!(correlated(kind("Spacecraft"), &[Artifact, Creature]));
    assert!(!correlated(kind("Spacecraft"), &[Creature]));
}

fn mistform_dreamer() -> Characteristics {
    Characteristics::creature("Mistform Dreamer", "{2}{U}", &["Illusion"], 2, 1)
        .with_ability(kw("Flying"))
        .with_ability(kw(
            "{1}: This creature becomes the creature type of your choice until end of turn.",
        ))
}

fn worf() -> Characteristics {
    Characteristics::creature(
        "Worf, Chief Tactical Officer",
        "{2}{W}",
        &["Klingon", "Warrior", "Officer"],
        2,
        3,
    )
    .with_supertypes(&[Legendary])
    .with_ability(kw("Vigilance"))
}

fn etchings_of_the_chosen() -> Characteristics {
    Characteristics::card("Etchings of the Chosen", "{1}{W}{B}", &[Enchantment])
        .with_ability(kw("As this enchantment enters, choose a creature type."))
        .with_ability(Ability::static_(
            "Creatures you control of the chosen type get +1/+1.",
            EffectSpec::new(
                Affects::matching(Filter::and(vec![
                    creatures(),
                    you_control(),
                    Filter::Subtype(SubtypeRef::chosen("creature_type")),
                ])),
                vec![Modification::modify_pt(1, 1)],
            ),
        ))
}

#[test]
fn the_later_of_two_creature_types_replaces_the_earlier() {
    cr!("205.1a", "205.3m", "613.7", "613.7b");
    ruling!("Mistform Ultimus", "Like any creature, if Mistform Ultimus becomes another type as the result of a spell or ability, it will lose all its other creature types");
    for (first, second) in [
        ("Android", "Ocampa"),
        ("Q", "Vulcan"),
        ("Officer", "Jem'Hadar"),
        ("Vau-N'Akat", "El-Aurian"),
        ("Tribble", "Bear"),
    ] {
        let out = run(
            vec![
                perm("dreamer", 1, mistform_dreamer()),
                perm("ultimus", 2, mistform_ultimus()),
            ],
            vec![
                eff(
                    "later",
                    4,
                    &["dreamer", "ultimus"],
                    vec![Modification::set_subtypes(&[second])],
                ),
                eff(
                    "earlier",
                    3,
                    &["dreamer", "ultimus"],
                    vec![Modification::set_subtypes(&[first])],
                ),
            ],
        );
        for id in ["dreamer", "ultimus"] {
            let o = out.o(id);
            assert_eq!(o.subtypes, [second], "{id}: {first}, then {second}");
            assert!(!o.all_creature_types, "{id}: {first}, then {second}");
        }
    }
}

#[test]
fn a_changeling_is_of_a_chosen_type_whatever_it_is() {
    cr!("205.3m", "702.73a");
    ruling!(
        "Etchings of the Chosen",
        "You must choose an existing creature type, such as Sliver or Warrior"
    );
    for chosen in cr_types("205.3m") {
        let out = run(
            vec![
                perm("etchings", 1, etchings_of_the_chosen()).with_choice("creature_type", &chosen),
                perm("colossus", 2, chameleon_colossus()),
                perm("dreamer", 3, mistform_dreamer()),
                perm("worf", 4, worf()),
                perm("theirs", 5, chameleon_colossus()).controlled_by(1),
            ],
            vec![],
        );
        let pt = |id: &str| out.o(id).pt().unwrap();
        assert_eq!(pt("colossus"), (5, 5), "{chosen}");
        let bonus = (chosen == "Illusion") as i64;
        assert_eq!(pt("dreamer"), (2 + bonus, 1 + bonus), "{chosen}");
        let bonus = matches!(chosen.as_str(), "Klingon" | "Warrior" | "Officer") as i64;
        assert_eq!(pt("worf"), (2 + bonus, 3 + bonus), "{chosen}");
        assert_eq!(pt("theirs"), (4, 4), "{chosen}");
    }
}

#[test]
fn a_permanent_that_stops_being_a_creature_loses_its_creature_types() {
    cr!("205.1a", "205.3m");
    ruling!(
        "Song of the Dryads",
        "The enchanted permanent loses any card types, subtypes, and colors it previously had"
    );
    let out = run(
        vec![
            perm("worf", 1, worf()),
            perm("song", 2, song_of_the_dryads()).attached_to("worf"),
        ],
        vec![],
    );
    let w = out.o("worf");
    assert_eq!(w.card_types, [Land]);
    assert_eq!(w.subtypes, ["Forest"]);
    assert_eq!(w.supertypes, [Legendary]);
}

#[test]
fn an_object_of_every_creature_type_has_as_many_as_the_rules_list() {
    cr!("205.3m", "702.73a");
    let out = run(
        vec![
            perm("dreamer", 1, mistform_dreamer()),
            perm("colossus", 2, chameleon_colossus()),
        ],
        vec![eff(
            "types",
            3,
            &["dreamer"],
            vec![Modification::ModifyPt {
                power: Value::Among {
                    what: AmongKind::CreatureTypes,
                    filter: creatures(),
                    zones: None,
                },
                toughness: Value::Fixed(0),
            }],
        )],
    );
    let types = cr_types("205.3m").len() as i64;
    assert_eq!(out.o("dreamer").pt(), Some((2 + types, 1)));
}

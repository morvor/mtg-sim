use super::*;
use serde_json::json;

fn survivors(name: &str) -> Vec<Survivor> {
    let card = mtg_data::cards().by_name(name).expect("a card");
    of_card(&CardDef::from_scryfall(card), &explained_kinds())
        .unwrap_or_else(|| panic!("{name} doesn't pass"))
        .1
}

#[test]
fn what_the_text_says_doesnt_survive() {
    // "~ deals 3 damage to any target.": the amount, the source and the target are seen.
    let s = survivors("Lightning Bolt");
    assert!(
        s.iter().all(|s| s.explained.is_some()),
        "{:?}",
        s.iter().map(|s| (s.kind(), &s.path)).collect::<Vec<_>>()
    );
}

#[test]
fn a_zone_the_rules_say_survives_and_is_explained() {
    let kinds = explained_kinds();
    let s = survivors("Akroan Hoplite");
    let zone: Vec<_> = s
        .iter()
        .filter(|s| s.path == "0.0.kind.Triggered.zone")
        .collect();
    assert!(!zone.is_empty());
    for z in zone {
        assert!(!kinds[z.explained.expect("explained")].same);
        assert_eq!(z.reads, None);
    }
}

#[test]
fn the_same_seed_gives_the_same_cards() {
    let order = |seed: &str| -> Vec<&str> {
        let o = parse(&["--seed".to_string(), seed.to_string()]);
        chosen(&o)
            .iter()
            .take(50)
            .map(|c| c.name.as_str())
            .collect()
    };
    assert_eq!(order("7"), order("7"));
    assert_ne!(order("7"), order("8"));
}

#[test]
fn changes_that_mean_nothing_arent_tried() {
    let same = |a: J, b: J| assert_eq!(mutations::canonical(&a), mutations::canonical(&b));
    same(
        json!({"And": [{"Type": "Creature"}, {"ControlledBy": "You"}]}),
        json!({"And": [{"ControlledBy": "You"}, {"Type": "Creature"}, "Any"]}),
    );
    same(
        json!({"Mul": [{"Const": 2}, "X"]}),
        json!({"Mul": ["X", {"Const": 2}]}),
    );
    assert_ne!(
        mutations::canonical(&json!({"Or": [{"Type": "Creature"}, {"Type": "Land"}]})),
        mutations::canonical(&json!({"And": [{"Type": "Creature"}, {"Type": "Land"}]})),
    );
}

#[test]
fn a_change_is_named_by_what_changed() {
    let two = json!([{"Type": "Creature"}, "Other"]);
    assert_eq!(
        change(&two, &json!([{"Type": "Creature"}])),
        "without Other"
    );
    assert_eq!(
        change(&json!("You"), &json!({"Target": 0})),
        "You -> Target"
    );
    assert_eq!(
        fields("0.1.kind.Triggered.body.targets.0.what"),
        "kind.Triggered.body.targets.what"
    );
}

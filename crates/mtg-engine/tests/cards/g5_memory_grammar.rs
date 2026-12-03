//! Grammar of the constructs compile-manual-triggers-memory-2 compiled, on neutral
//! wordings (the cards' own wordings are tested in `m_<card>.rs`).

use mtg_engine::ability::*;

/// The abilities `text` compiles to on a card named "Neutral" with type line `tl`, or the
/// unsupported text.
fn compile(text: &str, tl: &str) -> Result<Vec<Ability>, Vec<String>> {
    let tl = mtg_engine::types::TypeLine::parse(tl);
    let ctx = mtg_engine::oracle::CompileContext {
        card_name: "Neutral",
        full_name: "Neutral",
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: Some("2"),
        toughness: Some("2"),
    };
    let c = mtg_engine::oracle::compile(text, &ctx);
    if c.unsupported.is_empty() {
        Ok(c.abilities)
    } else {
        Err(c.unsupported)
    }
}

#[test]
fn attach_it_to_a_player_as_it_transforms() {
    let a = compile(
        "As this permanent transforms into Neutral, attach it to a player.",
        "Enchantment — Aura Curse",
    )
    .expect("compiles");
    let s = format!("{a:?}");
    assert!(s.contains("Transforms") && s.contains("Attach"), "{s}");
}

#[test]
fn characteristics_of_the_last_card_exiled_with_it() {
    let a = compile(
        "As long as a card exiled with ~ is a creature card, ~ has the power and toughness of the last creature card exiled with it.",
        "Artifact Creature — Golem",
    )
    .expect("compiles");
    let s = format!("{a:?}");
    assert!(s.contains("SetPT") && s.contains("Last") && !s.contains("CreatureTypesOf"), "{s}");
    // A quality the engine doesn't take ("colors") isn't accepted.
    assert!(compile(
        "~ has the colors of the last creature card exiled with it.",
        "Artifact Creature — Golem",
    )
    .is_err());
}

#[test]
fn self_and_one_object_of_each_name_as_a_cost() {
    let a = compile(
        "Sacrifice ~ and creatures you control named Grizzly Bears and Hill Giant: Draw a card.",
        "Artifact",
    )
    .expect("compiles");
    let s = format!("{a:?}");
    assert!(s.contains("SacrificeSelf") && s.matches("Named").count() == 2, "{s}");
}

#[test]
fn token_with_the_triggered_abilities_of_the_cards_the_cost_exiled() {
    let a = compile(
        "{T}, Exile ~ and artifacts you control named Alpha and Beta: Create a 4/4 black Horror creature token with flying and all triggered abilities of the exiled cards.",
        "Artifact",
    )
    .expect("compiles");
    assert!(format!("{a:?}").contains("AddAbilitiesOf"));
    // Without a cost that exiled them, "the exiled cards" has no referent here.
    assert!(compile(
        "{T}: Create a 4/4 black Horror creature token with flying and all triggered abilities of the exiled cards.",
        "Artifact",
    )
    .is_err());
}

#[test]
fn a_static_effect_that_continues_after_its_source_leaves() {
    let a = compile(
        "Each noncreature artifact loses all abilities and becomes an artifact creature with power and toughness each equal to its mana value. If ~ leaves the battlefield, this effect continues until end of turn.",
        "Enchantment",
    )
    .expect("compiles");
    let AbilityKind::Static(s) = &a[0].kind else {
        panic!("{a:?}");
    };
    assert!(matches!(s.lingers, Some(Duration::EndOfTurn)), "{s:?}");
    // Another wording of the rider isn't taken.
    assert!(compile(
        "Each noncreature artifact is an artifact creature with power and toughness each equal to its mana value. If ~ leaves the battlefield, this effect continues until your next turn.",
        "Enchantment",
    )
    .is_err());
}


#[test]
fn counters_put_with_this_and_a_delayed_ability_for_the_rest_of_the_game() {
    let a = compile(
        "When ~ dies, at the beginning of each of your upkeeps for the rest of the game, remove all ice counters from a creature that an ice counter was put onto with ~ but that an ice counter has not been removed from with ~.",
        "Artifact",
    )
    .expect("compiles");
    let s = format!("{a:?}");
    assert!(s.contains("ForRestOfGame") && s.contains("counter put onto it with ~"), "{s}");
    // Different kinds of counters aren't one quality.
    assert!(compile(
        "When ~ dies, at the beginning of each of your upkeeps for the rest of the game, remove all ice counters from a creature that an ice counter was put onto with ~ but that a mire counter has not been removed from with ~.",
        "Artifact",
    )
    .is_err());
}

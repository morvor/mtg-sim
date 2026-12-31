//! "~ is the chosen type [in addition to its other types]" and "~ is the chosen color" define
//! subtypes and a color of the object itself, unconditionally: they're characteristic-defining
//! abilities (CR 604.3a), as a ruling of the card Shapeshifter says of its power and toughness by
//! the number chosen for it. They apply before the other effects in their layers, whatever the
//! timestamps (CR 613.3), and a copy effect that sets what they define leaves them out
//! (CR 707.9d). Found by the question sets (`spm-25` of `name-the-rule`), whose own test is
//! `tests/rulings/ntr_spm_characteristics.rs`.

use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn supported(name: &str) {
    let c = mtg_engine::card::card(name);
    assert!(
        c.is_fully_supported(),
        "{name}: unsupported {:?}",
        c.unsupported_text()
    );
}

/// The next creature type P0 chooses is `ty`.
fn choose_type(t: &mut TestGame, ty: &str) {
    let types = &subtype_lists().creature;
    let i = types.iter().position(|c| c == ty).unwrap();
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
}

/// The next color P0 chooses is green (white, blue, black, red, green).
fn choose_green(t: &mut TestGame) {
    t.answer(P0, DecisionKind::Option, Answer::Index(4));
}

fn subtypes(t: &mut TestGame, id: ObjectId) -> Vec<String> {
    t.g.recompute();
    let mut v: Vec<String> = (t.obj_now(id).chars.subtypes.iter())
        .map(|s| s.to_string())
        .collect();
    v.sort();
    v
}

fn colors(t: &mut TestGame, id: ObjectId) -> ColorSet {
    t.g.recompute();
    t.obj_now(id).chars.colors
}

#[test]
fn the_chosen_type_and_color_apply_before_older_effects() {
    cr!("604.3a", "613.3", "613.1d", "613.1e", "607.2d");
    ruling!(
        "Conspiracy",
        "Affected spells, cards, and creatures lose all of their other creature types."
    );
    for name in ["Metallic Mimic", "Alloy Golem", "Conspiracy", "Thran Lens"] {
        supported(name);
    }
    for effect_first in [true, false] {
        // Conspiracy names Elf and the Mimic Goblin.
        let mut t = TestGame::new(2);
        let conspiracy = |t: &mut TestGame| {
            choose_type(t, "Elf");
            t.enter(P0, "Conspiracy");
        };
        if effect_first {
            conspiracy(&mut t);
        }
        choose_type(&mut t, "Goblin");
        let mimic = t.enter(P0, "Metallic Mimic");
        if !effect_first {
            assert_eq!(subtypes(&mut t, mimic), ["Goblin", "Shapeshifter"]);
            conspiracy(&mut t);
        }
        assert_eq!(subtypes(&mut t, mimic), ["Elf"], "{effect_first}");

        // Thran Lens: "All permanents are colorless."
        let mut t = TestGame::new(2);
        if effect_first {
            t.enter(P0, "Thran Lens");
        }
        choose_green(&mut t);
        let golem = t.enter(P0, "Alloy Golem");
        if !effect_first {
            assert_eq!(colors(&mut t, golem), ColorSet::single(Color::Green));
            t.enter(P0, "Thran Lens");
        }
        assert_eq!(colors(&mut t, golem), ColorSet::NONE, "{effect_first}");
    }
}

#[test]
fn a_copy_given_its_color_and_types_isnt_the_chosen_ones_as_well() {
    cr!("707.9d", "604.3a", "707.6");
    for name in ["The Scarab God", "Phyrexian Metamorph"] {
        supported(name);
    }
    // The Scarab God: "Create a token that's a copy of it, except it's a 4/4 black Zombie."
    // The player still chooses as the token enters.
    let token = |card: &str, choose: &dyn Fn(&mut TestGame)| {
        let mut t = TestGame::new(2);
        let god = t.battlefield(P0, "The Scarab God");
        let dead = t.graveyard(P0, card);
        t.lands(P0, "Watery Grave", 4);
        t.activate(P0, god, 0, &[Entity::Object(dead)]).unwrap();
        choose(&mut t);
        let from = t.asked().len();
        t.resolve_all();
        assert!(
            t.asked().len() > from,
            "a choice as the {card} token enters"
        );
        let token = t.named_on_battlefield(card)[0];
        assert_eq!(t.pt(token), (4, 4));
        (t, token)
    };
    let (mut t, mimic) = token("Metallic Mimic", &|t| choose_type(t, "Goblin"));
    assert_eq!(subtypes(&mut t, mimic), ["Zombie"]);
    assert_eq!(colors(&mut t, mimic), ColorSet::single(Color::Black));
    // Its other ability works with the chosen type.
    let piker = t.enter(P0, "Goblin Piker");
    assert_eq!(t.counters(piker, "+1/+1"), 1);
    let (mut t, golem) = token("Alloy Golem", &choose_green);
    assert_eq!(subtypes(&mut t, golem), ["Zombie"]);
    assert_eq!(colors(&mut t, golem), ColorSet::single(Color::Black));

    // Phyrexian Metamorph: "it's an artifact in addition to its other types" sets nothing.
    let mut t = TestGame::new(2);
    let golem = t.enter(P1, "Alloy Golem");
    assert_ne!(colors(&mut t, golem), ColorSet::single(Color::Green));
    t.answer_choose(P0, &[Entity::Object(golem)]);
    choose_green(&mut t);
    let copy = t.enter(P0, "Phyrexian Metamorph");
    assert_eq!(t.obj_now(copy).chars.name, "Alloy Golem");
    assert_eq!(colors(&mut t, copy), ColorSet::single(Color::Green));
    let mut t = TestGame::new(2);
    let mimic = t.battlefield(P1, "Metallic Mimic");
    t.answer_choose(P0, &[Entity::Object(mimic)]);
    choose_type(&mut t, "Goblin");
    let copy = t.enter(P0, "Phyrexian Metamorph");
    assert_eq!(subtypes(&mut t, copy), ["Goblin", "Shapeshifter"]);
}

/// Tajuru Paragon: "Tajuru Paragon is also a Cleric, Rogue, Warrior, and Wizard."
#[test]
fn a_copy_given_its_types_isnt_also_those_an_ability_adds() {
    cr!("707.9d", "604.3a");
    ruling!(
        "Machine God's Effigy",
        "will not copy any types (such as creature or enchantment) or non-artifact subtypes (such as Phyrexian or Elf) that creature had"
    );
    for name in [
        "The Scarab God",
        "Phyrexian Metamorph",
        "Tajuru Paragon",
        "Machine God's Effigy",
    ] {
        supported(name);
    }
    // "... except it's a 4/4 black Zombie."
    let mut t = TestGame::new(2);
    let god = t.battlefield(P0, "The Scarab God");
    let dead = t.graveyard(P0, "Tajuru Paragon");
    let types = ["Cleric", "Elf", "Rogue", "Warrior", "Wizard"];
    assert_eq!(subtypes(&mut t, dead), types);
    t.lands(P0, "Watery Grave", 4);
    t.activate(P0, god, 0, &[Entity::Object(dead)]).unwrap();
    t.resolve_all();
    let token = t.named_on_battlefield("Tajuru Paragon")[0];
    assert_eq!(subtypes(&mut t, token), ["Zombie"]);

    // "... except it's an artifact in addition to its other types."
    let paragon = t.battlefield(P1, "Tajuru Paragon");
    t.answer_choose(P0, &[Entity::Object(paragon)]);
    let copy = t.enter(P0, "Phyrexian Metamorph");
    assert_eq!(subtypes(&mut t, copy), types);

    // Machine God's Effigy: "... except it's an artifact and it has "{T}: Add {U}." (It's not a
    // creature.)": it doesn't copy the creature types, so neither what gives them all.
    let changeling = t.battlefield(P1, "Woodland Changeling");
    t.answer_choose(P0, &[Entity::Object(changeling)]);
    let effigy = t.enter(P0, "Machine God's Effigy");
    let chars = &t.obj_now(effigy).chars;
    assert_eq!(chars.name, "Woodland Changeling");
    assert!(!chars.card_types.contains(CardType::Creature));
    assert!(!chars.has_keyword(KeywordKind::Changeling));
}

//! CR 205.3: the subtypes with a capital letter inside a word ("Jem'Hadar", "Vau-N'Akat",
//! "Power-Plant") named by the wordings that look up one subtype themselves. The compiler
//! reads text in lowercase, so each must find the type as the rule prints it, not
//! capitalize the word's first letter (leftovers-dec23-1).

use crate::r105_util::card_from_text;
use mtg_engine::ability::*;
use mtg_engine::card::{CardDef, FaceDef};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const TYPES: [&str; 2] = ["Jem'Hadar", "Vau-N'Akat"];

fn face(def: &CardDef) -> &FaceDef {
    &def.faces[0]
}

/// A 1/1 creature card of the type.
fn creature(ty: &str, text: &str) -> CardDef {
    card_from_text(
        "Test Soldier",
        "{1}{B}",
        &format!("Creature — {ty}"),
        Some((1, 1)),
        text,
    )
}

/// The abilities of a card with the text, in words that name `ty` as "[type]".
fn abilities(type_line: &str, text: &str, ty: &str) -> String {
    let pt = type_line.contains("Creature").then_some((1, 1));
    // (Asserts that the whole text is supported.)
    let def = card_from_text(
        "Test Card",
        "{1}",
        type_line,
        pt,
        &text.replace("[type]", ty),
    );
    let printed = format!(
        "{:?}",
        face(&def)
            .chars
            .abilities
            .iter()
            .map(|a| &a.kind)
            .collect::<Vec<_>>()
    );
    // Ability ids differ between two compilations.
    let mut out = String::new();
    let mut rest = printed.as_str();
    while let Some(i) = rest.find("uid: ") {
        out.push_str(&rest[..i]);
        rest = rest[i + 5..].trim_start_matches(|c: char| c.is_ascii_digit());
    }
    out.push_str(rest);
    out.replace(&ty.to_lowercase(), "[type]")
        .replace(ty, "[type]")
}

/// Each wording compiles to the same abilities with these types as with Goblin.
#[test]
fn each_wording_finds_the_type_as_the_rule_prints_it() {
    cr!("205.3m");
    for (type_line, text) in [
        // Tarrian's Journal
        ("Land", "{T}: You may cast a creature spell from your graveyard this turn. If you do, it enters with a finality counter on it and is a [type] in addition to its other types."),
        // Ezio Auditore da Firenze
        ("Creature — Human", "[type] spells you cast have freerunning {B}{B}."),
        // Zinnia, Valley's Voice
        ("Creature — Bird", "[type] spells you cast gain offspring {2} as you cast them."),
        // Dark Impostor, Steward of the Harvest
        ("Creature — Vampire", "{4}{B}{B}: Exile target creature and put a +1/+1 counter on this creature.\nThis creature has all activated abilities of all [type] cards exiled with it."),
        // Allosaurus Shepherd
        ("Creature — Elf", "{4}{G}{G}: Until end of turn, each Elf creature you control has base power and toughness 5/5 and becomes a [type] in addition to its other creature types."),
        // Thranduil, the Elvenking
        ("Creature — Elf", "This creature has all activated abilities of all [type] cards in your graveyard."),
        ("Artifact", "As long as this artifact is on the battlefield, it has all activated abilities of all [type] cards in all graveyards."),
        // Dawn-Blessed Pennant
        ("Artifact", "As this artifact enters, choose Elf, [type], or Merfolk.\nWhenever a permanent you control of the chosen type enters, you gain 1 life."),
        // Sarpadian Empires, Vol. VII
        ("Artifact", "As this artifact enters, choose white Citizen, blue Camarid, or black [type].\n{3}, {T}: Create a 1/1 creature token of the chosen color and type."),
        // A Killer Among Us
        ("Enchantment", "When this enchantment enters, create a 1/1 white Human creature token. Then secretly choose Human, [type], or Elf.\nSacrifice this enchantment, Reveal the creature type you chose: If target attacking creature token is the chosen type, put three +1/+1 counters on it and it gains deathtouch until end of turn."),
        // Artificial Evolution
        ("Instant", "Change the text of target spell or permanent by replacing all instances of one creature type with another. The new creature type can't be [type]."),
        // Sensei Golden-Tail
        ("Creature — Fox", "{1}{W}, {T}: Put a training counter on target creature. That creature gains bushido 1 and becomes a [type] in addition to its other creature types. Activate only as a sorcery."),
    ] {
        let usual = abilities(type_line, text, "Goblin");
        assert!(usual.contains("[type]"), "{text}: {usual}");
        for ty in TYPES {
            assert_eq!(abilities(type_line, text, ty), usual, "{ty}: {text}");
        }
    }
}

/// A word that isn't a subtype isn't taken for one.
#[test]
fn a_word_that_is_no_creature_type_is_not_compiled() {
    cr!("205.3m");
    for text in [
        "Change the text of target spell or permanent by replacing all instances of one creature type with another. The new creature type can't be Island.",
        "{T}: Target creature gets +1/+0 until end of turn. That creature gains bushido 1 and becomes a Cromulent in addition to its other creature types.",
    ] {
        let r = std::panic::catch_unwind(|| {
            card_from_text("Test Card", "{1}", "Artifact", None, text)
        });
        assert!(r.is_err(), "{text}");
    }
}

/// Thranduil's wording: the abilities of the Jem'Hadar cards in the graveyard, and of no
/// other card.
#[test]
fn abilities_of_the_cards_of_the_type_in_the_graveyard() {
    cr!("205.3m", "613.1f");
    for ty in TYPES {
        let mut t = TestGame::new(2);
        let text = format!(
            "This creature has all activated abilities of all {ty} cards in your graveyard."
        );
        let lord = card_from_text("Test Lord", "{B}", "Creature — Elf", Some((2, 2)), &text);
        let lord = t.custom(P0, lord, Zone::Battlefield);
        t.graveyard(P0, "Llanowar Elves");
        t.g.recompute();
        assert_eq!(t.obj_now(lord).chars.abilities.len(), 1);
        t.custom(
            P0,
            creature(ty, "{0}: You gain 1 life."),
            Zone::Graveyard(P0),
        );
        t.g.recompute();
        assert_eq!(t.obj_now(lord).chars.abilities.len(), 2, "{ty}");
        t.activate(P0, lord, 0, &[]).unwrap();
        t.resolve();
        assert_eq!(t.life(P0), 21);
    }
}

/// Sensei Golden-Tail's and Allosaurus Shepherd's wordings give the type a changeling, or a
/// creature printed with it, has.
#[test]
fn a_creature_becomes_the_type() {
    cr!("205.3m", "205.1b");
    for ty in TYPES {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let elves = t.battlefield(P0, "Llanowar Elves");
        let sensei = card_from_text(
            "Test Sensei",
            "{1}{W}",
            "Creature — Fox",
            Some((2, 1)),
            &format!("{{0}}: Put a training counter on target creature. That creature gains bushido 1 and becomes a {ty} in addition to its other creature types."),
        );
        let sensei = t.custom(P0, sensei, Zone::Battlefield);
        let shepherd = card_from_text(
            "Test Shepherd",
            "{G}",
            "Creature — Human",
            Some((1, 1)),
            &format!("{{0}}: Until end of turn, each Elf creature you control has base power and toughness 5/5 and becomes a {ty} in addition to its other creature types."),
        );
        let shepherd = t.custom(P0, shepherd, Zone::Battlefield);
        t.activate(P0, sensei, 0, &[bears.into()]).unwrap();
        t.resolve();
        t.activate(P0, shepherd, 0, &[]).unwrap();
        t.resolve();
        for (id, first) in [(bears, "Bear"), (elves, "Elf")] {
            assert!(t.obj_now(id).chars.has_subtype(ty), "{ty}");
            assert!(t.obj_now(id).chars.has_subtype(first));
        }
        assert!(t.obj_now(bears).chars.has_keyword(KeywordKind::Bushido));
        assert_eq!(t.pt(elves), (5, 5));
        // "[type] creatures you control get +1/+1" sees them as that type.
        let lord = card_from_text(
            "Test Banner",
            "{B}",
            "Enchantment",
            None,
            &format!("{ty} creatures you control get +1/+1."),
        );
        t.custom(P0, lord, Zone::Battlefield);
        t.g.recompute();
        assert_eq!(t.pt(elves), (6, 6), "{ty}");
        assert_eq!(t.pt(bears), (3, 3), "{ty}");
    }
}

/// Artificial Evolution's wording: the excluded type isn't offered as the new word.
#[test]
fn the_new_creature_type_cant_be_it() {
    cr!("205.3m", "612.2");
    for ty in TYPES {
        let text = format!("Change the text of target spell or permanent by replacing all instances of one creature type with another. The new creature type can't be {ty}.");
        let def = card_from_text("Test Evolution", "{U}", "Instant", None, &text);
        let printed = format!("{:?}", face(&def).chars.abilities);
        assert!(
            printed.contains(&format!("exclude: [\"{ty}\"]")),
            "{printed}"
        );
    }
}

/// A land type with a capital inside ("Power-Plant", CR 205.3i) in a list of kinds of land to
/// search for.
#[test]
fn a_land_type_in_a_search_for_one_of_several() {
    cr!("205.3i");
    let text = "Search your library for a basic, Power-Plant, or Locus land card, reveal it, put it into your hand, then shuffle.";
    let mut t = TestGame::new(2);
    let def = card_from_text("Test Search", "{0}", "Sorcery", None, text);
    let c = t.custom(P0, def, Zone::Hand(P0));
    t.library_top(P0, "Volcanic Island");
    let plant = t.library_top(P0, "Urza's Power Plant");
    t.set_step(P0, Step::PrecombatMain);
    t.answer_choose_moved(P0, &[plant.into()]);
    t.cast(P0, c).go();
    t.resolve();
    assert!(t.in_hand(P0, "Urza's Power Plant"));
}

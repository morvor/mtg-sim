//! Casting / playing / paying rules (`GameRule`s of `cast_rules.rs`, CR 601.2f, 601.3,
//! 305.1) compiled from neutral wordings (custom cards, not the cards the wordings come
//! from), with the scopes the grammar accepts. Each checks the compiled ability and its
//! behaviour in a game.

use super::r600_common::compile_def;
use mtg_engine::ability::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

/// The compiled abilities of a custom card with `text`, none unsupported.
fn compiled(name: &str, type_line: &str, text: &str) -> mtg_engine::card::CardDef {
    let def = compile_def(name, type_line, "{1}", text);
    assert!(
        !unsupported(&def),
        "{text}: {:?}",
        def.faces[0].chars.abilities
    );
    def
}

/// Whether a compiled definition has an ability the compiler didn't understand.
fn unsupported(def: &mtg_engine::card::CardDef) -> bool {
    def.faces[0]
        .chars
        .abilities
        .iter()
        .any(|a| matches!(a.kind, AbilityKind::Unsupported(_)))
}

/// The static rule of a definition's first ability.
fn rule_of(def: &mtg_engine::card::CardDef) -> GameRule {
    match &def.faces[0].chars.abilities[0].kind {
        AbilityKind::Static(s) => match &s.effect {
            StaticEffect::Rule(r) => r.clone(),
            other => panic!("not a rule: {other:?}"),
        },
        other => panic!("not a static ability: {other:?}"),
    }
}

#[test]
fn creature_spells_cost_at_least_four_mana() {
    cr!("601.2f");
    let def = compiled(
        "Quadsphere",
        "Artifact",
        "Each creature spell that would cost less than four mana to cast costs four mana to cast.",
    );
    assert!(matches!(
        rule_of(&def),
        GameRule::MinimumSpellCost { mana: 4, .. }
    ));
    let mut t = TestGame::new(2);
    t.custom(P1, def, Zone::Battlefield);
    t.g.recompute();
    // A creature spell: {G} costs four.
    t.lands(P0, "Forest", 3);
    let elf = t.hand(P0, "Llanowar Elves");
    assert!(t.cast(P0, elf).try_go().is_err());
    t.lands(P0, "Forest", 1);
    let elf = t.g.current(elf);
    t.cast(P0, elf).go();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Llanowar Elves").len(), 1);
    // A noncreature spell isn't affected: Giant Growth costs {G}.
    let mut t = TestGame::new(2);
    let def = compiled(
        "Quadsphere",
        "Artifact",
        "Each creature spell that would cost less than four mana to cast costs four mana to cast.",
    );
    t.custom(P1, def, Zone::Battlefield);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.recompute();
    t.lands(P0, "Forest", 1);
    let growth = t.hand(P0, "Giant Growth");
    t.cast(P0, growth).target(bears).go();
    t.resolve();
    assert_eq!(t.g.obj(bears).power(), 5);
}

#[test]
fn unequal_amounts_dont_parse() {
    cr!("601.2f");
    let def = compile_def(
        "Oddsphere",
        "Artifact",
        "{1}",
        "Each spell that would cost less than three mana to cast costs four mana to cast.",
    );
    assert!(unsupported(&def));
}


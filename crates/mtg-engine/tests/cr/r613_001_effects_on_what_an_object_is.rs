//! What effects of one layer do to an object that effects of earlier ones made something else
//! (CR 613.1, 305.7, 205.3d), and what an ability granted doesn't do in the layer before it.

use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// Dryad Arbor is an Island until end of turn and then a copy of Llanowar Elves, no land any
/// more: it has the Elves' types and ability.
#[test]
fn a_land_type_is_set_only_on_a_land() {
    cr!("305.7", "205.3d", "613.1a", "613.1d");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let arbor = t.battlefield(P0, "Dryad Arbor");
    let elves = t.battlefield(P1, "Llanowar Elves");
    let mystic = t.battlefield(P0, "Tideshaper Mystic");
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.activate(P0, mystic, 0, &[arbor.into()]).unwrap();
    t.resolve_all();
    assert!(t.obj_now(arbor).chars.has_subtype("Island"));
    let shape = t.hand(P0, "Cytoshape");
    t.lands(P0, "Tropical Island", 3);
    t.answer_choose(P0, &[elves.into()]);
    t.cast(P0, shape).target(arbor).go();
    t.resolve_all();
    let (is, of) = (&t.obj_now(arbor).chars, &t.obj_now(elves).chars);
    assert_eq!(is.subtypes, of.subtypes);
    assert_eq!(is.abilities.len(), 1);
    assert_eq!(is.abilities[0].text, of.abilities[0].text);
}

/// "Slivers you control have devoid": the ruling has them be colorless too.
#[test]
fn devoid_given_to_a_permanent_makes_it_colorless() {
    cr!("702.114a", "613.1e");
    ruling!(
        "Slivdrazi Monstrosity",
        "Slivers you control have devoid and annihilator 1 and are colorless"
    );
    ruling!(
        "Slivdrazi Monstrosity",
        "While not on the battlefield, it’s all colors"
    );
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Muscle Sliver");
    let theirs = t.battlefield(P1, "Muscle Sliver");
    let card = t.hand(P0, "Slivdrazi Monstrosity");
    let monstrosity = t.battlefield(P0, "Slivdrazi Monstrosity");
    let colors = |t: &TestGame, o| t.obj_now(o).chars.colors.iter().count();
    assert_eq!(
        [card, monstrosity, mine, theirs].map(|o| colors(&t, o)),
        [5, 0, 0, 1]
    );
    assert!(t.obj_now(mine).chars.has_keyword(KeywordKind::Devoid));
}

/// A Saga that enters as a creature without abilities doesn't have the one that has it enter with
/// a lore counter, nor one that triggers.
#[test]
fn a_saga_without_abilities_gets_no_lore_counters() {
    cr!("613.1f", "614.12", "715.3a", "715.4");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Humility");
    t.battlefield(P0, "Opalescence");
    let saga = t.enter(P0, "History of Benalia");
    t.resolve_all();
    assert!(t.on_battlefield(saga));
    assert_eq!(t.counters(saga, "lore"), 0);
    assert!(t.named_on_battlefield("Knight Token").is_empty());
}

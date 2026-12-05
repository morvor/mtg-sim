//! Phyrexian Splicer (formerly hand-written; compiled by `src/oracle/patterns/keyword_chosen_as_cost.rs`).

use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn moves_the_chosen_keyword() {
    cr!("602.2b", "613.1f");
    let mut t = TestGame::new(2);
    let sp = t.battlefield(P0, "Phyrexian Splicer");
    let angel = t.battlefield(P1, "Serra Angel");
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Plains", 2);
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
    t.activate(P0, sp, 0, &[Entity::Object(angel), Entity::Object(bear)])
        .unwrap();
    t.resolve_all();
    assert!(!t.obj_now(angel).has_keyword(KeywordKind::Flying));
    assert!(t.obj_now(bear).has_keyword(KeywordKind::Flying));
}

#[test]
fn the_keyword_is_chosen_before_the_targets() {
    // The ability chosen as part of the cost restricts the first target: with flying
    // chosen, a creature without flying can't be that target.
    cr!("601.2b", "602.2b");
    interp!("choice-in-an-activation-cost-is-made-with-the-modes");
    let mut t = TestGame::new(2);
    let sp = t.battlefield(P0, "Phyrexian Splicer");
    let bear = t.battlefield(P1, "Grizzly Bears");
    let other = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Plains", 2);
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
    assert!(t
        .activate(P0, sp, 0, &[Entity::Object(bear), Entity::Object(other)])
        .is_err());
    // With trample chosen, a creature with trample (Colossal Dreadmaw) can be the first target.
    let crusher = t.battlefield(P1, "Colossal Dreadmaw");
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![2]));
    t.activate(P0, sp, 0, &[Entity::Object(crusher), Entity::Object(other)])
        .unwrap();
    t.resolve_all();
    assert!(!t.obj_now(crusher).has_keyword(KeywordKind::Trample));
    assert!(t.obj_now(other).has_keyword(KeywordKind::Trample));
}

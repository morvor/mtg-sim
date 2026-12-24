//! Oubliette (formerly hand-written; compiled by `src/oracle/patterns/phase_in_tapped.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn the_creature_phases_in_tapped_when_oubliette_leaves() {
    cr!("702.26b", "702.26c", "610.4");
    ruling!(
        "Oubliette",
        "it phases in immediately after Oubliette leaves the battlefield"
    );
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[Entity::Object(bear)]);
    let oub = t.enter(P0, "Oubliette");
    t.resolve_all();
    assert!(t.obj_now(bear).phased_out);
    t.g.destroy(oub, None);
    t.resolve_all();
    assert!(!t.obj_now(bear).phased_out);
    assert!(t.obj_now(bear).tapped);
}

#[test]
fn nothing_happens_if_it_left_before_the_ability_resolved() {
    cr!("610.4c");
    ruling!(
        "Oubliette",
        "the target creature won't be phased out or tapped"
    );
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[Entity::Object(bear)]);
    let oub = t.enter(P0, "Oubliette");
    t.settle();
    // Its ability is on the stack, targeting the Bears.
    assert_eq!(t.stack_len(), 1);
    t.g.destroy(oub, None);
    t.resolve_all();
    assert!(!t.obj_now(bear).phased_out);
    assert!(!t.obj_now(bear).tapped);
}

#[test]
fn phasing_in_tapped_doesnt_trigger_becomes_tapped_abilities() {
    cr!("610.4", "603.2e");
    ruling!(
        "Oubliette",
        "Abilities that trigger when a creature becomes tapped won't trigger when the creature phases in tapped."
    );
    // Fallowsage: "Whenever this creature becomes tapped, you may draw a card."
    let mut t = TestGame::new(2);
    let sage = t.battlefield(P1, "Fallowsage");
    t.answer_targets(P0, &[Entity::Object(sage)]);
    let oub = t.enter(P0, "Oubliette");
    t.resolve_all();
    let hand = t.hand_size(P1);
    t.answer_yes(P1, true);
    t.g.destroy(oub, None);
    t.resolve_all();
    assert!(t.obj_now(sage).tapped);
    assert_eq!(t.hand_size(P1), hand, "no card drawn");
    // Going from untapped to tapped while it's on the battlefield does trigger it.
    t.g.untap(sage);
    t.g.tap(sage);
    t.resolve_all();
    assert_eq!(t.hand_size(P1), hand + 1);
}

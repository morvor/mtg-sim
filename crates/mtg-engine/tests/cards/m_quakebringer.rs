//! Quakebringer (formerly hand-written; compiled by `src/oracle/patterns/triggers_only_if_zones.rs`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn upkeep(t: &mut TestGame) {
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
}

#[test]
fn triggers_on_the_battlefield() {
    cr!("603.2");
    ruling!(
        "Quakebringer",
        "its ability will trigger even if it’s no longer a Giant"
    );
    let mut t = TestGame::new(2);
    let quakebringer = t.battlefield(P0, "Quakebringer");
    upkeep(&mut t);
    assert_eq!(t.life(P1), 18);
    // With Conspiracy naming Bear, it's no longer a Giant and P0 controls no other one.
    let bear = mtg_engine::types::subtype_lists()
        .creature
        .iter()
        .position(|c| c == "Bear")
        .expect("a creature type");
    t.answer(P0, DecisionKind::Option, Answer::Index(bear));
    t.enter(P0, "Conspiracy");
    t.g.recompute();
    assert!(!t.obj_now(quakebringer).chars.has_subtype("Giant"));
    upkeep(&mut t);
    assert_eq!(t.life(P1), 16);
}

#[test]
fn triggers_from_your_graveyard_if_you_control_a_giant() {
    cr!("113.6b", "603.2");
    let mut t = TestGame::new(2);
    t.graveyard(P0, "Quakebringer");
    t.battlefield(P0, "Hill Giant");
    upkeep(&mut t);
    assert_eq!(t.life(P1), 18);
}

#[test]
fn no_trigger_from_the_graveyard_without_a_giant() {
    cr!("113.6b");
    let mut t = TestGame::new(2);
    t.graveyard(P0, "Quakebringer");
    t.battlefield(P0, "Grizzly Bears");
    upkeep(&mut t);
    assert_eq!(t.life(P1), 20);
}

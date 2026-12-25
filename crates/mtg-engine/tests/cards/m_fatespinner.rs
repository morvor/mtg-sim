//! Fatespinner (compiled: a choice of steps and phases skipped this turn, `oracle/patterns/procedures.rs`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn opponent_chooses(choice: usize) -> TestGame {
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Fatespinner");
    t.set_step(P0, Step::End);
    t.answer(P1, DecisionKind::Option, Answer::Index(choice));
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    t.advance_to(P1, Step::End);
    t
}

#[test]
fn skipping_the_combat_phase() {
    cr!("614.1b", "614.10");
    let t = opponent_chooses(2);
    let log = &t.g.turn.step_log;
    assert!(!log.iter().any(|s| s.is_combat()));
    assert!(log.contains(&Step::Draw));
    assert!(log.contains(&Step::PrecombatMain));
}

#[test]
fn skipping_the_main_phase_skips_both() {
    cr!("614.1b", "614.10");
    ruling!("Fatespinner", "your opponent skips them all");
    let t = opponent_chooses(1);
    let log = &t.g.turn.step_log;
    assert!(!log.iter().any(|s| s.is_main()));
    assert!(log.contains(&Step::BeginningOfCombat));
}

#[test]
fn skipping_the_draw_step() {
    cr!("614.1b");
    let t = opponent_chooses(0);
    assert!(!t.g.turn.step_log.contains(&Step::Draw));
    assert!(t.g.turn.step_log.contains(&Step::PrecombatMain));
}

/// A combat phase added after the ability resolved is skipped too; the main phase added
/// with it isn't (Fatespinner's ruling).
#[test]
fn a_combat_phase_added_later_is_skipped_too() {
    cr!("614.1b", "614.10", "500.8");
    ruling!(
        "Fatespinner",
        "even if a new step or phase is added to the turn after the ability resolves"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Fatespinner");
    t.set_step(P0, Step::End);
    t.answer(P1, DecisionKind::Option, Answer::Index(2));
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    t.advance_to(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 4);
    let assault = t.hand(P1, "Relentless Assault");
    t.cast(P1, assault).go();
    t.resolve();
    t.advance_to(P1, Step::End);
    let log = &t.g.turn.step_log;
    assert!(!log.iter().any(|s| s.is_combat()));
    // The precombat, the additional and the postcombat main phases.
    assert_eq!(log.iter().filter(|s| s.is_main()).count(), 3);
}

/// Only the player who chose skips: another opponent's turn has its steps, and their own
/// choice is their own (CR 603.2b: it triggers as each opponent's upkeep begins).
#[test]
fn only_that_player_skips_in_multiplayer() {
    cr!("614.10", "603.2");
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Fatespinner");
    t.set_step(P0, Step::End);
    // P1 skips combat; P2 skips their draw step.
    t.answer(P1, DecisionKind::Option, Answer::Index(2));
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    t.advance_to(P1, Step::End);
    assert!(!t.g.turn.step_log.iter().any(|s| s.is_combat()));
    t.answer(P2, DecisionKind::Option, Answer::Index(0));
    t.advance_to(P2, Step::Upkeep);
    t.resolve_all();
    t.advance_to(P2, Step::End);
    let log = &t.g.turn.step_log;
    assert!(!log.contains(&Step::Draw));
    assert!(log.contains(&Step::BeginningOfCombat));
}

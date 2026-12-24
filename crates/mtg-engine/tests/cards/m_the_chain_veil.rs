//! The Chain Veil (compiled; was hand-written): a rule for the rest of the turn
//! (`GameRule::ExtraLoyaltyActivation`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn planeswalkers_may_activate_one_more_loyalty_ability() {
    cr!("606.3");
    ruling!("The Chain Veil", "essentially be able to activate a loyalty ability of each planeswalker you control a total of twice");
    let mut t = TestGame::new(2);
    let veil = t.battlefield(P0, "The Chain Veil");
    let jace = t.battlefield(P0, "Jace Beleren");
    t.activate(P0, jace, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.activate(P0, jace, 0, &[]).is_err());
    t.lands(P0, "Island", 4);
    t.activate(P0, veil, 0, &[]).unwrap();
    t.resolve_all();
    t.activate(P0, jace, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.activate(P0, jace, 0, &[]).is_err());
}

#[test]
fn planeswalkers_that_come_under_your_control_later_count() {
    cr!("606.3", "613.11");
    ruling!(
        "The Chain Veil",
        "also planeswalkers that come under your control later in the turn"
    );
    let mut t = TestGame::new(2);
    let veil = t.battlefield(P0, "The Chain Veil");
    t.lands(P0, "Island", 4);
    t.activate(P0, veil, 0, &[]).unwrap();
    t.resolve_all();
    let jace = t.battlefield(P0, "Jace Beleren");
    t.activate(P0, jace, 0, &[]).unwrap();
    t.resolve_all();
    t.activate(P0, jace, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.activate(P0, jace, 0, &[]).is_err());
    // An opponent's planeswalker isn't one you control: P0 activates the Veil during P1's
    // turn, and P1's Jace still has only one activation.
    let mut t = TestGame::new(2);
    let veil = t.battlefield(P0, "The Chain Veil");
    t.lands(P0, "Island", 4);
    let theirs = t.battlefield(P1, "Jace Beleren");
    t.advance_to(P1, Step::PrecombatMain);
    t.activate(P0, veil, 0, &[]).unwrap();
    t.resolve_all();
    t.activate(P1, theirs, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.activate(P1, theirs, 0, &[]).is_err());
}

#[test]
fn each_resolution_adds_an_activation_for_the_turn() {
    cr!("606.3", "611.2a");
    ruling!("The Chain Veil", "Each additional time The Chain Veil");
    let mut t = TestGame::new(2);
    let veil = t.battlefield(P0, "The Chain Veil");
    let jace = t.battlefield(P0, "Jace Beleren");
    for _ in 0..2 {
        t.lands(P0, "Island", 4);
        t.g.objects[veil.0 as usize].tapped = false;
        t.activate(P0, veil, 0, &[]).unwrap();
        t.resolve_all();
    }
    for _ in 0..3 {
        t.activate(P0, jace, 0, &[]).unwrap();
        t.resolve_all();
    }
    assert!(t.activate(P0, jace, 0, &[]).is_err());
    // Next turn: once again.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    let jace = t.g.current(jace);
    t.activate(P0, jace, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.activate(P0, jace, 0, &[]).is_err());
}

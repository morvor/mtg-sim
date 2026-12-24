//! Undiscovered Paradise (formerly hand-written; compiled by `src/oracle/patterns/next_untap_step.rs`, `NextTurnPart::UntapStep`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn returns_to_hand_during_your_next_untap_step() {
    cr!("502.3", "502.4");
    let mut t = TestGame::new(2);
    let land = t.battlefield(P0, "Undiscovered Paradise");
    t.activate(P0, land, 0, &[]).unwrap();
    // Not during the opponent's untap step.
    t.advance_to(P1, Step::Upkeep);
    assert!(t.on_battlefield(land));
    t.advance_to(P0, Step::Upkeep);
    assert!(t.in_hand(P0, "Undiscovered Paradise"));
}

#[test]
fn stays_if_not_tapped_for_mana() {
    cr!("502.3");
    let mut t = TestGame::new(2);
    let used = t.battlefield(P0, "Undiscovered Paradise");
    t.activate(P0, used, 0, &[]).unwrap();
    // Another one, which something else tapped, untaps as the first returns to P0's hand.
    let land = t.battlefield(P0, "Undiscovered Paradise");
    t.g.tap(land);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    assert!(t.in_hand(P0, "Undiscovered Paradise"));
    assert_eq!(t.named_on_battlefield("Undiscovered Paradise"), [land]);
    assert!(!t.obj_now(land).tapped);
}

#[test]
fn it_returns_even_if_it_doesnt_untap() {
    cr!("502.3");
    ruling!(
        "Undiscovered Paradise",
        "It will return even if some effect prevents you from untapping it."
    );
    // Rising Waters: "Lands don't untap during their controllers' untap steps."
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Rising Waters");
    let land = t.battlefield(P0, "Undiscovered Paradise");
    t.activate(P0, land, 0, &[]).unwrap();
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    assert!(t.in_hand(P0, "Undiscovered Paradise"));
}

#[test]
fn a_new_object_doesnt_return() {
    cr!("502.3", "400.7");
    ruling!(
        "Undiscovered Paradise",
        "Only returns to owner’s hand if it is still on the battlefield"
    );
    // Tapped for mana, then returned to hand and played again: the land on the battlefield
    // is a new object, which stays.
    let mut t = TestGame::new(2);
    let land = t.battlefield(P0, "Undiscovered Paradise");
    t.activate(P0, land, 0, &[]).unwrap();
    t.g.move_object(
        land,
        mtg_engine::object::Zone::Hand(P0),
        mtg_engine::events::MoveCause::Return,
        Some(P0),
    );
    let again = t.battlefield(P0, "Undiscovered Paradise");
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    assert!(t.on_battlefield(again));
}

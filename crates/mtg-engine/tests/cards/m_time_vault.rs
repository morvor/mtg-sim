//! Time Vault (compiled: a "skip that turn instead" replacement, `oracle/patterns/replacement_grammar_scopes.rs`): "If you would begin your turn
//! while ~ is tapped, you may skip that turn instead. If you do, untap ~." (CR 614.10).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn skipping_a_turn_untaps_it_and_the_next_player_takes_a_turn() {
    cr!("614.10", "614.10a");
    ruling!(
        "Time Vault",
        "Time Vault untaps before anything else happens in the next turn"
    );
    let mut t = TestGame::new(2);
    let vault = t.battlefield(P0, "Time Vault");
    t.g.tap(vault);
    t.set_step(P1, Step::PrecombatMain);
    let turns = t.g.player(P0).turns_taken;
    t.answer_yes(P0, true);
    // P0's turn is skipped: the next turn is P1's again.
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.g.player(P0).turns_taken, turns);
    assert!(!t.obj_now(vault).tapped);
}

#[test]
fn declining_takes_the_turn_and_it_stays_tapped() {
    cr!("614.10");
    ruling!(
        "Time Vault",
        "The choice of whether or not to skip a turn is made as that turn would begin"
    );
    let mut t = TestGame::new(2);
    let vault = t.battlefield(P0, "Time Vault");
    t.g.tap(vault);
    t.set_step(P1, Step::PrecombatMain);
    t.answer_yes(P0, false);
    t.advance_to(P0, Step::Upkeep);
    // "doesn't untap during your untap step".
    assert!(t.obj_now(vault).tapped);
}

#[test]
fn an_untapped_vault_offers_no_skip() {
    cr!("614.10");
    ruling!("Time Vault", "only if Time Vault is tapped at that time");
    for tapped in [true, false] {
        let mut t = TestGame::new(2);
        let vault = t.battlefield(P0, "Time Vault");
        if tapped {
            t.g.tap(vault);
        }
        t.set_step(P1, Step::PrecombatMain);
        t.advance_to(P0, Step::Upkeep);
        // P0 is asked about their turn only with the vault tapped, and takes it by default.
        let offers = t
            .asked()
            .iter()
            .filter(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }))
            .count();
        assert_eq!(offers, usize::from(tapped));
        assert_eq!(t.obj_now(vault).tapped, tapped);
    }
}

#[test]
fn tap_for_an_extra_turn_then_skip_the_next_turn_to_untap_it() {
    cr!("614.10", "500.7");
    let mut t = TestGame::new(2);
    let vault = t.battlefield(P0, "Time Vault");
    t.set_step(P0, Step::PrecombatMain);
    t.activate(P0, vault, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.obj_now(vault).tapped);
    let turns = t.g.player(P0).turns_taken;
    // The extra turn would begin with the vault tapped: skip it.
    t.answer_yes(P0, true);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.g.player(P0).turns_taken, turns);
    assert!(!t.obj_now(vault).tapped);
}

#[test]
fn skipping_skips_one_turn_however_many_extra_turns_it_made() {
    cr!("614.10", "500.7");
    ruling!("Time Vault", "This wording means that you no longer end up skipping multiple turns if you find a way to activate the ability multiple times.");
    let mut t = TestGame::new(2);
    let vault = t.battlefield(P0, "Time Vault");
    t.set_step(P0, Step::PrecombatMain);
    t.activate(P0, vault, 0, &[]).unwrap();
    t.resolve_all();
    t.g.untap(vault);
    t.activate(P0, vault, 0, &[]).unwrap();
    t.resolve_all();
    let (p0, p1) = (t.g.player(P0).turns_taken, t.g.player(P1).turns_taken);
    // The first extra turn is skipped; the second, which P0 doesn't choose to skip, is
    // taken, and the vault untaps as it begins (CR 614.10b).
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::Upkeep);
    assert_eq!(t.g.player(P0).turns_taken, p0 + 1);
    assert_eq!(t.g.player(P1).turns_taken, p1);
    assert!(!t.obj_now(vault).tapped);
}

/// The untap is the first thing that happens in the next turn that actually occurs (CR
/// 614.10b), not as the turn is skipped: as P0's second extra turn would begin, the vault
/// is still tapped, so P0 may skip that turn too; it untaps as P1's turn begins.
#[test]
fn the_vault_untaps_as_the_next_turn_that_actually_occurs_begins() {
    cr!("614.10b");
    rulesguru!(842);
    ruling!(
        "Time Vault",
        "Time Vault untaps before anything else happens in the next turn"
    );
    let mut t = TestGame::new(2);
    let vault = t.battlefield(P0, "Time Vault");
    t.set_step(P0, Step::PrecombatMain);
    t.activate(P0, vault, 0, &[]).unwrap();
    t.resolve_all();
    t.g.untap(vault);
    t.activate(P0, vault, 0, &[]).unwrap();
    t.resolve_all();
    let (p0, p1) = (t.g.player(P0).turns_taken, t.g.player(P1).turns_taken);
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.advance_to(P1, Step::Upkeep);
    // Both extra turns were offered and skipped.
    let offers = t.asked()[from..]
        .iter()
        .filter(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }))
        .count();
    assert_eq!(offers, 2);
    assert_eq!(t.g.player(P0).turns_taken, p0);
    assert_eq!(t.g.player(P1).turns_taken, p1 + 1);
    assert!(!t.obj_now(vault).tapped);
}

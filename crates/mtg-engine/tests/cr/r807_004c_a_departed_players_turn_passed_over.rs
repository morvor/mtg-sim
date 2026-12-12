//! CR 807.4c-d with 800.4k-m: in Grand Melee a turn marker passes over a player who has
//! left the game. Had they been in the game, the marker would have come to them, and their
//! turn would have begun at once unless another marker sat within the three seats to their
//! left, or else once the player four seats to their left took that marker; their "until
//! your next turn" effects end then (800.4m), not when the marker's new holder, who may
//! have to wait longer (807.4d), begins their turn.

use super::r800_common::*;
use crate::r105_util::card_from_text;
use mtg_engine::game::GameConfig;
use mtg_engine::multiplayer::grand_melee;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn holder_of(g: &mtg_engine::Game, i: usize) -> (PlayerId, bool) {
    let m = &grand_melee::markers(g)[i];
    (m.holder, m.taking_turn)
}

/// Ten players, markers at P0 and P4. During P0's turn, P1 makes P0's Hill Giant 1/1
/// until P1's next turn, then leaves the game. Returns the game and the Giant.
fn diminished_then_left() -> (TestGame, ObjectId) {
    let mut t = TestGame::with_config(
        10,
        GameConfig {
            starting_player: Some(P0),
            ..GameConfig::grand_melee()
        },
    );
    grand_melee::ensure(&mut t.g);
    for i in 0..10u8 {
        for _ in 0..6 {
            t.library_top(PlayerId(i), "Island");
        }
    }
    let giant = t.battlefield(P0, "Hill Giant");
    let c = card_from_text(
        "Instant Diminish",
        "{0}",
        "Instant",
        None,
        "Until your next turn, creatures target player controls have base power and toughness 1/1.",
    );
    let spell = t.custom(P1, c, Zone::Hand(P1));
    t.cast(P1, spell).target(P0).go();
    t.resolve();
    t.g.recompute();
    assert_eq!(t.pt(giant), (1, 1));
    concede(&mut t, P1);
    (t, giant)
}

#[test]
fn a_departed_players_turn_would_have_begun_as_the_marker_passed_them() {
    cr!("807.4c", "807.4d", "800.4k", "800.4m");
    interp!("grand-melee-departed-turn-as-the-marker-passes");
    let (mut t, giant) = diminished_then_left();
    // P4's turn ends first: the second marker goes to P5, who begins.
    grand_melee::switch_to(&mut t.g, 1);
    t.set_step(P4, Step::End);
    assert!(t.g.run_until(40_000, |g| holder_of(g, 1) == (P5, true)));
    assert_eq!(holder_of(&t.g, 0), (P0, true));
    t.g.recompute();
    assert_eq!(t.pt(giant), (1, 1));
    // P0's turn ends: the first marker passes over P1 to P2, who waits (P5 is within the
    // three seats to P2's left). P1's turn could have begun (no marker within P2, P3, P4):
    // the effect ends now.
    assert!(t.g.run_until(40_000, |g| holder_of(g, 0).0 == P2));
    assert_eq!(holder_of(&t.g, 0), (P2, false));
    t.g.recompute();
    assert_eq!(t.pt(giant), (3, 3));
}

#[test]
fn a_departed_players_turn_would_have_waited_for_the_other_marker() {
    cr!("807.4c", "807.4d", "800.4m");
    interp!("grand-melee-departed-turn-as-the-marker-passes");
    let (mut t, giant) = diminished_then_left();
    // P0's turn ends first: the first marker passes over P1 to P2, who waits (P4 is within
    // the three seats to P2's left). So would P1 have waited: P4 is within P2, P3, P4.
    t.set_step(P0, Step::End);
    assert!(t.g.run_until(40_000, |g| holder_of(g, 0).0 == P2));
    assert_eq!(holder_of(&t.g, 0), (P2, false));
    assert_eq!(holder_of(&t.g, 1), (P4, true));
    t.g.recompute();
    assert_eq!(t.pt(giant), (1, 1));
    // P4's turn ends: P5, four seats to P1's left, takes the second marker. P1's turn would
    // have begun now, while P2 still waits (P5 is within the three seats to P2's left).
    grand_melee::switch_to(&mut t.g, 1);
    t.set_step(P4, Step::End);
    assert!(t.g.run_until(40_000, |g| holder_of(g, 1) == (P5, true)));
    assert_eq!(holder_of(&t.g, 0), (P2, false));
    t.g.recompute();
    assert_eq!(t.pt(giant), (3, 3));
}

/// Ten players, markers at P0 and P4. During P0's turn, P1 gains control of P0's Grizzly
/// Bears and phases it out, then leaves the game: control goes back to P0 (CR 800.4a), but
/// the Bears phased out under P1's control.
fn phased_out_under_departed() -> (TestGame, ObjectId) {
    let mut t = TestGame::with_config(
        10,
        GameConfig {
            starting_player: Some(P0),
            ..GameConfig::grand_melee()
        },
    );
    grand_melee::ensure(&mut t.g);
    for i in 0..10u8 {
        for _ in 0..6 {
            t.library_top(PlayerId(i), "Island");
        }
    }
    let bears = t.battlefield(P0, "Grizzly Bears");
    let steal = card_from_text(
        "Instant Theft",
        "{0}",
        "Instant",
        None,
        "Gain control of target creature.",
    );
    let spell = t.custom(P1, steal, Zone::Hand(P1));
    t.cast(P1, spell).target(bears).go();
    t.resolve();
    let fade = card_from_text(
        "Instant Fade",
        "{0}",
        "Instant",
        None,
        "Target creature phases out.",
    );
    let spell = t.custom(P1, fade, Zone::Hand(P1));
    t.cast(P1, spell).target(bears).go();
    t.resolve();
    assert!(t.obj_now(bears).phased_out);
    concede(&mut t, P1);
    assert!(t.obj_now(bears).phased_out);
    (t, bears)
}

#[test]
fn a_departed_players_phased_out_permanent_phases_in_at_the_next_untap_step_of_any_marker() {
    cr!("702.26n", "807.4c", "807.4d", "800.4k");
    interp!("grand-melee-departed-turn-as-the-marker-passes");
    let (mut t, bears) = phased_out_under_departed();
    // P0's turn ends: the first marker passes over P1 to P2, who waits (P4 is within the
    // three seats to P2's left); so would P1 have waited. P4's turn ends: P5, four seats to
    // P1's left, takes the second marker, and P1's turn would have begun then. The next
    // untap step is P5's, which begins at once: the Bears phases in then, though P2, the
    // first marker's holder, still waits.
    t.set_step(P0, Step::End);
    assert!(t.g.run_until(40_000, |g| holder_of(g, 0).0 == P2));
    assert!(t.obj_now(bears).phased_out);
    grand_melee::switch_to(&mut t.g, 1);
    t.set_step(P4, Step::End);
    assert!(t.g.run_until(40_000, |g| holder_of(g, 1) == (P5, true)
        && g.turn.step != Step::Untap));
    assert_eq!(holder_of(&t.g, 0), (P2, false));
    assert!(!t.obj_now(bears).phased_out);
    assert_eq!(t.obj_now(bears).controller, P0);
}

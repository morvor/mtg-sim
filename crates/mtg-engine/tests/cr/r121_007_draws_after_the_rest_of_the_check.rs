//! CR 121.7: the card draws a replacement effect makes ("If you would lose the game, instead
//! draw seven cards ...") happen after the parts of the event that weren't replaced. For a
//! loss that is a state-based action, that's the rest of the check (CR 704.3, a single
//! event): a creature dying in it isn't there any more as the cards are drawn.

use mtg_data::{cr, interp, ruling};
use mtg_engine::testing::{TestGame, P0, P1};

/// P1's Razorkin Needlehead ("Whenever an opponent draws a card, this creature deals 1
/// damage to them") and P0, at 2 life, are dealt 2 damage by P0's Earthquake.
fn earthquake(t: &mut TestGame) {
    t.library_top(P0, "Forest");
    t.battlefield(P1, "Razorkin Needlehead");
    for _ in 0..9 {
        t.library_top(P0, "Forest");
    }
    t.g.players[P0.idx()].life = 2;
    t.lands(P0, "Mountain", 3);
    let quake = t.hand(P0, "Earthquake");
    t.cast(P0, quake).x(2).go();
    t.resolve_all();
}

#[test]
fn stunning_reversal_draws_after_the_creatures_dying_with_its_player() {
    cr!("121.7", "704.3", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Stunning Reversal",
        "Stunning Reversal’s effect applies any time you would lose the game, even if you’re not losing due to your life total being 0 or less."
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 4);
    let reversal = t.hand(P0, "Stunning Reversal");
    t.cast(P0, reversal).go();
    t.resolve_all();
    let hand = t.hand_size(P0);
    earthquake(&mut t);
    // The Needlehead died in the check that replaced P0's loss: it saw none of the draws.
    assert!(t.in_graveyard(P1, "Razorkin Needlehead"));
    assert_eq!(t.hand_size(P0), hand + 7);
    assert!(!t.has_lost(P0), "{}", t.dump_log());
    assert_eq!(t.life(P0), 1);
}

#[test]
fn lichs_mirror_shuffles_with_the_check_and_draws_after_it() {
    // "... instead shuffle your hand, your graveyard, and all permanents you own into your
    // library, then draw seven cards": the shuffle is part of the event, the draws aren't.
    cr!("121.7", "704.3", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lich's Mirror");
    earthquake(&mut t);
    assert!(t.in_graveyard(P1, "Razorkin Needlehead"));
    assert_eq!(t.hand_size(P0), 7);
    assert_eq!(t.life(P0), 20, "{}", t.dump_log());
}

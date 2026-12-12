//! Noxious Vapors (compiled: `Effect::Procedure`, `oracle/patterns/procedures.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn keeps_one_card_of_each_color_and_lands() {
    cr!("701.9a");
    let mut t = TestGame::new(2);
    let bolt = t.hand(P1, "Lightning Bolt");
    t.hand(P1, "Shock");
    t.hand(P1, "Grizzly Bears");
    t.hand(P1, "Forest");
    t.lands(P0, "Swamp", 3);
    let s = t.hand(P0, "Noxious Vapors");
    t.cast(P0, s).go();
    t.answer_choose(P1, &[bolt.into()]);
    t.resolve();
    assert!(t.in_hand(P1, "Lightning Bolt"));
    assert!(t.in_hand(P1, "Grizzly Bears"));
    assert!(t.in_hand(P1, "Forest"));
    assert!(t.in_graveyard(P1, "Shock"));
    assert_eq!(t.hand_size(P1), 3);
}

/// Lightning Helix (red and white) may be the card kept as the red one and as the white
/// one: the player keeps it and discards Shock and Savannah Lions. Or it's kept as one
/// color, and another card as the other.
#[test]
fn a_multicolored_card_may_be_kept_for_each_of_its_colors() {
    cr!("608.2d", "701.9a");
    interp!("one-of-each-quality-may-repeat-an-object");
    for helix_for_both in [true, false] {
        let mut t = TestGame::new(2);
        let helix = t.hand(P1, "Lightning Helix");
        let lions = t.hand(P1, "Savannah Lions");
        t.hand(P1, "Shock");
        t.lands(P0, "Swamp", 3);
        let s = t.hand(P0, "Noxious Vapors");
        t.cast(P0, s).go();
        // White first, then red (the colors in WUBRG order).
        if helix_for_both {
            t.answer_choose(P1, &[helix.into()]);
        } else {
            t.answer_choose(P1, &[lions.into()]);
        }
        t.answer_choose(P1, &[helix.into()]);
        t.resolve();
        assert!(t.in_hand(P1, "Lightning Helix"));
        assert!(t.in_graveyard(P1, "Shock"));
        assert_eq!(t.in_hand(P1, "Savannah Lions"), !helix_for_both);
        assert_eq!(t.hand_size(P1), if helix_for_both { 1 } else { 2 });
    }
}

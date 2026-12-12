//! Haakon, Stromgald Scourge (compiled; was hand-written): a permission to cast it from
//! your graveyard and `GameRule::CastOnlyFromOwn` (CR 601.3).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn cast_from_your_graveyard() {
    cr!("601.3");
    ruling!(
        "Haakon, Stromgald Scourge",
        "While Haakon is in your graveyard, you may cast it"
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 3);
    let h = t.graveyard(P0, "Haakon, Stromgald Scourge");
    t.cast(P0, h).go();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Haakon, Stromgald Scourge").len(), 1);
}

#[test]
fn not_from_your_hand() {
    cr!("601.3");
    ruling!(
        "Haakon, Stromgald Scourge",
        "Haakon can't be cast from your hand"
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 3);
    let h = t.hand(P0, "Haakon, Stromgald Scourge");
    assert!(t.cast(P0, h).try_go().is_err());
}

#[test]
fn knights_from_your_graveyard_only_while_haakon_is_on_the_battlefield() {
    // "As long as Haakon is on the battlefield, you may cast Knight spells from your
    // graveyard": a static ability of the permanent (CR 113.6), compiled without the
    // condition that says so.
    cr!("601.3", "113.6");
    ruling!(
        "Haakon, Stromgald Scourge",
        "The same applies for Knight cards you cast from your graveyard while Haakon is on the battlefield"
    );
    for on_battlefield in [true, false] {
        let mut t = TestGame::new(2);
        if on_battlefield {
            t.battlefield(P0, "Haakon, Stromgald Scourge");
        } else {
            t.graveyard(P0, "Haakon, Stromgald Scourge");
        }
        t.lands(P0, "Plains", 2);
        let knight = t.graveyard(P0, "White Knight");
        assert_eq!(
            t.cast(P0, knight).try_go().is_ok(),
            on_battlefield,
            "Haakon on the battlefield: {on_battlefield}"
        );
    }
}

#[test]
fn not_from_exile_even_with_another_effects_permission() {
    cr!("601.3");
    ruling!(
        "Haakon, Stromgald Scourge",
        "even if an effect such as that of Spelljack or Muse Vessel would otherwise allow you to"
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 3);
    t.lands(P0, "Forest", 2);
    let haakon = t.exile(P0, "Haakon, Stromgald Scourge");
    let bears = t.exile(P0, "Grizzly Bears");
    // "You may cast that card for as long as it remains exiled" for both.
    mtg_engine::casting::grant_play_permission(
        &mut t.g,
        P0,
        vec![haakon, bears],
        mtg_engine::ability::Duration::Permanent,
        false,
        None,
    );
    t.g.recompute();
    assert!(t.cast(P0, haakon).try_go().is_err());
    t.cast(P0, bears).go();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}

//! CR 305.1, 305.2a, 614.6: a land a player plays that a replacement effect puts into
//! another zone instead of onto the battlefield. It counts as the land played this turn
//! either way; whether "plays a land" abilities trigger depends on how the replacement is
//! worded (register `land-play-replaced-into-another-zone`, provisional): the land play's
//! own move sent elsewhere (Containment Priest's "exile it instead") is announced as a land
//! play, a land whose own "instead" puts it into its owner's graveyard ("If you don't, put
//! it into its owner's graveyard") isn't. Left undecided by
//! `land-play-replaced-by-its-own-instead-is-played` and registered by work item
//! register-sweep-7.

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

/// P0 plays `land` from hand with City of Traitors ("When you play another land, sacrifice
/// this land.") and Horn of Greed ("Whenever a player plays a land, that player draws a
/// card.") on the battlefield and an Island on top of the library. Returns the game, the
/// land's card and City of Traitors.
fn play(land: &str, setup: impl FnOnce(&mut TestGame)) -> (TestGame, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    let city = t.battlefield(P0, "City of Traitors");
    t.battlefield(P0, "Horn of Greed");
    t.library_top(P0, "Island");
    setup(&mut t);
    let card = t.hand(P0, land);
    t.play_land(P0, card).unwrap();
    t.resolve_all();
    (t, card, city)
}

#[test]
fn a_land_played_that_its_own_replacement_puts_into_the_graveyard_isnt_announced() {
    cr!("305.1", "305.2a", "614.6");
    interp!("land-play-replaced-into-another-zone");
    ruling!(
        "Lotus Vale",
        "If you don't sacrifice the lands, Lotus Vale never enters — it goes directly to your graveyard."
    );
    // Heart of Yavimaya ("If this land would enter, sacrifice a Forest instead. If you do,
    // put this land onto the battlefield. If you don't, put it into its owner's
    // graveyard.") with no Forest, and Lotus Vale ("... sacrifice two untapped lands
    // instead. ...") with no untapped land (City of Traitors tapped): each goes to the
    // graveyard. The land play counts (no other land can be played this turn), but neither
    // City of Traitors nor Horn of Greed triggers.
    for land in ["Heart of Yavimaya", "Lotus Vale"] {
        let (mut t, card, city) = play(land, |t| {
            let city = t.named_on_battlefield("City of Traitors")[0];
            assert!(t.g.tap(city));
        });
        assert_eq!(t.zone(t.g.current(card)), Zone::Graveyard(P0), "{land}");
        assert_eq!(t.g.players[0].lands_played_this_turn, 1, "{land}");
        assert!(
            t.on_battlefield(city),
            "{land}: City of Traitors didn't trigger"
        );
        assert_eq!(t.hand_size(P0), 0, "{land}: Horn of Greed didn't trigger");
        let forest = t.hand(P0, "Forest");
        assert!(
            t.play_land(P0, forest).is_err(),
            "{land}: the turn's land play is used"
        );
    }
}

#[test]
fn a_land_played_into_containment_priests_exile_is_announced() {
    cr!("305.1", "305.2a", "614.6");
    interp!("land-play-replaced-into-another-zone");
    ruling!(
        "Dryad Arbor",
        "Dryad Arbor is played as a land. It doesn't use the stack, it's not a spell, it can't be responded to, it has no mana cost, and it counts as your land play for the turn."
    );
    // Dryad Arbor (a Land Creature) played with P1's Containment Priest ("If a nontoken
    // creature would enter and it wasn't cast, exile it instead.") on the battlefield: the
    // land play's move is sent to exile. The land play counts, and it's announced: City of
    // Traitors is sacrificed and Horn of Greed draws P0 a card.
    let (mut t, card, city) = play("Dryad Arbor", |t| {
        t.battlefield(P1, "Containment Priest");
    });
    assert_eq!(t.zone(t.g.current(card)), Zone::Exile);
    assert_eq!(t.g.players[0].lands_played_this_turn, 1);
    assert!(t.in_graveyard(P0, "City of Traitors"), "{}", t.dump_log());
    assert!(!t.on_battlefield(city));
    assert_eq!(t.hand_size(P0), 1, "Horn of Greed drew the Island");
    let island = t.g.find_in_zone(Zone::Hand(P0), "Island")[0];
    assert!(
        t.play_land(P0, island).is_err(),
        "the turn's land play is used"
    );
}

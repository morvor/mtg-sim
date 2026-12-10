//! CR 305.1, 701.18a: a land is played even when its own replacement effect is what puts
//! it onto the battlefield ("If ~ would enter, sacrifice a Forest instead. If you do, put
//! ~ onto the battlefield."). "Whenever/When you play a land" abilities trigger on it.
//! Found by the every-card sweep of verified-refresh-final: the engine announced the
//! land play only when the land's own move went through, so City of Traitors stayed and
//! the sweep counted these lands as never played.

use mtg_engine::testing::*;
use mtg_engine::*;

/// Plays `land` (from P0's hand) with City of Traitors and `lands` on P0's battlefield;
/// returns the game and the land's card id.
fn play_with_city(land: &str, lands: &[&str]) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    t.battlefield(P0, "City of Traitors");
    for l in lands {
        t.battlefield(P0, l);
    }
    let card = t.hand(P0, land);
    t.play_land(P0, card).unwrap();
    t.resolve_all();
    (t, card)
}

#[test]
fn a_land_its_own_replacement_puts_onto_the_battlefield_was_played() {
    cr!("305.1", "701.18a", "614.1a");
    ruling!(
        "City of Traitors",
        "City of Traitors does not trigger on lands that are put onto the battlefield without playing them."
    );
    // Heart of Yavimaya: "If Heart of Yavimaya would enter, sacrifice a Forest instead.
    // If you do, put Heart of Yavimaya onto the battlefield."
    let (t, heart) = play_with_city("Heart of Yavimaya", &["Forest"]);
    let heart = t.g.current(heart);
    assert!(t.on_battlefield(heart), "Heart entered");
    assert!(t.in_graveyard(P0, "Forest"), "the Forest was sacrificed");
    assert!(
        t.in_graveyard(P0, "City of Traitors"),
        "Heart of Yavimaya was played: City of Traitors's trigger sacrificed it"
    );
    assert_eq!(t.g.players[0].lands_played_this_turn, 1);

    // Lotus Vale: "sacrifice two untapped lands instead".
    let (t, vale) = play_with_city("Lotus Vale", &["Plains", "Island"]);
    let vale = t.g.current(vale);
    assert!(t.on_battlefield(vale), "Lotus Vale entered");
    assert!(t.in_graveyard(P0, "City of Traitors"));
}

#[test]
fn a_land_entering_by_its_own_move_is_played_as_before() {
    cr!("305.1", "603.2");
    // The ordinary case is unchanged: a land played that enters by its own move triggers
    // City of Traitors.
    let (t, forest) = play_with_city("Forest", &[]);
    assert!(t.on_battlefield(t.g.current(forest)));
    assert!(t.in_graveyard(P0, "City of Traitors"));
    assert_eq!(t.g.players[0].lands_played_this_turn, 1);
}

//! CR 406.3a: "A card exiled face down has no characteristics, but the spell or ability
//! that exiled it may allow it to be played from exile. Unless that card is being cast
//! face down (see rule 708.4), the card is turned face up just before the player announces
//! that they are playing the card (see rule 601.2)." A land card exiled face down and
//! played enters as the land it is: its own replacement effects apply (CR 614.12). (A land
//! play is never a face-down cast: casting Zoetic Cavern face down with morph isn't playing
//! it as a land.) Found reviewing the land-play fix of verified-refresh-final: a land
//! Praetor's Grasp exiled was still face down as it was played, so Azorius Guildgate
//! entered untapped and Heart of Yavimaya without its Forest.

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Casts Praetor's Grasp for P0 on P1, exiling P1's `name` from their library face down,
/// in P0's main phase; returns the exiled card.
fn grasp(t: &mut TestGame, name: &str) -> ObjectId {
    let card = t.library_top(P1, name);
    t.lands(P0, "Swamp", 3);
    t.set_step(P0, Step::PrecombatMain);
    t.answer_choose(P0, &[Entity::Object(card)]);
    let spell = t.hand(P0, "Praetor's Grasp");
    t.cast(P0, spell).target(P1).go();
    t.resolve_all();
    let card = t.g.current(card);
    assert_eq!(t.zone(card), Zone::Exile);
    assert!(t.g.obj(card).face_down);
    card
}

#[test]
fn a_land_exiled_face_down_is_played_as_the_land_it_is() {
    cr!("406.3a", "614.12");
    ruling!(
        "Praetor's Grasp",
        "Playing a card exiled with Praetor’s Grasp follows all the normal rules for playing that card. You must pay its costs, and you must follow all timing restrictions, for example."
    );
    // Azorius Guildgate: "This land enters tapped."
    let mut t = TestGame::new(2);
    let gate = grasp(&mut t, "Azorius Guildgate");
    t.play_land(P0, gate).unwrap();
    let gate = t.g.current(gate);
    assert!(t.on_battlefield(gate));
    assert!(!t.obj_now(gate).face_down);
    assert!(t.obj_now(gate).tapped, "it entered tapped");

    // Heart of Yavimaya: "If this land would enter, sacrifice a Forest instead. If you do,
    // put this land onto the battlefield." Its player sacrifices their Forest, and it was
    // played (City of Traitors).
    let mut t = TestGame::new(2);
    t.battlefield(P0, "City of Traitors");
    t.battlefield(P0, "Forest");
    let heart = grasp(&mut t, "Heart of Yavimaya");
    t.play_land(P0, heart).unwrap();
    t.resolve_all();
    assert!(t.on_battlefield(t.g.current(heart)));
    assert!(t.in_graveyard(P0, "Forest"), "the Forest was sacrificed");
    assert!(t.in_graveyard(P0, "City of Traitors"));
}

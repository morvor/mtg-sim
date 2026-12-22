//! CR 305.1, 701.18a: a land is played even when its own replacement effect is what puts
//! it onto the battlefield ("If ~ would enter, sacrifice a Forest instead. If you do, put
//! ~ onto the battlefield."). "Whenever/When you play a land" abilities trigger on it, and
//! it didn't enter "without being played", even if it left again at once; the same land
//! put onto the battlefield by an effect isn't played (CR 305.4).
//! Found by the every-card sweep of verified-refresh-final: the engine announced the
//! land play only when the land's own move went through, so City of Traitors stayed and
//! the sweep counted these lands as never played.

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Plays `land` (from P0's hand) with City of Traitors and `lands` on P0's battlefield,
/// the lands its replacement sacrifices (City of Traitors, untapped too, kept by choice);
/// returns the game and the land's card id.
fn play_with_city(land: &str, lands: &[&str]) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    t.battlefield(P0, "City of Traitors");
    let ids: Vec<Entity> = lands
        .iter()
        .map(|l| Entity::Object(t.battlefield(P0, l)))
        .collect();
    let card = t.hand(P0, land);
    t.answer_choose(P0, &ids);
    t.play_land(P0, card).unwrap();
    t.resolve_all();
    (t, card)
}

/// `p` puts `land` from their hand onto the battlefield with Walking Atlas ("{T}: You may
/// put a land card from your hand onto the battlefield.").
fn put_with_walking_atlas(t: &mut TestGame, p: PlayerId, land: ObjectId) {
    let atlas = t.battlefield(p, "Walking Atlas");
    t.answer_yes(p, true);
    t.answer_choose(p, &[Entity::Object(land)]);
    t.activate(p, atlas, 0, &[]).unwrap();
    t.resolve_all();
}

#[test]
fn a_land_its_own_replacement_puts_onto_the_battlefield_was_played() {
    cr!("305.1", "701.18a", "614.1a");
    interp!("land-play-replaced-by-its-own-instead-is-played");
    // Heart of Yavimaya: "If this land would enter, sacrifice a Forest instead. If you do,
    // put this land onto the battlefield."
    let (t, heart) = play_with_city("Heart of Yavimaya", &["Forest"]);
    let heart = t.g.current(heart);
    assert!(t.on_battlefield(heart), "Heart entered");
    assert!(t.in_graveyard(P0, "Forest"), "the Forest was sacrificed");
    assert!(
        t.in_graveyard(P0, "City of Traitors"),
        "Heart of Yavimaya was played: City of Traitors's trigger sacrificed it"
    );
    assert_eq!(t.g.players[0].lands_played_this_turn, 1);

    // Lotus Vale: "sacrifice two untapped lands instead" (the Plains and the Island).
    let (t, vale) = play_with_city("Lotus Vale", &["Plains", "Island"]);
    let vale = t.g.current(vale);
    assert!(t.on_battlefield(vale), "Lotus Vale entered");
    assert!(t.in_graveyard(P0, "Plains") && t.in_graveyard(P0, "Island"));
    assert!(
        t.in_graveyard(P0, "City of Traitors"),
        "Lotus Vale was played: City of Traitors's trigger sacrificed it"
    );

    // Sheltered Valley, worded differently: "If this land would enter, instead sacrifice
    // each other permanent named Sheltered Valley you control, then put this land onto the
    // battlefield."
    let (t, valley) = play_with_city("Sheltered Valley", &["Sheltered Valley"]);
    assert!(
        t.on_battlefield(t.g.current(valley)),
        "Sheltered Valley entered"
    );
    assert!(
        t.in_graveyard(P0, "Sheltered Valley"),
        "the other one was sacrificed"
    );
    assert!(
        t.in_graveyard(P0, "City of Traitors"),
        "Sheltered Valley was played: City of Traitors's trigger sacrificed it"
    );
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

#[test]
fn the_same_land_put_onto_the_battlefield_by_an_effect_wasnt_played() {
    cr!("305.4", "701.18a");
    ruling!(
        "City of Traitors",
        "City of Traitors does not trigger on lands that are put onto the battlefield without playing them."
    );
    ruling!(
        "Heart of Yavimaya",
        "You have to sacrifice a forest before this card is put onto the battlefield, and no matter how it is put onto the battlefield."
    );
    let mut t = TestGame::new(2);
    let city = t.battlefield(P0, "City of Traitors");
    t.battlefield(P0, "Forest");
    let heart = t.hand(P0, "Heart of Yavimaya");
    put_with_walking_atlas(&mut t, P0, heart);
    assert!(t.on_battlefield(t.g.current(heart)), "Heart entered");
    assert!(t.in_graveyard(P0, "Forest"), "the Forest was sacrificed");
    assert!(t.on_battlefield(city), "City of Traitors didn't trigger");
    assert_eq!(t.g.players[0].lands_played_this_turn, 0);
}

#[test]
fn a_land_its_own_replacement_puts_onto_the_battlefield_didnt_enter_without_being_played() {
    cr!("305.1", "305.4", "614.6");
    interp!("land-play-replaced-by-its-own-instead-is-played");
    // Deep Gnome Terramancer: "Whenever one or more lands enter under an opponent's
    // control without being played, you may search your library for a Plains card, put
    // it onto the battlefield tapped, then shuffle." The move that puts Heart of Yavimaya
    // onto the battlefield is its land play as modified by its replacement effect.
    for played in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Deep Gnome Terramancer");
        t.library_top(P0, "Plains");
        t.set_step(P1, Step::PrecombatMain);
        t.battlefield(P1, "Forest");
        let heart = t.hand(P1, "Heart of Yavimaya");
        t.answer_yes(P0, true);
        if played {
            t.play_land(P1, heart).unwrap();
            t.resolve_all();
        } else {
            put_with_walking_atlas(&mut t, P1, heart);
        }
        assert!(t.on_battlefield(t.g.current(heart)), "played: {played}");
        assert!(t.in_graveyard(P1, "Forest"), "played: {played}");
        assert_eq!(
            t.named_on_battlefield("Plains").len(),
            usize::from(!played),
            "played: {played}"
        );
    }
}

#[test]
fn a_land_its_own_replacement_puts_onto_the_battlefield_was_played_though_it_left_at_once() {
    cr!("305.1", "614.6", "616.1f");
    interp!("land-play-replaced-by-its-own-instead-is-played");
    ruling!(
        "Land Equilibrium",
        "If a land that would enter has its own \"If [this land] would enter\" replacement effect, the player who will control that land chooses which replacement effect to apply. After applying one, if the other one would still be applicable, it's then applied."
    );
    // Land Equilibrium: "If an opponent who controls at least as many lands as you do would
    // put a land onto the battlefield, that player instead puts that land onto the
    // battlefield then sacrifices a land of their choice." P1 applies Heart of Yavimaya's
    // replacement first, then Land Equilibrium's to the move that puts Heart onto the
    // battlefield, and sacrifices Heart itself: Heart was played all the same (City of
    // Traitors, not Deep Gnome Terramancer, triggers), as a Forest played and sacrificed
    // that way is.
    for land in ["Forest", "Heart of Yavimaya"] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Land Equilibrium");
        t.battlefield(P0, "Deep Gnome Terramancer");
        t.library_top(P0, "Plains");
        t.set_step(P1, Step::PrecombatMain);
        t.battlefield(P1, "City of Traitors");
        let forest = t.battlefield(P1, "Forest");
        let card = t.hand(P1, land);
        let heart = land == "Heart of Yavimaya";
        if heart {
            // Heart's replacement first, sacrificing the Forest.
            t.answer(P1, DecisionKind::Replacement, Answer::Index(1));
            t.answer_choose(P1, &[Entity::Object(forest)]);
        }
        // Land Equilibrium's sacrifice: the land just played.
        t.answer_choose_moved(P1, &[Entity::Object(card)]);
        t.answer_yes(P0, true);
        t.play_land(P1, card).unwrap();
        t.resolve_all();
        if heart {
            let orders: Vec<(PlayerId, Vec<String>)> = t
                .asked()
                .into_iter()
                .filter_map(|(p, d)| match d {
                    Decision::ChooseReplacement { options } => Some((p, options)),
                    _ => None,
                })
                .collect();
            assert_eq!(orders.len(), 1, "{orders:?}");
            assert_eq!(orders[0].0, P1, "the player who will control Heart chooses");
            assert!(
                orders[0].1[1].starts_with("Heart of Yavimaya"),
                "{orders:?}"
            );
            assert!(
                t.in_graveyard(P1, "Forest"),
                "the Forest was sacrificed for Heart"
            );
        }
        assert_eq!(t.zone(t.g.current(card)), Zone::Graveyard(P1), "{land}");
        assert!(
            t.in_graveyard(P1, "City of Traitors"),
            "{land} was played: City of Traitors's trigger sacrificed it"
        );
        assert!(
            t.named_on_battlefield("Plains").is_empty(),
            "{land} didn't enter without being played"
        );
        assert_eq!(t.g.players[1].lands_played_this_turn, 1, "{land}");
    }
}

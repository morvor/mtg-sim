//! CR 305.1, 305.2a, 614.6: a land a player plays that a replacement effect puts into
//! another zone instead of onto the battlefield was played all the same (register
//! `land-play-replaced-into-another-zone`, decided by the user on Dec 23): it counts as the
//! land played this turn, "plays a land" abilities trigger, and "if you played a land this
//! turn" holds, whether the land play's own move is sent elsewhere (Containment Priest's
//! "exile it instead") or the land's own "instead" puts it into its owner's graveyard ("If
//! you don't, put it into its owner's graveyard").

use mtg_engine::mana::ManaType;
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
fn a_land_played_that_its_own_replacement_puts_into_the_graveyard_was_played() {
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
    // graveyard. It was played: no other land can be played this turn, City of Traitors is
    // sacrificed and Horn of Greed draws P0 a card.
    for land in ["Heart of Yavimaya", "Lotus Vale"] {
        let (mut t, card, city) = play(land, |t| {
            let city = t.named_on_battlefield("City of Traitors")[0];
            assert!(t.g.tap(city));
        });
        assert_eq!(t.zone(t.g.current(card)), Zone::Graveyard(P0), "{land}");
        assert_eq!(t.g.players[0].lands_played_this_turn, 1, "{land}");
        assert!(
            !t.on_battlefield(city),
            "{land}: City of Traitors triggered"
        );
        assert_eq!(t.hand_size(P0), 1, "{land}: Horn of Greed drew the Island");
        let forest = t.hand(P0, "Forest");
        assert!(
            t.play_land(P0, forest).is_err(),
            "{land}: the turn's land play is used"
        );
    }
}

#[test]
fn a_land_played_into_containment_priests_exile_was_played() {
    cr!("305.1", "305.2a", "614.6");
    interp!("land-play-replaced-into-another-zone");
    ruling!(
        "Dryad Arbor",
        "Dryad Arbor is played as a land. It doesn't use the stack, it's not a spell, it can't be responded to, it has no mana cost, and it counts as your land play for the turn."
    );
    // Dryad Arbor (a Land Creature) played with P1's Containment Priest ("If a nontoken
    // creature would enter and it wasn't cast, exile it instead.") on the battlefield: the
    // land play's move is sent to exile. It was played: City of Traitors is sacrificed and
    // Horn of Greed draws P0 a card.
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

#[test]
fn river_of_tears_counts_a_land_played_wherever_it_ended_up() {
    cr!("305.1", "305.2a", "614.6");
    interp!("land-play-replaced-into-another-zone");
    ruling!(
        "River of Tears",
        "River of Tears produces {B} only after you've played a land, not after you've put a land onto the battlefield"
    );
    // River of Tears ("{T}: Add {U}. If you played a land this turn, add {B} instead."):
    // {B} after Heart of Yavimaya went to the graveyard, and after Dryad Arbor went into
    // Containment Priest's exile; {U} without a land played.
    for land in [None, Some("Heart of Yavimaya"), Some("Dryad Arbor")] {
        let mut t = TestGame::new(2);
        let river = t.battlefield(P0, "River of Tears");
        t.battlefield(P1, "Containment Priest");
        if let Some(land) = land {
            let card = t.hand(P0, land);
            t.play_land(P0, card).unwrap();
            assert!(!t.on_battlefield(t.g.current(card)), "{land}");
        }
        t.activate(P0, river, 0, &[]).unwrap();
        let pool = &t.g.players[0].mana_pool;
        assert_eq!(
            (pool.count(ManaType::U) == 1, pool.count(ManaType::B) == 1,),
            (land.is_none(), land.is_some()),
            "{land:?}"
        );
    }
}

#[test]
fn a_land_that_cant_enter_the_battlefield_cant_be_played() {
    cr!("101.2", "614.17", "701.18a");
    interp!("land-play-replaced-into-another-zone");
    ruling!(
        "Soulless Jailer",
        "Putting a permanent card onto the battlefield from a graveyard is an impossible action while Soulless Jailer is on the battlefield."
    );
    ruling!(
        "Grafdigger's Cage",
        "Players can still play lands from graveyards or libraries if an effect allows them to do so."
    );
    // P0 has Crucible of Worlds ("You may play lands from your graveyard.") and Horn of
    // Greed. A land that can't enter from the graveyard isn't offered and can't be played:
    // nothing triggers, and the turn's land play is still available. Grafdigger's Cage stops
    // creature cards only (Dryad Arbor).
    for (hoser, land, ok) in [
        ("Grizzly Bears", "Forest", true),
        ("Soulless Jailer", "Forest", false),
        ("Grafdigger's Cage", "Forest", true),
        ("Grafdigger's Cage", "Dryad Arbor", false),
        ("Worms of the Earth", "Forest", false),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Crucible of Worlds");
        t.battlefield(P0, "Horn of Greed");
        t.battlefield(P1, hoser);
        t.library_top(P0, "Island");
        let card = t.graveyard(P0, land);
        t.set_step(P0, turn::Step::PrecombatMain);
        t.g.recompute();
        let what = format!("{hoser} {land}");
        let offered = format!("{:?}", t.g.legal_actions(P0)).contains("PlayLand");
        assert_eq!(offered, ok, "{what}");
        assert_eq!(t.play_land(P0, card).is_ok(), ok, "{what}");
        t.resolve_all();
        assert_eq!(t.on_battlefield(t.g.current(card)), ok, "{what}");
        assert_eq!(t.hand_size(P0), ok as usize, "{what}: Horn of Greed");
        assert_eq!(t.g.players[0].lands_played_this_turn, ok as u32, "{what}");
    }
}

#[test]
fn djinn_of_wishes_exiles_a_land_that_cant_enter() {
    cr!("101.2", "614.17", "118.12");
    interp!("land-play-replaced-into-another-zone");
    // "Reveal the top card of your library. You may play that card without paying its mana
    // cost. If you don't, exile it.": Dryad Arbor can't be put onto the battlefield from the
    // library with Grafdigger's Cage, so it isn't played.
    for cage in [false, true] {
        let mut t = TestGame::new(2);
        let djinn = t.enter(P0, "Djinn of Wishes");
        t.lands(P0, "Island", 4);
        if cage {
            t.battlefield(P1, "Grafdigger's Cage");
        }
        let card = t.library_top(P0, "Dryad Arbor");
        t.set_step(P0, turn::Step::PrecombatMain);
        t.answer_yes(P0, true);
        t.activate(P0, djinn, 0, &[]).unwrap();
        t.resolve_all();
        let zone = if cage { Zone::Exile } else { Zone::Battlefield };
        assert_eq!(t.zone(t.g.current(card)), zone, "{cage}: {}", t.dump_log());
    }
}

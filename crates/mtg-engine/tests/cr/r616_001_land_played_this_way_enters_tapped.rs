//! CR 614.1d, 616.1, 614.5: "Each land played this way enters tapped." (Lightstall
//! Inquisitor) is a continuous effect that reads "[Objects] enter ...": a replacement
//! effect, which the player who will control the land orders with the land's own
//! replacement effect ("If this land would enter, sacrifice a Forest instead. If you do,
//! put this land onto the battlefield.", Heart of Yavimaya). Applied first, it modifies an
//! event that Heart's effect then replaces (CR 614.6) and doesn't apply again to the land
//! Heart's effect puts onto the battlefield (CR 614.5): Heart enters untapped. Applied
//! second, it applies to that land, which was played all the same: Heart enters tapped.
//! Found by the review of verified-refresh-final: the tapped term travelled with the land
//! play's own move, and the engine never offered the second order.

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0's Lightstall Inquisitor has P1 exile Heart of Yavimaya; P1 then plays it with a
/// Forest to sacrifice, applying first the effect whose option starts with `first`.
/// Returns the game and Heart's card.
fn play_exiled_heart(first: &str) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    let heart = t.hand(P1, "Heart of Yavimaya");
    t.answer_choose(P1, &[Entity::Object(heart)]);
    t.enter(P0, "Lightstall Inquisitor");
    t.resolve_all();
    assert_eq!(t.zone(heart), Zone::Exile);
    let forest = t.battlefield(P1, "Forest");
    t.set_step(P1, Step::PrecombatMain);
    let index = if first == "Heart of Yavimaya" { 0 } else { 1 };
    t.answer(P1, DecisionKind::Replacement, Answer::Index(index));
    t.answer_choose(P1, &[Entity::Object(forest)]);
    let c = t.g.current(heart);
    t.play_land(P1, c).expect("play the exiled Heart of Yavimaya");
    t.resolve_all();
    let orders: Vec<(PlayerId, Vec<String>)> = t
        .asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseReplacement { options } => Some((p, options)),
            _ => None,
        })
        .collect();
    assert_eq!(orders.len(), 1, "{orders:?}");
    assert_eq!(orders[0].0, P1, "the player who will control Heart orders them");
    assert!(orders[0].1[0].starts_with("Heart of Yavimaya"), "{orders:?}");
    assert!(orders[0].1[1].starts_with("Lightstall Inquisitor"), "{orders:?}");
    assert!(orders[0].1[index].starts_with(first));
    assert!(t.in_graveyard(P1, "Forest"), "the Forest was sacrificed for Heart");
    assert!(t.on_battlefield(heart));
    assert_eq!(t.g.players[1].lands_played_this_turn, 1);
    (t, heart)
}

#[test]
fn heart_of_yavimaya_played_this_way_enters_tapped_or_not_as_its_player_orders_the_effects() {
    cr!("614.1d", "616.1", "616.1e", "616.1f", "614.5", "614.6");
    interp!("land-played-this-way-enters-tapped-is-ordered");
    interp!("land-play-replaced-by-its-own-instead-is-played");
    ruling!(
        "Heart of Yavimaya",
        "You have to sacrifice a forest before this card is put onto the battlefield, and no matter how it is put onto the battlefield."
    );
    ruling!(
        "Lightstall Inquisitor",
        "Playing the exiled card follows all normal timing restrictions."
    );
    // Heart's effect first: the land it puts onto the battlefield was played this way.
    let (t, heart) = play_exiled_heart("Heart of Yavimaya");
    assert!(t.obj_now(heart).tapped, "Heart's effect first: enters tapped");
    // The tapped effect first: Heart's effect replaces the event it modified.
    let (t, heart) = play_exiled_heart("Lightstall Inquisitor");
    assert!(!t.obj_now(heart).tapped, "the tapped effect first: enters untapped");
    // The effect was made for the land play only.
    assert!(
        t.g.replacements.is_empty(),
        "{:?}",
        t.g.replacements.iter().map(|r| r.id).collect::<Vec<_>>()
    );
}

#[test]
fn a_land_played_this_way_with_spelunking_enters_tapped_or_not_as_its_player_orders_the_effects() {
    // Spelunking: "Lands you control enter untapped." Both are replacement effects on the
    // land's entering (CR 614.1d), ordered by its player (CR 616.1): the tapped effect
    // first, then Spelunking's, untaps it; the other order leaves it tapped.
    cr!("614.1d", "616.1", "616.1e", "616.1f");
    interp!("land-played-this-way-enters-tapped-is-ordered");
    for (first, tapped) in [("Spelunking", true), ("Lightstall Inquisitor", false)] {
        let mut t = TestGame::new(2);
        let forest = t.hand(P1, "Forest");
        t.answer_choose(P1, &[Entity::Object(forest)]);
        t.enter(P0, "Lightstall Inquisitor");
        t.resolve_all();
        t.battlefield(P1, "Spelunking");
        t.set_step(P1, Step::PrecombatMain);
        let index = if first == "Spelunking" { 0 } else { 1 };
        t.answer(P1, DecisionKind::Replacement, Answer::Index(index));
        let c = t.g.current(forest);
        t.play_land(P1, c).expect("play the exiled Forest");
        let orders: Vec<Vec<String>> = t
            .asked()
            .into_iter()
            .filter_map(|(_, d)| match d {
                Decision::ChooseReplacement { options } => Some(options),
                _ => None,
            })
            .collect();
        assert_eq!(orders.len(), 1, "{orders:?}");
        assert!(orders[0][index].starts_with(first), "{orders:?}");
        assert!(t.on_battlefield(forest));
        assert_eq!(t.obj_now(forest).tapped, tapped, "{first} first");
    }
}

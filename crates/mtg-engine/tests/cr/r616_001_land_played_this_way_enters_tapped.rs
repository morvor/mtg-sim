//! CR 614.1d, 616.1, 614.5: "Each land played this way enters tapped." (Lightstall
//! Inquisitor) is a continuous effect that reads "[Objects] enter ...": a replacement
//! effect, which the player who will control the land orders with the land's own
//! replacement effect ("If this land would enter, sacrifice a Forest instead. If you do,
//! put this land onto the battlefield.", Heart of Yavimaya). Applied first, it modifies an
//! event that Heart's effect then replaces (CR 614.6), and how the land was to enter is
//! kept (register `settled-entry-survives-its-own-instead`): Heart enters tapped. Applied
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
    t.play_land(P1, c)
        .expect("play the exiled Heart of Yavimaya");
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
    assert_eq!(
        orders[0].0, P1,
        "the player who will control Heart orders them"
    );
    assert!(
        orders[0].1[0].starts_with("Heart of Yavimaya"),
        "{orders:?}"
    );
    assert!(
        orders[0].1[1].starts_with("Lightstall Inquisitor"),
        "{orders:?}"
    );
    assert!(orders[0].1[index].starts_with(first));
    assert!(
        t.in_graveyard(P1, "Forest"),
        "the Forest was sacrificed for Heart"
    );
    assert!(t.on_battlefield(heart));
    assert_eq!(t.g.players[1].lands_played_this_turn, 1);
    (t, heart)
}

#[test]
fn heart_of_yavimaya_played_this_way_enters_tapped_in_whichever_order_its_player_applies_the_effects(
) {
    cr!("614.1d", "616.1", "616.1e", "616.1f", "614.5", "614.6");
    interp!("land-played-this-way-enters-tapped-is-ordered");
    interp!("land-play-replaced-by-its-own-instead-is-played");
    interp!("settled-entry-survives-its-own-instead");
    ruling!(
        "Heart of Yavimaya",
        "You have to sacrifice a forest before this card is put onto the battlefield, and no matter how it is put onto the battlefield."
    );
    // Heart's effect first: the land it puts onto the battlefield was played this way.
    let (t, heart) = play_exiled_heart("Heart of Yavimaya");
    assert!(
        t.obj_now(heart).tapped,
        "Heart's effect first: enters tapped"
    );
    // The tapped effect first: Heart's effect replaces the event it modified, and the land
    // it puts onto the battlefield enters as that event had it enter.
    let (t, heart) = play_exiled_heart("Lightstall Inquisitor");
    assert!(
        t.obj_now(heart).tapped,
        "the tapped effect first: enters tapped"
    );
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

#[test]
fn heart_of_yavimaya_played_this_way_without_a_forest_goes_to_the_graveyard_and_the_effect_ends() {
    // With no Forest to sacrifice, Heart's effect puts it into its owner's graveyard: the
    // land never enters, so the tapped effect, whichever was applied first, does nothing
    // (CR 614.7), and it ends with the land play; Heart was played all the same (register
    // `land-play-replaced-by-its-own-instead-is-played`).
    cr!("614.7");
    interp!("land-played-this-way-enters-tapped-is-ordered");
    for first in [0usize, 1] {
        let mut t = TestGame::new(2);
        let heart = t.hand(P1, "Heart of Yavimaya");
        t.answer_choose(P1, &[Entity::Object(heart)]);
        t.enter(P0, "Lightstall Inquisitor");
        t.resolve_all();
        assert_eq!(t.zone(heart), Zone::Exile);
        t.set_step(P1, Step::PrecombatMain);
        t.answer(P1, DecisionKind::Replacement, Answer::Index(first));
        let c = t.g.current(heart);
        t.play_land(P1, c)
            .expect("play the exiled Heart of Yavimaya");
        t.resolve_all();
        assert_eq!(
            t.zone(t.g.current(heart)),
            Zone::Graveyard(P1),
            "order {first}"
        );
        assert_eq!(t.g.players[1].lands_played_this_turn, 1, "order {first}");
        assert!(
            t.g.replacements.is_empty(),
            "order {first}: {:?}",
            t.g.replacements.iter().map(|r| r.id).collect::<Vec<_>>()
        );
    }
}

/// Asserts that P0 was asked once to order replacement effects, `first` being option `index`.
fn assert_ordered_once(t: &TestGame, index: usize, first: &str) {
    let orders: Vec<(PlayerId, Vec<String>)> = t
        .asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseReplacement { options } => Some((p, options)),
            _ => None,
        })
        .collect();
    assert_eq!(orders.len(), 1, "{orders:?}");
    assert_eq!(orders[0].0, P0);
    assert!(orders[0].1[index].starts_with(first), "{orders:?}");
}

#[test]
fn what_any_other_effect_says_stays_when_the_permanents_own_effect_is_applied_after_it() {
    // P1's Kismet: "Artifacts, creatures, and lands your opponents control enter tapped."
    // Applied before "If this land would enter, sacrifice two untapped lands instead. If you
    // do, put this land onto the battlefield.", it modifies the entering that effect
    // replaces, and what it says of that entering stays.
    cr!("614.1d", "614.5", "614.6", "616.1e", "616.1f");
    interp!("settled-entry-survives-its-own-instead");
    for (index, first) in [(0, "Kismet"), (1, "Lotus Vale")] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Kismet");
        t.lands(P0, "Forest", 2);
        let vale = t.hand(P0, "Lotus Vale");
        t.answer(P0, DecisionKind::Replacement, Answer::Index(index));
        t.play_land(P0, vale).expect("play Lotus Vale");
        t.settle();
        assert_ordered_once(&t, index, first);
        assert!(t.on_battlefield(vale), "{first}: {}", t.dump_log());
        assert!(t.named_on_battlefield("Forest").is_empty(), "{first}");
        assert!(t.obj_now(vale).tapped, "{first} first");
    }
    // Doubling Season: "If an effect would put one or more counters on a permanent you control,
    // it puts twice that many of those counters on that permanent instead.", as Perennation
    // returns Mox Diamond "with a hexproof counter and an indestructible counter on it".
    for (index, first) in [(1, "Doubling Season"), (0, "Mox Diamond")] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Doubling Season");
        for (land, n) in [("Plains", 1), ("Swamp", 1), ("Forest", 4)] {
            t.lands(P0, land, n);
        }
        t.hand(P0, "Island");
        let mox = t.graveyard(P0, "Mox Diamond");
        let spell = t.hand(P0, "Perennation");
        t.answer(P0, DecisionKind::Replacement, Answer::Index(index));
        t.answer_yes(P0, true);
        t.cast(P0, spell).target(mox).go();
        t.resolve_all();
        assert_ordered_once(&t, index, first);
        assert!(t.on_battlefield(mox), "{first}: {}", t.dump_log());
        assert!(t.in_graveyard(P0, "Island"), "{first}");
        for kind in ["hexproof", "indestructible"] {
            assert_eq!(t.counters(mox, kind), 2, "{first} first: {kind}");
        }
    }
}

/// Puts Jorn, God of Winter // Kaldring, the Rimestaff onto the battlefield as Kaldring,
/// the Rimestaff, under `p`'s control.
fn kaldring(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let id = t.battlefield(p, "Jorn, God of Winter // Kaldring, the Rimestaff");
    let o = &mut t.g.objects[id.0 as usize];
    o.face = mtg_engine::object::FaceState::Back;
    o.base = o
        .card
        .clone()
        .expect("a card")
        .characteristics(mtg_engine::object::FaceState::Back);
    t.g.recompute();
    id
}

#[test]
fn a_snow_land_played_with_kaldrings_permission_enters_tapped_or_not_with_spelunking_as_ordered() {
    // Kaldring, the Rimestaff: "{T}: You may play target snow permanent card from your
    // graveyard this turn. If you do, it enters tapped." Its "it enters tapped" is the same
    // term as Lightstall Inquisitor's "Each land played this way enters tapped": a
    // replacement effect on the land's entering (CR 614.1d) that its player orders with
    // Spelunking's "Lands you control enter untapped." (CR 616.1). Before, it was an
    // instruction of the land play's move, which Spelunking's effect always untapped.
    cr!("614.1d", "616.1", "616.1e", "616.1f");
    interp!("land-played-this-way-enters-tapped-is-ordered");
    for (first, tapped) in [("Spelunking", true), ("Kaldring", false)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Spelunking");
        let forest = t.graveyard(P0, "Snow-Covered Forest");
        let staff = kaldring(&mut t, P0);
        t.activate(P0, staff, 0, &[Entity::Object(forest)]).unwrap();
        t.resolve();
        let index = if first == "Spelunking" { 0 } else { 1 };
        t.answer(P0, DecisionKind::Replacement, Answer::Index(index));
        t.play_land(P0, forest)
            .expect("play the Snow-Covered Forest");
        t.settle();
        let orders: Vec<(PlayerId, Vec<String>)> = t
            .asked()
            .into_iter()
            .filter_map(|(p, d)| match d {
                Decision::ChooseReplacement { options } => Some((p, options)),
                _ => None,
            })
            .collect();
        assert_eq!(orders.len(), 1, "{orders:?}");
        assert_eq!(orders[0].0, P0);
        assert!(orders[0].1[index].starts_with(first), "{orders:?}");
        assert!(t.on_battlefield(forest));
        assert_eq!(t.obj_now(forest).tapped, tapped, "{first} first");
        assert!(t.g.replacements.is_empty(), "{first} first");
    }
}

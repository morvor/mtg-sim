//! CR 614.6, 616.1: what a replacement effect does after the event it modifies ("that
//! player instead puts that land onto the battlefield then sacrifices a land of their
//! choice", Land Equilibrium) belongs to that event: it happens once the modified event
//! has happened, not when some other event that another replacement effect causes while
//! the event is still being modified or performed (Heart of Yavimaya's "sacrifice a Forest
//! instead. If you do, put this land onto the battlefield.") is done.
//! Found by the review of verified-refresh-final: the riders were kept in one game-wide
//! queue, which the Forest's sacrifice ran before Heart entered.

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P1 plays Heart of Yavimaya with a Forest and a Mountain under P0's Land Equilibrium,
/// applying `first` (0: Land Equilibrium, 1: Heart of Yavimaya) first, sacrificing the
/// Forest for Heart and Heart for Land Equilibrium. Returns the game, Heart's card and the
/// Mountain.
fn play_heart(first: usize) -> (TestGame, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Land Equilibrium");
    t.set_step(P1, Step::PrecombatMain);
    let forest = t.battlefield(P1, "Forest");
    let mountain = t.battlefield(P1, "Mountain");
    let heart = t.hand(P1, "Heart of Yavimaya");
    t.answer(P1, DecisionKind::Replacement, Answer::Index(first));
    t.answer_choose(P1, &[Entity::Object(forest)]);
    t.answer_choose_moved(P1, &[Entity::Object(heart)]);
    t.play_land(P1, heart).unwrap();
    t.resolve_all();
    (t, heart, mountain)
}

/// The lands P1 was offered to sacrifice for Land Equilibrium (the decision after the
/// Forest's).
fn sacrifice_offers(t: &TestGame) -> Vec<Vec<Entity>> {
    t.asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if p == P1 => Some(candidates),
            _ => None,
        })
        .collect()
}

#[test]
fn land_equilibriums_sacrifice_comes_after_heart_of_yavimaya_enters_in_either_order() {
    cr!("614.6", "616.1", "616.1f");
    interp!("rider-order");
    ruling!(
        "Land Equilibrium",
        "If a land that would enter has its own \"If [this land] would enter\" replacement effect, the player who will control that land chooses which replacement effect to apply. After applying one, if the other one would still be applicable, it's then applied."
    );
    ruling!(
        "Land Equilibrium",
        "If an opponent puts a land onto the battlefield under their own control, they may sacrifice that same land."
    );
    ruling!(
        "Heart of Yavimaya",
        "You have to sacrifice a forest before this card is put onto the battlefield"
    );
    for first in [0, 1] {
        let (t, heart, mountain) = play_heart(first);
        let orders: Vec<Vec<String>> = t
            .asked()
            .into_iter()
            .filter_map(|(_, d)| match d {
                Decision::ChooseReplacement { options } => Some(options),
                _ => None,
            })
            .collect();
        assert_eq!(orders.len(), 1, "order {first}: {orders:?}");
        assert!(orders[0][0].starts_with("Land Equilibrium"), "{orders:?}");
        assert!(orders[0][1].starts_with("Heart of Yavimaya"), "{orders:?}");
        assert!(t.in_graveyard(P1, "Forest"), "order {first}: Heart's Forest");
        let offers = sacrifice_offers(&t);
        assert_eq!(offers.len(), 2, "order {first}: {offers:?}");
        assert!(
            offers[1]
                .iter()
                .any(|e| e.object().map(|o| t.g.obj(o).name().to_string()) == Some("Heart of Yavimaya".to_string())),
            "order {first}: Heart was on the battlefield when Land Equilibrium's sacrifice \
             was made: {offers:?}"
        );
        assert_eq!(
            t.zone(t.g.current(heart)),
            Zone::Graveyard(P1),
            "order {first}: P1 sacrificed Heart for Land Equilibrium"
        );
        assert!(t.g.is_live(mountain), "order {first}: the Mountain stayed");
        assert_eq!(t.g.players[1].lands_played_this_turn, 1);
    }
}

#[test]
fn land_equilibriums_sacrifice_comes_after_lotus_vale_enters_in_either_order() {
    cr!("614.6", "616.1", "616.1f");
    interp!("rider-order");
    ruling!(
        "Land Equilibrium",
        "If an opponent puts a land onto the battlefield under their own control, they may sacrifice that same land."
    );
    // Lotus Vale: "If this land would enter, sacrifice two untapped lands instead. If you
    // do, put this land onto the battlefield. ...": its sacrifice doesn't run Land
    // Equilibrium's, applied first or not; P1 then sacrifices Lotus Vale itself.
    for first in [0, 1] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Land Equilibrium");
        t.set_step(P1, Step::PrecombatMain);
        let forest = t.battlefield(P1, "Forest");
        let mountain = t.battlefield(P1, "Mountain");
        let vale = t.hand(P1, "Lotus Vale");
        t.answer(P1, DecisionKind::Replacement, Answer::Index(first));
        t.answer_choose(P1, &[Entity::Object(forest), Entity::Object(mountain)]);
        t.answer_choose_moved(P1, &[Entity::Object(vale)]);
        t.play_land(P1, vale).unwrap();
        t.resolve_all();
        assert!(t.in_graveyard(P1, "Forest") && t.in_graveyard(P1, "Mountain"));
        let offers = sacrifice_offers(&t);
        assert_eq!(offers.len(), 2, "order {first}: {offers:?}");
        let names: Vec<String> = offers[1]
            .iter()
            .filter_map(|e| e.object())
            .map(|o| t.g.obj(o).name().to_string())
            .collect();
        assert_eq!(
            names,
            ["Lotus Vale"],
            "order {first}: Lotus Vale was on the battlefield for Land Equilibrium's sacrifice"
        );
        assert_eq!(t.zone(t.g.current(vale)), Zone::Graveyard(P1), "order {first}");
    }
}

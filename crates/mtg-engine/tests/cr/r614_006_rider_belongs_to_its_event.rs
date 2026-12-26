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
    t.offered()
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
        let orders: Vec<(PlayerId, Vec<String>)> = t
            .offered()
            .into_iter()
            .filter_map(|(p, d)| match d {
                Decision::ChooseReplacement { options } => Some((p, options)),
                _ => None,
            })
            .collect();
        assert_eq!(orders.len(), 1, "order {first}: {orders:?}");
        assert_eq!(
            orders[0].0, P1,
            "the player who will control Heart orders them"
        );
        assert!(orders[0].1[0].starts_with("Land Equilibrium"), "{orders:?}");
        assert!(
            orders[0].1[1].starts_with("Heart of Yavimaya"),
            "{orders:?}"
        );
        assert!(
            t.in_graveyard(P1, "Forest"),
            "order {first}: Heart's Forest"
        );
        let offers = sacrifice_offers(&t);
        assert_eq!(offers.len(), 2, "order {first}: {offers:?}");
        assert!(
            offers[1]
                .iter()
                .any(|e| e.object().map(|o| t.g.obj(o).name().to_string())
                    == Some("Heart of Yavimaya".to_string())),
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
        assert_eq!(
            t.zone(t.g.current(vale)),
            Zone::Graveyard(P1),
            "order {first}"
        );
    }
}

#[test]
fn land_equilibriums_sacrifice_comes_after_a_land_whose_as_enters_choice_sacrifices_enters() {
    // A land whose "As this land enters" choice makes an event (a sacrifice: no real land
    // has one) under Land Equilibrium, applied first: the choice is made as the land
    // enters, and Land Equilibrium's sacrifice comes after it has entered, the
    // land among the choices, not when the creature is sacrificed (CR 614.6, 616.1f).
    cr!("614.1c", "614.6", "616.1f");
    interp!("rider-order");
    let text =
        "As this land enters, you may sacrifice a creature. If you don't, it enters tapped.\n{T}: Add {G}.";
    for first in [0, 1] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Land Equilibrium");
        t.set_step(P1, Step::PrecombatMain);
        t.battlefield(P1, "Forest");
        t.battlefield(P1, "Mountain");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let land = t.custom(
            P1,
            crate::r506_common::custom_card("Bone Glade", "Land", None, text),
            Zone::Hand(P1),
        );
        t.answer(P1, DecisionKind::Replacement, Answer::Index(first));
        t.answer(P1, DecisionKind::YesNo, Answer::Bool(true));
        t.answer_choose(P1, &[Entity::Object(bears)]);
        t.answer_choose_moved(P1, &[Entity::Object(land)]);
        t.play_land(P1, land).unwrap();
        t.resolve_all();
        let orders: Vec<(PlayerId, Vec<String>)> = t
            .offered()
            .into_iter()
            .filter_map(|(p, d)| match d {
                Decision::ChooseReplacement { options } => Some((p, options)),
                _ => None,
            })
            .collect();
        assert_eq!(orders.len(), 1, "order {first}: {orders:?}");
        assert_eq!(
            orders[0].0, P1,
            "the player who will control the land orders them"
        );
        assert!(orders[0].1[0].starts_with("Land Equilibrium"), "{orders:?}");
        assert!(orders[0].1[1].starts_with("Bone Glade"), "{orders:?}");
        assert!(
            t.in_graveyard(P1, "Grizzly Bears"),
            "order {first}: sacrificed as it entered"
        );
        let offers = sacrifice_offers(&t);
        assert_eq!(offers.len(), 2, "order {first}: {offers:?}");
        let names: Vec<String> = offers[1]
            .iter()
            .filter_map(|e| e.object())
            .map(|o| t.g.obj(o).name().to_string())
            .collect();
        assert!(
            names.iter().any(|n| n == "Bone Glade"),
            "order {first}: the land was on the battlefield for Land Equilibrium's sacrifice: \
             {names:?}"
        );
        assert_eq!(
            t.zone(t.g.current(land)),
            Zone::Graveyard(P1),
            "order {first}"
        );
        assert!(!t.in_graveyard(P1, "Forest") && !t.in_graveyard(P1, "Mountain"));
    }
}

#[test]
fn a_regeneration_rider_runs_after_the_state_based_actions_that_moved_nothing() {
    // Matopi Golem ("{1}: Regenerate this creature. When it regenerates this way, put a
    // -1/-1 counter on it.") with a shield, dealt lethal damage by Blasphemous Act, alone or
    // with Serra Angel enchanted with Hyena Umbra (umbra armor): the state-based action's
    // destruction (CR 704.5g) is replaced for each, the Golem regenerating (CR 701.19a) and
    // the Aura destroyed instead of the Angel, so nothing else moves. The rider belongs to
    // that event and happens once it's done (CR 603.12, a reflexive trigger). Found by the
    // review of gaps-fixes-6: it waited for the next action that ran the queue; with the
    // Angel, the Aura's destruction ran it before this item's rider scope.
    cr!("704.5g", "701.19a", "603.12");
    interp!("rider-order");
    ruling!(
        "Hyena Umbra",
        "Umbra armor's effect is applied no matter why the enchanted creature would be destroyed: because it's been dealt lethal damage"
    );
    ruling!(
        "Hyena Umbra",
        "Umbra armor's effect is not regeneration. Specifically, if umbra armor's effect is applied, the enchanted creature does not become tapped"
    );
    for with_angel in [false, true] {
        let mut t = TestGame::new(2);
        let golem = t.battlefield(P0, "Matopi Golem");
        t.lands(P0, "Plains", 1);
        t.activate(P0, golem, 0, &[]).unwrap();
        t.resolve();
        assert_eq!(t.counters(golem, "-1/-1"), 0);
        let angel = with_angel.then(|| {
            let angel = t.battlefield(P0, "Serra Angel");
            let umbra = t.battlefield(P0, "Hyena Umbra");
            t.g.attach(umbra, Entity::Object(angel));
            angel
        });
        t.set_step(P1, Step::PrecombatMain);
        t.lands(P1, "Mountain", 9);
        let act = t.hand(P1, "Blasphemous Act");
        t.cast(P1, act).go();
        t.resolve_all();
        assert!(t.on_battlefield(golem), "with the Angel: {with_angel}");
        assert!(t.obj_now(golem).tapped, "regenerated");
        assert_eq!(
            t.counters(golem, "-1/-1"),
            1,
            "with the Angel: {with_angel}: the rider happened"
        );
        assert!(t.g.post_replacement_effects.is_empty());
        if let Some(angel) = angel {
            assert!(t.on_battlefield(angel));
            assert!(!t.obj_now(angel).tapped, "umbra armor isn't regeneration");
            assert!(t.in_graveyard(P0, "Hyena Umbra"));
        }
    }
}

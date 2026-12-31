//! A "waterbend {X}" cost is part of the total cost like a "waterbend {N}" one, so cost
//! reductions reduce it (CR 601.2f, 701.67b), and delve pays for its generic mana (702.66a).
use mtg_engine::casting::PERMISSION_COST;
use mtg_engine::decision::Action;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Katara, Water Tribe's Hope: "Waterbend {X}: ..." with X = 3 under Training Grounds ("cost
/// {2} less to activate") costs {1}.
#[test]
fn training_grounds_reduces_a_waterbend_x_ability() {
    cr!("601.2f", "602.2b", "701.67b");
    ruling!(
        "Training Grounds",
        "reduces the generic mana in waterbend costs for activated abilities"
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Training Grounds");
    let katara = t.battlefield(P0, "Katara, Water Tribe's Hope");
    // Tapped, so that she can't help to pay.
    t.g.tap(katara);
    t.lands(P0, "Island", 1);
    t.answer(P0, DecisionKind::X, Answer::Number(3));
    t.activate(P0, katara, 0, &[]).expect("X = 3 costs {1}");
    t.resolve_all();
    assert_eq!(t.obj(katara).chars.power, Some(3));
}

/// Crashing Wave ({U}{U}, "As an additional cost to cast this spell, waterbend {X}") with
/// X = 1 and Baral, Chief of Compliance ("Instant and sorcery spells you cast cost {1} less
/// to cast") costs {U}{U}.
#[test]
fn a_reduction_reduces_a_waterbend_x_additional_cost() {
    cr!("601.2f", "701.67b");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let baral = t.battlefield(P0, "Baral, Chief of Compliance");
    t.g.tap(baral);
    t.lands(P0, "Island", 2);
    let wave = t.hand(P0, "Crashing Wave");
    t.cast(P0, wave).x(1).try_go().expect("X = 1 costs {U}{U}");
}

/// Hama, the Bloodbender: "you may cast the exiled card during your turn by waterbending {X}
/// rather than paying its mana cost, where X is its mana value." The waterbend cost is all the
/// mana there is in the cost of Thoughtcast ({4}{U}, affinity for artifacts), which three
/// artifacts make {3} less.
#[test]
fn affinity_reduces_a_waterbend_cost_that_is_the_spells_alternative_cost() {
    cr!("601.2f", "701.67b", "702.41a", "118.9");
    for (wastes, creature, castable) in [(1, false, false), (2, false, true), (1, true, true)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let thoughtcast = exiled_by_hama(&mut t, "Thoughtcast");
        // (Tapped, so that they can't help to pay.)
        for _ in 0..3 {
            let relic = t.battlefield(P0, "Darksteel Relic");
            t.g.tap(relic);
        }
        t.lands(P0, "Wastes", wastes);
        if creature {
            t.battlefield(P0, "Grizzly Bears");
        }
        let hand = t.hand_size(P0);
        let cast = cast_with_hama(&mut t, thoughtcast);
        assert_eq!(cast, castable, "{wastes} {creature}");
        if castable {
            t.resolve_all();
            assert_eq!(t.hand_size(P0), hand + 2);
            assert!(t.g.permanents().all(|o| o.tapped));
        }
    }
}

/// P0 controls Hama, the Bloodbender (tapped, so that she can't help to pay), who exiled the card
/// `name` from P1's graveyard as she entered.
fn exiled_by_hama(t: &mut TestGame, name: &str) -> ObjectId {
    let card = t.graveyard(P1, name);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.answer_choose(P0, &[Entity::Object(card)]);
    let hama = t.enter(P0, "Hama, the Bloodbender");
    t.resolve_all();
    t.g.tap(hama);
    t.g.current(card)
}

/// Whether P0 is offered to cast `card` by waterbending; they do, if they can.
fn cast_with_hama(t: &mut TestGame, card: ObjectId) -> bool {
    let method = CastMethod::Alternative(PERMISSION_COST);
    t.g.turn.priority = Some(P0);
    let action = Action::Cast {
        card,
        method: method.clone(),
    };
    let offered = t.g.legal_actions(P0).contains(&action);
    assert_eq!(t.cast(P0, card).method(method).try_go().is_ok(), offered);
    offered
}

/// Treasure Cruise ({7}{U}, delve) cast by waterbending {8}: "for each generic mana in this
/// spell's total cost, you may exile a card from your graveyard rather than pay that mana", and
/// all of the {8} is.
#[test]
fn delve_pays_for_a_waterbend_cost_that_is_the_spells_alternative_cost() {
    cr!("701.67b", "702.66a", "702.66b");
    ruling!(
        "Treasure Cruise",
        "it can be used in conjunction with alternative costs"
    );
    let ways = [
        // Cards in P0's graveyard, lands and artifacts that make no mana.
        (8, 0, 0, true),
        (7, 0, 0, false),
        (3, 5, 0, true),
        (3, 4, 0, false),
        (4, 2, 2, true),
        (4, 2, 1, false),
        (0, 0, 8, true),
    ];
    for (cards, wastes, relics, castable) in ways {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let cruise = exiled_by_hama(&mut t, "Treasure Cruise");
        for _ in 0..cards {
            t.graveyard(P0, "Grizzly Bears");
        }
        t.lands(P0, "Wastes", wastes);
        for _ in 0..relics {
            t.battlefield(P0, "Darksteel Relic");
        }
        let hand = t.hand_size(P0);
        let ways = format!("{cards} cards, {wastes} lands, {relics} artifacts");
        assert_eq!(cast_with_hama(&mut t, cruise), castable, "{ways}");
        if castable {
            t.resolve_all();
            assert_eq!(t.hand_size(P0), hand + 3, "{ways}");
            assert_eq!(t.graveyard_size(P0), 0, "{ways}");
            assert!(t.g.permanents().all(|o| o.tapped), "{ways}");
        }
    }
}

/// Water Whip ({U}{U}, "As an additional cost to cast this spell, waterbend {5}.") with Teval,
/// Arbiter of Virtue ("Spells you cast have delve.").
#[test]
fn delve_pays_for_a_waterbend_cost_that_is_an_additional_cost() {
    cr!("601.2f", "701.67b", "702.66a");
    ruling!(
        "Treasure Cruise",
        "It can also be used to pay for additional costs that include generic mana"
    );
    for (cards, castable) in [(3, true), (2, false)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let teval = t.battlefield(P0, "Teval, Arbiter of Virtue");
        t.g.tap(teval);
        for _ in 0..cards {
            t.graveyard(P0, "Grizzly Bears");
        }
        t.lands(P0, "Island", 2);
        t.lands(P0, "Wastes", 1);
        t.battlefield(P0, "Darksteel Relic");
        let whip = t.hand(P0, "Water Whip");
        let cast = t.cast(P0, whip).try_go().is_ok();
        assert_eq!(cast, castable, "{cards} cards");
        if castable {
            assert_eq!(t.graveyard_size(P0), 0);
            assert!(t.g.permanents().all(|o| o.tapped));
        }
    }
}

/// Foggy Swamp Visions ({1}{B}{B}, "As an additional cost to cast this spell, waterbend {X}.")
/// with delve: the card exiled pays for the {1}, and two creatures for the waterbend {2}.
#[test]
fn what_delve_pays_leaves_the_waterbend_cost_for_creatures() {
    cr!("601.2f", "701.67b", "702.66a");
    ruling!(
        "Foggy Swamp Visions",
        "you may tap an untapped artifact or creature you control rather than pay one generic mana in that total cost any number of times up to a maximum of the amount of generic mana in the waterbend component"
    );
    for (cards, castable) in [(1, true), (0, false)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let teval = t.battlefield(P0, "Teval, Arbiter of Virtue");
        t.g.tap(teval);
        for _ in 0..cards {
            t.graveyard(P0, "Island");
        }
        let dead = [0; 2].map(|_| Entity::Object(t.graveyard(P1, "Grizzly Bears")));
        t.lands(P0, "Swamp", 2);
        for _ in 0..2 {
            t.battlefield(P0, "Hill Giant");
        }
        let visions = t.hand(P0, "Foggy Swamp Visions");
        let cast = t.cast(P0, visions).x(2).targets(&dead).try_go();
        assert_eq!(cast.is_ok(), castable, "{cards} cards");
        if castable {
            assert_eq!(t.graveyard_size(P0), 0);
            assert!(t.g.permanents().all(|o| o.tapped));
        }
    }
}

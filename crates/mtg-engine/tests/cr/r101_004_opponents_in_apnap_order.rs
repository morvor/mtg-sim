//! CR 101.4: players are taken in APNAP order — the active player, then the others in
//! turn order — never by where they sit. Found by the seat symmetry property
//! (docs/PROPERTIES.md): a player's opponents were listed in seat order, so when the
//! engine declared attackers for a player whose declaration broke a requirement
//! (CR 508.1d), the attack went to the opponent in the lowest seat.

use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn opponents_are_listed_from_the_active_player_in_turn_order() {
    cr!("101.4", "102.3");
    let mut t = TestGame::new(4);
    t.set_step(P2, Step::PrecombatMain);
    assert_eq!(t.g.opponents(P2), vec![P3, P0, P1]);
    assert_eq!(t.g.opponents(P0), vec![P2, P3, P1]);
}

#[test]
fn a_required_attack_the_engine_declares_goes_to_the_next_player_in_turn_order() {
    cr!("101.4", "508.1d");
    let mut t = TestGame::new(3);
    // "Juggernaut attacks each combat if able."
    let juggernaut = t.battlefield(P1, "Juggernaut");
    t.set_step(P1, Step::PrecombatMain);
    // P1 declares no attackers, breaking the requirement: the engine declares a legal
    // attack instead, and its first choice of defender is the next player in turn order.
    t.answer(P1, DecisionKind::Attackers, Answer::Attackers(vec![]));
    t.advance_to(P1, Step::DeclareAttackers);
    let c = t.g.combat.as_ref().expect("combat");
    let a = c
        .attackers
        .iter()
        .find(|a| a.id == juggernaut)
        .expect("it attacks");
    assert_eq!(a.target, Some(Entity::Player(P2)));
}

#[test]
fn choices_at_random_take_the_players_in_apnap_order() {
    // Found by seat symmetry: "target opponent chosen at random" shuffled the candidates
    // as listed, in seat order, so the same random draw picked a different player
    // depending on where the players sat.
    cr!("101.4");
    let mut t = TestGame::new(3);
    t.set_step(P1, Step::PrecombatMain);
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P2, "Grizzly Bears");
    let mut v = vec![
        Entity::Object(a),
        Entity::Player(P0),
        Entity::Object(b),
        Entity::Player(P1),
        Entity::Player(P2),
    ];
    t.g.sort_apnap(&mut v);
    assert_eq!(
        v,
        vec![
            Entity::Player(P1),
            Entity::Player(P2),
            Entity::Player(P0),
            Entity::Object(b),
            Entity::Object(a),
        ]
    );
}

#[test]
fn a_target_reselected_at_random_is_drawn_in_turn_order_not_seats() {
    // Grip of Chaos: "Whenever a spell or ability is put onto the stack, if it has a single
    // target, reselect its target at random." Found by seat symmetry: the candidates were
    // drawn from as listed, in seat order. With the same randomness the same player is found,
    // counted from the active player, whoever that is.
    cr!("101.4");
    let drawn = |active: PlayerId| {
        let mut t = TestGame::new(4);
        t.set_step(active, Step::PrecombatMain);
        t.battlefield(active, "Grip of Chaos");
        let mut from_active = Vec::new();
        for _ in 0..6 {
            t.lands(active, "Island", 1);
            let c = t.hand(active, "Tome Scour");
            let s = t.cast(active, c).target(active).go();
            t.settle();
            t.g.resolve_top();
            let targets = &t.g.obj(s).stack.as_ref().unwrap().chosen[0].targets[0];
            let p = targets[0].player().unwrap();
            from_active.push((p.0 + 4 - active.0) % 4);
            t.resolve_all();
        }
        from_active
    };
    let first = drawn(P0);
    assert!(first.iter().any(|n| *n != first[0]), "{first:?}");
    for active in [P1, P2, P3] {
        assert_eq!(drawn(active), first);
    }
}

/// Deadeye Tracker ("{1}{B}, {T}: Exile two target cards from an opponent's graveyard. This
/// creature explores.") controlled by the active player P1, with three cards in each of P0's
/// and P2's graveyards.
fn deadeye_tracker() -> (TestGame, ObjectId, [ObjectId; 3], [ObjectId; 3]) {
    let mut t = TestGame::new(3);
    t.set_step(P1, Step::PrecombatMain);
    let tracker = t.battlefield(P1, "Deadeye Tracker");
    t.lands(P1, "Swamp", 2);
    let names = ["Grizzly Bears", "Hill Giant", "Gray Ogre"];
    let p0 = names.map(|n| t.graveyard(P0, n));
    let p2 = names.map(|n| t.graveyard(P2, n));
    (t, tracker, p0, p2)
}

#[test]
fn targets_that_must_go_together_are_completed_from_the_players_answer() {
    // P1 answers with a card from each opponent's graveyard: the first one chosen stays, and
    // P1 chooses the second among the other cards of that graveyard.
    cr!("601.2c", "115.1");
    interp!("together-targets-replaced-by-the-first-group");
    ruling!(
        "Deadeye Tracker",
        "You can't activate Deadeye Tracker's ability without targeting two cards in a single opponent's graveyard."
    );
    let (mut t, tracker, p0, p2) = deadeye_tracker();
    let of = |v: &[ObjectId]| -> Vec<Entity> { v.iter().map(|o| Entity::Object(*o)).collect() };
    t.answer(
        P1,
        DecisionKind::Targets,
        Answer::Entities(of(&[p0[0], p2[0]])),
    );
    t.answer(P1, DecisionKind::Targets, Answer::Entities(of(&[p0[2]])));
    let from = t.asked().len();
    let ab = t
        .activate(P1, tracker, 0, &[])
        .unwrap()
        .expect("on the stack");
    let targets = &t.g.obj(ab).stack.as_ref().unwrap().chosen[0].targets[0];
    assert_eq!(targets, &of(&[p0[0], p0[2]]));
    let asked: Vec<(Vec<Entity>, u32, u32)> = t.asked()[from..]
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseTargets {
                candidates,
                min,
                max,
                ..
            } if *p == P1 => Some((candidates.clone(), *min, *max)),
            _ => None,
        })
        .collect();
    // All six cards, then the two that can complete the first one's group.
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert_eq!(asked[0].0.len(), 6);
    assert_eq!(asked[1], (of(&[p0[1], p0[2]]), 1, 1));
}

#[test]
fn up_to_targets_with_a_total_keep_those_that_fit_in_the_order_chosen() {
    // Patch Up: "Return up to three target creature cards with total mana value 3 or less
    // from your graveyard to the battlefield." The Bears (2) are kept, the Ogre (3) would
    // make 5 and isn't, the Memnite (0) still fits; nothing more has to be chosen, so
    // nothing more is asked.
    cr!("601.2c", "115.1");
    interp!("together-targets-replaced-by-the-first-group");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Plains", 3);
    let [bears, ogre, memnite, vanguard] =
        ["Grizzly Bears", "Gray Ogre", "Memnite", "Elite Vanguard"].map(|n| t.graveyard(P0, n));
    let patch = t.hand(P0, "Patch Up");
    let of = |v: &[ObjectId]| -> Vec<Entity> { v.iter().map(|o| Entity::Object(*o)).collect() };
    t.answer(
        P0,
        DecisionKind::Targets,
        Answer::Entities(of(&[bears, ogre, memnite])),
    );
    let from = t.asked().len();
    let spell = t.cast(P0, patch).go();
    let targets = &t.g.obj(spell).stack.as_ref().unwrap().chosen[0].targets[0];
    assert_eq!(targets, &of(&[bears, memnite]));
    let asked = t.asked()[from..]
        .iter()
        .filter(|(_, d)| matches!(d, Decision::ChooseTargets { .. }))
        .count();
    assert_eq!(asked, 1);
    t.resolve();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    assert_eq!(t.named_on_battlefield("Memnite").len(), 1);
    assert_eq!(t.zone(ogre), t.zone(vanguard));
}

#[test]
fn a_default_answer_for_targets_that_go_together_follows_turn_order_not_seats() {
    // Found by seat symmetry: the group chosen for a default answer was the first among the
    // candidates in seat order. They're listed in APNAP order.
    cr!("101.4", "601.2c");
    interp!("together-targets-replaced-by-the-first-group");
    let (mut t, tracker, _, p2) = deadeye_tracker();
    t.answer(P1, DecisionKind::Targets, Answer::Default);
    let ab = t
        .activate(P1, tracker, 0, &[])
        .unwrap()
        .expect("on the stack");
    let targets = &t.g.obj(ab).stack.as_ref().unwrap().chosen[0].targets[0];
    // P2 is the first opponent after P1 in turn order.
    assert_eq!(targets, &vec![Entity::Object(p2[0]), Entity::Object(p2[1])]);
}

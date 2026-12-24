//! Butcher Orgg (compiled: `GameRule::AssignsCombatDamageAmong`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn unblocked_it_divides_damage_among_the_player_and_their_creatures() {
    cr!("510.1b");
    ruling!(
        "Butcher Orgg",
        "You can use the ability to divide damage even if it is not blocked."
    );
    let mut t = TestGame::new(2);
    let orgg = t.battlefield(P0, "Butcher Orgg");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![4, 2]));
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(orgg, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 16);
    assert!(!t.on_battlefield(bears));
}

#[test]
fn blocked_it_can_still_hit_the_player() {
    cr!("510.1c");
    let mut t = TestGame::new(2);
    let orgg = t.battlefield(P0, "Butcher Orgg");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![4, 2]));
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(orgg, Entity::Player(P1))], &[(giant, orgg)]);
    assert_eq!(t.life(P1), 16);
    assert!(t.on_battlefield(giant));
    assert_eq!(t.obj_now(giant).damage, 2);
}

#[test]
fn declining_assigns_normally() {
    cr!("510.1c");
    let mut t = TestGame::new(2);
    let orgg = t.battlefield(P0, "Butcher Orgg");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_yes(P0, false);
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(orgg, Entity::Player(P1))], &[(giant, orgg)]);
    // P0 was offered the other way.
    assert!(t.asked().iter().any(
        |(p, d)| *p == P0 && matches!(d, Decision::YesNo { source: Some(s), .. } if *s == orgg)
    ));
    assert_eq!(t.life(P1), 20);
    assert!(!t.on_battlefield(giant));
}

#[test]
fn blocked_with_its_blockers_gone_it_assigns_nothing() {
    cr!("510.1c");
    ruling!(
        "Butcher Orgg",
        "If it is blocked but then all of its blockers are removed before combat damage is assigned"
    );
    let mut t = TestGame::new(2);
    let orgg = t.battlefield(P0, "Butcher Orgg");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![6, 0]));
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(orgg, Entity::Player(P1))]),
    );
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(giant, orgg)]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    t.g.destroy(giant, None);
    t.settle();
    t.advance_to(P0, Step::EndOfCombat);
    assert!(!t.on_battlefield(giant));
    assert_eq!(t.life(P1), 20);
}

#[test]
fn it_can_divide_its_damage_among_several_creatures() {
    cr!("510.1b");
    ruling!(
        "Butcher Orgg",
        "you must choose at least one creature or the defending player"
    );
    let mut t = TestGame::new(2);
    let orgg = t.battlefield(P0, "Butcher Orgg");
    let b1 = t.battlefield(P1, "Grizzly Bears");
    let b2 = t.battlefield(P1, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![2, 2, 2]));
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(orgg, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 18);
    assert!(!t.on_battlefield(b1));
    assert!(!t.on_battlefield(b2));
}

#[test]
fn an_invalid_division_gives_it_all_to_the_defending_player() {
    cr!("510.1c");
    interp!("default-alternative-damage-assignment-declined");
    ruling!(
        "Butcher Orgg",
        "you must choose at least one creature or the defending player"
    );
    let mut t = TestGame::new(2);
    let orgg = t.battlefield(P0, "Butcher Orgg");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_yes(P0, true);
    // Nothing to anyone: not a division of its 6 damage. The other way still applies (all
    // to the first recipient offered, the defending player), not the usual assignment to
    // its blocker.
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![0, 0]));
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(orgg, Entity::Player(P1))], &[(giant, orgg)]);
    assert_eq!(t.life(P1), 14);
    assert!(t.on_battlefield(giant));
}

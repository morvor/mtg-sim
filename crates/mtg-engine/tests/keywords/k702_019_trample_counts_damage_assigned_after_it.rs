//! CR 702.19b–c, 510.1e: a trampler's lethal damage (and, with trample over planeswalkers,
//! the damage the attacked planeswalker needs) counts the damage the other creatures
//! assign in the same combat damage step, including those whose damage is assigned after
//! it; the total assignment is what's checked. Found by the combat damage property
//! (`mtg_engine::properties::damage`, docs/PROPERTIES.md).

use mtg_engine::ability::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::{Keyword, KeywordKind};
use mtg_engine::object::{Characteristics, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;
use std::sync::Arc;

fn creature(name: &str, p: i32, t: i32, kws: &[KeywordKind]) -> CardDef {
    with_keywords(name, p, t, kws.iter().map(|k| Keyword::new(*k)).collect())
}

fn with_keywords(name: &str, p: i32, t: i32, kws: Vec<Keyword>) -> CardDef {
    CardDef::custom(Characteristics {
        name: name.into(),
        card_types: CardTypeSet::single(CardType::Creature),
        power: Some(p),
        toughness: Some(t),
        abilities: kws
            .into_iter()
            .map(|k| {
                let n = k.kind.name();
                AbilityDef::new(AbilityKind::Keyword(k), n)
            })
            .collect(),
        rules_text: Arc::from(""),
        ..Default::default()
    })
}

/// Two 3/3 tramplers in a band, blocked by a 0/4: each assigns `a` and `b` (to the
/// blocker, then the defending player). Returns the defending player's life and whether
/// the blocker died.
fn banded_tramplers(a: [i64; 2], b: [i64; 2]) -> (i32, bool) {
    let mut t = TestGame::new(2);
    let x = t.custom(
        P0,
        creature(
            "Banded Trampler",
            3,
            3,
            &[KeywordKind::Trample, KeywordKind::Banding],
        ),
        Zone::Battlefield,
    );
    let y = t.custom(
        P0,
        creature("Trampler", 3, 3, &[KeywordKind::Trample]),
        Zone::Battlefield,
    );
    let wall = t.custom(P1, creature("Wall", 0, 4, &[]), Zone::Battlefield);
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(x, Entity::Player(P1)), (y, Entity::Player(P1))]),
    );
    // The band (CR 702.22c); the Wall blocks it (CR 702.22h).
    t.answer_choose(P0, &[Entity::Object(y)]);
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(wall, x)]),
    );
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(a.to_vec()));
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(b.to_vec()));
    t.advance_to(P0, Step::EndOfCombat);
    // The first trampler's decision offers the minimum counting the second's 3 damage to
    // the 0/4 (4 - 3); the second, assigning last, only the lethal counting what's
    // already assigned to it.
    let offered: Vec<_> = t
        .asked()
        .into_iter()
        .filter_map(|(_, d)| match d {
            mtg_engine::decision::Decision::AssignCombatDamage {
                creature,
                lethal_counting_later,
                ..
            } => Some((creature, lethal_counting_later)),
            _ => None,
        })
        .collect();
    assert_eq!(offered[0], (x, Some(vec![1])));
    assert_eq!(offered[1].1, None);
    (t.life(P1), !t.on_battlefield(wall))
}

#[test]
fn tramplers_may_count_each_others_damage_to_a_shared_blocker() {
    cr!("702.19b", "510.1e", "702.22h");
    // 2 + 2 is lethal for the 0/4: each assigns its last point to the player.
    assert_eq!(banded_tramplers([2, 1], [2, 1]), (18, true));
}

#[test]
fn a_total_assignment_without_lethal_damage_is_illegal_and_assigned_again() {
    cr!("702.19b", "510.1e");
    interp!("trample-reassignment-counts-only-assigned-damage");
    // 1 + 1 isn't lethal: the assignment is illegal, the player assigns again (here the
    // defaults: 3 to the Wall, then 1 more and 2 to the player).
    assert_eq!(banded_tramplers([1, 2], [1, 2]), (18, true));
}

/// Two attackers with trample over planeswalkers attacking a planeswalker with loyalty 4:
/// 3 + 2 is at least its loyalty, so each may assign its last point to its controller
/// (CR 702.19c).
#[test]
fn trample_over_planeswalkers_counts_damage_assigned_after_it() {
    cr!("702.19c", "510.1e");
    let over = || {
        let mut k = Keyword::new(KeywordKind::Trample);
        k.text = Some(mtg_engine::kw::trample::OVER_PLANESWALKERS.into());
        vec![k]
    };
    let mut t = TestGame::new(2);
    let x = t.custom(P0, with_keywords("Big", 4, 4, over()), Zone::Battlefield);
    let y = t.custom(P0, with_keywords("Small", 3, 3, over()), Zone::Battlefield);
    let walker = t.custom(
        P1,
        CardDef::custom(Characteristics {
            name: "Walker".into(),
            card_types: CardTypeSet::single(CardType::Planeswalker),
            loyalty: Some(4),
            rules_text: Arc::from(""),
            ..Default::default()
        }),
        Zone::Battlefield,
    );
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![
            (x, Entity::Object(walker)),
            (y, Entity::Object(walker)),
        ]),
    );
    // Recipients: the planeswalker, then its controller.
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![3, 1]));
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![2, 1]));
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 18);
    assert!(!t.on_battlefield(walker));
    // The first attacker's decision counts what the second can assign to the planeswalker;
    // the second, assigning last, has no one after it to count (mutation-2 combat.rs
    // sample, `3196:27`: it was offered a minimum "counting later damage" too).
    let offered = offered_counting_later(&t);
    assert_eq!(offered.len(), 2);
    assert_eq!(offered[0].0, x);
    assert!(offered[0].1.is_some());
    assert_eq!(offered[1], (y, None));
}

#[test]
fn a_total_lethal_by_damage_alone_keeps_the_assignment() {
    // Mutation-2 combat.rs sample (`3104:21`): the total check counts lethal damage
    // without deathtouch too. 2 + 3 to the 0/4 is lethal, so the first trampler's point
    // to the player stands (the defaults, after an assignment judged illegal, would put
    // 2 on the player).
    cr!("702.19b", "510.1e");
    assert_eq!(banded_tramplers([2, 1], [3, 0]), (19, true));
}

/// The `lethal_counting_later` each damage assignment decision offered, in order.
fn offered_counting_later(t: &TestGame) -> Vec<(ObjectId, Option<Vec<u32>>)> {
    t.asked()
        .into_iter()
        .filter_map(|(_, d)| match d {
            mtg_engine::decision::Decision::AssignCombatDamage {
                creature,
                lethal_counting_later,
                ..
            } => Some((creature, lethal_counting_later)),
            _ => None,
        })
        .collect()
}

/// A 4/4 with banding and a 3/3, both with trample over planeswalkers, attack a
/// planeswalker with loyalty 10 as a band; a 0/4 blocks the band. Each assigns `a` and `b`
/// (to the blocker, the planeswalker, then its controller). Returns the planeswalker's
/// loyalty afterwards and whether the blocker died.
fn banded_over_planeswalkers(a: [i64; 3], b: [i64; 3]) -> (u32, bool, TestGame) {
    let over = |banding: bool| {
        let mut k = Keyword::new(KeywordKind::Trample);
        k.text = Some(mtg_engine::kw::trample::OVER_PLANESWALKERS.into());
        let mut v = vec![k];
        if banding {
            v.push(Keyword::new(KeywordKind::Banding));
        }
        v
    };
    let mut t = TestGame::new(2);
    let x = t.custom(
        P0,
        with_keywords("Big", 4, 4, over(true)),
        Zone::Battlefield,
    );
    let y = t.custom(
        P0,
        with_keywords("Small", 3, 3, over(false)),
        Zone::Battlefield,
    );
    let walker = t.custom(
        P1,
        CardDef::custom(Characteristics {
            name: "Walker".into(),
            card_types: CardTypeSet::single(CardType::Planeswalker),
            loyalty: Some(10),
            rules_text: Arc::from(""),
            ..Default::default()
        }),
        Zone::Battlefield,
    );
    let wall = t.custom(P1, creature("Wall", 0, 4, &[]), Zone::Battlefield);
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![
            (x, Entity::Object(walker)),
            (y, Entity::Object(walker)),
        ]),
    );
    t.answer_choose(P0, &[Entity::Object(y)]);
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(wall, x)]),
    );
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(a.to_vec()));
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(b.to_vec()));
    t.advance_to(P0, Step::EndOfCombat);
    let loyalty = t.counters(walker, "loyalty");
    let died = !t.on_battlefield(wall);
    (loyalty, died, t)
}

#[test]
fn a_trampler_relying_on_later_damage_to_a_blocker_needs_nothing_more_for_the_planeswalker() {
    // The total check asks for the planeswalker's loyalty only of an attacker that assigned
    // damage to its controller. The 4/4 counts the 3/3's damage to the 0/4 (2, then 3 more)
    // and puts 2 on the planeswalker, nothing on its controller: legal, though the
    // planeswalker gets less than its loyalty. (Judged illegal, the defaults would put 4 on
    // the 0/4 and 3 on the planeswalker.)
    cr!("702.19b", "702.19c", "510.1e", "702.22h");
    let (loyalty, died, t) = banded_over_planeswalkers([2, 2, 0], [3, 0, 0]);
    assert!(died);
    assert_eq!(loyalty, 8);
    assert_eq!(t.life(P1), 20);
    // The 4/4's decision offered the minimum counting the 3/3's damage to the 0/4 (4 - 3).
    let offered = offered_counting_later(&t);
    assert_eq!(offered.len(), 2);
    assert_eq!(offered[0].1.as_ref().map(|v| v[0]), Some(1));
}

fn walker(loyalty: i32) -> CardDef {
    CardDef::custom(Characteristics {
        name: "Walker".into(),
        card_types: CardTypeSet::single(CardType::Planeswalker),
        loyalty: Some(loyalty),
        rules_text: Arc::from(""),
        ..Default::default()
    })
}

#[test]
fn another_attackers_damage_to_the_controller_doesnt_bind_a_trampler_that_assigned_none() {
    // Mutation-2 combat.rs sample (`3113:45`): the planeswalker part of the total check is
    // about the attacker's own damage to that planeswalker's controller. Two 4/4s with
    // trample over planeswalkers attack two planeswalkers of P1's (loyalty 10 and 1); Palace
    // Guard (1/4, "can block any number of creatures") blocks both. The first counts the
    // second's damage to the Guard (2, then 2 more) and puts 2 on its planeswalker, none on
    // P1; the second puts 2 on the Guard, 1 on its planeswalker and 1 on P1. Legal: the
    // first assigned nothing to P1, so its planeswalker needn't get its loyalty. (Judged
    // illegal, the defaults would put 4 on the Guard and 1 and 3 beyond it.)
    cr!("702.19b", "702.19c", "510.1e");
    let over = || {
        let mut k = Keyword::new(KeywordKind::Trample);
        k.text = Some(mtg_engine::kw::trample::OVER_PLANESWALKERS.into());
        vec![k]
    };
    let mut t = TestGame::new(2);
    let x = t.custom(P0, with_keywords("First", 4, 4, over()), Zone::Battlefield);
    let y = t.custom(P0, with_keywords("Second", 4, 4, over()), Zone::Battlefield);
    let w1 = t.custom(P1, walker(10), Zone::Battlefield);
    let w2 = t.custom(P1, walker(1), Zone::Battlefield);
    let guard = t.battlefield(P1, "Palace Guard");
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(x, Entity::Object(w1)), (y, Entity::Object(w2))]),
    );
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(guard, x), (guard, y)]),
    );
    // Recipients: the Guard, the planeswalker attacked, then P1.
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![2, 2, 0]));
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![2, 1, 1]));
    t.advance_to(P0, Step::EndOfCombat);
    // Each attacker assigned once (the Guard's own division is the third decision).
    let offered: Vec<_> = offered_counting_later(&t)
        .into_iter()
        .filter(|(c, _)| *c == x || *c == y)
        .collect();
    assert_eq!(offered.len(), 2, "assigned once each");
    assert_eq!(offered[0].0, x);
    assert!(!t.on_battlefield(guard));
    assert!(!t.on_battlefield(w2));
    assert_eq!(t.counters(w1, "loyalty"), 8);
    assert_eq!(t.life(P1), 19);
}

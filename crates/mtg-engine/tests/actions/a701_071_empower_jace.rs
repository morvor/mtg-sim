//! CR 701.71: empower Jace.

use crate::a701_028_071_common::*;
use mtg_engine::ability::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn jaces(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    t.g.permanents()
        .filter(|o| o.controller == p && o.is_token() && o.chars.has_subtype("Jace"))
        .map(|o| o.id)
        .collect()
}

#[test]
fn empower_jace_creates_a_jace_token_if_needed_and_adds_loyalty() {
    cr!("701.71a");
    supported("Protege's Awakening");
    // "Empower Jace 6. Draw a card."
    let mut t = TestGame::new(2);
    t.lands(P0, "Island", 4);
    let spell = t.hand(P0, "Protege's Awakening");
    t.cast(P0, spell).go();
    t.resolve_all();
    let j = jaces(&t, P0);
    assert_eq!(j.len(), 1);
    let jace = j[0];
    let o = t.obj(jace);
    assert!(o.is(CardType::Planeswalker));
    assert_eq!(o.chars.colors, ColorSet::single(Color::Blue));
    assert_eq!(t.counters(jace, "loyalty"), 6);
    let loyalty: Vec<i32> = o
        .chars
        .abilities
        .iter()
        .filter_map(|a| match &a.kind {
            AbilityKind::Activated(act) if act.is_loyalty => {
                act.cost.parts.iter().find_map(|p| match p {
                    CostPart::Loyalty(n) => Some(*n),
                    _ => None,
                })
            }
            _ => None,
        })
        .collect();
    assert_eq!(loyalty, vec![-1, -3]);
    // "[−3]: Draw a card."
    let hand = t.hand_size(P0);
    t.activate(P0, jace, 1, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
    assert_eq!(t.counters(jace, "loyalty"), 3);
    // With a Jace token, no new token: that one gets the loyalty counters.
    run(
        &mut t,
        P0,
        None,
        ka(KeywordAction::EmpowerJace, Sel::None, 2),
        &[],
    );
    assert_eq!(jaces(&t, P0), vec![jace]);
    assert_eq!(t.counters(jace, "loyalty"), 5);
    // Another player's Jace token isn't yours: you create your own.
    run(
        &mut t,
        P1,
        None,
        ka(KeywordAction::EmpowerJace, Sel::None, 1),
        &[],
    );
    assert_eq!(jaces(&t, P1).len(), 1);
    assert_eq!(t.counters(jaces(&t, P1)[0], "loyalty"), 1);
    assert_eq!(t.counters(jace, "loyalty"), 5);
}

/// Countersculpt: "As an additional cost to cast this spell, behold a Jace or pay {1}. Counter
/// target spell. Empower Jace 1."
#[test]
fn countersculpt_counters_a_spell_and_empowers_jace() {
    cr!("701.71a", "701.6a", "608.2b");
    ruling!(
        "Countersculpt",
        "You have to put the loyalty counters on your existing Jace planeswalker token."
    );
    ruling!("Countersculpt", "If each target chosen is an illegal target as that spell or ability tries to resolve, it won't resolve. You won't empower Jace.");
    supported("Countersculpt");
    let untapped_lands = |t: &TestGame| {
        let lands = t.g.permanents().filter(|o| o.controller == P0 && !o.tapped);
        lands.filter(|o| o.is(CardType::Land)).count()
    };
    let mut t = TestGame::new(2);
    t.set_step(P1, turn::Step::PrecombatMain);
    t.lands(P0, "Island", 5);
    t.lands(P1, "Forest", 4);
    let bear = t.hand(P1, "Grizzly Bears");
    let bear = t.cast(P1, bear).go();
    // With no Jace to behold, {1} is paid: three Islands.
    let first = t.hand(P0, "Countersculpt");
    t.cast(P0, first).target(bear).go();
    assert_eq!(untapped_lands(&t), 2);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    let jace = jaces(&t, P0);
    assert_eq!(jace.len(), 1);
    assert_eq!(t.counters(jace[0], "loyalty"), 1);
    // The Jace token is beheld for the second, and gets its loyalty counter; the third's
    // target is gone by the time it would resolve.
    let bear = t.hand(P1, "Grizzly Bears");
    let bear = t.cast(P1, bear).go();
    let third = t.hand(P0, "Countersculpt");
    t.lands(P0, "Island", 2);
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.cast(P0, third).target(bear).go();
    let second = t.hand(P0, "Countersculpt");
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.cast(P0, second).target(bear).go();
    assert_eq!(untapped_lands(&t), 0);
    t.resolve();
    assert_eq!(t.graveyard_size(P1), 2);
    assert_eq!(t.counters(jace[0], "loyalty"), 2);
    t.resolve_all();
    assert_eq!(t.graveyard_size(P0), 3);
    assert_eq!(jaces(&t, P0), jace);
    assert_eq!(t.counters(jace[0], "loyalty"), 2);
}

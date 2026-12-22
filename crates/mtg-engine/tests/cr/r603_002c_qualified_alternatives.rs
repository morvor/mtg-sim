//! CR 603.2, 603.2c: a trigger condition with alternatives, one of them a "one or more"
//! (batched) event, qualified as a whole ("[A] or [B] during your turn"): the qualifier
//! applies to each alternative, and the batched one triggers once for its batch.

use crate::r600_common::{abilities, compile_def, CB};
use crate::r603_audit_common::triggers_of;
use mtg_engine::ability::*;
use mtg_engine::object::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// "Whenever this creature becomes tapped or is dealt damage during your turn, you gain 1
/// life." on a 1/4. (No card in the pool qualifies alternatives with a batched one;
/// Cryoshatter's "becomes tapped or is dealt damage" has no qualifier.)
fn sentry() -> CardDef {
    let compiled = compile_def(
        "Watchful Sentry",
        "Creature — Human Soldier",
        "{1}{W}",
        "Whenever this creature becomes tapped or is dealt damage during your turn, you gain 1 life.",
    );
    assert!(
        compiled.is_fully_supported(),
        "{:?}",
        compiled.unsupported_text()
    );
    let abs = abilities(&compiled);
    assert_eq!(abs.len(), 1, "{abs:?}");
    CB::new("Watchful Sentry")
        .creature(1, 4)
        .ability(abs[0].clone())
        .build()
}

#[test]
fn a_qualified_trigger_with_a_one_or_more_alternative_triggers_once_for_its_batch() {
    cr!("603.2", "603.2c");
    let mut t = TestGame::new(2);
    let s = t.custom(P0, sentry(), Zone::Battlefield);
    // Your turn, tapped: the per-event alternative (the control).
    t.g.tap(s);
    t.settle();
    assert_eq!(triggers_of(&t, "Watchful Sentry"), 1);
    t.resolve_all();
    assert_eq!(t.life(P0), 21);
    // Your turn, dealt damage by two sources at once: the batched alternative, once.
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Grizzly Bears");
    t.g.deal_damage_batch(
        vec![(a, Entity::Object(s), 1), (b, Entity::Object(s), 1)],
        false,
    );
    t.settle();
    assert_eq!(
        triggers_of(&t, "Watchful Sentry"),
        1,
        "dealt damage during your turn"
    );
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    // An opponent's turn: the qualifier still applies to the batched alternative.
    t.set_step(P1, Step::PrecombatMain);
    t.g.deal_damage(a, Entity::Object(s), 1, false);
    t.settle();
    assert_eq!(triggers_of(&t, "Watchful Sentry"), 0);
}

#[test]
fn a_qualified_alternative_with_a_condition_on_its_batch_keeps_it() {
    cr!("603.2", "603.2c");
    // "Whenever this creature becomes tapped or is dealt 3 or more damage during your turn,
    // you gain 1 life.": the second alternative is the damage dealt to it at once, in total
    // (a condition on its whole batch), qualified like the first. (The compiler doesn't read
    // that text; the trigger is the qualified one above with the batch condition "is dealt
    // damage" gets in "is dealt 3 or more damage".)
    let abs = abilities(&sentry());
    let AbilityKind::Triggered(tr) = &abs[0].kind else {
        panic!("{abs:?}");
    };
    let TriggerCond::AnyOf(alts) = &tr.trigger else {
        panic!("{:?}", tr.trigger);
    };
    assert!(
        matches!(&alts[1], TriggerCond::Batched { trigger, .. }
            if matches!(**trigger, TriggerCond::Where { cond: Condition::YourTurn, .. })),
        "{alts:?}"
    );
    let three_or_more = TriggerCond::Where {
        trigger: Box::new(alts[1].clone()),
        cond: Condition::Compare(Value::EventAmount, Cmp::Ge, Value::Const(3)),
    };
    let mut ta = tr.clone();
    ta.trigger = TriggerCond::AnyOf(vec![alts[0].clone(), three_or_more]);
    let def = CB::new("Stalwart Sentry")
        .creature(1, 10)
        .ability(AbilityDef::new(AbilityKind::Triggered(ta), "triggered"))
        .build();
    let mut t = TestGame::new(2);
    let s = t.custom(P0, def, Zone::Battlefield);
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Grizzly Bears");
    // 2 damage at once: not 3 or more.
    t.g.deal_damage_batch(
        vec![(a, Entity::Object(s), 1), (b, Entity::Object(s), 1)],
        false,
    );
    t.settle();
    assert_eq!(triggers_of(&t, "Stalwart Sentry"), 0);
    // 3 damage at once, from two sources: once.
    t.g.deal_damage_batch(
        vec![(a, Entity::Object(s), 2), (b, Entity::Object(s), 1)],
        false,
    );
    t.settle();
    assert_eq!(triggers_of(&t, "Stalwart Sentry"), 1);
    t.resolve_all();
    assert_eq!(t.life(P0), 21);
    // An opponent's turn: not during your turn.
    t.set_step(P1, Step::PrecombatMain);
    t.g.deal_damage(a, Entity::Object(s), 3, false);
    t.settle();
    assert_eq!(triggers_of(&t, "Stalwart Sentry"), 0);
}

/// "Whenever this creature becomes tapped or is dealt damage for the first time each turn,
/// you gain 1 life." on a 1/4 (GI13; no pool card has the form).
fn first_time_sentry() -> CardDef {
    first_time_sentry_with(
        "Whenever this creature becomes tapped or is dealt damage for the first time each turn, you gain 1 life.",
    )
}

/// A 1/4 "Wary Sentry" with the triggered ability `text`.
fn first_time_sentry_with(text: &str) -> CardDef {
    let compiled = compile_def("Wary Sentry", "Creature — Human Soldier", "{1}{W}", text);
    assert!(
        compiled.is_fully_supported(),
        "{:?}",
        compiled.unsupported_text()
    );
    let abs = abilities(&compiled);
    assert_eq!(abs.len(), 1, "{abs:?}");
    CB::new("Wary Sentry")
        .creature(1, 4)
        .ability(abs[0].clone())
        .build()
}

#[test]
fn the_first_time_either_alternative_happens_each_turn_damage_first() {
    cr!("603.2", "603.2c");
    // "The first time [A] or [one or more B] each turn" is one trigger event: the first
    // time either happens. Dealt damage by two sources at once (the batched alternative):
    // once; tapped later that turn: not the first time.
    let mut t = TestGame::new(2);
    let s = t.custom(P0, first_time_sentry(), Zone::Battlefield);
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Grizzly Bears");
    t.g.deal_damage_batch(
        vec![(a, Entity::Object(s), 1), (b, Entity::Object(s), 1)],
        false,
    );
    t.settle();
    assert_eq!(triggers_of(&t, "Wary Sentry"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.life(P0), 21);
    t.g.deal_damage(a, Entity::Object(s), 1, false);
    t.g.tap(s);
    t.settle();
    assert_eq!(triggers_of(&t, "Wary Sentry"), 0);
}

#[test]
fn the_first_time_either_alternative_happens_each_turn_tapped_first() {
    cr!("603.2", "603.2c");
    // Tapped first (the per-event alternative): once; dealt damage later that turn: not
    // the first time. Dealt damage on the next turn: the first time that turn.
    let mut t = TestGame::new(2);
    let s = t.custom(P0, first_time_sentry(), Zone::Battlefield);
    let a = t.battlefield(P1, "Grizzly Bears");
    t.g.tap(s);
    t.settle();
    assert_eq!(triggers_of(&t, "Wary Sentry"), 1);
    t.resolve_all();
    assert_eq!(t.life(P0), 21);
    t.g.deal_damage(a, Entity::Object(s), 1, false);
    t.settle();
    assert_eq!(triggers_of(&t, "Wary Sentry"), 0);
    // The next turn it's the first time again.
    t.advance_to(P1, Step::PrecombatMain);
    t.resolve_all();
    t.g.deal_damage(a, Entity::Object(s), 1, false);
    t.settle();
    assert_eq!(triggers_of(&t, "Wary Sentry"), 1, "{}", t.dump_log());
}

#[test]
fn the_first_time_either_alternative_happens_each_turn_both_at_once() {
    cr!("603.2", "603.2c");
    // Tapped and dealt damage at the same time (one batch of simultaneous events): the
    // first time either happens is one trigger event, which triggers the ability once
    // (CR 603.2c), not once for each alternative ("the first time it becomes tapped" and
    // "the first time it's dealt damage" aren't separate trigger events).
    let mut t = TestGame::new(2);
    let s = t.custom(P0, first_time_sentry(), Zone::Battlefield);
    let a = t.battlefield(P1, "Grizzly Bears");
    t.g.batch_hold += 1;
    t.g.tap(s);
    t.g.deal_damage(a, Entity::Object(s), 1, false);
    t.g.batch_hold -= 1;
    t.g.end_event_batch();
    t.g.flush_events();
    t.settle();
    assert_eq!(triggers_of(&t, "Wary Sentry"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.life(P0), 21);
}

#[test]
fn the_first_time_either_alternative_happens_each_turn_during_your_turn() {
    cr!("603.2", "603.2c");
    // "... for the first time each turn during your turn" (the whole condition qualified):
    // the same one trigger event, on its controller's turn only.
    let mut t = TestGame::new(2);
    let s = t.custom(
        P0,
        first_time_sentry_with(
            "Whenever this creature becomes tapped or is dealt damage for the first time each turn during your turn, you gain 1 life.",
        ),
        Zone::Battlefield,
    );
    let a = t.battlefield(P1, "Grizzly Bears");
    // P0's turn: tapped, then dealt damage: once.
    t.g.tap(s);
    t.settle();
    assert_eq!(triggers_of(&t, "Wary Sentry"), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.life(P0), 21);
    t.g.deal_damage(a, Entity::Object(s), 1, false);
    t.settle();
    assert_eq!(triggers_of(&t, "Wary Sentry"), 0);
    // P1's turn: dealt damage for the first time that turn, but not during P0's turn.
    t.advance_to(P1, Step::PrecombatMain);
    t.resolve_all();
    t.g.deal_damage(a, Entity::Object(s), 1, false);
    t.settle();
    assert_eq!(triggers_of(&t, "Wary Sentry"), 0, "{}", t.dump_log());
    // P0's next turn: dealt damage by two sources at once: once.
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    let b = t.battlefield(P1, "Grizzly Bears");
    t.g.deal_damage_batch(
        vec![(a, Entity::Object(s), 1), (b, Entity::Object(s), 1)],
        false,
    );
    t.settle();
    assert_eq!(triggers_of(&t, "Wary Sentry"), 1, "{}", t.dump_log());
}

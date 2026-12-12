//! CR 510.1c, 601.2d: an answer dividing an amount whose numbers add up to it only by
//! passing the largest 64-bit number isn't a division of that amount, and the engine's
//! default division is used. The checks added the numbers up unchecked: a debug build
//! panicked (overflow), and a release build wrapped around, so that [2⁶³−1, 2⁶³−1, 6]
//! added up to 4 and the recipients were dealt the numbers cut to 32 bits (4,294,967,295
//! damage each). Found in the review of coverage-fuzz-1 (the malformed answers of its
//! fuzz target change one number of a division at a time, so they never had two huge
//! ones).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const HUGE: i64 = i64::MAX;

#[test]
fn combat_damage_divided_by_numbers_adding_up_only_by_overflowing_is_assigned_by_default() {
    cr!("510.1c");
    interp!("default-damage-assignment");
    // Elvish Regrower (4/3) blocked by Vampire Spawn (2/3), Helpful Hunter (1/1) and
    // Grizzly Bears (2/2): by default lethal damage to each in order, 3 to the Spawn and 1
    // to the Hunter, none to the Bears.
    let play = |answer: Answer| {
        let mut t = TestGame::new(2);
        let regrower = t.battlefield(P0, "Elvish Regrower");
        let spawn = t.battlefield(P1, "Vampire Spawn");
        let hunter = t.battlefield(P1, "Helpful Hunter");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.answer(P0, DecisionKind::Damage, answer);
        t.attack(
            &[(regrower, Entity::Player(P1))],
            &[(spawn, regrower), (hunter, regrower), (bears, regrower)],
        );
        (
            t.on_battlefield(spawn),
            t.on_battlefield(hunter),
            t.on_battlefield(bears),
            t.obj_now(bears).damage,
        )
    };
    let by_default = play(Answer::Default);
    assert_eq!(by_default, (false, false, true, 0));
    for v in [vec![HUGE, HUGE, 6], vec![HUGE, 1, 0], vec![4, HUGE, HUGE]] {
        assert_eq!(play(Answer::Numbers(v.clone())), by_default, "{v:?}");
    }
    // A division that adds up is taken as given: 2 each to the Hunter and the Bears.
    assert_eq!(
        play(Answer::Numbers(vec![0, 2, 2])),
        (true, false, false, 0)
    );
}

#[test]
fn a_spells_damage_divided_by_numbers_adding_up_only_by_overflowing_is_divided_by_default() {
    cr!("601.2d");
    interp!("default-division");
    // Arc Lightning's 3 damage among a player and Hill Giants (3/3, one or two): by default
    // as evenly as possible, the remainder to the first targets.
    let play = |two_bears: bool, answer: Answer| {
        let mut t = TestGame::new(2);
        let a = t.battlefield(P1, "Hill Giant");
        let b = t.battlefield(P1, "Hill Giant");
        t.set_step(P0, Step::PrecombatMain);
        t.lands(P0, "Mountain", 3);
        let arc = t.hand(P0, "Arc Lightning");
        t.answer(P0, DecisionKind::Divide, answer);
        let mut targets = vec![Entity::Player(P1), Entity::Object(a)];
        if two_bears {
            targets.push(Entity::Object(b));
        }
        t.cast(P0, arc).targets(&targets).go();
        t.resolve();
        (t.life(P1), t.obj_now(a).damage, t.obj_now(b).damage)
    };
    let by_default = play(true, Answer::Default);
    assert_eq!(by_default, (19, 1, 1));
    for v in [vec![HUGE, HUGE, 5], vec![1, HUGE, 1], vec![HUGE, 1, 1]] {
        assert_eq!(play(true, Answer::Numbers(v.clone())), by_default, "{v:?}");
    }
    // Two targets: 2 and 1 by default; a division that adds up is taken as given.
    assert_eq!(play(false, Answer::Default), (18, 1, 0));
    assert_eq!(play(false, Answer::Numbers(vec![HUGE, 4])), (18, 1, 0));
    assert_eq!(play(false, Answer::Numbers(vec![1, 2])), (19, 2, 0));
}

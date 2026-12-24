//! Johan (compiled; was hand-written): its "if you do" creates a rule for this combat
//! (`GameRule::AttacksWithoutTapping`, condition "if ~ is untapped").

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn your_creatures_attack_without_tapping_while_johan_is_untapped() {
    cr!("508.1f");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Johan");
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    t.attack(&[(bear, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 18);
    assert!(!t.obj_now(bear).tapped);
}

#[test]
fn johan_cant_attack_if_you_do() {
    cr!("508.1c");
    let mut t = TestGame::new(2);
    let johan = t.battlefield(P0, "Johan");
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    assert!(!t.g.can_attack(johan));
}

#[test]
fn creatures_tap_if_you_dont() {
    cr!("508.1f");
    let mut t = TestGame::new(2);
    let johan = t.battlefield(P0, "Johan");
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.answer_yes(P0, false);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    // P0 was given the choice and declined: Johan can attack, and attacking taps.
    assert!(t
        .asked()
        .iter()
        .any(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. })));
    assert!(t.g.can_attack(johan));
    t.attack(&[(bear, Entity::Player(P1))], &[]);
    assert!(t.obj_now(bear).tapped);
}

#[test]
fn creatures_tap_if_johan_is_tapped_as_they_attack() {
    cr!("508.1f", "110.5");
    interp!("rule-condition-source-left-battlefield");
    let mut t = TestGame::new(2);
    let johan = t.battlefield(P0, "Johan");
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    t.g.tap(johan);
    t.attack(&[(bear, Entity::Player(P1))], &[]);
    assert!(t.obj_now(bear).tapped);
}

#[test]
fn creatures_tap_once_johan_has_left_the_battlefield() {
    cr!("508.1f", "400.7");
    interp!("rule-condition-source-left-battlefield");
    let mut t = TestGame::new(2);
    let johan = t.battlefield(P0, "Johan");
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    t.g.destroy(johan, None);
    t.settle();
    t.attack(&[(bear, Entity::Player(P1))], &[]);
    assert!(t.obj_now(bear).tapped);
}

#[test]
fn the_rule_lasts_only_this_combat() {
    cr!("508.1f", "611.2a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Johan");
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    t.attack(&[(bear, Entity::Player(P1))], &[]);
    assert!(!t.obj_now(bear).tapped);
    // Next turn, declined: the earlier combat's rule is gone.
    t.answer_yes(P0, false);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    t.attack(&[(bear, Entity::Player(P1))], &[]);
    assert!(t.obj_now(bear).tapped);
}

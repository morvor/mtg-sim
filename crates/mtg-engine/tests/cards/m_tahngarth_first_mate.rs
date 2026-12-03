//! Tahngarth, First Mate (compiled: `Effect::ChooseAttackedBy`, `Effect::BecomeAttacking`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn joins_the_opponents_attack_until_end_of_combat() {
    cr!("508.4", "506.4");
    ruling!("Tahngarth, First Mate", "Tahngarth may end up attacking its owner this way");
    let mut t = TestGame::new(2);
    let tahn = t.battlefield(P0, "Tahngarth, First Mate");
    t.g.objects[tahn.0 as usize].tapped = true;
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::BeginningOfCombat);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Player(P0)]);
    t.attack(&[(bear, Entity::Player(P0))], &[]);
    // Both dealt combat damage to P0; then control reverts.
    assert_eq!(t.life(P0), 13);
    t.advance_to_step(Step::PostcombatMain);
    assert_eq!(t.obj_now(tahn).controller, P0);
}

#[test]
fn not_while_untapped() {
    cr!("603.4");
    let mut t = TestGame::new(2);
    let tahn = t.battlefield(P0, "Tahngarth, First Mate");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::BeginningOfCombat);
    t.answer_yes(P0, true);
    t.attack(&[(bear, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 18);
    assert_eq!(t.obj_now(tahn).controller, P0);
}

#[test]
fn it_can_attack_only_what_that_opponent_is_attacking() {
    cr!("508.4", "506.2");
    ruling!(
        "Tahngarth, First Mate",
        "If an opponent is attacking a planeswalker but not that planeswalker’s controller, Tahngarth can’t attack that player."
    );
    let mut t = TestGame::new(2);
    let tahn = t.battlefield(P0, "Tahngarth, First Mate");
    t.g.objects[tahn.0 as usize].tapped = true;
    let jace = t.battlefield(P0, "Jace Beleren");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::BeginningOfCombat);
    t.answer_yes(P0, true);
    // P0 isn't being attacked: only the planeswalker can be chosen.
    t.answer_choose(P0, &[Entity::Player(P0)]);
    t.attack(&[(bear, Entity::Object(jace))], &[]);
    assert_eq!(t.life(P0), 20);
    assert!(!t.on_battlefield(jace));
}

#[test]
fn declining_leaves_it_with_you_and_not_attacking() {
    cr!("508.4", "603.5");
    let mut t = TestGame::new(2);
    let tahn = t.battlefield(P0, "Tahngarth, First Mate");
    t.g.objects[tahn.0 as usize].tapped = true;
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::BeginningOfCombat);
    t.answer_yes(P0, false);
    t.attack(&[(bear, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 18);
    assert_eq!(t.obj_now(tahn).controller, P0);
}

#[test]
fn by_default_it_joins_the_attack() {
    cr!("508.4", "603.5");
    interp!("default-yes-no");
    let mut t = TestGame::new(2);
    let tahn = t.battlefield(P0, "Tahngarth, First Mate");
    t.g.objects[tahn.0 as usize].tapped = true;
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::BeginningOfCombat);
    t.attack(&[(bear, Entity::Player(P0))], &[]);
    // "You may have that opponent gain control of ~": by default you do; the only thing
    // to choose is P0.
    assert_eq!(t.life(P0), 13);
}

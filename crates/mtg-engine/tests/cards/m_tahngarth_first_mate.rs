//! Tahngarth, First Mate (compiled: `Effect::ChooseAttackedBy`, `Effect::BecomeAttacking`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P1 attacks P0 with `attacker`: up to where what triggered is on the stack.
fn attack_declared(t: &mut TestGame, attacker: ObjectId) {
    t.answer(
        P1,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(attacker, Entity::Player(P0))]),
    );
    t.advance_to(P1, Step::DeclareAttackers);
    t.settle();
    assert!(t.g.is_attacking(attacker));
}

#[test]
fn joins_the_opponents_attack_until_end_of_combat() {
    cr!("508.4", "506.4");
    ruling!(
        "Tahngarth, First Mate",
        "Tahngarth may end up attacking its owner this way"
    );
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
    attack_declared(&mut t, bear);
    assert_eq!(t.stack_len(), 0, "it doesn't trigger");
    t.advance_to(P1, Step::EndOfCombat);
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
    cr!("603.5");
    let mut t = TestGame::new(2);
    let tahn = t.battlefield(P0, "Tahngarth, First Mate");
    t.g.objects[tahn.0 as usize].tapped = true;
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::BeginningOfCombat);
    attack_declared(&mut t, bear);
    // The ability goes on the stack all the same; whether to use it is chosen as it resolves.
    assert_eq!(t.stack_len(), 1);
    t.answer_yes(P0, false);
    t.resolve_all();
    assert!(!t.g.is_attacking(tahn));
    assert_eq!(t.obj_now(tahn).controller, P0);
    t.advance_to(P1, Step::EndOfCombat);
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

#[test]
fn in_multiplayer_it_attacks_whom_that_opponent_attacks_until_end_of_combat() {
    cr!("508.4", "511.2", "511.3");
    let mut t = TestGame::new(3);
    let tahn = t.battlefield(P0, "Tahngarth, First Mate");
    t.g.objects[tahn.0 as usize].tapped = true;
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::BeginningOfCombat);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Player(P2)]);
    // P1 attacks P2: P0's Tahngarth joins P1's attack on P2.
    t.attack(&[(bear, Entity::Player(P2))], &[]);
    assert_eq!(t.life(P2), 13);
    assert_eq!(t.life(P0), 20);
    // "Until end of combat": still P1's in the end of combat step (CR 511.2), P0's once
    // the combat phase is over, and still tapped.
    assert_eq!(t.g.turn.step, Step::EndOfCombat);
    assert_eq!(t.obj_now(tahn).controller, P1);
    t.advance_to_step(Step::PostcombatMain);
    assert_eq!(t.obj_now(tahn).controller, P0);
    assert!(!t.g.is_attacking(tahn));
    assert!(t.obj_now(tahn).tapped);
}

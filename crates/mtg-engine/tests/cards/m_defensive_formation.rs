//! Defensive Formation (compiled: `GameRule::AssignsCombatDamageOf`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn the_defending_player_assigns_the_attackers_damage() {
    cr!("510.1c");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Defensive Formation");
    let wurm = t.battlefield(P0, "Craw Wurm");
    let b1 = t.battlefield(P1, "Grizzly Bears");
    let b2 = t.battlefield(P1, "Grizzly Bears");
    // All of it on the first blocker, regardless of lethal damage.
    t.answer(P1, DecisionKind::Damage, Answer::Numbers(vec![6, 0]));
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(wurm, Entity::Player(P1))], &[(b1, wurm), (b2, wurm)]);
    assert!(!t.on_battlefield(b1));
    assert!(t.on_battlefield(b2));
}

#[test]
fn its_controllers_own_attackers_are_unaffected() {
    cr!("510.1c");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Defensive Formation");
    let wurm = t.battlefield(P0, "Craw Wurm");
    let b1 = t.battlefield(P1, "Grizzly Bears");
    let b2 = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(wurm, Entity::Player(P1))], &[(b1, wurm), (b2, wurm)]);
    // The attacking player's default assignment kills both.
    assert!(!t.on_battlefield(b1));
    assert!(!t.on_battlefield(b2));
}

#[test]
fn its_controller_makes_the_trample_choices_too() {
    cr!("510.1c", "702.22j", "702.19b");
    ruling!(
        "Defensive Formation",
        "Damage assignment choices from Trample and other things which allow alternative damage assignments for attacking creatures are all made by you."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Defensive Formation");
    let maw = t.battlefield(P0, "Colossal Dreadmaw");
    let bear = t.battlefield(P1, "Grizzly Bears");
    // P1 assigns all six to the Bears: none tramples over.
    t.answer(P1, DecisionKind::Damage, Answer::Numbers(vec![6, 0]));
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(maw, Entity::Player(P1))], &[(bear, maw)]);
    assert!(!t.on_battlefield(bear));
    assert_eq!(t.life(P1), 20);
}

#[test]
fn its_controller_chooses_for_an_alternative_assignment() {
    cr!("510.1a", "702.22j");
    ruling!(
        "Defensive Formation",
        "Damage assignment choices from Trample and other things which allow alternative damage assignments for attacking creatures are all made by you."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Defensive Formation");
    let giant = t.battlefield(P0, "Cunning Giant");
    let ogre = t.battlefield(P1, "Gray Ogre");
    // The Giant's controller would have it hit the Ogre; P1 decides and declines.
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(ogre)]);
    t.answer_yes(P1, false);
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(giant, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 16);
    assert!(t.on_battlefield(ogre));
}

#[test]
fn creatures_attacking_another_player_are_unaffected() {
    cr!("510.1c", "506.2");
    let mut t = TestGame::new(3);
    t.battlefield(P1, "Defensive Formation");
    let wurm = t.battlefield(P0, "Craw Wurm");
    let b1 = t.battlefield(P2, "Grizzly Bears");
    let b2 = t.battlefield(P2, "Grizzly Bears");
    t.answer(P1, DecisionKind::Damage, Answer::Numbers(vec![6, 0]));
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(wurm, Entity::Player(P2))], &[(b1, wurm), (b2, wurm)]);
    // P0 assigns (by default lethal damage to each).
    assert!(!t.on_battlefield(b1));
    assert!(!t.on_battlefield(b2));
}

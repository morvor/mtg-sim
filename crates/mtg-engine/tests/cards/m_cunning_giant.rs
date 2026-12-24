//! Cunning Giant (compiled: `GameRule::AssignsCombatDamageAmong`).

use mtg_engine::testing::*;
use mtg_engine::*;

/// Whether P0 was asked if `giant` should assign its combat damage to a creature.
fn offered(t: &TestGame, giant: ObjectId) -> bool {
    t.asked().iter().any(|(p, d)| {
        *p == P0 && matches!(d, Decision::YesNo { source: Some(s), .. } if *s == giant)
    })
}

#[test]
fn unblocked_it_may_assign_its_damage_to_a_creature() {
    cr!("510.1a");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Cunning Giant");
    let ogre = t.battlefield(P1, "Gray Ogre");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(ogre)]);
    t.attack(&[(giant, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 20);
    assert!(t.in_graveyard(P1, "Gray Ogre"));
}

#[test]
fn or_to_the_player_as_usual() {
    cr!("510.1b");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Cunning Giant");
    let ogre = t.battlefield(P1, "Gray Ogre");
    t.answer_yes(P0, false);
    t.attack(&[(giant, Entity::Player(P1))], &[]);
    assert!(offered(&t, giant));
    assert_eq!(t.life(P1), 16);
    assert_eq!(t.obj_now(ogre).damage, 0);
    assert!(t.on_battlefield(ogre));
}

#[test]
fn blocked_it_assigns_its_damage_as_usual() {
    cr!("510.1a", "510.1c");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Cunning Giant");
    let ogre = t.battlefield(P1, "Gray Ogre");
    let wall = t.battlefield(P1, "Wall of Stone");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(ogre)]);
    t.attack(&[(giant, Entity::Player(P1))], &[(wall, giant)]);
    assert!(t.on_battlefield(ogre));
    assert_eq!(t.obj_now(wall).damage, 4);
    assert_eq!(t.life(P1), 20);
}

#[test]
fn by_default_it_assigns_its_damage_to_the_player() {
    cr!("510.1b");
    interp!("default-alternative-damage-assignment-declined");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Cunning Giant");
    let ogre = t.battlefield(P1, "Gray Ogre");
    t.attack(&[(giant, Entity::Player(P1))], &[]);
    assert!(offered(&t, giant));
    assert_eq!(t.life(P1), 16);
    assert!(t.on_battlefield(ogre));
}

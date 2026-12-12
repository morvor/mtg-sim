//! Canal Courier (compiled: `TriggerCond::AttackDifferentPlayers`).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn unblockable_when_it_and_another_attack_different_players() {
    cr!("508.1", "509.1b");
    ruling!(
        "Canal Courier",
        "Both Canal Courier and the other creature must attack different players"
    );
    let mut t = TestGame::new(3);
    let courier = t.battlefield(P0, "Canal Courier");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let wall = t.battlefield(P1, "Wall of Stone");
    t.attack(
        &[(courier, Entity::Player(P1)), (bear, Entity::Player(P2))],
        &[(wall, courier)],
    );
    // The block was illegal: the Courier dealt its damage to P1.
    assert_eq!(t.life(P1), 17);
}

#[test]
fn blockable_when_attacking_the_same_player() {
    cr!("509.1b");
    let mut t = TestGame::new(3);
    let courier = t.battlefield(P0, "Canal Courier");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let wall = t.battlefield(P1, "Wall of Stone");
    t.attack(
        &[(courier, Entity::Player(P1)), (bear, Entity::Player(P1))],
        &[(wall, courier)],
    );
    assert_eq!(t.life(P1), 18);
}

#[test]
fn attacking_a_planeswalker_isnt_attacking_a_player() {
    cr!("506.2", "508.1b");
    ruling!(
        "Canal Courier",
        "Attacking a planeswalker isn’t the same thing as attacking a player."
    );
    let mut t = TestGame::new(3);
    let courier = t.battlefield(P0, "Canal Courier");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let jace = t.battlefield(P2, "Jace Beleren");
    let wall = t.battlefield(P1, "Wall of Stone");
    t.attack(
        &[(courier, Entity::Player(P1)), (bear, Entity::Object(jace))],
        &[(wall, courier)],
    );
    // No trigger: the Wall blocked it.
    assert_eq!(t.life(P1), 20);
    assert_eq!(t.obj_now(wall).damage, 3);
}

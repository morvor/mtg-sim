//! Suppressor Skyguard (compiled: an intervening "if" about the attacking player's other
//! opponents, `combat_procedures::another_opponent_not_attacked`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn prevents_combat_damage_to_you_if_another_opponent_isnt_attacked() {
    cr!("603.4", "615.1a");
    let mut t = TestGame::new(3);
    t.battlefield(P1, "Suppressor Skyguard");
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.attack(&[(bear, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 20);
}

#[test]
fn no_prevention_if_every_opponent_is_attacked() {
    cr!("603.4");
    ruling!(
        "Suppressor Skyguard",
        "if any of the attacking player's opponents besides you aren't being attacked"
    );
    let mut t = TestGame::new(3);
    t.battlefield(P1, "Suppressor Skyguard");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let ogre = t.battlefield(P0, "Gray Ogre");
    t.attack(
        &[(bear, Entity::Player(P1)), (ogre, Entity::Player(P2))],
        &[],
    );
    assert_eq!(t.life(P1), 18);
    assert_eq!(t.life(P2), 18);
}

#[test]
fn two_players_no_other_opponent() {
    cr!("603.4");
    // The condition is checked as the attack is declared: the ability triggers if there's a
    // third player, whom nobody attacks, and doesn't trigger at all without one.
    for (players, triggered, life) in [(3, 1, 20), (2, 0, 18)] {
        let mut t = TestGame::new(players);
        t.battlefield(P1, "Suppressor Skyguard");
        let bear = t.battlefield(P0, "Grizzly Bears");
        t.answer(
            P0,
            DecisionKind::Attackers,
            Answer::Attackers(vec![(bear, Entity::Player(P1))]),
        );
        t.advance_to(P0, Step::DeclareAttackers);
        t.settle();
        assert_eq!(t.stack_len(), triggered, "{players} players");
        t.advance_to(P0, Step::EndOfCombat);
        assert_eq!(t.life(P1), life, "{players} players");
    }
}

#[test]
fn attacking_the_other_opponents_planeswalker_doesnt_count() {
    cr!("603.4", "506.2");
    ruling!(
        "Suppressor Skyguard",
        "It doesn’t matter if that player is also attacking any planeswalkers those opponents control"
    );
    let mut t = TestGame::new(3);
    t.battlefield(P1, "Suppressor Skyguard");
    let jace = t.battlefield(P2, "Jace Beleren");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let ogre = t.battlefield(P0, "Gray Ogre");
    t.attack(
        &[(bear, Entity::Player(P1)), (ogre, Entity::Object(jace))],
        &[],
    );
    assert_eq!(t.life(P1), 20);
    assert_eq!(t.obj_now(jace).loyalty(), 1);
}

#[test]
fn the_prevention_lasts_this_combat() {
    cr!("615.1a", "611.2a");
    let mut t = TestGame::new(3);
    t.battlefield(P1, "Suppressor Skyguard");
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.attack(&[(bear, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 20);
    // "this combat": the prevention effect ends with the combat phase, not the turn.
    t.advance_to(P0, Step::PostcombatMain);
    assert!(t.g.replacements.is_empty());
}

#[test]
fn an_additional_combat_this_turn_isnt_covered() {
    cr!("615.1a", "611.2a", "511.2");
    let mut t = TestGame::new(3);
    t.battlefield(P1, "Suppressor Skyguard");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let ogre = t.battlefield(P0, "Gray Ogre");
    t.attack(&[(bear, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 20);
    // "Untap all creatures that attacked this turn. After this main phase, there is an
    // additional combat phase followed by an additional main phase."
    t.advance_to(P0, Step::PostcombatMain);
    t.lands(P0, "Mountain", 4);
    let assault = t.hand(P0, "Relentless Assault");
    t.cast(P0, assault).go();
    t.resolve();
    // In the additional combat P0 attacks both opponents (no trigger): the first combat's
    // prevention is over.
    t.advance_to(P0, Step::BeginningOfCombat);
    t.attack(
        &[(bear, Entity::Player(P1)), (ogre, Entity::Player(P2))],
        &[],
    );
    assert_eq!(t.life(P1), 18);
    assert_eq!(t.life(P2), 18);
}

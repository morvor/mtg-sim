//! CR 506.4, 800.4a: a permanent that leaves the game because its owner left the game has
//! left the battlefield (CR 603.6c), so it's removed from combat like any other permanent
//! leaving the battlefield. Found reviewing mutation-2's combat.rs sample: a departed
//! player's blocking creature stayed in the combat as a blocking creature, and a first
//! striker among them gave the combat a first-strike combat damage step.

use super::r800_common::*;
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn a_blocker_whose_owner_left_the_game_is_removed_from_combat() {
    cr!("506.4", "800.4a", "509.1h", "510.4");
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    // First strike, protection from black.
    let knight = t.battlefield(P1, "White Knight");
    t.set_step(P0, Step::BeginningOfCombat);
    declare(
        &mut t,
        &[(bears, Entity::Player(P1)), (giant, Entity::Player(P2))],
    );
    block(&mut t, P1, &[(knight, bears)]);
    go_to(&mut t, Step::DeclareBlockers);
    assert!(t.g.is_blocking(knight));
    concede(&mut t, P1);
    // The Knight left the game with P1: it's no longer a blocking creature, and the Bears
    // remain blocked (CR 509.1h).
    assert!(!t.g.is_blocking(knight));
    assert!(t.g.blockers().is_empty());
    assert!(is_blocked(&t, bears));
    go_to(&mut t, Step::EndOfCombat);
    // No attacking or blocking creature has first strike as combat damage begins: one
    // combat damage step (CR 510.4), in which the Giant deals its damage to P2.
    assert_eq!(
        steps_this_turn(&t),
        vec![
            Step::DeclareAttackers,
            Step::DeclareBlockers,
            Step::CombatDamage,
            Step::EndOfCombat
        ]
    );
    assert_eq!(t.life(P2), 17);
}

#[test]
fn attackers_whose_owner_left_the_game_during_their_turn_are_removed_from_combat() {
    cr!("506.4", "800.4a", "800.4j", "510.4");
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    // First strike, protection from black.
    let knight = t.battlefield(P0, "White Knight");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P1, "Hill Giant");
    t.set_step(P0, Step::BeginningOfCombat);
    declare(
        &mut t,
        &[(knight, Entity::Player(P1)), (bears, Entity::Player(P2))],
    );
    block(&mut t, P1, &[]);
    go_to(&mut t, Step::DeclareBlockers);
    assert_eq!(t.g.attackers().len(), 2);
    concede(&mut t, P0);
    // P0's creatures left the game with P0: no creature is attacking.
    assert!(t.g.attackers().is_empty());
    // The turn continues without an active player (CR 800.4j), and with no attacking or
    // blocking creature with first strike there's no first-strike combat damage step.
    let turn = t.g.turn.number;
    assert!(t
        .g
        .run_until(10_000, |g| g.turn.step == Step::EndOfCombat || g.turn.number != turn));
    assert_eq!(t.g.turn.number, turn);
    let steps = steps_this_turn(&t);
    assert!(steps.contains(&Step::CombatDamage));
    assert!(!steps.contains(&Step::FirstStrikeDamage));
    assert_eq!((t.life(P1), t.life(P2)), (20, 20));
}

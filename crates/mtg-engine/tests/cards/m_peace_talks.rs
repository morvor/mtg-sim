//! Peace Talks (compiled: restrictions lasting `Duration::ThisTurnAndNextTurn`,
//! `TargetRestriction::SpellsOrActivatedAbilities`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn peace(t: &mut TestGame) {
    t.lands(P0, "Plains", 2);
    let s = t.hand(P0, "Peace Talks");
    t.cast(P0, s).go();
    t.resolve();
}

#[test]
fn no_targeting_players_or_permanents_this_turn() {
    cr!("115.4", "601.2c");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    peace(&mut t);
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    assert!(t.cast(P0, bolt).target(bears).try_go().is_err());
    assert!(t.cast(P0, bolt).target(P1).try_go().is_err());
    assert_eq!(t.life(P1), 20);
}

#[test]
fn no_attacks_this_turn_and_next_turn_then_normal() {
    cr!("508.1c");
    ruling!(
        "Peace Talks",
        "It affects the current turn and the next turn."
    );
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P1, "Grizzly Bears");
    peace(&mut t);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.attack(&[(a, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 20);
    t.advance_to(P1, Step::BeginningOfCombat);
    t.attack(&[(b, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 20);
    // The turn after next is unaffected.
    t.advance_to(P0, Step::BeginningOfCombat);
    t.attack(&[(a, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 18);
}

#[test]
fn activated_abilities_cant_target() {
    cr!("115.4", "602.2b");
    let mut t = TestGame::new(2);
    let sorcerer = t.battlefield(P0, "Prodigal Sorcerer");
    let bears = t.battlefield(P1, "Grizzly Bears");
    peace(&mut t);
    // "{T}: deals 1 damage to any target": no player or permanent can be chosen.
    assert!(t.activate(P0, sorcerer, 0, &[P1.into()]).is_err());
    assert!(t.activate(P0, sorcerer, 0, &[bears.into()]).is_err());
    assert_eq!(t.life(P1), 20);
    assert_eq!(t.obj_now(bears).damage, 0);
}

#[test]
fn triggered_abilities_can_still_target() {
    cr!("603.3d");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    peace(&mut t);
    t.answer_targets(P0, &[bears.into()]);
    t.enter(P0, "Flametongue Kavu");
    t.resolve_all();
    assert!(!t.on_battlefield(bears));
}

#[test]
fn the_turn_after_next_allows_targeting_again() {
    cr!("601.2c", "611.2a");
    let mut t = TestGame::new(2);
    peace(&mut t);
    t.advance_to(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 1);
    let b1 = t.hand(P1, "Lightning Bolt");
    assert!(t.cast(P1, b1).target(P0).try_go().is_err());
    t.advance_to(P0, Step::PrecombatMain);
    t.lands(P0, "Mountain", 1);
    let b2 = t.hand(P0, "Lightning Bolt");
    t.cast(P0, b2).target(P1).go();
    t.resolve();
    assert_eq!(t.life(P1), 17);
}

#[test]
fn in_multiplayer_it_affects_exactly_two_turns() {
    cr!("508.1c", "611.2a");
    ruling!(
        "Peace Talks",
        "In a multiplayer game it affects exactly two turns, not a full round of turns."
    );
    let mut t = TestGame::new(3);
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P1, "Grizzly Bears");
    let c = t.battlefield(P2, "Grizzly Bears");
    peace(&mut t);
    // P0's turn and P1's turn are affected; P2's isn't.
    t.attack(&[(a, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 20);
    t.advance_to(P1, Step::BeginningOfCombat);
    t.attack(&[(b, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 20);
    t.advance_to(P2, Step::BeginningOfCombat);
    t.attack(&[(c, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 18);
}

#[test]
fn it_can_be_cast_after_your_attack() {
    cr!("508.1c", "611.2a");
    ruling!("Peace Talks", "Can be cast after your attack.");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(a, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 18);
    t.advance_to(P0, Step::PostcombatMain);
    peace(&mut t);
    // The next turn is P1's: no attacks.
    t.advance_to(P1, Step::BeginningOfCombat);
    t.attack(&[(b, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 20);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.attack(&[(a, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 16);
}

#[test]
fn an_extra_turn_taken_next_is_the_next_turn() {
    cr!("500.7", "611.2a");
    ruling!(
        "Peace Talks",
        "This could affect the same player twice if they have two turns in a row"
    );
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P1, "Grizzly Bears");
    // "Target player takes an extra turn after this one."
    t.lands(P0, "Island", 5);
    let warp = t.hand(P0, "Time Warp");
    t.cast(P0, warp).target(P0).go();
    t.resolve();
    peace(&mut t);
    // P0's extra turn is the next turn: no attacks.
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.attack(&[(a, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 20);
    // P1's turn after it is the third: attacks again.
    t.advance_to(P1, Step::BeginningOfCombat);
    t.attack(&[(b, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 18);
}

#[test]
fn creatures_and_permanents_arriving_later_are_covered_too() {
    cr!("611.2c", "508.1c", "115.4");
    let mut t = TestGame::new(2);
    peace(&mut t);
    // A rule of the game for this turn and the next, not a set of objects (CR 611.2c).
    let late = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    assert!(t.cast(P0, bolt).target(late).try_go().is_err());
    t.advance_to(P1, Step::BeginningOfCombat);
    t.attack(&[(late, Entity::Player(P0))], &[]);
    assert_eq!(t.life(P0), 20);
}

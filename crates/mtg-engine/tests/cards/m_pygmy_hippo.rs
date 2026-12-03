//! Pygmy Hippo (compiled: the drain as an optional instruction, "the amount of mana that
//! player lost this way" as `vars::MANA_LOST`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn drains_the_defending_players_lands_for_your_next_main_phase() {
    cr!("605.3a", "106.4");
    let mut t = TestGame::new(2);
    let hippo = t.battlefield(P0, "Pygmy Hippo");
    let lands = t.lands(P1, "Forest", 3);
    t.answer_yes(P0, true);
    t.attack(&[(hippo, Entity::Player(P1))], &[]);
    // No combat damage; their lands were tapped and the mana lost.
    assert_eq!(t.life(P1), 20);
    assert!(lands.iter().all(|l| t.obj_now(*l).tapped));
    t.advance_to(P0, Step::PostcombatMain);
    t.resolve_all();
    assert_eq!(t.g.player(P0).mana_pool.total(), 3);
}

#[test]
fn deals_damage_normally_if_you_dont() {
    cr!("510.1a");
    let mut t = TestGame::new(2);
    let hippo = t.battlefield(P0, "Pygmy Hippo");
    t.lands(P1, "Forest", 3);
    t.answer_yes(P0, false);
    t.attack(&[(hippo, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 18);
}

#[test]
fn blocked_it_doesnt_trigger() {
    cr!("509.1h", "603.2");
    ruling!(
        "Pygmy Hippo",
        "triggers in the declare blockers step after blockers are declared if (1) that creature is attacking and (2) no creatures are declared to block it"
    );
    let mut t = TestGame::new(2);
    let hippo = t.battlefield(P0, "Pygmy Hippo");
    let lands = t.lands(P1, "Forest", 3);
    let wall = t.battlefield(P1, "Wall of Stone");
    t.answer_yes(P0, true);
    t.attack(&[(hippo, Entity::Player(P1))], &[(wall, hippo)]);
    assert!(lands.iter().all(|l| !t.obj_now(*l).tapped));
    assert_eq!(t.obj_now(wall).damage, 2);
}

#[test]
fn the_mana_comes_at_your_next_main_phase_this_turn_only() {
    cr!("106.4", "603.7");
    let mut t = TestGame::new(2);
    let hippo = t.battlefield(P0, "Pygmy Hippo");
    t.lands(P1, "Forest", 2);
    t.answer_yes(P0, true);
    t.attack(&[(hippo, Entity::Player(P1))], &[]);
    // Not yet: the mana is added at the beginning of the postcombat main phase.
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    t.advance_to(P0, Step::PostcombatMain);
    t.resolve_all();
    assert_eq!(t.g.player(P0).mana_pool.total(), 2);
    // No more next turn.
    t.advance_to(P0, Step::End);
    t.advance_to(P1, Step::PrecombatMain);
    t.resolve_all();
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
}

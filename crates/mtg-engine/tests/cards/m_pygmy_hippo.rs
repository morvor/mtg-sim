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

#[test]
fn by_default_you_have_them_lose_the_mana() {
    cr!("603.5", "118.12");
    interp!("default-yes-no");
    let mut t = TestGame::new(2);
    let hippo = t.battlefield(P0, "Pygmy Hippo");
    let lands = t.lands(P1, "Forest", 2);
    t.attack(&[(hippo, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 20);
    assert!(lands.iter().all(|l| t.obj_now(*l).tapped));
}

#[test]
fn with_nothing_to_lose_it_still_assigns_no_combat_damage() {
    cr!("118.12", "603.7a");
    let mut t = TestGame::new(2);
    let hippo = t.battlefield(P0, "Pygmy Hippo");
    // P1's only land is tapped: no mana ability can be activated, no mana is lost.
    let land = t.lands(P1, "Forest", 1)[0];
    t.g.tap(land);
    t.answer_yes(P0, true);
    t.attack(&[(hippo, Entity::Player(P1))], &[]);
    // "If you do" asks whether you chose to (CR 118.12), whatever happened: no combat
    // damage, and the delayed mana ability is created (for no mana).
    assert_eq!(t.life(P1), 20);
    assert_eq!(t.g.delayed_triggers.len(), 1);
    t.advance_to(P0, Step::PostcombatMain);
    t.resolve_all();
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
}

#[test]
fn if_the_turn_ends_before_another_main_phase_no_mana_comes() {
    cr!("725.1d", "514.2");
    let mut t = TestGame::new(2);
    let hippo = t.battlefield(P0, "Pygmy Hippo");
    t.lands(P1, "Forest", 3);
    t.answer_yes(P0, true);
    t.attack(&[(hippo, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 20);
    // "{1}, {T}: End the turn.": no main phase this turn, and "your next main phase this
    // turn" doesn't wait for the next turn.
    let sundial = t.battlefield(P0, "Sundial of the Infinite");
    t.lands(P0, "Plains", 1);
    t.activate(P0, sundial, 0, &[]).unwrap();
    t.resolve_all();
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    assert!(t.g.delayed_triggers.is_empty());
}

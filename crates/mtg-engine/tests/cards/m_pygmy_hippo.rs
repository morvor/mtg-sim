//! Pygmy Hippo (compiled: the drain as an optional instruction, "the amount of mana that
//! player lost this way" as `vars::MANA_LOST`).

use mtg_engine::mana::ManaType;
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
    assert_eq!(t.g.player(P0).mana_pool.count(ManaType::C), 2);
    // No more next turn, nor in P0's next main phase.
    t.advance_to(P0, Step::End);
    t.advance_to(P1, Step::PrecombatMain);
    t.resolve_all();
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    t.advance_to(P0, Step::PrecombatMain);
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
    // P0 had the choice; the answer is the default one.
    assert!(t
        .asked()
        .iter()
        .any(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. })));
    assert_eq!(t.life(P1), 20);
    assert!(lands.iter().all(|l| t.obj_now(*l).tapped));
}

/// The Hippo attacks P1, who has `lands` Forests, `tapped` of them tapped, and P0 says yes to
/// the drain if asked. P1's life after combat, whether P0 was asked, how many delayed
/// triggered abilities were created, and the mana P0 gets in the postcombat main phase.
fn drain(lands: usize, tapped: usize) -> (i32, bool, usize, usize) {
    let mut t = TestGame::new(2);
    let hippo = t.battlefield(P0, "Pygmy Hippo");
    let lands = t.lands(P1, "Forest", lands);
    for l in &lands[..tapped] {
        t.g.tap(*l);
    }
    t.answer_yes(P0, true);
    t.attack(&[(hippo, Entity::Player(P1))], &[]);
    let asked = t
        .asked()
        .iter()
        .any(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }));
    let (life, delayed) = (t.life(P1), t.g.delayed_triggers.len());
    assert!(lands.iter().all(|l| t.obj_now(*l).tapped));
    t.advance_to(P0, Step::PostcombatMain);
    t.resolve_all();
    (life, asked, delayed, t.g.player(P0).mana_pool.total())
}

#[test]
fn with_every_land_tapped_the_drain_cant_be_chosen() {
    // The drain is a cost, paid as the ability resolves (118.12), and a tapped land can't be
    // tapped to pay it (118.3): the option isn't there (608.2d), so the Hippo deals its damage.
    // Charismatic Conqueror's ruling (2023-11-10) says so of an optional tap: "If the permanent
    // is tapped as the ability resolves, the opponent can't choose to tap it". (Judge audit 3;
    // this test had the drain chosen, for no mana.)
    cr!("118.3", "118.12", "608.2d", "701.26a");
    assert_eq!(drain(1, 1), (18, false, 0, 0));
    assert_eq!(drain(3, 3), (18, false, 0, 0));
}

#[test]
fn with_some_lands_tapped_the_drain_takes_the_others_mana() {
    cr!("118.12", "609.3");
    interp!("optional-action-on-each-when-some-cant");
    assert_eq!(drain(2, 1), (20, true, 1, 1));
    assert_eq!(drain(3, 1), (20, true, 1, 2));
}

/// P1 taps both Forests for mana in response. No land can do it as the ability resolves, so the
/// drain can't be chosen, though the mana is still in P1's pool: it isn't taken.
#[test]
fn mana_made_in_response_isnt_taken() {
    cr!("118.3", "608.2d");
    interp!("optional-action-on-each-when-some-cant");
    let mut t = TestGame::new(2);
    let hippo = t.battlefield(P0, "Pygmy Hippo");
    let lands = t.lands(P1, "Forest", 2);
    let attack = Answer::Attackers(vec![(hippo, Entity::Player(P1))]);
    t.answer(P0, DecisionKind::Attackers, attack);
    t.advance_to(P0, Step::DeclareBlockers);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    for l in lands {
        t.activate(P1, l, 0, &[]).unwrap();
    }
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!(t.g.player(P1).mana_pool.total(), 2);
    assert!(t.g.delayed_triggers.is_empty());
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 18);
}

#[test]
fn with_no_lands_the_drain_can_be_chosen_for_nothing() {
    // "Each land they control" is none: nothing in the action is impossible, as with discarding
    // an empty hand (Moonveil Regent's ruling, 2021-09-24: "you may still choose to discard your
    // hand").
    cr!("118.12", "603.7a");
    assert_eq!(drain(0, 0), (20, true, 1, 0));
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

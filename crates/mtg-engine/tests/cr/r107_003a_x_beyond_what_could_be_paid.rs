//! CR 107.3a, 601.2h, 602.2b, 734.1: an X so great that no game could pay it (more than a
//! million, `mana::MAX_X`) can't be paid: the casting or activation is reversed. Found by the
//! `game` fuzz target (`crates/mtg-fuzz`): an agent announcing X = 2⁶³−1 made the mana value
//! of the total cost overflow, and X = 2³² + 2 was paid as X = 2.

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn a_spell_announced_with_an_x_no_game_could_pay_is_reversed() {
    cr!("107.3a", "601.2h", "734.1");
    interp!("x-announced-beyond-a-million-is-unpayable");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Mountain", 3);
    let blaze = t.hand(P0, "Blaze");
    for x in [i64::MAX, (1 << 32) + 2, 1_000_001] {
        let r = t.cast(P0, blaze).x(x).target(Entity::Player(P1)).try_go();
        assert!(r.is_err(), "X = {x} was cast");
        assert!(t.in_hand(P0, "Blaze"), "X = {x}");
        assert_eq!(t.stack_len(), 0);
        t.clear_answers();
    }
    // An X it can pay for is cast as announced.
    t.cast(P0, blaze).x(2).target(Entity::Player(P1)).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
}

#[test]
fn an_ability_activated_with_an_x_no_game_could_pay_is_reversed() {
    cr!("107.3a", "602.2b", "601.2h", "734.1");
    interp!("x-announced-beyond-a-million-is-unpayable");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Forest", 2);
    let pinnacle = t.battlefield(P0, "Helix Pinnacle");
    for x in [i64::MAX, (1 << 32) + 2, 1_000_001] {
        t.answer(P0, DecisionKind::X, Answer::Number(x));
        assert!(
            t.activate(P0, pinnacle, 0, &[]).is_err(),
            "X = {x} was activated"
        );
        assert_eq!(t.stack_len(), 0);
        t.clear_answers();
    }
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.activate(P0, pinnacle, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(pinnacle, "tower"), 2);
}

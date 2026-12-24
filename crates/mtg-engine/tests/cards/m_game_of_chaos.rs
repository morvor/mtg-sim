//! Game of Chaos (compiled: `Effect::Procedure`, `oracle/patterns/procedures.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

/// Who was asked whether to flip again, in order.
fn deciders(t: &TestGame) -> Vec<PlayerId> {
    t.asked()
        .iter()
        .filter(|(_, d)| matches!(d, Decision::YesNo { .. }))
        .map(|(p, _)| *p)
        .collect()
}

#[test]
fn the_stakes_double_and_the_winner_decides() {
    cr!("705.2");
    ruling!(
        "Game of Chaos",
        "To “double the life stakes” means to double the amount of life lost or gained"
    );
    let mut t = TestGame::new(2);
    // Won (heads called and flipped), then lost.
    t.g.dice.loaded_coins.extend([true, false]);
    t.lands(P0, "Mountain", 3);
    let s = t.hand(P0, "Game of Chaos");
    t.answer_yes(P0, true);
    t.answer_yes(P1, false);
    t.cast(P0, s).target(P1).go();
    t.resolve();
    // +1/-1, then -2/+2.
    assert_eq!(t.life(P0), 19);
    assert_eq!(t.life(P1), 21);
    assert_eq!(deciders(&t), [P0, P1]);
}

#[test]
fn stops_when_the_winner_declines() {
    cr!("705.2");
    let mut t = TestGame::new(2);
    t.g.dice.loaded_coins.extend([true]);
    t.lands(P0, "Mountain", 3);
    let s = t.hand(P0, "Game of Chaos");
    t.answer_yes(P0, false);
    t.cast(P0, s).target(P1).go();
    t.resolve();
    assert_eq!(t.life(P0), 21);
    assert_eq!(t.life(P1), 19);
    assert_eq!(deciders(&t), [P0]);
}

/// Life totals are 32-bit numbers: P0, winning every flip, stops at the largest and P1 at
/// the smallest, and the stakes stop doubling at 2^30, however long P0 goes on flipping.
#[test]
fn life_totals_and_stakes_stop_at_the_engines_bounds() {
    cr!("705.2", "119.3");
    interp!("life-totals-and-life-stakes-bounded");
    let mut t = TestGame::new(2);
    t.g.dice.loaded_coins.extend([true; 33]);
    t.lands(P0, "Mountain", 3);
    let s = t.hand(P0, "Game of Chaos");
    for _ in 0..32 {
        t.answer_yes(P0, true);
    }
    t.cast(P0, s).target(P1).go();
    t.resolve();
    assert_eq!(t.life(P0), i32::MAX);
    assert_eq!(t.life(P1), i32::MIN);
    let lost: Vec<u32> =
        t.g.turn_events
            .iter()
            .filter_map(|e| match e {
                mtg_engine::events::Event::LifeLost { player, amount } if *player == P1 => {
                    Some(*amount)
                }
                _ => None,
            })
            .collect();
    let mut stakes: Vec<u32> = (0..=30).map(|k| 1u32 << k).collect();
    stakes.extend([1 << 30, 1 << 30]);
    assert_eq!(lost, stakes);
}

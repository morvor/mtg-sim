//! CR 800.4m with CR 500.7: a departed player's "until your next turn" effects end when
//! that player's turn would have begun in the turn order, which resumes after an extra
//! turn from the turn the extra turn was added after, not from the extra turn's player.

use super::r800_common::*;
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn a_departed_players_effect_outlasts_another_players_extra_turn() {
    cr!("800.4m", "500.7");
    // Hag of Inner Weakness (P3): "At the beginning of your upkeep, target creature an
    // opponent controls gets -2/-1 until your next turn."
    let mut t = TestGame::with_config(4, GameConfig::free_for_all());
    let giant = t.battlefield(P0, "Hill Giant");
    t.battlefield(P3, "Hag of Inner Weakness");
    t.set_step(P2, Step::End);
    t.answer_targets(P3, &[Entity::Object(giant)]);
    to_step(&mut t, P3, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.pt(giant), (1, 2));
    // P3 leaves during P0's turn, and P0 gives P2 an extra turn (Time Warp: "Target player
    // takes an extra turn after this one.").
    to_turn_of(&mut t, P0);
    concede(&mut t, P3);
    to_step(&mut t, P0, Step::PrecombatMain);
    t.lands(P0, "Island", 5);
    let warp = t.hand(P0, "Time Warp");
    t.cast(P0, warp).target(P2).go();
    t.resolve();
    // P2's extra turn, then the turn order resumes after P0: P1, then P2. P3's turn would
    // have begun only after P2's normal turn.
    to_turn_of(&mut t, P2);
    assert!(t.g.turn.extra);
    t.g.recompute();
    assert_eq!(t.pt(giant), (1, 2));
    to_turn_of(&mut t, P1);
    t.g.recompute();
    assert_eq!(t.pt(giant), (1, 2), "P3's turn wouldn't have begun before P1's");
    to_turn_of(&mut t, P2);
    assert!(!t.g.turn.extra);
    t.g.recompute();
    assert_eq!(t.pt(giant), (1, 2));
    // It ends as P3's turn would have begun, before P0's.
    to_turn_of(&mut t, P0);
    t.g.recompute();
    assert_eq!(t.pt(giant), (3, 3));
}

#[test]
fn a_departed_players_extra_turn_would_have_been_their_next_turn() {
    cr!("800.4m", "800.4k", "500.7");
    // Hag of Inner Weakness (P2): "At the beginning of your upkeep, target creature an
    // opponent controls gets -2/-1 until your next turn."
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    let giant = t.battlefield(P0, "Hill Giant");
    t.battlefield(P2, "Hag of Inner Weakness");
    t.set_step(P1, Step::End);
    t.answer_targets(P2, &[Entity::Object(giant)]);
    to_step(&mut t, P2, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.pt(giant), (1, 2));
    // P0 gives P2 an extra turn after this one (Time Warp), then P2 leaves.
    to_step(&mut t, P0, Step::PrecombatMain);
    t.lands(P0, "Island", 5);
    let warp = t.hand(P0, "Time Warp");
    t.cast(P0, warp).target(P2).go();
    t.resolve();
    concede(&mut t, P2);
    t.g.recompute();
    assert_eq!(t.pt(giant), (1, 2), "the effect doesn't end as P2 leaves");
    // P2's extra turn doesn't begin, but it would have, before P1's turn: the effect ends.
    to_turn_of(&mut t, P1);
    t.g.recompute();
    assert_eq!(t.pt(giant), (3, 3));
}

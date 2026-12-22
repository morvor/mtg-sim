//! CR 800.4m: a departed player's "until your next turn" effects end when their next turn
//! would have begun (CR 800.4k). The turn order resumes after an extra turn from the turn
//! it was added after (CR 500.7); an extra turn of theirs is their next turn, unless it would
//! have been skipped (CR 614.10a); and with shared team turns their next turn is their
//! team's (CR 805.4).

use super::r800_common::*;
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::*;

/// `caster` casts Mass Diminish ("Until your next turn, creatures target player controls
/// have base power and toughness 1/1.") in a main phase of their turn, targeting P0, whose
/// Hill Giant becomes 1/1. Returns the Giant.
fn diminished_giant(t: &mut TestGame, caster: PlayerId) -> ObjectId {
    let giant = t.battlefield(P0, "Hill Giant");
    t.set_step(caster, Step::PrecombatMain);
    t.lands(caster, "Island", 2);
    let spell = t.hand(caster, "Mass Diminish");
    t.cast(caster, spell).target(P0).go();
    t.resolve();
    assert_eq!(pt(t, giant), (1, 1));
    giant
}

/// P0 casts Time Warp ("Target player takes an extra turn after this one.") targeting `p`.
fn time_warp(t: &mut TestGame, p: PlayerId) {
    t.lands(P0, "Island", 5);
    let warp = t.hand(P0, "Time Warp");
    t.cast(P0, warp).target(p).go();
    t.resolve();
}

fn pt(t: &mut TestGame, id: ObjectId) -> (i32, i32) {
    t.g.recompute();
    t.pt(id)
}

/// Advances to the next turn's first priority: whose it is, and whether it's an extra turn.
fn next_turn(t: &mut TestGame) -> (PlayerId, bool) {
    let turn = t.g.turn.number;
    assert!(t.g.run_until(20_000, |g| g.turn.number != turn
        && g.turn.stage == Stage::Priority));
    (t.g.turn.active, t.g.turn.extra)
}

#[test]
fn a_departed_players_effect_outlasts_another_players_extra_turn() {
    cr!("800.4m", "500.7");
    ruling!(
        "Mass Diminish",
        "In a multiplayer game, if you leave the game after Mass Diminish resolves but before your next turn begins, its effect lasts until your next turn would have begun."
    );
    // P3 casts Mass Diminish on P0, then leaves during P0's turn, in which P0 gives P2 an
    // extra turn.
    let mut t = TestGame::with_config(4, GameConfig::free_for_all());
    let giant = diminished_giant(&mut t, P3);
    to_turn_of(&mut t, P0);
    concede(&mut t, P3);
    assert_eq!(pt(&mut t, giant), (1, 1));
    to_step(&mut t, P0, Step::PrecombatMain);
    time_warp(&mut t, P2);
    // P2's extra turn, then the turn order resumes after P0: P1, then P2. P3's turn would
    // have begun only after P2's normal turn.
    assert_eq!(next_turn(&mut t), (P2, true));
    assert_eq!(pt(&mut t, giant), (1, 1));
    assert_eq!(next_turn(&mut t), (P1, false));
    assert_eq!(
        pt(&mut t, giant),
        (1, 1),
        "P3's turn wouldn't have begun before P1's"
    );
    assert_eq!(next_turn(&mut t), (P2, false));
    assert_eq!(pt(&mut t, giant), (1, 1));
    // It ends as P3's turn would have begun, before P0's.
    assert_eq!(next_turn(&mut t), (P0, false));
    assert_eq!(pt(&mut t, giant), (3, 3));
}

#[test]
fn a_departed_players_extra_turn_would_have_been_their_next_turn() {
    cr!("800.4m", "800.4k", "500.7");
    ruling!(
        "Mass Diminish",
        "In a multiplayer game, if you leave the game after Mass Diminish resolves but before your next turn begins, its effect lasts until your next turn would have begun."
    );
    // P2 casts Mass Diminish on P0; in P0's turn P0 gives P2 an extra turn, then P2 leaves.
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    let giant = diminished_giant(&mut t, P2);
    to_step(&mut t, P0, Step::PrecombatMain);
    time_warp(&mut t, P2);
    concede(&mut t, P2);
    assert_eq!(
        pt(&mut t, giant),
        (1, 1),
        "the effect doesn't end as P2 leaves"
    );
    // P2's extra turn doesn't begin, but it would have, before P1's turn: the effect ends.
    assert_eq!(next_turn(&mut t), (P1, false));
    assert_eq!(pt(&mut t, giant), (3, 3));
}

#[test]
fn a_departed_players_extra_turn_that_would_have_been_skipped_isnt_their_next_turn() {
    cr!("800.4m", "800.4k", "614.10a");
    interp!("departed-players-next-turn");
    // As above, with P1's Gerrard's Hourglass Pendant ("If a player would begin an extra
    // turn, that player skips that turn instead."): had P2 stayed, their extra turn would
    // have been skipped, so their next turn is their normal one, after P1's.
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    let giant = diminished_giant(&mut t, P2);
    t.battlefield(P1, "Gerrard's Hourglass Pendant");
    to_step(&mut t, P0, Step::PrecombatMain);
    time_warp(&mut t, P2);
    concede(&mut t, P2);
    assert_eq!(next_turn(&mut t), (P1, false));
    assert_eq!(pt(&mut t, giant), (1, 1));
    assert_eq!(next_turn(&mut t), (P0, false));
    assert_eq!(pt(&mut t, giant), (3, 3));
}

#[test]
fn a_departed_players_turn_that_would_have_been_skipped_isnt_their_next_turn() {
    cr!("800.4m", "614.10a");
    interp!("departed-players-next-turn");
    // P2 casts Mass Diminish on P0 and activates Chronatog ("{0}: This creature gets +3/+3
    // until end of turn. You skip your next turn."), then leaves during their turn. P2's
    // next turn in the turn order would have been skipped: the effect lasts until the one
    // after it would have begun.
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    let giant = diminished_giant(&mut t, P2);
    let tog = t.battlefield(P2, "Chronatog");
    t.activate(P2, tog, 0, &[]).expect("Chronatog's ability");
    t.resolve();
    concede(&mut t, P2);
    for (p, round) in [(P0, 1), (P1, 1), (P0, 2), (P1, 2)] {
        assert_eq!(next_turn(&mut t), (p, false));
        assert_eq!(pt(&mut t, giant), (1, 1), "{p}'s turn of round {round}");
    }
    assert_eq!(next_turn(&mut t), (P0, false));
    assert_eq!(pt(&mut t, giant), (3, 3));
}

#[test]
fn the_extra_turns_added_before_a_departed_players_come_next() {
    cr!("500.7", "800.4k");
    // P0 gives P2 an extra turn, then P3 (the most recent is taken first), and P3 leaves.
    // P3's extra turn doesn't begin; P2's comes next, then the turn order resumes after P0.
    let mut t = TestGame::with_config(4, GameConfig::free_for_all());
    time_warp(&mut t, P2);
    time_warp(&mut t, P3);
    concede(&mut t, P3);
    assert_eq!(next_turn(&mut t), (P2, true));
    assert_eq!(next_turn(&mut t), (P1, false));
    assert_eq!(next_turn(&mut t), (P2, false));
    assert_eq!(next_turn(&mut t), (P0, false));
}

/// An Archenemy game (the shared team turns option, CR 904.2): P0, the archenemy, against
/// P1, P2 and P3.
fn archenemy() -> TestGame {
    TestGame::with_config(4, GameConfig::archenemy_game(vec![0, 1, 1, 1]))
}

#[test]
fn a_departed_players_next_turn_is_their_teams() {
    cr!("800.4m", "805.4");
    ruling!(
        "Mass Diminish",
        "In a multiplayer game, if you leave the game after Mass Diminish resolves but before your next turn begins, its effect lasts until your next turn would have begun."
    );
    // P2 casts Mass Diminish on P0 in their team's turn and leaves in P0's. P2's next turn
    // would have been their team's next turn.
    let mut t = archenemy();
    let giant = diminished_giant(&mut t, P2);
    assert_eq!(next_turn(&mut t), (P0, false));
    concede(&mut t, P2);
    assert_eq!(pt(&mut t, giant), (1, 1));
    let (_, extra) = next_turn(&mut t);
    assert!(!extra);
    assert_eq!(t.g.player(t.g.turn.active).team, 1, "the team's turn");
    assert_eq!(pt(&mut t, giant), (3, 3));
    // P2 leaves in their team's turn instead: the effect lasts through P0's turn.
    let mut t = archenemy();
    let giant = diminished_giant(&mut t, P2);
    concede(&mut t, P2);
    assert_eq!(next_turn(&mut t), (P0, false));
    assert_eq!(pt(&mut t, giant), (1, 1), "P2's team's turn hasn't begun");
    next_turn(&mut t);
    assert_eq!(t.g.player(t.g.turn.active).team, 1);
    assert_eq!(pt(&mut t, giant), (3, 3));
}

#[test]
fn a_departed_players_extra_turn_is_their_teams() {
    cr!("805.8", "800.4m");
    // P2 casts Mass Diminish on P0 and Time Warp on themselves in their team's turn, then
    // leaves. With shared team turns the extra turn is the team's: the team takes it, and it
    // was P2's next turn, so the effect ends as it begins.
    let mut t = archenemy();
    let giant = diminished_giant(&mut t, P2);
    t.lands(P2, "Island", 5);
    let warp = t.hand(P2, "Time Warp");
    t.cast(P2, warp).target(P2).go();
    t.resolve();
    concede(&mut t, P2);
    assert_eq!(pt(&mut t, giant), (1, 1));
    let (p, extra) = next_turn(&mut t);
    assert!(extra, "the team's extra turn");
    assert_eq!(t.g.player(p).team, 1);
    assert_eq!(pt(&mut t, giant), (3, 3));
    assert_eq!(next_turn(&mut t), (P0, false));
}

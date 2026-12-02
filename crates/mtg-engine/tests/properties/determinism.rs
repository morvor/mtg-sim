//! Determinism: the same seed and the same decisions give the same game (see
//! `mtg_engine::properties::determinism`; replays through the protocol are tested in
//! `mtg-api/tests/replay.rs`).

use super::common::*;
use mtg_engine::properties::*;

fn check(i: usize) {
    let s = &fixed_set()[i];
    determinism(s).unwrap_or_else(|e| panic!("seed {}: {e}", s.seed));
}

#[test]
fn the_same_two_player_game_twice_is_the_same_game() {
    check(0);
    check(1);
}

#[test]
fn the_same_multiplayer_game_twice_is_the_same_game() {
    check(2);
    check(3);
}

/// Ability ids come from a counter shared by the whole process, so an ability created during
/// a game (the Ring's emblem, created as the Ring first tempts a player) has another id each
/// time the game is played. The whole game's text renames them wherever the game keeps them,
/// also among the objects each static ability's continuous effect applies to
/// (`ActiveStatics::continuous_affected`).
#[test]
fn ability_ids_created_during_a_game_are_renamed_in_the_whole_games_text() {
    use mtg_engine::testing::*;
    let text = || {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Grizzly Bears");
        mtg_engine::kwa::ring::tempt(&mut t.g, P0, None);
        t.g.recompute();
        assert!(t
            .g
            .statics
            .continuous_affected
            .iter()
            .any(|(_, objs)| !objs.is_empty()));
        mtg_engine::properties::agent::full_text(&t.g)
    };
    let (a, b) = (text(), text());
    let at = a.bytes().zip(b.bytes()).position(|(x, y)| x != y);
    assert!(
        a == b,
        "the texts differ: …{}",
        at.map_or(String::new(), |i| String::from_utf8_lossy(
            &a.as_bytes()[i.saturating_sub(150)..(i + 50).min(a.len())]
        )
        .into_owned())
    );
}

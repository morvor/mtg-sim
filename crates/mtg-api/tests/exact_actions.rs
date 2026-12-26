//! What a player is offered at priority can be taken, and what isn't offered can't, for a
//! reason the rules give: see `mtg_api::exact` and docs/PROPERTIES.md, property 9.
//! (`tests/exactness.rs` asks the narrower question of the protocol's options.)

mod common;

use common::*;
use mtg_api::exact::*;
use mtg_engine::*;

#[test]
fn offered_actions_can_be_taken_and_others_cant_in_random_games() {
    cr!("117.1", "601.2", "602.2", "305.1");
    let mut summary = Summary::default();
    for seed in 1..=3u64 {
        let decks = (0..2).map(|i| random_deck(seed * 10 + i)).collect();
        let config = GameConfig {
            seed,
            max_turns: 12,
            max_actions: 1200,
            ..Default::default()
        };
        let r = check_game(config, decks, seed, 7);
        for (turn, f) in &r.findings {
            eprintln!("seed {seed}, turn {turn}: {f:?}");
        }
        assert!(r.findings.is_empty(), "{} findings", r.findings.len());
        summary.merge(&r.summary);
    }
    assert!(
        summary.decisions > 50 && summary.listed > 50 && summary.reordered > 0,
        "{summary:?}"
    );
}

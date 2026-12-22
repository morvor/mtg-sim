//! Replays every committed seed of every target (`seeds/<target>/`): curated inputs and
//! the minimized repros of crashes found and fixed. Inputs in `known-failures/` are
//! crashes not fixed yet; they aren't replayed (see the README).

use std::path::PathBuf;

fn seeds(target: &str) -> Vec<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("seeds")
        .join(target);
    let mut v: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("can't read {}: {e}", dir.display()))
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file())
        .collect();
    v.sort();
    v
}

fn replay(target: &str) {
    replay_seeds_of(target, target);
}

/// Replays the seeds of `seeds_of` through `target` (`game_fast` reads `game`'s inputs).
fn replay_seeds_of(target: &str, seeds_of: &str) {
    let files = seeds(seeds_of);
    assert!(!files.is_empty(), "no seeds for {target}");
    for f in files {
        let data = std::fs::read(&f).unwrap();
        let r = std::panic::catch_unwind(|| mtg_fuzz::run(target, &data));
        assert!(r.is_ok(), "{target} seed {} failed", f.display());
    }
}

#[test]
fn game_seeds() {
    replay("game");
}

#[test]
fn game_fast_replays_the_game_seeds() {
    replay_seeds_of("game_fast", "game");
}

#[test]
fn protocol_seeds() {
    replay("protocol");
}

#[test]
fn oracle_seeds() {
    replay("oracle");
}

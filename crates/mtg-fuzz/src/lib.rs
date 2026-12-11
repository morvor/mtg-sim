//! Coverage-guided fuzzing harnesses (see `README.md`).
//!
//! Each target takes the fuzzer's bytes and panics on a failure:
//!
//! * [`game::game`]: a game whose decks and every decision's answer come from the bytes
//!   (malformed answers included, which the engine must replace with its defaults),
//!   checked as it's played (the simulator's rules checks, `mtg_sim::checks`) and against
//!   the per-game metamorphic property of `docs/PROPERTIES.md` its header picks (rollback
//!   identity, determinism, snapshots, seat symmetry);
//! * [`game::game_fast`]: the same input and the same checked game, without the property
//!   games (rollback identity, checked in the game itself, stays): cheaper per input;
//! * [`protocol::protocol`]: a game played through [`mtg_api::Session`] whose answers are
//!   the bytes' lines, raw or shaped into answers: no panic, every request well formed, and
//!   every answer the protocol rejects (`docs/AGENT_PROTOCOL.md`, "Invalid answers")
//!   answered with the same request again with an `error`;
//! * [`oracle::oracle`]: a card made from the bytes (name, type line, mana cost, Oracle
//!   text, faces) compiled and rendered back: no panic, no hang.
//!
//! The cargo-fuzz project in `fuzz/` (nightly, libFuzzer) calls these. The seeds in
//! `seeds/<target>/` (curated inputs and minimized crash repros) are replayed by this
//! crate's tests on stable.

pub mod decks;
pub mod game;
pub mod input;
pub mod oracle;
pub mod protocol;

/// The targets by name.
pub const TARGETS: [&str; 4] = ["game", "game_fast", "protocol", "oracle"];

/// Runs the target `name` on `data`. Panics on a failure (or an unknown target).
pub fn run(name: &str, data: &[u8]) {
    match name {
        "game" => game::game(data),
        "game_fast" => game::game_fast(data),
        "protocol" => protocol::protocol(data),
        "oracle" => oracle::oracle(data),
        _ => panic!("unknown fuzz target {name}"),
    }
}

/// Runs `f` on a thread with a large stack (the engine recurses deeply; the fuzzer's
/// main thread has the platform's default stack), passing a panic on.
pub fn with_big_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    let h = std::thread::Builder::new()
        .name("mtg-fuzz".into())
        .stack_size(256 << 20)
        .spawn(f)
        .expect("spawn a thread");
    match h.join() {
        Ok(v) => v,
        Err(e) => std::panic::resume_unwind(e),
    }
}

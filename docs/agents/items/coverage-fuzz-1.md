# coverage-fuzz-1: coverage-guided fuzzing of games, with the metamorphic properties as the oracle

WHY (user approved, Dec 10): random agents and random decks rarely reach rare branches. Coverage-guided fuzzing
(libFuzzer via cargo-fuzz, or AFL++ via cargo-afl) mutates the inputs that reach new code. It also tests the agent
protocol against malformed input, which production needs.

## Work
1. Targets (crates/mtg-fuzz or fuzz/): (a) a game driven by a byte stream: the bytes pick decks from verified cards and
   every decision's answer (valid or not — invalid answers must fall back as `ask()` promises), checking after each
   step the engine invariants and, at the end, the properties that can run per game (determinism, snapshot/rollback,
   seat symmetry on a smaller budget); (b) the JSON agent protocol (docs/AGENT_PROTOCOL.md) fed arbitrary bytes:
   no panic, every bad message answered with an error; (c) the Oracle compiler fed arbitrary text: no panic, no hang.
2. Toolchain: cargo-fuzz needs nightly. If nightly or the tool can't be installed in this environment, use an
   alternative that works on stable (cargo-afl, or a bolero/arbitrary-based harness) and say why. If a needed host is
   blocked, stop and report it; never work around it.
3. Run each target for a bounded time (start with 30–60 min each, `-jobs 2`), minimize every crash, fix it with a
   regression test citing the rule (or an API/robustness test), re-run. Commit the corpus seeds that matter (small),
   not the whole corpus.
4. Document how to run it (README in the fuzz crate) and what CI should run nightly (for ci-1).
Report: targets, coverage reached, crashes found and fixed. Effort high; reviewer at max on every engine fix.
Parallel sessions: several. Merge the branch before landing. `cargo test --workspace` passes; yield row; notify.

## Status/results (coverage-fuzz-1, Dec 11)

Done. Toolchain: cargo-fuzz 0.13.2 with libFuzzer on nightly (rustc 1.102.0-nightly), `--sanitizer none -a`
(debug assertions and overflow checks on, no AddressSanitizer: safe Rust, and it would multiply the card
database's memory).

- Harnesses: `crates/mtg-fuzz` (stable workspace crate: `game`, `protocol`, `oracle`, a stable corpus
  replay test `tests/corpus.rs`, an `examples/replay.rs` runner); `fuzz/` (the cargo-fuzz project, its own
  workspace, excluded from the root one). How to run, minimize and what CI should run nightly:
  `crates/mtg-fuzz/README.md`.
- The game target drives `properties::PropertyAgent` from the bytes (`GameSetup::choice_bytes`,
  `properties::choices::ByteChoices`) with malformed answers at 5% (`GameSetup::invalid_rate`,
  `properties::choices::malformed`), runs `mtg_sim::checks` (now a library target of mtg-sim) and one
  per-game property chosen by the header (rollback, determinism, snapshot, seat symmetry).
- Bugs found and fixed (regression tests and seeds `crates/mtg-fuzz/seeds/game/crash-*`):
  1. An answer naming an object id the game never had panicked (`is_live` indexed past the objects,
     via a priority special action). `Game::ask` now replaces an answer naming a nonexistent object or
     player with `Answer::Default` (`Answer::names_only_existing`). Test
     `tests/properties/malformed_answers.rs`.
  2. An announced X of 2^63-1 overflowed the mana value (debug panic) and X = 2^32+2 was paid as X = 2.
     An X above `mana::MAX_X` (1,000,000) is reversed as unpayable; mana values add up saturating.
     Register entry `x-announced-beyond-a-million-is-unpayable` (provisional). Tests
     `tests/cr/r107_003a_x_beyond_what_could_be_paid.rs`.
- No crash or hang in the protocol or oracle targets.
- Campaigns (two processes each; cov/ft are libFuzzer's edge and feature counts at the end; corpus =
  inputs kept in `fuzz/corpus/<target>`, not committed):

  | Target | Time | Execs | cov | ft | Corpus | Crashes |
  |---|---|---|---|---|---|---|
  | oracle | 40 min (`-jobs=2`) | 323,747 | 51,207 | 221,126 | 12,017 | 0 |
  | protocol | 40 min (`-jobs=2`) | 42,739 | 124,940 | 403,029 | 4,230 | 0 |
  | game, run 1 | 5 min (`-jobs=2`, stopped at the crash) | ~600 | 57,451 | 122,947 | 19 | nonexistent object id |
  | game, run 2 | 40 min (`-fork=2 -ignore_crashes=1`) | 9,360 | 120,420 | 444,689 | 2,864 | X overflow |
  | game, run 3 (after both fixes) | 40 min (17 of them re-running run 2's 2,923 inputs) | 5,860 | 126,642 | 471,180 | 3,181 | 0 |
- Throughput is the limit for the game target (about 2-3 executions per second with two processes: each
  execution plays a checked game of up to 8 turns and a property game, under coverage instrumentation).
  Longer nightly runs with a cached corpus are the way to go deeper; a cheaper variant (no property
  game) would be a possible follow-up.

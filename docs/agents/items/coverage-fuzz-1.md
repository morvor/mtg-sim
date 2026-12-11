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

## Review (coverage-fuzz-1, Dec 11)

- Both fixes confirmed by reverting them: without the `Game::ask` check the nonexistent-object test fails;
  without `MAX_X` the spell test panics (overflow) and the ability test activates Helix Pinnacle with
  X = 2³²+2 as X = 2 (after minutes spent trying to pay 4,294,967,295 for X = 2⁶³−1).
- Engine bugs found by the review (each with a test that fails without its fix):
  1. Answers dividing an amount were added up unchecked (`iter().sum::<i64>()`, 8 sites: combat damage
     assignment, divisions at casting, Butcher Orgg's, banding's, Master of the Wild Hunt's, counters
     distributed, prevention shields, per-source prevention): `[2⁶³−1, 1, 0]` made a debug build panic,
     and in a release build `[2⁶³−1, 2⁶³−1, 6]` wrapped around to 4, was accepted, and each number was cut
     to 32 bits (4,294,967,295 damage). Now `decision::checked_sum`. Tests
     `tests/cr/r510_001c_divisions_adding_up_by_overflowing.rs`. (mtg-api's protocol already checked its
     sums, item ci-1; in-process agents weren't.)
  2. A repeatable optional cost's count (multikicker, replicate) was cut to 32 bits before it was bounded:
     2³²+1 times was paid as once. Test: `a_repeatable_additional_cost_is_paid_a_whole_number_of_times`.
  3. "You may pay any amount of mana" (Chorus of the Conclave) likewise: 2³²+3 was paid as 3. Test:
     `an_amount_of_mana_paid_as_an_additional_cost_gives_counters`.
- Other fixes: `Game::perform_action` (public, used by mtg-api and tests) refuses an action naming an object
  the game never had or taken by a player not in it instead of panicking (`Action::names_only_existing`);
  a sweep test tries every priority action kind, eleven casting methods and every ability uid on every
  object of a game with objects in every zone (in range, none panics). `ChoiceSource::Rng` drew 32-bit
  numbers and bytes as the top of 64-bit draws, so every seeded property game (`mtg-sim --properties`,
  the repro commands of earlier reports) played differently than before the item: it now delegates to the
  generator (test `a_seeded_choice_source_draws_what_its_generator_draws`). The malformed answers now
  include divisions adding up only by overflowing and numbers that cut to 32 bits fall in range. A test
  that passed without malformed answers (`=> Default` lines come from combat damage and card names too)
  now checks for answers of the wrong kind to priority. `MAX_X` is `choices::MAX_CHOSEN_NUMBER` and the
  mana value of {∞}; the register entry's Why said no game has a million life (the engine holds up to
  2³¹−1): the deviation is an X paid with life, counters or energy past a million. The nightly job runs
  every target even when libFuzzer's fork mode exits non-zero (it exits with its last job's status), and
  restores the cache before installing cargo-fuzz. `fuzz/Cargo.lock` follows the root lock's versions
  (it had newer patch releases of 24 crates, serde_json among them, than the stable replay builds with).
  The protocol harness didn't look at `Session::failure`: replayed on stable (the corpus test,
  `examples/replay.rs`), a panic in the session's game thread ended the game quietly and the input
  passed (under libFuzzer the panic hook aborts the process first); it now fails the input. The README's
  memory figures are the logs' (`rss:` about 350 MB game, 550 MB protocol, 250 MB oracle).
- Sanity runs of the reviewed build (`-fork=2`, from 300 inputs sampled from the implementer's corpus plus
  the seeds; the fuzz build took 12 m 54 s with two jobs): game 11 min, 1,634 executions, cov 106,089,
  ft 387,141, corpus 788; protocol 5 min, 1,717 executions, cov 98,956, ft 341,932, corpus 626; no crash,
  timeout or out-of-memory input. (The oracle target's code paths were not changed.)
- Not changed, for a later item: "you may pay any amount of mana" (Chorus of the Conclave) stops an amount
  past the mana available at the mana available instead of reversing the casting as an unpayable count
  of multikicker is (the two agree whenever the spell itself costs mana; a {0} spell pays everything);
  `cast_spell`, `activate_ability` and `play_land`, public below `perform_action`, still expect objects
  that exist.

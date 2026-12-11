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

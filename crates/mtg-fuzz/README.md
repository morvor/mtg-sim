# mtg-fuzz: coverage-guided fuzzing

Three harnesses (this crate, stable Rust) and a cargo-fuzz project over them (`fuzz/` at
the repository root, nightly + libFuzzer). Each harness takes the fuzzer's bytes and panics
on a failure.

| Target | What the bytes are | What's checked |
|---|---|---|
| `game` (`src/game.rs`) | header (players: 2, or 3 for one header in eight; the property), seed, each deck (colors, 3–7 verified cards × 3, 12 basics), then every decision's answer: the agent of deck `i` reads every `n`th byte; out of bytes, it answers with the engine's defaults | No panic. Malformed answers (out of range, wrong kind, not an option, duplicates, `Answer::Default`) at 5% and illegal priority actions at 5%, which the engine must replace with its defaults. The simulator's rules checks (`mtg_sim::checks`) before every 4th priority decision and at every event. Then the property the header picks (`docs/PROPERTIES.md`): rollback identity (in the same game), or, in a shorter game of the same input, determinism, snapshot equivalence or seat symmetry |
| `protocol` (`src/protocol.rs`) | header (seed), two decks, then one answer per line: raw text (a line starting with `{`, or with byte 0) or an answer shaped for the request at hand (well-formed JSON with near-miss values, sometimes several fields or the wrong `id`); a line starting with byte 1 is first offered to the wrong seat | No panic. Every request serializes to one JSON line and back, options are numbered 0, 1, …, priority offers pass first and conceding last. Every answer `docs/AGENT_PROTOCOL.md` says must be rejected (unparseable, not exactly one answer field, wrong `id`, index out of range) gets the same request again with `error` and `attempt + 1` until the retries run out; a re-ask always has an `error`; a new decision never does. The wrong seat's answer and answers after the game are refused |
| `oracle` (`src/oracle.rs`) | header (layout, whether the name and type line are read or picked from a list), name, type line, mana cost, P/T lines, then the Oracle text (`\n//\n` separates faces) | `CardDef::from_scryfall` (the compiler, as every real card goes through it), each face's characteristics and the round-trip renderer: no panic; the fuzzer's `-timeout` catches a hang. Inputs over 4096 bytes are skipped |

The game target reuses the property checks' agent (`mtg_engine::properties::PropertyAgent`,
which chooses by seat-independent keys): `GameSetup::choice_bytes` makes its choices come
from the bytes (`properties::choices::ByteChoices`) and `GameSetup::invalid_rate` makes it
give malformed answers (`properties::choices::malformed`).

## Seeds and the regression replay

`seeds/<target>/` holds the committed corpus seeds: a few starting inputs and the
minimized repro of every crash found and fixed (named `crash-<what>`). `cargo test -p
mtg-fuzz` (part of `cargo test --workspace`, stable) replays them all (`tests/corpus.rs`,
a few seconds). `known-failures/<target>/` would hold repros of crashes not fixed yet; they
aren't replayed.

Replay inputs on stable, with timings:

```sh
cargo run --release -p mtg-fuzz --example replay -- game crates/mtg-fuzz/seeds/game
cargo run --release -p mtg-fuzz --example replay -- protocol fuzz/artifacts/protocol/crash-...
```

## Running the fuzzers

Needs a nightly toolchain and `cargo install cargo-fuzz`. From the repository root (or
`fuzz/`), with the committed seeds as a read-only extra corpus directory (new inputs go
to the first directory, `fuzz/corpus/<target>`, which is not committed):

```sh
export CARGO_BUILD_JOBS=2
cd fuzz
cargo +nightly fuzz build --sanitizer none -a     # -a: debug assertions and overflow checks
mkdir -p corpus/game
cargo +nightly fuzz run --sanitizer none -a game corpus/game ../crates/mtg-fuzz/seeds/game -- \
    -jobs=2 -workers=2 -max_total_time=2400 -timeout=30 -rss_limit_mb=3072 -max_len=4096
```

The same for `protocol` (`-timeout=10`) and `oracle` (`-timeout=10 -max_len=4096`).
`--sanitizer none`: the engine is safe Rust, and AddressSanitizer would multiply the
memory of the card database for nothing. One process with the card database loaded peaks
at about 250 MB (game), 150 MB (protocol); the oracle target doesn't load it (35 MB).
Keep to two workers on a 4-core, 15 GB machine, and don't fuzz while building.

A crash leaves `fuzz/artifacts/<target>/crash-<hash>` (or `timeout-`, `oom-`). Then:

```sh
cargo +nightly fuzz tmin --sanitizer none -a game artifacts/game/crash-<hash>   # minimize
cargo run --release -p mtg-fuzz --example replay -- game fuzz/artifacts/game/minimized-from-<hash>
```

fix the cause with a regression test (an engine rules bug: a test in
`crates/mtg-engine/tests/...` citing the rule; a protocol or parser bug: a test in its
crate), and copy the minimized input to `seeds/<target>/crash-<what>`.

Coverage of a corpus: `cargo +nightly fuzz coverage --sanitizer none game corpus/game`
(writes `coverage/game/coverage.profdata`; `llvm-cov report` with the target binary shows it).

## Nightly CI

Build, then a bounded run of each target on the committed seeds plus a corpus cached
between nights; fail the job on a crash and keep `fuzz/artifacts/` as a job artifact.

```sh
cd fuzz
cargo +nightly fuzz build --sanitizer none -a
for t in game protocol oracle; do
  mkdir -p corpus/$t
  cargo +nightly fuzz run --sanitizer none -a $t corpus/$t ../crates/mtg-fuzz/seeds/$t -- \
      -jobs=2 -workers=2 -max_total_time=1200 -timeout=30 -rss_limit_mb=3072 -max_len=4096 \
      || exit 1
done
# Keep the cached corpus small between nights (minimized in place):
for t in game protocol oracle; do
  cargo +nightly fuzz cmin --sanitizer none -a $t corpus/$t -- -rss_limit_mb=3072 -timeout=30
done
```

`cargo test --workspace` (every push) already replays the seeds on stable.

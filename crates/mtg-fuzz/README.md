# mtg-fuzz: coverage-guided fuzzing

Four harnesses (this crate, stable Rust) and a cargo-fuzz project over them (`fuzz/` at
the repository root, nightly + libFuzzer). Each harness takes the fuzzer's bytes and panics
on a failure.

| Target | What the bytes are | What's checked |
|---|---|---|
| `game` (`src/game.rs`) | header (players: 2, or 3 for one header in eight; the property), seed, each deck (colors, 3–7 verified cards × 3, 12 basics), then every decision's answer: the agent of deck `i` reads every `n`th byte; out of bytes, it answers with the engine's defaults | No panic. Malformed answers (out of range, wrong kind, not an option, duplicates, `Answer::Default`) at 5% and illegal priority actions at 5%, which the engine must replace with its defaults. The simulator's rules checks (`mtg_sim::checks`) before every 4th priority decision and at every event. Then the property the header picks (`docs/PROPERTIES.md`): rollback identity (in the same game), or, in a shorter game of the same input, determinism, snapshot equivalence or seat symmetry |
| `game_fast` (`src/game.rs`) | the same as `game` (the corpora are interchangeable) | The checked game of `game` (no panic, malformed answers and illegal actions, the rules checks, and rollback identity when the header picks it), without the shorter games played again for determinism, snapshots or seat symmetry: cheaper per input (follow-up of coverage-fuzz-1, item ci-2) |
| `protocol` (`src/protocol.rs`) | header (seed), two decks, then one answer per line: raw text (a line starting with `{`, or with byte 0) or an answer shaped for the request at hand (well-formed JSON with near-miss values, sometimes several fields or the wrong `id`); a line starting with byte 1 is first offered to the wrong seat | No panic, the session's game thread included (`Session::failure`). Every request serializes to one JSON line and back, options are numbered 0, 1, …, priority offers pass first and conceding last. Every answer `docs/AGENT_PROTOCOL.md` says must be rejected (unparseable, not exactly one answer field, wrong `id`, index out of range) gets the same request again with `error` and `attempt + 1` until the retries run out; a re-ask always has an `error`; a new decision never does. The wrong seat's answer and answers after the game are refused |
| `oracle` (`src/oracle.rs`) | header (layout, whether the name and type line are read or picked from a list), name, type line, mana cost, P/T lines, then the Oracle text (`\n//\n` separates faces) | `CardDef::from_scryfall` (the compiler, as every real card goes through it), each face's characteristics and the round-trip renderer: no panic; the fuzzer's `-timeout` catches a hang. Inputs over 4096 bytes are skipped |

## The game target's second input format

An input whose first byte is `0xF5` (`game::V2`) is of the second format (item
coverage-fuzz-2); every other input, the committed seeds before it among them, reads as
the table above says. Both `game` and `game_fast` read both formats. After the `0xF5`:

| Bytes | What they pick |
|---|---|
| header byte | bits 0–1 the property (determinism, snapshot, seat symmetry, rollback); bits 2–4 where the snapshot is taken (× 8 units of play); bit 5 rare-mechanics decks; bits 6–7 the most permanents of each starting board (0, 3, 6 or 10) |
| variant byte | bits 0–1 the variant: a two-player game, a free-for-all (CR 806), a Commander game (CR 903) or one with the Brawl option (CR 903.12); bits 2–3 the number of players (3 or 4 in a free-for-all, 2 to 4 in Commander); in a game of more than two, bit 4 switches the attack multiple players option from the variant's default (CR 802) and bits 5–6 pick a limited range of influence of 1 or 2 (CR 801) |
| 4 bytes | the seed |
| each deck | a Commander deck: 2 bytes for the commander (any verified card that can be one, CR 903.3, with at least one color), whose color identity is the deck's; otherwise a byte for the colors. Then as in the first format: 3–7 cards × 3 (from the rare-mechanics cards when bit 5 is set), 12 basics, and the commander |
| each starting board | a byte for the number of permanents, then 2 bytes per permanent: a permanent card of the deck's colors (from the rare-mechanics cards when bit 5 is set), put onto the battlefield under its owner's control before the first turn, as `TestGame::battlefield` does (not summoning sick, nothing triggering) |
| the rest | the agents' choices, as in the first format |

*Rare-mechanics cards* (`data/rare-cards.txt`, `decks::rare_pool`): the 1,698 verified
cards (of 22,693) with an ability using an AST node (an effect, cost part, trigger
condition, keyword, filter, duration, ... read from its structural fingerprint,
`mtg_engine::structure`) that at most 5 verified cards use. The structures
`docs/STRUCTURE_COVERAGE.md` lists as unexercised aren't on any verified card (a verified
card has every structure exercised by a test), and structures themselves are no measure of
rarity (13,588 of the 16,741 structures of verified cards are on one card, and more than
half the verified cards have one): rare nodes are what random decks seldom reach. Regenerate
the list after a tier refresh:

```sh
cargo run --release -p mtg-fuzz --example rare_cards -- --write
```

The committed `seeds/game/v2-*` inputs start the fuzzer on each variant.

The game target reuses the property checks' agent (`mtg_engine::properties::PropertyAgent`,
which chooses by seat-independent keys): `GameSetup::choice_bytes` makes its choices come
from the bytes (`properties::choices::ByteChoices`) and `GameSetup::invalid_rate` makes it
give malformed answers (`properties::choices::malformed`).

## Seeds and the regression replay

`seeds/<target>/` holds the committed corpus seeds: a few starting inputs and the
minimized repro of every crash found and fixed (named `crash-<what>`). `cargo test -p
mtg-fuzz` (part of `cargo test --workspace`, stable) replays them all (`tests/corpus.rs`,
a few seconds). `game_fast` has no seeds of its own: it reads `seeds/game` (and is fuzzed
with them), and the replay runs them through it too. An input that fails `game_fast` fails
`game` too (the same checked game comes first), so its repro goes in `seeds/game`.
`known-failures/<target>/` would hold repros of crashes not fixed yet; they aren't
replayed.

The `game` and `protocol` inputs pick their decks by index among the verified cards
(`docs/verified-cards.tsv`), so when the tiers change the same bytes play other cards: a
`crash-*` seed reproduces its crash only with the tiers it was found with (the engine test
named with its fix is what pins the bug), and a seed can start failing on a bug of a newly
verified card, to be fixed like any crash the fuzzer finds.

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
    -fork=2 -ignore_crashes=1 -ignore_timeouts=1 -max_total_time=2400 -timeout=30 \
    -rss_limit_mb=3072 -max_len=4096
```

The same for `protocol` and `oracle`. `-fork=2 -ignore_crashes=1` keeps fuzzing after a
crash (each crash lands in `artifacts/`); `-jobs=2 -workers=2` instead stops a worker at its
first crash. Each fork job is a new process, which loads the card database again (about a
second) and compiles the cards it meets anew: the game target runs at about 2–4 executions
a second with two processes, `game_fast` about 8 (measured in item ci-2, 10 minutes each
from the seeds: `game_fast` 4,573 executions, cov 109,026, ft 378,353; `game` 2,354,
cov 100,121, ft 361,289; no crash), the protocol target about 9, the oracle target about
70 each. Re-running a corpus of a few thousand game inputs takes a quarter of an hour
before new fuzzing starts.
`--sanitizer none`: the engine is safe Rust, and AddressSanitizer would multiply the
memory of the card database for nothing. One process's resident memory, as libFuzzer
reports it (`rss:`), reaches about 350 MB (game), 550 MB (protocol) and 250 MB (oracle,
which doesn't load the card database: its corpus grows to thousands of inputs) in a
40-minute run.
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

The `fuzz` job of `.github/workflows/nightly.yml` (docs/CI.md) builds the targets and runs
each for 20 minutes from the committed seeds (`game_fast` from `seeds/game`) in fork mode
(going on after a crash), failing on any file in `fuzz/artifacts/`, which it uploads. With
a corpus cached between nights (not done yet: the workflows pin each action, and no cache
action is pinned), it would look like this:

```sh
cd fuzz
cargo +nightly fuzz build --sanitizer none -a
failed=0
for t in game game_fast protocol oracle; do
  mkdir -p corpus/$t
  # In fork mode libFuzzer exits with its last job's status: go on to the next target.
  cargo +nightly fuzz run --sanitizer none -a $t corpus/$t ../crates/mtg-fuzz/seeds/${t%_fast} -- \
      -fork=2 -ignore_crashes=1 -ignore_timeouts=1 -max_total_time=1200 -timeout=30 \
      -rss_limit_mb=3072 -max_len=4096 || failed=1
done
if ls artifacts/*/* >/dev/null 2>&1; then failed=1; fi   # a crash, timeout or OOM input
# Keep the cached corpus small between nights (minimized in place):
for t in game game_fast protocol oracle; do
  cargo +nightly fuzz cmin --sanitizer none -a $t corpus/$t -- -rss_limit_mb=3072 -timeout=30
done
exit $failed
```

`cargo test --workspace` (every push) already replays the seeds on stable.

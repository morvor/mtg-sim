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

### Campaigns

Item coverage-fuzz-2 (Dec 11), two processes each (`-fork=2`), with the targets built from the
second input format. cov/ft are libFuzzer's edge and feature counts at the end, corpus the inputs
it kept (`fuzz/corpus/<target>`, not committed):

| Target | Time | Execs | cov | ft | Corpus | Crashes |
|---|---|---|---|---|---|---|
| `game_fast`, first input format only (before) | 15 min, from the seeds | 8,032 | 110,460 | 379,161 | 2,023 | 0 |
| `game_fast`, both formats (after) | 15 min, from the seeds | 5,185 | 125,961 | 482,708 | 1,752 | 1: rollback identity (a harness bug, `seeds/game/crash-rollback-malformed-action-answer`) |
| `game_fast`, run 1 | 60 min, from the 15-minute corpus | 16,875 | 152,697 | 612,783 | 5,000 | 0 |
| `game_fast`, run 2 | 60 min, from run 1's corpus | 11,510 | 158,088 | 635,910 | 5,623 | 0 |
| `game` | 60 min, from the seeds | 17,517 | 154,581 | 639,447 | 5,138 | 0 |
| `protocol` | 30 min, from the seeds | 18,500 | 132,980 | 444,141 | 3,685 | 0 |
| `oracle` | 30 min, from the seeds | 143,170 | 46,237 | 193,775 | 5,735 | 1: a quote before a group subject's verb (`seeds/oracle/crash-group-subject-quote-before-the-verb`) |
| `oracle`, after the fix | 20 min, from the 30-minute corpus | 76,140 | 47,381 | 206,823 | 5,617 | 0 |

The second format reaches more on the same budget (+14% cov, +27% ft) with fewer executions:
its games have more players, starting boards and rarer cards. The engine bugs it found are in
item coverage-fuzz-2's file (docs/agents/items/). A few inputs run for over 10 seconds
(libFuzzer's `slow-unit-` reports, not failures): one 9-second two-player game with
rare-mechanics starting boards spends its time recomputing layers (`static_affected`,
`depends_on`), a cost of many continuous effects, not a hang.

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
each from the committed seeds (`game_fast` from `seeds/game`) and the corpus it had at the
end of the last night, in fork mode (going on after a crash): `oracle` 15 minutes,
`protocol` 20, `game` 25 and `game_fast` 40 (it reaches the most coverage a minute, see the
campaigns above). It fails on any `crash-`, `timeout-` or `oom-` file in `fuzz/artifacts/`,
which it uploads; libFuzzer's `slow-unit-` reports (inputs over 10 seconds) don't fail it.
The corpus is cached between nights (item harness-robustness-1): `actions/cache/restore`
restores each target's newest `fuzz/corpus/<target>` before the fuzzing and
`actions/cache/save` saves it after (a failing night included). libFuzzer replays the whole
corpus first, within the target's minutes, so each corpus is cut to its newest inputs
before fuzzing (at most `oracle` 10,000, `protocol` 2,000, `game` 2,500, `game_fast`
8,000: about a third of each target's minutes of replay, from the rates above). The step,
locally:

```sh
cd fuzz || exit 1
cargo +nightly fuzz build --sanitizer none -a
failed=0
for t in oracle:900:10000 protocol:1200:2000 game:1500:2500 game_fast:2400:8000; do
  keep=${t##*:}; t=${t%:*}; secs=${t#*:}; t=${t%:*}
  mkdir -p "corpus/$t"
  # Keep the newest $keep inputs of a corpus kept from earlier runs.
  find "corpus/$t" -type f -printf '%T@ %p\0' | sort -z -rn | tail -z -n +"$((keep + 1))" \
    | cut -z -d' ' -f2- | xargs -0 -r rm -f
  # In fork mode libFuzzer exits with its last job's status: go on to the next target.
  cargo +nightly fuzz run --sanitizer none -a "$t" "corpus/$t" "../crates/mtg-fuzz/seeds/${t%_fast}" -- \
      -fork=2 -ignore_crashes=1 -ignore_timeouts=1 -max_total_time="$secs" -timeout=30 \
      -rss_limit_mb=3072 -max_len=4096 || failed=1
done
# A crash, timeout or OOM input (not a slow-unit report):
if find artifacts -type f \( -name 'crash-*' -o -name 'timeout-*' -o -name 'oom-*' \) | grep -q .; then failed=1; fi
exit $failed
```

A minimized corpus (`cargo +nightly fuzz cmin --sanitizer none -a <target> corpus/<target> --
-rss_limit_mb=3072 -timeout=30`) would keep more coverage in fewer inputs, but costs a
replay of its own each night; it's not in the job.

`cargo test --workspace` (every push) already replays the seeds on stable.

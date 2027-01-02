# Continuous integration

Four GitHub Actions workflows, in `.github/workflows/`:

| Workflow | When | Jobs | Runner minutes per run | Per month |
|---|---|---|---:|---:|
| `ci.yml` (CI) | every landing on the development branch (through its pull request), every pull request, every push to `main`, by hand | `fmt`, `test` | ~16 | ~4,000 at ~250 runs |
| `nightly.yml` (Nightly) | every night 03:17 UTC, by hand; the scheduled runs test `main` (below) | `properties`, `random-decks`, `layers-diff`, `combat-diff`, `settle-diff`, `costs-diff`, `stack-diff`, `fuzz` | ~229 | ~6,900 |
| `every-card.yml` (Every-card sweep) | Sundays 04:23 UTC, by hand; the scheduled runs test `main` | `sweep` ×4, `structlog`, `tiers` | ~230 | ~1,000 |
| `weekly.yml` (Weekly comparisons) | Saturdays 05:41 UTC, by hand; the scheduled runs test `main` | `references` | ~60 | ~260 |

About **12,200 runner minutes a month** in all. The repository is
public, and GitHub-hosted runners are free for public repositories, so this costs
nothing. (A private repository on the Free plan has 2,000 minutes a month: CI alone would
use them up. It would then need `ci.yml` limited to pull requests that are ready for
review, the nightly runs weekly, and the sweep monthly.)

## Where the workflows run: the default branch

The repository's default branch is `main`; all work lands on the development branch
`claude/mtg-rules-engine-lkr27h`, which the user merges into `main` through pull requests:
#1 (December 22, 23:46 UTC, which brought the four workflow files to `main`), #3 (December
23, 00:48 UTC), and #4 (open on December 23). GitHub's rules for that layout:

* **`ci.yml` runs on every landing.** A push to the development branch updates its open
  pull request, and the `pull_request` event runs the workflow file of the pull request's
  branch. This holds while a pull request from the development branch is open and can be
  merged (GitHub doesn't run `pull_request` workflows for a pull request with merge
  conflicts). When it is merged or closed, landings stop being tested until the next one is
  open, or until `push.branches` in `ci.yml` lists the development branch.
* **`nightly.yml`, `every-card.yml` and `weekly.yml` run from `main`, as of its last
  merge.** GitHub runs scheduled workflows from the default branch only: its version of the
  workflow file, on its last commit. So a job added on the development branch (`stack-diff`,
  ci-6), or an engine fix, reaches the scheduled runs only when the user merges the open
  pull request, and until then a night's failure can be one the development branch has
  already fixed. By hand (the "Run workflow" button, `gh workflow run`, the
  `workflow_dispatch` API), a run can pick any branch, with that branch's workflow file.

**Scheduled runs so far: one** (checked December 23, 12:55 UTC, with
`gh api 'repos/morvor/mtg-sim/actions/runs?event=schedule'`). The first due, the nightly of
December 23, 03:17 UTC, three and a half hours after the files reached `main`, started seven
hours late, at 10:20 UTC, on `main`'s commit `ef9788b`, and took 1 h 53 m (the `fuzz` job).
Five of its jobs passed and two failed: `costs-diff` on the two disagreements known from that
seed (engine bugs fixed by diff-triage-1, below), `layers-diff` on 55 states because the
reference's lists of subtypes were older than the CR in `data/` (diff-triage-2). GitHub's
documentation says scheduled runs can be delayed when Actions is busy and that some are
dropped then (read through a web search: the documentation site can't be reached from the
build machine). The weekly comparisons are first due on Saturday, December 26, and the
every-card sweep on Sunday, December 27.

What the scheduled runs on `main` will show until the open pull request is merged: no
`stack-diff`; `layers-diff` failing if one of its games turns on a creature type the CR of
2026-11-06 added, and `costs-diff` if one reaches a bug diff-triage-1 fixed (the seeds are new
every night); and the weekly job failing on one settle loop the harness now recognizes (its
fifth run, below), or on Rest in Peace and a copy of a spell, which is neither "a card
or token" (the run of January 2, 2027: a false alarm of `mtg-replace-compare`, mended on
the development branch since December 30 and checked there on the same game).

`scripts/land.sh` exits 5 ("push refused") with the server's message when a push is
refused for a reason retrying can't fix, such as a workflow file without the `workflow`
scope.

The `.github/workflows/*.yml` files are canonical. This document carries a verbatim copy
of each (below), because a token without the `workflow` scope can't push files under
`.github/workflows/`: if a push is refused, the files can be added by hand from here.
`crates/mtg-data/tests/ci_workflows.rs` fails when a workflow file and its copy here
differ.

## Assumptions behind the estimates

Measured on this project's build machine (a 4-core cloud VM, Intel Xeon @ 2.10 GHz,
15 GB, `CARGO_BUILD_JOBS=2`), at commit `9c57242` (the every-card rows at `6ed3cce`):

| Step | Measured |
|---|---:|
| `cargo build --workspace --all-targets`, from scratch (dev profile) | 413 s |
| the same after a change to `mtg-data` (every crate above it rebuilt) | 232 s |
| `cargo test --workspace` (34,799 tests), already built | 394 s |
| `mtg-tools manual-check` / `interpretations --check` / `rulings-coverage --check` (debug build) | 0.4 s / 0.3 s / 2.0 s |
| `cargo build --release -p mtg-sim -p mtg-tools` (dependencies built) | 436 s |
| `mtg-sim --properties --games 10 --jobs 3` (five properties) | 37 s wall, 100 s of property time |
| `mtg-sim --random-decks --games 100` (one thread) | 44 s |
| `mtg-sim --every-card --threads 4 --from 12000 --count 80` | 57 s compiling the pool, then 15 s for the cards (0.75 thread-s a card); peak memory 657 MB |
| `mtg-sim --every-card --threads 4 --from 25500 --count 40` | 58 s compiling the pool, then 9.3 s (0.93 thread-s a card) |
| the whole every-card sweep (CLAUDE.md: ~2.5 hours on 3 threads for 32,672 cards) | 0.83 thread-s a card |
| `MTG_STRUCTURE_LOG=… cargo test --workspace`, already built | 405 s |
| `mtg-tools verified --fuzz-from …` (compile and round-trip every card), release | 43 s |
| `mtg-tools card-coverage --write …`, release | 51 s |

The rows of `combat-diff` and `weekly.yml`, at commit `c13d39a` (same machine, from an
empty `target/`):

| Step | Measured |
|---|---:|
| `cargo build --release -p mtg-replace-compare -p mtg-sim -p mtg-tools`, from scratch | 666 s |
| `mtg-tools combat-diff --scenarios --games 1000 --seed 1000000 --jobs 2 --quiet` (the first night's seed) | 91 s: 136 scenario records and 15,574 game records, all agreeing (77 skipped) |
| `cargo test --workspace --no-run`, from scratch (incremental on: `target/debug` 12 GB, of which 5.4 GB incremental, which CI turns off) | 577 s |
| `MTG_REPLACE_LOG=… MTG_COMBAT_SNAPSHOT=… cargo test --workspace --no-fail-fast`, built | 553 s; replacement log 1.6 GB, combat snapshots 41 MB |
| `REPLACE_COMPARE_TESTS_LOG=… scripts/replace_compare.sh 300` (scenarios, the tests' log, 300 random-deck and 300 corpus-deck games with their logs) | 404 s; game logs 0.7 + 1.3 GB |
| `mtg-tools combat-diff --snapshots … --quiet` | 17 s: 22,624 records, all agreeing (411 skipped) |

The rows of `settle-diff` and of `weekly.yml` with all four recorders, at commit `05bfe35`
(same machine, `CARGO_BUILD_JOBS=2`, from an empty `target/`):

| Step | Measured |
|---|---:|
| `cargo build --release -p mtg-replace-compare -p mtg-sim -p mtg-tools`, from scratch | 507 s; `target/` 1.3 GB |
| `mtg-tools settle-diff --stress --games 300 --seed 1000000 --jobs 2 --quiet --dump target/settle-diff` (the first night's seed) | 162 s (about 2 minutes of it building the settle-heavy card pool): 37 stress-board loops and 2,263 game loops, all agreeing (12 at a named harness limit) |
| `cargo test --workspace --no-run`, from scratch | 375 s; `target/debug` 6.8 GB; memory in use on the machine at most 7.3 GB (while linking; 10 s samples) |
| `MTG_REPLACE_LOG=… MTG_COMBAT_SNAPSHOT=… MTG_SETTLE_SNAPSHOT=… MTG_LAYERS_SNAPSHOT=… cargo test --workspace --no-fail-fast`, built | 488 s, 35,736 tests passing; replacement log 1.6 GB, combat 41 MB, settle 484 MB (16 files), layers 105 MB (11 files); `target/` peak 10.4 GB; memory in use on the machine at most 2.1 GB (10 s samples), though one record is large (below) |
| `REPLACE_COMPARE_TESTS_LOG=… scripts/replace_compare.sh 300` | 309 s, exit 1: the same 8 corpus-deck disagreements as the first run (below) |
| `mtg-tools combat-diff --snapshots … --quiet` | 13 s: 22,733 records, all agreeing (411 skipped) |
| `mtg-tools settle-diff --snapshots … --quiet` | 10 s: 46,878 settle loops (266,428 steps, 44,656 whole loops), all agreeing (133 loops at registered readings or named harness limits; 591 steps skipped, 2,222 whole loops not compared); peak memory 0.9 GB (it reads each file whole, the largest 319 MB) |
| `mtg-tools layers-diff --snapshots … --quiet` | 5 s: 18,546 boards, all agreeing (264 skipped) |

The same steps again after nversion-replacement-3 landed (its third game source, the
corpus-biased random decks, and its fixes), at commit `1ec6e0b` (builds incremental, so
their times above stand):

| Step | Measured |
|---|---:|
| the suite with the four variables, built | 546 s, 35,748 tests passing; replacement log 1.7 GB, combat 41 MB, settle 484 MB, layers 105 MB; `target/` 10.7 GB at its end (the release build 1.6 GB here, the test build 6.8 GB) |
| `REPLACE_COMPARE_TESTS_LOG=… scripts/replace_compare.sh 300` | 587 s, exit 0: scenarios 82 compared, the tests' log 7,192, random-deck games 21, corpus-biased games 3,299, corpus-deck games 7,075, every disagreement at a registered reading (0 to triage); `target/replace-compare` at most 1.3 GB (the script deletes each game source's log once compared) |
| `combat-diff --snapshots` / `settle-diff --snapshots` / `layers-diff --snapshots` | 12 / 11 / 4 s: 22,736 records, 46,879 settle loops, 18,546 boards, all agreeing |

The rows of ci-5 (the nightly `costs-diff` and combat configurations, the weekly job with
the five recorders), at commit `a9a725cdc` (same machine, `CARGO_BUILD_JOBS=2`,
`CARGO_INCREMENTAL=0`; the weekly builds from an empty `target/`, the rest of the job resumed
after a machine restart with the builds kept):

| Step | Measured |
|---|---:|
| `mtg-tools costs-diff --games 1000 --seed 1000000 --jobs 2 --game-timeout 300 --quiet --dump target/costs-diff` (the first night's seed) | 88–108 s over five runs (the same 88–98 s without the guard, before ci-5: the same report): 17,751 records, 99,208 checks, slowest game 1.0 s; exit 1 on 2 disagreements (game 1,000,674), fixed since (diff-triage-1, below) |
| the six `combat-diff` configurations, 200 games each, seed 1,000,000 | 368 s: 31,390 records, all agreeing, slowest game 5.7 s (above) |
| `cargo build --release -p mtg-replace-compare -p mtg-sim -p mtg-tools`, from scratch | 607 s |
| `cargo test --workspace --no-run`, from scratch | 448 s |
| the suite with the five variables, built | 656 s, 36,077 tests passing; replacement log 1.7 GB, combat 43 MB, settle 486 MB, layers 106 MB, costs 134 MB (16 files); `target/` peak 11.0 GB (the test build 7.4 GB); memory in use on the machine at most 1.5 GB (5 s samples) |
| `REPLACE_COMPARE_TESTS_LOG=… scripts/replace_compare.sh 300` | 484 s, exit 0, every disagreement at a registered reading (0 to triage); memory in use at most 7.5 GB, in this step |
| `combat-diff --snapshots` / `settle-diff --snapshots` / `layers-diff --snapshots` | 16 / 10 / 4 s: 23,602 records, 47,079 settle loops, 18,714 boards, all agreeing |
| `costs-diff --snapshots … --quiet` | 529 s: 49,548 records (284,649 checks), all agreeing (2 at registered readings); memory at most 0.8 GB |

The rows of ci-6 (the nightly `stack-diff`, the weekly job with the six recorders), at
commit `9a168b2` (same machine, `CARGO_BUILD_JOBS=2`, `CARGO_INCREMENTAL=0`, from an empty
`target/`; the release build made first, as the job did until then):

| Step | Measured |
|---|---:|
| `cargo build --release -p mtg-replace-compare -p mtg-sim -p mtg-tools`, from scratch | 628 s |
| `mtg-tools stack-diff --scenarios --games 1000 --seed 1000000 --jobs 2 --game-timeout 300 --quiet --dump target/stack-diff` (the first night's seed) | 78 s: 228 scenario records and 12,718 game records (34,653 checks), all agreeing (1 and 1,436 skipped), slowest game 0.3 s; memory in use on the machine at most 1.0 GB |
| `cargo test --workspace --no-run`, from scratch | 460 s; memory in use at most 7.3 GB |
| the suite with the six variables, built | 784 s, 36,404 tests passing; replacement log 1.8 GB, combat 43 MB, settle 513 MB, layers 106 MB, costs 134 MB, stack 422 MB (16 files); `target/` 12.2 GB at its end (the test build 7.7 GB, the release build 1.5 GB); memory in use at most 3.8 GB (5 s samples) |
| `combat-diff --snapshots` / `layers-diff --snapshots` | 19 / 5 s: 23,602 records, 18,769 boards, all agreeing |
| `settle-diff --snapshots` | 17 s: 46,077 settle loops, 1 disagreeing (a harness limit, below) |
| `costs-diff --snapshots` | 714 s: 49,750 records (285,852 checks), all agreeing (2 at registered readings); memory at most 0.9 GB |
| `stack-diff --snapshots` | 9 s: 76,701 records, 74,113 compared (191,514 checks), all agreeing (2 at a registered reading) |
| `REPLACE_COMPARE_TESTS_LOG=… scripts/replace_compare.sh 300` | 673 s, exit 0: every disagreement at a registered reading (0 to triage); memory in use at most 7.8 GB, in this step |

GitHub's `ubuntu-latest` runner for a public repository has 4 vCPUs and 16 GB; its cores
are assumed as fast as this machine's, give or take 30%. `Swatinem/rust-cache` restores
the dependencies' build (keyed by `Cargo.lock`, the toolchain and the `CARGO_*` and
`RUST*` environment variables, which is why every workflow sets the same ones); the
workspace's own crates, most of the build, are rebuilt on every run. Peak memory while
building and testing with 2 jobs here was 7.3 GB, so the workflows use
`CARGO_BUILD_JOBS=3` on the 16 GB runner (the engine crate compiles as one unit, so more
jobs mostly help the test binaries; 4 jobs would risk running out of memory while linking
them). Each job also spends about a minute on checkout (the data files, 36 MB, are in
git: no LFS), the toolchain and the cache.

## `ci.yml`: build and test

Runs on each landing (through the development branch's pull request, see above), on
every other pull request, on pushes to `main`, and by hand. A
newer run for the same pull request or branch cancels the one it supersedes
(`concurrency`).

| Job | Runs | Timeout | Estimate |
|---|---|---:|---:|
| `fmt` | `scripts/fmt.sh --check`: `rustfmt --check --edition 2021` on every Rust file git knows of (below) | 10 min | ~1 min (the check itself 25 s here) |
| `test` | `cargo build --workspace --all-targets` (benchmarks included: compiled, not run, see docs/BENCHMARKS.md); `cargo test --workspace` (which includes the interpretation-register check `cargo test -p mtg-data`, `manual-check` through its engine test, the protocol v1 corpus, and the check that this document has the workflow files verbatim); `mtg-tools manual-check`, `interpretations --check` (docs/INTERPRETATIONS.md and docs/DECISIONS.md up to date), `rulings-coverage --check` (citations and exemptions consistent) | 120 min | ~15 min: build ~4–6, tests ~6–10, checks ~1–2, setup under 1 (the 17 successful runs on GitHub from December 12 to 23 took 10 to 17 min) |

`cargo fmt --all --check` alone doesn't see every file (verified-gap-2):
`crates/mtg-engine/build.rs` declares the modules of the directories agents add files to
(`src/kw`, `src/kwa`, `src/cards`, `src/oracle/patterns`, `tests/{cr,keywords,rulings,cards,actions,properties}`)
in generated files that are `include!`d, and rustfmt follows `mod` declarations, not
`include!`. `scripts/fmt.sh` (ci-5) hands rustfmt every `*.rs` file git knows of (tracked,
or new and not ignored), whichever module tree it is in, the fuzz workspace's included; with
`--check` it exits 1 with the diffs. When it was added, 2,185 files in those directories
weren't formatted: they were formatted in a commit of their own (formatting only; the
coverage tools' outputs unchanged). `scripts/land.sh` runs the same check before building,
so a landing doesn't turn this job red; locally, `scripts/fmt.sh` formats everything.

Per month: the development branch landed 61 times in the week to December 11
(first-parent commits of `claude/mtg-rules-engine-lkr27h`), so ~250 runs a month, ~4,000
minutes (fewer when superseded runs are cancelled).

## `nightly.yml`: randomized runs

Every night at 03:17 UTC on `main` (see above), and by hand on any branch (with the number
of games as inputs). Each job uses a different seed every night (`github.run_number`; the
five comparisons with a reference, `layers-diff`, `combat-diff`, `settle-diff`, `costs-diff`
and `stack-diff`, play the games of the seeds S, S + 1, ..., so their S is a million times
the run number), so the nights cover new games; a failure prints the command that reproduces
it (the five comparisons name each disagreeing state's or record's game seed and upload
them, each replayed with `mtg-tools layers-diff --state FILE`, `combat-diff --state FILE`,
`settle-diff --record FILE`, `costs-diff --state FILE` or `stack-diff --record FILE`). The
jobs run in parallel: `properties` and `random-decks` each build `mtg-sim` in release (~8
min), the five comparisons build `mtg-tools` in release; `fuzz` builds the fuzz targets with
nightly Rust (~12 min) and uses libFuzzer's own random seed. The five comparisons play each
game on a thread of its own with a wall-clock guard, `--game-timeout 300` (seconds; the
default, given explicitly; item harness-robustness-1, and ci-5 for `costs-diff`): a game still running then is reported on a
`HANG: game N ...` line with its seed, where its last decision was and the command that
replays it (with the options that shaped the game, e.g. `--turns 12`), dumped as
`hang_seed_N.json` with the disagreements, and counted as an error (the summary's
`errors:` count of `HANG` lines, exit 1), while the run goes on with the other games. A
hung game's thread can't be killed: it is left behind, stopped at its next decision if it
makes one (none of it is counted), and ends with the process. Since a game
stuck inside one engine call keeps a core busy, a run starts no more games after 3 HANGs
(a `STOPPED:` line, and the games left are an error, "games not played"), so a bug that
hangs many games still ends the run with its summary, at most about a quarter of an hour
later. A game that panics outside the harness's own checks is an error too (a `PANIC:`
line with its message and the command that replays it), and the run goes on. With the
first night's seed at the nightly sizes the slowest game took 8.3 s (`layers-diff`, 1,000
games in 271 s, 193,683 states agreeing), 2.2 s (`settle-diff`, 300 games and the stress
boards in 139 s, 2,257 loops agreeing) and 0.4 s (`combat-diff`, 1,000 games and the
scenarios in 60 s, 15,574 records agreeing; 15,651 game records in 58 s in the review's
run, after nversion-combat-3's export), far under the guard; a hang now costs the
job 5 minutes, with the summary and the artifacts kept, instead of the job's 60-minute
timeout with neither.

| Job | Runs | Timeout | Estimate |
|---|---|---:|---:|
| `properties` | `mtg-sim --properties --games 200 --jobs 4` (seat symmetry, snapshots, rollback, determinism, replay: docs/PROPERTIES.md) | 180 min | ~20 min: build ~8, run ~10 s of property time a game × 200 / 4 jobs ≈ 8–11 |
| `random-decks` | `mtg-sim --random-decks --games 2000` | 180 min | ~25–30 min: build ~8, run 0.44 s a game × 2000 ≈ 15–19 |
| `layers-diff` | `mtg-tools layers-diff --stress --games 1000 --seed <run number × 1,000,000> --jobs 2 --game-timeout 300 --quiet --dump target/layers-diff`: the engine's layer system against the clean-room reference `crates/mtg-layers-ref` on 52 stress boards and every priority pass of 1,000 random layer-heavy games (docs/agents/reports/nversion-layers-2.md); fails on a disagreement no registered reading or named harness limit explains, a reference error, a panic or a HANG (a game past `--game-timeout`), and prints how to reproduce it; the disagreeing states (and `hang_seed_N.json` files) are uploaded as `layers-diff` | 60 min | ~12 min: build ~8, run 3 (measured here: 2 m 59 s with seed 11, 111,425 game states and the 45 boards, all agreeing; 2 m 52 s with the first night's seed, 1,000,000, 111,767 states, all agreeing; the first night itself, with the CR of 2026-11-06, disagreed on 55 of 193,853 states because the reference's subtype lists were older (diff-triage-2), and with those updated the seeds 1,000,000 and 2,000,000 agree on all 193,800 and 191,647 states and the 52 boards) |
| `combat-diff` | `mtg-tools combat-diff --scenarios --games 1000 --seed <run number × 1,000,000> --jobs 2 --game-timeout 300 --quiet --dump target/combat-diff`: the engine's combat (CR 506–511) against the clean-room reference `crates/mtg-combat-ref` on the reference's own scenarios built with real cards, and at every declaration of attackers and blockers and every combat damage step of 1,000 random combat-heavy games (docs/agents/reports/nversion-combat-2.md); fails on a disagreement no registered reading or named harness limit explains, or an error (a panic of the engine, the export or the reference, or a HANG), and prints how to reproduce it (`combat-diff --games 1 --seed N` for a game the summary or a HANG line names, `--state FILE` for a record of the artifact); the disagreeing records are uploaded as `combat-diff`. Then (ci-5; docs/agents/reports/nversion-combat-3.md) the multiplayer and requirement configurations, 200 games of each (the `combat_variant_games` input), the same seeds: `--players 3`, `--players 4` (free-for-all, attack multiple players, CR 806.2b), `--2hg` (Two-Headed Giant), and requirement-mix decks with brawling agents (`--mix requirements --brawl`) in two-player, `--players 4` and `--2hg` games; each with `--jobs 2 --game-timeout 300 --quiet --dump target/combat-diff-configs/<name>`, every configuration run, the step failing if one did (after a failed default run too), the reproduce command (with the configuration's options) in its error line and the dumps in the same `combat-diff` artifact | 150 min (seven runs, each of which HANGs can lengthen by up to ~15 min, 3 of 300 s: room for all of them to end with their summaries and artifacts if a bug hangs games in every one) | ~18 min: build ~8, the default run 1.5, the configurations 6 (measured here: 91 s with the first night's seed, 1,000,000: 136 scenario records and 15,574 game records, all agreeing; the six configurations 368 s with that seed at 200 games each: 3 players 49 s, 4 players 78 s, Two-Headed Giant 61 s, requirement mix 37 s, 4 players with the requirement mix 76 s, Two-Headed Giant with it 67 s; 31,390 records, all agreeing; slowest game 5.7 s) |
| `costs-diff` | `mtg-tools costs-diff --games 1000 --seed <run number × 1,000,000> --jobs 2 --game-timeout 300 --quiet --dump target/costs-diff` (ci-5): the engine's costs (CR 601.2b–h, 602.2b, 118, 107.3, 202.3) against the clean-room reference `crates/mtg-costs-ref` at every spell cast and ability activated in 1,000 random games of cost-heavy decks: the total cost, the order of reductions, the mana value, the greatest X offered, payability, and the engine's payment replayed through the reference (docs/agents/reports/nversion-costs-2.md, "Nightly CI recommendation"; the reference's own scenarios, its run (b), are in `cargo test`); fails on a disagreement no registered reading or named harness limit explains, or an error (a panic of the engine, the export or the reference, or a HANG), and prints how to reproduce it (`costs-diff --games 1 --seed N` for a game the summary or a HANG line names, `--state FILE` for a record of the artifact); the disagreeing records are uploaded as `costs-diff` | 60 min | ~11 min: build ~8, run 1.5 (measured here: 88–108 s with the first night's seed, 1,000,000: 17,751 records, 99,208 checks, slowest game 1.0 s; 2 disagreements then, none since diff-triage-1, below) |
| `settle-diff` | `mtg-tools settle-diff --stress --games 300 --seed <run number × 1,000,000> --jobs 2 --game-timeout 300 --quiet --dump target/settle-diff`: the engine's settle loop (state-based actions, CR 704, and putting triggered abilities on the stack, 603.3b, 117.5) against the clean-room reference `crates/mtg-settle-ref` on its 37 stress boards built with real cards and at every settle loop that did something in 300 random games, the variant rotating with the seed (two-player, Free-for-All, Two-Headed Giant, Commander, Archenemy, Planechase; docs/agents/reports/nversion-settle-2.md, "Nightly recommendation"); fails on a disagreement no registered reading or named harness limit explains, or an error (a reference error, a panic of the engine or the comparison, or a HANG), and prints how to reproduce it (`settle-diff --games 1 --seed N` for a game the summary or a HANG line names, `--record FILE` for a record of the artifact); the disagreeing records are uploaded as `settle-diff` | 60 min | ~12 min: build ~8, run 3 (measured here: 162 s with the first night's seed, 1,000,000: 37 stress-board loops and 2,263 game loops, all agreeing) |
| `stack-diff` | `mtg-tools stack-diff --scenarios --games 1000 --seed <run number × 1,000,000> --jobs 2 --game-timeout 300 --quiet --dump target/stack-diff` (ci-6): the engine's targets and resolution (CR 115, 601.2c–d, 603.3d, 608.2b, 700.2, 707.10c, 707.10e) against the clean-room reference `crates/mtg-stack-ref` on 77 scenario boards built with real cards, and at every announcement, resolution with targets, change of targets and copy with a target in 1,000 random two-player games of target-heavy decks (docs/agents/reports/nversion-stack-2.md, "CI recommendation"); fails on a disagreement no registered reading or named harness limit explains, or an error (a panic of the engine, the export or the reference, or a HANG), and prints how to reproduce it (`stack-diff --games 1 --seed N` for a game the summary or a HANG line names, `--record FILE` for a record of the artifact); the disagreeing records are uploaded as `stack-diff` | 60 min | ~10 min: build ~8, run 1 (measured here: 78 s with the first night's seed, 1,000,000: 228 scenario records and 12,718 game records, all agreeing (1 and 1,436 skipped); slowest game 0.3 s) |
| `fuzz` | `cargo +nightly fuzz run` of `oracle`, `protocol`, `game` and `game_fast` (the game target without its property games, about twice the executions a second) for 15, 20, 25 and 40 minutes (game_fast reaches the most coverage a minute, item coverage-fuzz-2), two processes, from the committed seeds and the corpus each target had at the end of the last night (below; `crates/mtg-fuzz/README.md`); fails on any crash, timeout or out-of-memory input (not on slow-unit reports), uploaded as `fuzz-artifacts` | 180 min | ~112 min: build ~12, run 100, cache a few seconds |

Per month: ~229 minutes a night (the fuzz job ~112 of them), ~6,900.

**The first eight nights' seeds pass `costs-diff`, and the first three `combat-diff` with its
six configurations (measured here, diff-triage-1, Dec 23).** ci-5 had found two disagreements
at the first night's seed; both were engine bugs, and running more seeds found two more engine
bugs and gaps in the costs export, all fixed with tests:

- Sarevok's Tome (`costs-diff` game 1,000,674): the automatic payment planned Victory Chimes'
  mana ("A player of your choice adds {C}") for itself, then asked who gets it, and the random
  agent gave it away (`planned-mana-goes-to-the-player-paying`);
- Funnel-Web Recluse and Phyrexian Marauder under Magnetic Web (`combat-diff --2hg --mix
  requirements --brawl`, game 1,000,235): a creature that could attack only for a cost kept the
  others from attacking without it (CR 508.1d, `conditional-attack-requirements-in-force`);
- Empty the Pits with Blood Vassal (`costs-diff` game 2,000,860): a permanent sacrificed for
  mana can then be exiled for delve (CR 601.2g-h, 702.66a);
- Oakhame Ranger and Bring Back with Fallaji Wayfarer (game 8,000,738): a creature convoking
  paid the first symbol it could, though the lands couldn't then pay the rest (CR 702.51a);
- the export didn't say that a card the payment itself put into the graveyard was then exiled
  from it (game 6,000,163).

`costs-diff --games 1000` at seeds 1,000,000 to 8,000,000: 139,884 records, 783,261 checks,
67-90 s each, exit 0. `combat-diff --scenarios
--games 1000` at seeds 1,000,000 to 3,000,000: 146 scenario records and 47,094 game records in
55-63 s each, exit 0; the six configurations at those seeds (300 games each at the first, 200 at
the others): 109,641 records, exit 0. The review fixed ten
more engine bugs in the same code (docs/agents/yield.tsv). A later night can still find a new disagreement: each seed
plays new games.

The fuzz corpus is cached between nights (item harness-robustness-1), so the campaigns go
on where the last night stopped: `actions/cache/restore` before the fuzzing and
`actions/cache/save` after it, one cache entry per target and night
(`fuzz-corpus-<target>-<run id>-<attempt>`; the restore key never matches, and the prefix
`fuzz-corpus-<target>-` restores that target's newest entry). The save runs after a failing
night too (a crash's input is in `fuzz/artifacts/`, not the corpus), not when the fuzzing
didn't run. libFuzzer replays the whole corpus before fuzzing, within the target's
minutes (`-max_total_time` counts from the start; the README measured a quarter of an hour
for a few thousand game inputs), so a growing corpus would leave less time for new inputs
each night: before fuzzing, each target's corpus is cut to its newest inputs (by file time,
which the cache keeps), at most `oracle` 10,000, `protocol` 2,000, `game` 2,500 and
`game_fast` 8,000, chosen so the replay takes about a third of the target's minutes at
most (estimates from the README's rates; the step prints each corpus's size before and its
disk use after, so the first nights' logs can check them). The committed seeds are always
read too. Caches count against the repository's 10 GB (least recently used evicted); a
corpus is tens of MB. The first scheduled night (December 23) found no corpus to restore and
saved one for each target (9 to 16 MB); restoring and cutting one hasn't run on GitHub yet.
The step was stub-tested locally (pruning 3,000 inputs to 2,500, every
target run after a failing one, the failure kept; the pruning is NUL-delimited, checked with
names holding spaces, quotes and newlines).

## `every-card.yml`: the every-card sweep and card tiers

Sundays at 04:23 UTC on `main` (see above), and by hand on any branch. The regeneration recipe of
CLAUDE.md ("Commands") as jobs; it pushes nothing: the regenerated
`docs/verified-cards.tsv` and `docs/CARD_COVERAGE.md` (and the full sweep report) are the
`card-tiers` artifact, kept 30 days, and the job summary shows the tier counts and the
diff stat. To adopt them, download the artifact and commit the two files.

| Job | Runs | Timeout | Estimate |
|---|---|---:|---:|
| `sweep` (matrix of 4) | `mtg-sim --every-card --threads 4 --from 0/8500/17000/25500 --count 8500 --report …`, uploaded as the artifact `every-card-<from>` | 240 min | ~50 min each: build ~8; the pool ~1; 8,500 cards × 0.83 thread-s / 4 threads ≈ 29 min, ×1.3 for a slower runner ≈ 39 (the last chunk has ~7,200 cards) |
| `structlog` | `MTG_STRUCTURE_LOG=$PWD/target/structlog cargo test --workspace`, uploaded as the artifact `structlog` | 120 min | ~15 min: build ~6–7, tests with the log ~7, setup and upload ~1 |
| `tiers` (after both) | downloads the chunks and the structure log; `mtg-tools verified --logs target/structlog --report target/every-card.tsv --write`; `mtg-tools card-coverage --write docs/CARD_COVERAGE.md`; uploads `card-tiers` | 90 min | ~11 min: release build of `mtg-tools` ~7–8, `verified` ~1, `card-coverage` ~1, setup ~1 |

A sweep's exit code decides its job: 0 (every game went well) and 1 (some cards' games
failed, which the report records: that's what the sweep is for) pass; 2 (the sweep
stopped early because too many games hung, so its report misses cards) or a crash fails
the job, and then `tiers` doesn't run, since tiers computed from a partial sweep would
demote every card it missed. A failed chunk's partial report is still uploaded.

The chunks run in parallel (a free account runs up to 20 jobs at once), so a sweep takes
about an hour of wall time (the chunks, then `tiers`); in one job it would take about
2.5 hours, also within the 6-hour limit of a GitHub-hosted job, but the chunks finish
sooner and leave room for a slower runner. Per month: ~230 minutes a week, ~1,000.

## `weekly.yml`: the replacement, combat, settle, layers, costs and stack references against the test suite

Saturdays at 05:41 UTC on `main` (see above), and by hand on any branch (with the number of
games as an input). One job, `references`: the comparisons with the clean-room references that
need the whole test suite run with a log on, recommended weekly by
docs/agents/reports/nversion-replacement-2.md ("Review: not nightly"),
nversion-combat-2.md (its pass (a)), nversion-settle-2.md (its pass (a), "Nightly
recommendation"), nversion-layers-2.md (its pass (a)), nversion-costs-2.md (its pass (a),
"Nightly CI recommendation"; added by ci-5) and nversion-stack-2.md (its pass (a), "CI
recommendation"; added by ci-6). The suite runs once with six
variables set, each naming a directory of its own (each comparison reads every file in its
directory): `MTG_REPLACE_LOG` (the replacement pipeline's log,
`crates/mtg-engine/src/replace_log.rs`), `MTG_COMBAT_SNAPSHOT` (the combat records,
`combat_export.rs`), `MTG_SETTLE_SNAPSHOT` (every settle loop that did something,
`settle_export.rs`), `MTG_LAYERS_SNAPSHOT` (each `TestGame`'s final board when it is
layer-relevant, `layers_export.rs`), `MTG_COSTS_SNAPSHOT` (each spell cast and ability
activated in a `TestGame`, its total cost and payment, `costs_export.rs`) and
`MTG_STACK_SNAPSHOT` (each announcement of modes or targets, resolution with targets, change
of targets and copy with a target in a `TestGame`, `stack_export.rs`). The recorders are independent and change nothing the
engine does: each process appends to a file of its own (`settle-<pid>.jsonl`,
`layers-<pid>.jsonl`, ...) in each directory. The layers recorder writes each board as its
`TestGame` is dropped and holds nothing in memory; the settle recorder holds the loop it is
recording (a state at every step, at most 1,000 iterations) and writes it as the loop ends:
the largest record of the measured run, a test's endless loop ending in a draw
(`r_p184_dragons::scalelord_reckoners_targeting_each_other_loop_into_a_draw`), is 143 MB
of JSON, about 1 GB in memory while it is recorded. Each recorder serializes a record whole
and writes it in one call (`crates/mtg-engine/src/record_file.rs`), so a test binary that
crashes leaves no truncated line (the text is in memory as it is written, 143 MB for that
record, while its steps are no longer copied into it); a settle unwound by a panic that a
test catches closes its record. In the five `--snapshots` comparisons below a record whose comparison panics
is an error of the run (the step fails), dumped as `panic_<label>.json` with the others,
and the remaining records are still compared; `mtg-replace-compare logs` likewise counts a
group whose comparison panics ("comparisons that panicked") and exits 1 after its summary.
`layers-diff` labels a test's boards by the test's name, the second and later ones
`<test> #2`, `#3`, ... (one dump file each). Then:

1. `scripts/replace_compare.sh` with `REPLACE_COMPARE_TESTS_LOG` naming that log (the
   script then compares it instead of running `cargo test -p mtg-engine` itself; run by
   hand without it, the script is unchanged): the replacement scenarios, the tests' log,
   damage dealt at the same time on 20,000 random boards (others every day; also dealt in
   other orders, which has to come to the same: engine-fixes-dec24-2),
   300 random-deck, 300 corpus-biased random-deck (spells drawn from the cards with a
   replacement or prevention effect, nversion-replacement-3) and 300 corpus-deck games,
   each compared with `crates/mtg-replace-ref`;
   exits 1 when a source has a disagreement no registered reading explains, or damage dealt
   in another order comes to something else, and the job
   uploads each source's output as `replace-compare` (with each game source's `mtg-sim`
   report, `NAME-games.txt`). Each source plays all its games (the payment solver's
   search that hung the corpus-biased games of seed 7 on a color-restricted X was fixed by
   mana-solver-x-color-hang). A game in which no decision is made for 60 s (`mtg-sim`'s
   hang check) would end that source's `mtg-sim` run early: the games played before it
   are still compared and the script prints the HANG line; `REPLACE_COMPARE_SIM_TIMEOUT`
   (default an hour) bounds each `mtg-sim` run besides.
2. `mtg-tools combat-diff --snapshots` of the combat records against
   `crates/mtg-combat-ref`; exits 1 on an unexplained disagreement or an error, and the job
   uploads the disagreeing records as `combat-diff-snapshots`. The step fails first if the
   suite wrote no records: on an empty or missing directory `combat-diff` compares nothing
   and passes.
3. `mtg-tools settle-diff --snapshots` of the settle loops against `crates/mtg-settle-ref`,
   step by step and as whole loops; exits 1 on an unexplained disagreement or an error, and
   the job uploads the disagreeing records as `settle-diff-snapshots` (each replayed with
   `settle-diff --record FILE`). Like combat's, the step fails first if the suite wrote no
   records.
4. `mtg-tools layers-diff --snapshots` of the final boards against `crates/mtg-layers-ref`;
   exits 1 on an unexplained disagreement or an error, and the job uploads the disagreeing
   boards as `layers-diff-snapshots` (each replayed with `layers-diff --state FILE`). The
   step fails first if the suite wrote no boards.
5. `mtg-tools costs-diff --snapshots` of the cost records against `crates/mtg-costs-ref`
   (ci-5): exits 1 on an unexplained disagreement or an error, and the job uploads the
   disagreeing records as `costs-diff-snapshots` (each replayed with `costs-diff --state
   FILE`). The step fails first if the suite wrote no records.
6. `mtg-tools stack-diff --snapshots` of the target and resolution records against
   `crates/mtg-stack-ref` (ci-6): exits 1 on an unexplained disagreement or an error, and the
   job uploads the disagreeing records as `stack-diff-snapshots` (each replayed with
   `stack-diff --record FILE`). The step fails first if the suite wrote no records.

All six comparisons run even if an earlier one fails; a failing test doesn't stop them
(its log is still compared) but fails the job at the end. Each failure prints how to reproduce it
locally as the job does: the suite with the variable naming an emptied directory (each test
process adds a file of its own there, so an earlier run's records would be compared too),
then `REPLACE_COMPARE_TESTS_LOG=… scripts/replace_compare.sh`, or `mtg-tools combat-diff
--snapshots`, `settle-diff --snapshots`, `layers-diff --snapshots`, `costs-diff --snapshots`
or `stack-diff --snapshots` (or `--state FILE`, `--record FILE` for a record of the artifact). The script alone reproduces
all but a disagreement in another crate's test (its games are deterministic: they use
`mtg-sim`'s default seed). The suite runs with `--workspace`, not just `-p mtg-engine` as
the script alone does: the other crates' tests (mtg-api's, the harnesses' own scenarios)
add records, and on the measured run they agreed as well. The combat records must not be
on while `mtg-sim` plays games (records outside a `TestGame` are kept in memory until the
thread ends), nor the settle records (they would record every settle loop of the script's
games), nor the costs or stack records (like combat's, a game's outside a `TestGame` are
kept in memory), so the variables are set on the test step only.

| Job | Runs | Timeout | Estimate |
|---|---|---:|---:|
| `references` | `cargo test --workspace --no-run`; the suite with the six variables; `rm -rf target/debug` (~8 GB); release build of `mtg-replace-compare`, `mtg-sim`, `mtg-tools`; `scripts/replace_compare.sh 300`; `combat-diff --snapshots`, `settle-diff --snapshots`, `layers-diff --snapshots`, `costs-diff --snapshots`, `stack-diff --snapshots` | 180 min | ~60 min: test build ~6–10, the suite with the logs ~11–14, release build ~8–11, the script ~8–12, the costs comparison ~9–12, the other four ~1, setup ~1 (measured here, ci-6, see above: 628 + 460 s of builds from an empty `target/`, then 784 + 673 + 19 + 17 + 5 + 714 + 9 s ≈ 55 min; ci-5's five recorders: 607 + 448 s of builds from an empty `target/`, then 656 + 484 + 16 + 10 + 4 + 529 s ≈ 46 min; ci-4's four recorders at `1ec6e0b` ≈ 34 min; ci-3's two ≈ 37 min, with slower builds) |

Disk: at most ~10.7 GB under `target/`, at the end of the suite (from the sizes measured with
the six recorders, ci-6: the test build 7.7 GB without incremental compilation, the
replacement log 1.8 GB, the settle records 513 MB, the stack records 422 MB, the costs
records 134 MB, the layers boards 106 MB, the combat records 43 MB), within the 14 GB of SSD
storage GitHub lists for the runner, which the toolchain and the checkout share (~1 GB).
The release build (1.5 GB) comes only after the test build is deleted (ci-6): built first, as
until ci-5, it took the measured peak to 12.2 GB. The script's games then write their logs
(at most 1.4 GB at a time). These sizes are `du -m`'s, in units of 1,024² bytes: in decimal
gigabytes 10.7 is 11.2, and 12.2 is 12.8. Per month: ~60 minutes a week, ~260.

**First run here (commit `c13d39a`): the job fails.** The combat snapshots agree (22,624
records), and so do the replacement scenarios (82 compared, 4 at registered readings), the
tests' log (2,024 compared, 12 at registered readings, 0 to triage) and the random-deck
games (2 compared, both at registered readings); the corpus-deck games have **8
disagreements to triage** (7,075 compared, 296 at registered readings): three where our
side lost life (2, 2, and 12 after Furnace of Rath) that the reference's Worship kept
(ThreadId 110, 34, 98), Essence of the Wild with Clone or Phyrexian Metamorph (the choices
among copy effects, ThreadId 123 twice), and Kalitas, Traitor of Ghet with Leyline of the
Void and Doubling Season (grouping, choices and tokens, ThreadId 263, 300, 34). They are
for the replacement comparison's triage (nversion-replacement-3 or a follow-up), not CI;
`scripts/replace_compare.sh` reproduces them. Triaged by nversion-replacement-3's review
(Dec 11; docs/agents/reports/nversion-replacement-3.md, "Review"): the three Worship groups
are the registered reading `life-floor-counts-life-gained-in-the-same-damage-event` (the
reference's floor reduced the loss to nothing, which the harness's label then took; since
replace-ref-update, Dec 23, the reference reads CR 120.4d as we do and the label is gone); the
Clone and Phyrexian Metamorph ones the harness's replay of our choices stopping before it
had matched every one of their 35 and 85 choices among copy effects (fixed); the Kalitas
ones an engine bug (fixed: a static replacement effect whose source a replacement's
instructions moved during a batch of zone changes still applies to the batch's other
events, CR 614.4).

**Second run here (commit `05bfe35`, ci-4, with the settle and layers snapshots): the job
still failed on the same 8,** before nversion-replacement-3's fixes landed; the settle loops
(46,878), the final boards (18,546) and the combat records (22,733) agreed. **Third run
(commit `1ec6e0b`, after nversion-replacement-3): the job passes.** Every replacement source
has 0 disagreements to triage, the settle loops (46,879), final boards (18,546) and combat
records (22,736) agree, and the 35,748 tests pass (the measurements above). **Fourth run
(ci-5, with the costs records): the job passes.** Every replacement source has 0 disagreements
to triage; the costs records (49,548), settle loops (47,079), final boards (18,714) and combat
records (23,602) agree; the 36,077 tests pass. **Fifth run (ci-6, with the stack
records): one settle loop disagreed, the rest agreed.** The loop is a test
nversion-replacement-4 added after ci-5's run
(`r614_004_batch_keeps_effects_of_moved_sources::an_aura_destroyed_by_umbra_armor_in_a_state_based_check_still_applies_to_its_other_events`):
one check in which umbra armor destroys the Aura instead of its creature and a Kalitas effect
exiles another creature. The engine is right (CR 614.6, 702.89a); the reference models neither
replacement, and `settle-diff` named each limit only when it explained the whole difference by
itself. Now it also recognizes the two together; compared again, the same records all agree, so
the job passes. The review then made its rule for a replaced destruction exact (`known.rs`):
one Aura moved for each permanent kept, and nothing else but permanents sent elsewhere instead
of dying. With that rule too, all 46,077 loops of a fresh run of the suite agree. Its tests plant engine bugs in such a check (the Aura stays, the creature
is destroyed too, ...), and each stays a disagreement.

## Not in CI

* nversion-settle-3 landed while ci-5 was under way: its report recommends no new runs, and
  `settle-diff` has no new options; its widened comparison runs in the existing nightly
  `settle-diff` job and the weekly `settle-diff --snapshots`.
* `stack-diff --scenarios` is also a `cargo test` (so `ci.yml` runs it on every landing);
  its random games are two-player only, so multiplayer targets are compared only in the
  weekly test-suite records.
* Benchmarks: compiled by `ci.yml` (`--all-targets`), not run, since shared runners are
  too noisy to compare timings (docs/BENCHMARKS.md).
* `mtg-tools cr-coverage --check` fails while any rule is uncovered, which is the normal
  state; the coverage reports are regenerated by hand.
* The new-card-set pipeline (`scripts/new-set.sh`, docs/NEW_SET.md): run by hand when a
  set is released; its download steps need network access to Scryfall and Wizards.

## Pinned actions

Every action is pinned to a commit, with its version in a comment (each checked against
the tag with `git ls-remote`; Swatinem/rust-cache's tag is annotated, so the pin is the
commit it points to): `actions/checkout` v7.0.1, `actions/upload-artifact` v7.0.2,
`actions/download-artifact` v8.0.2, `Swatinem/rust-cache` v2.9.3, `actions/cache` v6.1.0
(its `restore` and `save` actions, the nightly fuzz corpus; a lightweight tag, so the pin is
the tag's own object, `55cc8345863c7cc4c66a329aec7e433d2d1c52a9`, the same commit as `v6`). The Rust toolchain is
the runner's `rustup` with `stable` (the project has no `rust-toolchain` file).
Validated with `actionlint` 1.7.12 (with ShellCheck 0.11.0 for the `run` scripts, and
ShellCheck on `scripts/replace_compare.sh`); every command was run locally (the long ones
with fewer games or cards). `ci.yml` runs on GitHub on every landing (a run
takes 10 to 17 minutes there); the other three haven't run on GitHub yet: their first runs are
the real test.

## The workflow files


### `.github/workflows/ci.yml`

Build and test.

```yaml
# Build, test and check every landing and pull request (docs/CI.md).
name: CI

on:
  # Work lands on the development branch, which is tested through its pull request into
  # main: each landing updates the pull request (a push to a branch with an open pull
  # request would otherwise run twice, once for the push and once for the pull request).
  # By hand (workflow_dispatch): once this file is on the default branch.
  push:
    branches: [main]
  pull_request:
  workflow_dispatch:

concurrency:
  # A newer push to the same branch or pull request cancels the run it supersedes.
  group: ci-${{ github.workflow }}-${{ github.event.pull_request.number || github.ref }}
  cancel-in-progress: true

permissions:
  contents: read

env:
  CARGO_TERM_COLOR: always
  CARGO_INCREMENTAL: "0"
  # ubuntu-latest for a public repository: 4 vCPUs, 16 GB. mtg-engine dominates the build
  # and compiles as one unit; 3 parallel jobs keep the peak well under the memory limit
  # while the test binaries build in parallel (docs/CI.md has the measurements).
  CARGO_BUILD_JOBS: "3"
  RUST_BACKTRACE: "1"

jobs:
  fmt:
    name: rustfmt
    runs-on: ubuntu-latest
    timeout-minutes: 10
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: rustup toolchain install stable --profile minimal --component rustfmt && rustup default stable
      - name: scripts/fmt.sh --check
        # rustfmt --check on every Rust file of the repository: `cargo fmt --all --check` misses
        # the directories crates/mtg-engine/build.rs includes (tests/cards/, src/kw/, ...).
        run: scripts/fmt.sh --check

  test:
    name: build and test
    runs-on: ubuntu-latest
    timeout-minutes: 120
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: rustup toolchain install stable --profile minimal && rustup default stable
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          # The dependencies' build, keyed by Cargo.lock, the toolchain and the CARGO_* and
          # RUST* variables above (the workspace's own crates are rebuilt every run). Saved
          # when the key is new; a pull request's cache is visible to its later runs,
          # main's to every branch.
          shared-key: debug
      - name: cargo build --workspace --all-targets
        # Builds the benchmarks too (they're compiled, not run: shared runners are too
        # noisy to compare timings; docs/BENCHMARKS.md).
        run: cargo build --workspace --all-targets
      - name: cargo test --workspace
        # Includes the interpretation-register check (cargo test -p mtg-data), the
        # manual-ability check, the protocol v1 corpus (crates/mtg-api/tests) and the
        # check that docs/CI.md has these workflow files verbatim.
        run: cargo test --workspace
      - name: mtg-tools manual-check
        run: cargo run -p mtg-tools -- manual-check
      - name: mtg-tools interpretations --check
        run: cargo run -p mtg-tools -- interpretations --check
      - name: mtg-tools rulings-coverage --check
        run: cargo run -p mtg-tools -- rulings-coverage --check
```

### `.github/workflows/nightly.yml`

Nightly randomized runs.

```yaml
# Longer randomized runs, every night and on demand (docs/CI.md). GitHub runs a scheduled
# workflow, and offers to run one by hand, only once the file is on the default branch.
name: Nightly

on:
  schedule:
    - cron: "17 3 * * *" # 03:17 UTC
  workflow_dispatch:
    inputs:
      property_games:
        description: Games per property (mtg-sim --properties --games N)
        type: number
        default: 200
      random_games:
        description: Random-deck games (mtg-sim --random-decks --games N)
        type: number
        default: 2000
      layers_games:
        description: Random games compared with the layers reference (mtg-tools layers-diff --games N)
        type: number
        default: 1000
      combat_games:
        description: Random games compared with the combat reference (mtg-tools combat-diff --games N)
        type: number
        default: 1000
      combat_variant_games:
        description: Random games of each multiplayer and requirement configuration of combat-diff (--games N each)
        type: number
        default: 200
      settle_games:
        description: Random games compared with the settle reference (mtg-tools settle-diff --games N)
        type: number
        default: 300
      costs_games:
        description: Random games compared with the costs reference (mtg-tools costs-diff --games N)
        type: number
        default: 1000
      stack_games:
        description: Random games compared with the stack reference (mtg-tools stack-diff --games N)
        type: number
        default: 1000

concurrency:
  group: nightly-${{ github.ref }}
  cancel-in-progress: true

permissions:
  contents: read

env:
  CARGO_TERM_COLOR: always
  CARGO_INCREMENTAL: "0"
  CARGO_BUILD_JOBS: "3"
  RUST_BACKTRACE: "1"

jobs:
  properties:
    name: metamorphic properties
    runs-on: ubuntu-latest
    timeout-minutes: 180
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: rustup toolchain install stable --profile minimal && rustup default stable
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          shared-key: release
      - run: cargo build --release -p mtg-sim
      - name: mtg-sim --properties
        # Seat symmetry, snapshots, rollback, determinism and replay (docs/PROPERTIES.md);
        # a failure prints the command that reproduces it. A different seed each night
        # covers new games.
        env:
          GAMES: ${{ inputs.property_games || 200 }}
          SEED: ${{ github.run_number }}
        run: cargo run --release -p mtg-sim -- --properties --games "$GAMES" --jobs 4 --seed "$SEED"

  random-decks:
    name: random-deck fuzzing
    runs-on: ubuntu-latest
    timeout-minutes: 180
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: rustup toolchain install stable --profile minimal && rustup default stable
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          shared-key: release
      - run: cargo build --release -p mtg-sim
      - name: mtg-sim --random-decks
        # Random decks of fully supported cards; panics and hangs print a repro command.
        env:
          GAMES: ${{ inputs.random_games || 2000 }}
          SEED: ${{ github.run_number }}
        run: cargo run --release -p mtg-sim -- --random-decks --games "$GAMES" --seed "$SEED"

  layers-diff:
    name: layers against the reference
    # docs/agents/reports/nversion-layers-2.md: the engine's characteristics (CR 613) compared
    # with the clean-room reference crates/mtg-layers-ref on the stress boards and at every
    # priority pass of random layer-heavy games, deterministic per seed. Exits 1 on a
    # disagreement no registered reading or named harness limit explains, a reference error,
    # a panic or a hang (a game still running after --game-timeout seconds: reported with its
    # seed, and the run goes on); the disagreeing states are uploaded as `layers-diff`.
    runs-on: ubuntu-latest
    timeout-minutes: 60
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: rustup toolchain install stable --profile minimal && rustup default stable
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          shared-key: release
      - run: cargo build --release -p mtg-tools
      - name: mtg-tools layers-diff
        # Game i is the one of seed S + i, so consecutive run numbers as S would repeat all
        # but one of the previous night's games: S is the run number times a million.
        env:
          GAMES: ${{ inputs.layers_games || 1000 }}
          SEED: ${{ github.run_number }}
        run: |
          cargo run --release -p mtg-tools -- layers-diff --stress --games "$GAMES" \
            --seed "$((SEED * 1000000))" --jobs 2 --game-timeout 300 --quiet --dump target/layers-diff || {
            echo "::error::layers-diff disagreed with the reference, or an error or a HANG. Reproduce locally: cargo run --release -p mtg-tools -- layers-diff --games 1 --seed N for a game named in the summary or on a HANG line, or --stress; or --state FILE for a state of the layers-diff artifact."
            exit 1
          }
      - if: failure()
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: layers-diff
          path: target/layers-diff

  combat-diff:
    name: combat against the reference
    # docs/agents/reports/nversion-combat-2.md: the engine's combat (CR 506-511) compared with
    # the clean-room reference crates/mtg-combat-ref on the reference's own scenarios built
    # with real cards, and at every declaration of attackers and blockers and every combat
    # damage step of random combat-heavy games, deterministic per seed; then, from
    # docs/agents/reports/nversion-combat-3.md, games of its multiplayer and requirement
    # configurations. Each run exits 1 on a disagreement no registered reading or named
    # harness limit explains, or an error (a panic of the engine, the export or the reference,
    # or a game still running after --game-timeout seconds, a HANG); the disagreeing records
    # are uploaded as `combat-diff`.
    runs-on: ubuntu-latest
    # ~18 minutes normally. Seven runs: a bug that hangs games in all of them costs each up
    # to ~15 minutes (3 HANGs of --game-timeout 300, then no more games start), so 60 would
    # cancel the job before its summaries and artifacts.
    timeout-minutes: 150
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: rustup toolchain install stable --profile minimal && rustup default stable
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          shared-key: release
      - id: build
        run: cargo build --release -p mtg-tools
      - name: mtg-tools combat-diff
        # Game i is the one of seed S + i: S is the run number times a million, as for
        # layers-diff. The summary names an example record ("seed N record I") of each kind
        # of disagreement.
        env:
          GAMES: ${{ inputs.combat_games || 1000 }}
          SEED: ${{ github.run_number }}
        run: |
          cargo run --release -p mtg-tools -- combat-diff --scenarios --games "$GAMES" \
            --seed "$((SEED * 1000000))" --jobs 2 --game-timeout 300 --quiet --dump target/combat-diff || {
            echo "::error::combat-diff disagreed with the reference, or an error or a HANG. Reproduce locally: cargo run --release -p mtg-tools -- combat-diff --games 1 --seed N for a game named in the summary (seed N record I) or on a HANG line, or --scenarios; or --state FILE for a record of the combat-diff artifact."
            exit 1
          }
      - name: mtg-tools combat-diff, multiplayer and requirement configurations
        # Free-for-all with 3 and 4 players (attack multiple players), Two-Headed Giant, and
        # requirement-mix decks with brawling agents (most creatures attack, blocks spread) in
        # two-player, 4-player and Two-Headed Giant games: N games of each, of the seeds S,
        # S + 1, ... as above (the configuration shapes each game, so they're different games).
        # After a failed run of the default configuration too (not when the build failed);
        # every configuration runs, and the step fails if one did.
        if: ${{ !cancelled() && steps.build.outcome == 'success' }}
        env:
          GAMES: ${{ inputs.combat_variant_games || 200 }}
          SEED: ${{ github.run_number }}
        run: |
          failed=0
          for config in "players-3:--players 3" "players-4:--players 4" "2hg:--2hg" \
            "requirements:--mix requirements --brawl" \
            "players-4-requirements:--players 4 --mix requirements --brawl" \
            "2hg-requirements:--2hg --mix requirements --brawl"; do
            name=${config%%:*}
            read -r -a opts <<< "${config#*:}"
            echo "== combat-diff ${opts[*]}"
            cargo run --release -p mtg-tools -- combat-diff --games "$GAMES" --seed "$((SEED * 1000000))" \
              "${opts[@]}" --jobs 2 --game-timeout 300 --quiet --dump "target/combat-diff-configs/$name" || {
              echo "::error::combat-diff ${opts[*]} disagreed with the reference, or an error or a HANG. Reproduce locally: cargo run --release -p mtg-tools -- combat-diff --games 1 --seed N ${opts[*]} for a game named in the summary (seed N record I) or on a HANG line (which has the command); or --state FILE for a record of the combat-diff artifact (combat-diff-configs/$name)."
              failed=1
            }
          done
          exit $failed
      - if: failure()
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: combat-diff
          path: |
            target/combat-diff
            target/combat-diff-configs
          if-no-files-found: ignore

  settle-diff:
    name: state-based actions and triggers against the reference
    # docs/agents/reports/nversion-settle-2.md: the engine's settle loop (state-based actions,
    # CR 704, and putting triggered abilities on the stack, 603.3b, 117.5) compared with the
    # clean-room reference crates/mtg-settle-ref on its stress boards built with real cards,
    # and at every settle loop that did something in random games (two-player, Free-for-All,
    # Two-Headed Giant, Commander, Archenemy and Planechase, rotating with the seed),
    # deterministic per seed.
    # Exits 1 on a disagreement no registered reading or named harness limit explains, or an
    # error (a reference error, a panic of the engine or the comparison, or a game still
    # running after --game-timeout seconds, a HANG); the disagreeing records are uploaded as
    # `settle-diff`.
    runs-on: ubuntu-latest
    timeout-minutes: 60
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: rustup toolchain install stable --profile minimal && rustup default stable
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          shared-key: release
      - run: cargo build --release -p mtg-tools
      - name: mtg-tools settle-diff
        # Game i is the one of seed S + i (its variant chosen by its seed): S is the run number
        # times a million, as for layers-diff. The summary names an example settle loop
        # ("seed N <variant> turn T settle I") of each kind of disagreement.
        env:
          GAMES: ${{ inputs.settle_games || 300 }}
          SEED: ${{ github.run_number }}
        run: |
          cargo run --release -p mtg-tools -- settle-diff --stress --games "$GAMES" \
            --seed "$((SEED * 1000000))" --jobs 2 --game-timeout 300 --quiet --dump target/settle-diff || {
            echo "::error::settle-diff disagreed with the reference, or an error or a HANG. Reproduce locally: cargo run --release -p mtg-tools -- settle-diff --games 1 --seed N for a game named in the summary (seed N <variant> turn T settle I) or on a HANG line, or --stress; or --record FILE for a record of the settle-diff artifact."
            exit 1
          }
      - if: failure()
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: settle-diff
          path: target/settle-diff
          if-no-files-found: ignore

  costs-diff:
    name: costs against the reference
    # docs/agents/reports/nversion-costs-2.md ("Nightly CI recommendation"): the engine's costs
    # (CR 601.2b-h, 602.2b, 118, 107.3, 202.3) compared with the clean-room reference
    # crates/mtg-costs-ref at every spell cast and ability activated in random games of
    # cost-heavy decks (the total cost, the order of reductions, the mana value, the greatest
    # X offered, payability, and the engine's payment replayed through the reference),
    # deterministic per seed; the reference's own scenarios are compared by cargo test.
    # Exits 1 on a disagreement no registered reading or named harness limit explains, or an
    # error (a panic of the engine, the export or the reference, or a game still running
    # after --game-timeout seconds, a HANG); the disagreeing records are uploaded as
    # `costs-diff`.
    runs-on: ubuntu-latest
    timeout-minutes: 60
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: rustup toolchain install stable --profile minimal && rustup default stable
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          shared-key: release
      - run: cargo build --release -p mtg-tools
      - name: mtg-tools costs-diff
        # Game i is the one of seed S + i: S is the run number times a million, as for
        # layers-diff. The summary names an example record ("seed N record I") of each kind
        # of disagreement.
        env:
          GAMES: ${{ inputs.costs_games || 1000 }}
          SEED: ${{ github.run_number }}
        run: |
          cargo run --release -p mtg-tools -- costs-diff --games "$GAMES" \
            --seed "$((SEED * 1000000))" --jobs 2 --game-timeout 300 --quiet --dump target/costs-diff || {
            echo "::error::costs-diff disagreed with the reference, or an error or a HANG. Reproduce locally: cargo run --release -p mtg-tools -- costs-diff --games 1 --seed N for a game named in the summary (seed N record I) or on a HANG line; or --state FILE for a record of the costs-diff artifact."
            exit 1
          }
      - if: failure()
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: costs-diff
          path: target/costs-diff
          if-no-files-found: ignore

  stack-diff:
    name: targets and resolution against the reference
    # docs/agents/reports/nversion-stack-2.md ("CI recommendation"): the engine's targets and
    # resolution (CR 115, 601.2c-d, 603.3d, 608.2b, 700.2, 707.10c, 707.10e) compared with the
    # clean-room reference crates/mtg-stack-ref on its scenario boards rebuilt with real cards,
    # and at every announcement of modes and targets, resolution with targets, change of
    # targets and copy with a target in random games of target-heavy decks (the legal targets
    # and modes, whether a legal choice exists, the announcement, what is still legal on
    # resolution, the new targets offered and chosen), deterministic per seed.
    # Exits 1 on a disagreement no registered reading or named harness limit explains, or an
    # error (a panic of the engine, the export or the reference, or a game still running
    # after --game-timeout seconds, a HANG); the disagreeing records are uploaded as
    # `stack-diff`.
    runs-on: ubuntu-latest
    timeout-minutes: 60
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: rustup toolchain install stable --profile minimal && rustup default stable
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          shared-key: release
      - run: cargo build --release -p mtg-tools
      - name: mtg-tools stack-diff
        # Game i is the one of seed S + i: S is the run number times a million, as for
        # layers-diff. The summary names an example record ("seed N record I") of each kind
        # of disagreement.
        env:
          GAMES: ${{ inputs.stack_games || 1000 }}
          SEED: ${{ github.run_number }}
        run: |
          cargo run --release -p mtg-tools -- stack-diff --scenarios --games "$GAMES" \
            --seed "$((SEED * 1000000))" --jobs 2 --game-timeout 300 --quiet --dump target/stack-diff || {
            echo "::error::stack-diff disagreed with the reference, or an error or a HANG. Reproduce locally: cargo run --release -p mtg-tools -- stack-diff --games 1 --seed N for a game named in the summary (seed N record I) or on a HANG line, or --scenarios; or --record FILE for a record of the stack-diff artifact."
            exit 1
          }
      - if: failure()
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: stack-diff
          path: target/stack-diff
          if-no-files-found: ignore

  fuzz:
    name: coverage-guided fuzzing
    # crates/mtg-fuzz/README.md: libFuzzer through cargo-fuzz (nightly), each target from its
    # committed seeds (game_fast reads game's) and the corpus it had at the end of the last
    # night (cached): oracle 15 minutes, protocol 20, game 25, game_fast 40 (the most
    # coverage a minute), going on after a crash; any crash, timeout or out-of-memory input
    # fails the job and is kept as an artifact (slow-unit reports, inputs over 10 s, don't).
    runs-on: ubuntu-latest
    timeout-minutes: 180
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: rustup toolchain install nightly --profile minimal
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          workspaces: fuzz
          shared-key: fuzz
      # After the cache (which keeps ~/.cargo/bin), so a cached cargo-fuzz is reused.
      - run: cargo install cargo-fuzz --locked --version 0.13.2
      - name: build the fuzz targets
        working-directory: fuzz
        run: cargo +nightly fuzz build --sanitizer none -a
      # Each target's corpus is kept between nights (a cache entry per target and night; the
      # newest is restored), so the campaigns go on from where the last night left them.
      - uses: actions/cache/restore@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        with:
          path: fuzz/corpus/oracle
          key: fuzz-corpus-oracle-${{ github.run_id }}-${{ github.run_attempt }}
          restore-keys: fuzz-corpus-oracle-
      - uses: actions/cache/restore@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        with:
          path: fuzz/corpus/protocol
          key: fuzz-corpus-protocol-${{ github.run_id }}-${{ github.run_attempt }}
          restore-keys: fuzz-corpus-protocol-
      - uses: actions/cache/restore@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        with:
          path: fuzz/corpus/game
          key: fuzz-corpus-game-${{ github.run_id }}-${{ github.run_attempt }}
          restore-keys: fuzz-corpus-game-
      - uses: actions/cache/restore@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        with:
          path: fuzz/corpus/game_fast
          key: fuzz-corpus-game_fast-${{ github.run_id }}-${{ github.run_attempt }}
          restore-keys: fuzz-corpus-game_fast-
      - name: fuzz each target
        id: fuzz
        working-directory: fuzz
        # In fork mode libFuzzer exits with its last job's status, so a crash just before a
        # target's time is up would stop the loop: every target runs, then the step fails
        # if a run failed or left an input in artifacts/. libFuzzer first replays the whole
        # corpus, within the target's minutes: a cached corpus is cut to its newest inputs
        # (target:seconds:inputs) so the replay takes about a third of them at most.
        run: |
          failed=0
          for t in oracle:900:10000 protocol:1200:2000 game:1500:2500 game_fast:2400:8000; do
            keep=${t##*:}
            t=${t%:*}
            secs=${t#*:}
            t=${t%:*}
            mkdir -p "corpus/$t"
            find "corpus/$t" -type f -printf '%T@ %p\0' | sort -z -rn | tail -z -n +"$((keep + 1))" \
              | cut -z -d' ' -f2- | xargs -0 -r rm -f
            echo "$t: $(find "corpus/$t" -type f | wc -l) corpus inputs to start from (at most $keep)"
            seeds=../crates/mtg-fuzz/seeds/${t%_fast}
            cargo +nightly fuzz run --sanitizer none -a "$t" "corpus/$t" "$seeds" -- \
              -fork=2 -ignore_crashes=1 -ignore_timeouts=1 -max_total_time="$secs" -timeout=30 \
              -rss_limit_mb=3072 -max_len=4096 || failed=1
          done
          du -sh corpus/*
          if find artifacts -type f \( -name 'crash-*' -o -name 'timeout-*' -o -name 'oom-*' \) 2>/dev/null | grep -q .; then
            ls -l artifacts/*; failed=1
          fi
          exit $failed
      # Saved after a failing night too (a crash's input is in artifacts/, not the corpus);
      # not when the fuzzing didn't run.
      - if: ${{ !cancelled() && steps.fuzz.outcome != 'skipped' }}
        uses: actions/cache/save@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        with:
          path: fuzz/corpus/oracle
          key: fuzz-corpus-oracle-${{ github.run_id }}-${{ github.run_attempt }}
      - if: ${{ !cancelled() && steps.fuzz.outcome != 'skipped' }}
        uses: actions/cache/save@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        with:
          path: fuzz/corpus/protocol
          key: fuzz-corpus-protocol-${{ github.run_id }}-${{ github.run_attempt }}
      - if: ${{ !cancelled() && steps.fuzz.outcome != 'skipped' }}
        uses: actions/cache/save@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        with:
          path: fuzz/corpus/game
          key: fuzz-corpus-game-${{ github.run_id }}-${{ github.run_attempt }}
      - if: ${{ !cancelled() && steps.fuzz.outcome != 'skipped' }}
        uses: actions/cache/save@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0
        with:
          path: fuzz/corpus/game_fast
          key: fuzz-corpus-game_fast-${{ github.run_id }}-${{ github.run_attempt }}
      - if: failure()
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: fuzz-artifacts
          path: fuzz/artifacts
```

### `.github/workflows/every-card.yml`

The every-card sweep.

```yaml
# The every-card sweep and the card tiers it feeds (docs/CI.md, CLAUDE.md "Commands"):
# weekly and on demand, once this file is on the default branch. Uploads the regenerated
# docs/verified-cards.tsv and docs/CARD_COVERAGE.md as an artifact; nothing is pushed.
name: Every-card sweep

on:
  schedule:
    - cron: "23 4 * * 0" # Sundays, 04:23 UTC
  workflow_dispatch:

concurrency:
  group: every-card-${{ github.ref }}
  cancel-in-progress: true

permissions:
  contents: read

env:
  CARGO_TERM_COLOR: always
  CARGO_INCREMENTAL: "0"
  CARGO_BUILD_JOBS: "3"
  # The same CARGO_* and RUST* variables as ci.yml and nightly.yml: Swatinem/rust-cache
  # keys its caches by them, so these jobs reuse those workflows' caches.
  RUST_BACKTRACE: "1"

jobs:
  sweep:
    name: sweep cards ${{ matrix.from }}..+8500
    runs-on: ubuntu-latest
    timeout-minutes: 240
    strategy:
      fail-fast: false
      matrix:
        # Four chunks covering 34,000 cards (the pool is about 32,700).
        from: [0, 8500, 17000, 25500]
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: rustup toolchain install stable --profile minimal && rustup default stable
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          shared-key: release
      - run: cargo build --release -p mtg-sim
      - name: mtg-sim --every-card
        # Exit code 1: some cards' games failed. Recording them is what the report is for
        # (the tier file lists the failures), so the job goes on. Anything else fails the
        # job and no tiers are computed: 2 means the sweep stopped early on hung games, so
        # its report misses cards; a crash leaves no report.
        env:
          FROM: ${{ matrix.from }}
        run: |
          set +e
          cargo run --release -p mtg-sim -- --every-card --threads 4 \
            --from "$FROM" --count 8500 --report "target/every-card-$FROM.tsv"
          code=$?
          set -e
          echo "mtg-sim exited with $code"
          [ "$code" -le 1 ]
          test -s "target/every-card-$FROM.tsv"
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        if: always()
        with:
          name: every-card-${{ matrix.from }}
          path: target/every-card-${{ matrix.from }}.tsv
          retention-days: 30

  structlog:
    name: structure log (the test suite)
    runs-on: ubuntu-latest
    timeout-minutes: 120
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: rustup toolchain install stable --profile minimal && rustup default stable
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          shared-key: debug
          save-if: false
      - name: cargo test --workspace with MTG_STRUCTURE_LOG
        run: MTG_STRUCTURE_LOG=$PWD/target/structlog cargo test --workspace
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: structlog
          path: target/structlog
          if-no-files-found: error
          retention-days: 30

  tiers:
    name: card tiers and coverage
    needs: [sweep, structlog]
    runs-on: ubuntu-latest
    timeout-minutes: 90
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: rustup toolchain install stable --profile minimal && rustup default stable
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          shared-key: release
          save-if: false
      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          pattern: every-card-*
          path: target/chunks
          merge-multiple: true
      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          name: structlog
          path: target/structlog
      - name: concatenate the chunks
        run: |
          ls -l target/chunks
          cat target/chunks/every-card-0.tsv target/chunks/every-card-8500.tsv \
            target/chunks/every-card-17000.tsv target/chunks/every-card-25500.tsv \
            > target/every-card.tsv
      - run: cargo build --release -p mtg-tools
      - name: mtg-tools verified --write
        run: cargo run --release -p mtg-tools -- verified --logs target/structlog --report target/every-card.tsv --write
      - name: mtg-tools card-coverage --write
        run: cargo run --release -p mtg-tools -- card-coverage --write docs/CARD_COVERAGE.md
      - name: summary
        run: |
          {
            echo '## Card tiers'
            echo '```'
            git diff --stat -- docs/verified-cards.tsv docs/CARD_COVERAGE.md
            awk -F'\t' '!/^#/ && $1 != "name" {print $2}' docs/verified-cards.tsv | sort | uniq -c
            echo '```'
          } >> "$GITHUB_STEP_SUMMARY"
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: card-tiers
          path: |
            docs/verified-cards.tsv
            docs/CARD_COVERAGE.md
            target/every-card.tsv
          if-no-files-found: error
          retention-days: 30
```

### `.github/workflows/weekly.yml`

The weekly comparisons with the replacement, combat, settle, layers, costs and stack references.

```yaml
# The clean-room references' comparisons that need the whole test suite run with a log on
# (docs/CI.md): weekly and on demand, once this file is on the default branch.
name: Weekly comparisons

on:
  schedule:
    - cron: "41 5 * * 6" # Saturdays, 05:41 UTC
  workflow_dispatch:
    inputs:
      replace_games:
        description: Random-deck, corpus-biased random-deck and corpus-deck games of scripts/replace_compare.sh (each)
        type: number
        default: 300

concurrency:
  group: weekly-${{ github.ref }}
  cancel-in-progress: true

permissions:
  contents: read

env:
  CARGO_TERM_COLOR: always
  CARGO_INCREMENTAL: "0"
  CARGO_BUILD_JOBS: "3"
  # The same CARGO_* and RUST* variables as the other workflows: Swatinem/rust-cache keys
  # its caches by them.
  RUST_BACKTRACE: "1"

jobs:
  references:
    name: replacement, combat, settle, layers, costs and stack against the references
    # docs/agents/reports/nversion-replacement-2.md, nversion-combat-2.md, nversion-settle-2.md,
    # nversion-layers-2.md, nversion-costs-2.md and nversion-stack-2.md. One run of the test
    # suite records the replacement log (MTG_REPLACE_LOG), the combat snapshots
    # (MTG_COMBAT_SNAPSHOT), the settle loops (MTG_SETTLE_SNAPSHOT), the tests' final boards
    # (MTG_LAYERS_SNAPSHOT), the costs of the spells cast and abilities activated
    # (MTG_COSTS_SNAPSHOT) and the announcements, resolutions, changes of targets and copies
    # with targets (MTG_STACK_SNAPSHOT), each in a directory of its own (each comparison reads
    # every file in its directory); then scripts/replace_compare.sh compares that log, its
    # scenarios and its random-deck and corpus-deck games with crates/mtg-replace-ref, and
    # `mtg-tools combat-diff --snapshots`, `settle-diff --snapshots`, `layers-diff --snapshots`,
    # `costs-diff --snapshots` and `stack-diff --snapshots` compare the records with
    # crates/mtg-combat-ref, mtg-settle-ref, mtg-layers-ref, mtg-costs-ref and mtg-stack-ref.
    # Each exits 1 on a disagreement no registered reading (or named harness limit) explains,
    # or an error; all six run, and the job fails if any did or a test failed.
    runs-on: ubuntu-latest
    timeout-minutes: 180
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: rustup toolchain install stable --profile minimal && rustup default stable
      - uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          # ci.yml's dependencies (the test build); the release dependencies are rebuilt.
          shared-key: debug
          save-if: false
      - run: cargo test --workspace --no-run
      - name: cargo test --workspace with the replacement log and the snapshots
        # A failing test doesn't stop the comparisons (its log is still compared); the last
        # step fails the job for it. The recorders are independent (each process appends to
        # a file of its own in each directory) and set on this step only: the combat, costs
        # and stack ones keep the records of a game outside a TestGame in memory, and the
        # settle one would record every settle loop of the games scripts/replace_compare.sh
        # plays.
        run: |
          set +e
          MTG_REPLACE_LOG="$PWD/target/weekly/replace-log" \
            MTG_COMBAT_SNAPSHOT="$PWD/target/weekly/combat-snapshots" \
            MTG_SETTLE_SNAPSHOT="$PWD/target/weekly/settle-snapshots" \
            MTG_LAYERS_SNAPSHOT="$PWD/target/weekly/layers-snapshots" \
            MTG_COSTS_SNAPSHOT="$PWD/target/weekly/costs-snapshots" \
            MTG_STACK_SNAPSHOT="$PWD/target/weekly/stack-snapshots" \
            cargo test --workspace --no-fail-fast
          echo "TESTS_EXIT=$?" >> "$GITHUB_ENV"
          du -sh target/weekly/* || true
      - name: free the test build
        # Nearly 8 GB the rest doesn't use (it runs release binaries), before the release
        # build and the games' logs of scripts/replace_compare.sh (up to 1.4 GB at a time).
        run: df -h . && rm -rf target/debug && df -h .
      - id: release
        # Only now: with the test build and the records there too, target/ would reach 12.2 GB
        # of the runner's 14 (docs/CI.md).
        run: cargo build --release -p mtg-replace-compare -p mtg-sim -p mtg-tools
      - name: scripts/replace_compare.sh
        env:
          GAMES: ${{ inputs.replace_games || 300 }}
          REPLACE_COMPARE_TESTS_LOG: ${{ github.workspace }}/target/weekly/replace-log
        # The reproduction empties the log directory first: each process adds a file of its
        # own there, so an earlier run's records would be compared too.
        run: |
          scripts/replace_compare.sh "$GAMES" || {
            echo "::error::scripts/replace_compare.sh: a disagreement with the replacement reference to triage, or an error (the replace-compare artifact has each source's output). Reproduce locally as this job does: rm -rf target/replace-log; MTG_REPLACE_LOG=\$PWD/target/replace-log cargo test --workspace --no-fail-fast; REPLACE_COMPARE_TESTS_LOG=\$PWD/target/replace-log scripts/replace_compare.sh $GAMES (without the variable the script logs only cargo test -p mtg-engine). One source: cargo run --release -p mtg-replace-compare -- scenarios -v, or logs DIR -v (--card NAME, --label TEST) with DIR target/replace-log, or a game source's DIR written by its mtg-sim line in the script run with MTG_REPLACE_LOG=DIR (the script deletes its game logs once compared; target/replace-compare/NAME-games.txt has each mtg-sim report, a HANG included) (crates/mtg-replace-compare/README.md)."
            exit 1
          }
      - name: mtg-tools combat-diff --snapshots
        # After a failed comparison of the replacement log too (not when the tests didn't run
        # or the release build failed).
        # combat-diff compares no record, and passes, when the directory is empty or missing.
        if: ${{ !cancelled() && steps.release.outcome == 'success' }}
        run: |
          ls target/weekly/combat-snapshots/*.jsonl >/dev/null || {
            echo "::error::The test suite wrote no combat snapshots (MTG_COMBAT_SNAPSHOT): nothing to compare."
            exit 1
          }
          cargo run --release -p mtg-tools -- combat-diff --snapshots target/weekly/combat-snapshots \
            --quiet --dump target/weekly/combat-diff || {
            echo "::error::combat-diff: a disagreement with the reference on the engine tests' combat snapshots, or an error. Reproduce locally: rm -rf target/combat-snapshots; MTG_COMBAT_SNAPSHOT=\$PWD/target/combat-snapshots cargo test --workspace --no-fail-fast; cargo run --release -p mtg-tools -- combat-diff --snapshots target/combat-snapshots (the summary names an example test of each kind of disagreement); or --state FILE for a record of the combat-diff-snapshots artifact."
            exit 1
          }
      - name: mtg-tools settle-diff --snapshots
        # Like combat-diff: settle-diff compares no record, and passes, on an empty or missing
        # directory.
        if: ${{ !cancelled() && steps.release.outcome == 'success' }}
        run: |
          ls target/weekly/settle-snapshots/*.jsonl >/dev/null || {
            echo "::error::The test suite wrote no settle records (MTG_SETTLE_SNAPSHOT): nothing to compare."
            exit 1
          }
          cargo run --release -p mtg-tools -- settle-diff --snapshots target/weekly/settle-snapshots \
            --quiet --dump target/weekly/settle-diff || {
            echo "::error::settle-diff: a disagreement with the reference on the engine tests' settle loops, or an error. Reproduce locally: rm -rf target/settle-snapshots; MTG_SETTLE_SNAPSHOT=\$PWD/target/settle-snapshots cargo test --workspace --no-fail-fast; cargo run --release -p mtg-tools -- settle-diff --snapshots target/settle-snapshots (the summary names an example test of each kind of disagreement); or --record FILE for a record of the settle-diff-snapshots artifact."
            exit 1
          }
      - name: mtg-tools layers-diff --snapshots
        # Like combat-diff: layers-diff compares no board, and passes, on an empty or missing
        # directory.
        if: ${{ !cancelled() && steps.release.outcome == 'success' }}
        run: |
          ls target/weekly/layers-snapshots/*.jsonl >/dev/null || {
            echo "::error::The test suite wrote no final boards (MTG_LAYERS_SNAPSHOT): nothing to compare."
            exit 1
          }
          cargo run --release -p mtg-tools -- layers-diff --snapshots target/weekly/layers-snapshots \
            --quiet --dump target/weekly/layers-diff || {
            echo "::error::layers-diff: a disagreement with the reference on the engine tests' final boards, or an error. Reproduce locally: rm -rf target/layers-snapshots; MTG_LAYERS_SNAPSHOT=\$PWD/target/layers-snapshots cargo test --workspace --no-fail-fast; cargo run --release -p mtg-tools -- layers-diff --snapshots target/layers-snapshots (the summary names an example test of each kind of disagreement); or --state FILE for a board of the layers-diff-snapshots artifact."
            exit 1
          }
      - name: mtg-tools costs-diff --snapshots
        # Like combat-diff: costs-diff compares no record, and passes, on an empty or missing
        # directory.
        if: ${{ !cancelled() && steps.release.outcome == 'success' }}
        run: |
          ls target/weekly/costs-snapshots/*.jsonl >/dev/null || {
            echo "::error::The test suite wrote no cost records (MTG_COSTS_SNAPSHOT): nothing to compare."
            exit 1
          }
          cargo run --release -p mtg-tools -- costs-diff --snapshots target/weekly/costs-snapshots \
            --quiet --dump target/weekly/costs-diff || {
            echo "::error::costs-diff: a disagreement with the reference on the engine tests' cost records, or an error. Reproduce locally: rm -rf target/costs-snapshots; MTG_COSTS_SNAPSHOT=\$PWD/target/costs-snapshots cargo test --workspace --no-fail-fast; cargo run --release -p mtg-tools -- costs-diff --snapshots target/costs-snapshots (the summary names an example test of each kind of disagreement); or --state FILE for a record of the costs-diff-snapshots artifact."
            exit 1
          }
      - name: mtg-tools stack-diff --snapshots
        # Like combat-diff: stack-diff compares no record, and passes, on an empty or missing
        # directory.
        if: ${{ !cancelled() && steps.release.outcome == 'success' }}
        run: |
          ls target/weekly/stack-snapshots/*.jsonl >/dev/null || {
            echo "::error::The test suite wrote no target and resolution records (MTG_STACK_SNAPSHOT): nothing to compare."
            exit 1
          }
          cargo run --release -p mtg-tools -- stack-diff --snapshots target/weekly/stack-snapshots \
            --quiet --dump target/weekly/stack-diff || {
            echo "::error::stack-diff: a disagreement with the reference on the engine tests' target and resolution records, or an error. Reproduce locally: rm -rf target/stack-snapshots; MTG_STACK_SNAPSHOT=\$PWD/target/stack-snapshots cargo test --workspace --no-fail-fast; cargo run --release -p mtg-tools -- stack-diff --snapshots target/stack-snapshots (the summary names an example test of each kind of disagreement); or --record FILE for a record of the stack-diff-snapshots artifact."
            exit 1
          }
      - name: the test suite passed
        if: ${{ !cancelled() && env.TESTS_EXIT != '' }}
        run: |
          if [ "$TESTS_EXIT" != 0 ]; then
            echo "::error::cargo test --workspace exited with $TESTS_EXIT with the replacement log and the combat, settle, layers, costs and stack snapshots on (see that step). Reproduce locally with the same command and variables."
            exit 1
          fi
      - if: failure()
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: replace-compare
          path: target/replace-compare/*.txt
          if-no-files-found: ignore
      - if: failure()
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: combat-diff-snapshots
          path: target/weekly/combat-diff
          if-no-files-found: ignore
      - if: failure()
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: settle-diff-snapshots
          path: target/weekly/settle-diff
          if-no-files-found: ignore
      - if: failure()
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: layers-diff-snapshots
          path: target/weekly/layers-diff
          if-no-files-found: ignore
      - if: failure()
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: costs-diff-snapshots
          path: target/weekly/costs-diff
          if-no-files-found: ignore
      - if: failure()
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: stack-diff-snapshots
          path: target/weekly/stack-diff
          if-no-files-found: ignore
```

# Continuous integration

Three GitHub Actions workflows, in `.github/workflows/`:

| Workflow | When | Jobs | Runner minutes per run | Per month |
|---|---|---|---:|---:|
| `ci.yml` (CI) | every landing on the development branch (through its pull request), every pull request, every push to `main`; by hand once on the default branch | `fmt`, `test` | ~16 | ~4,000 at ~250 runs |
| `nightly.yml` (Nightly) | every night 03:17 UTC, by hand: **only once the file is on the default branch** | `properties`, `random-decks`, `layers-diff`, `fuzz` | ~177 | ~5,300 |
| `every-card.yml` (Every-card sweep) | Sundays 04:23 UTC, by hand: **only once the file is on the default branch** | `sweep` ×4, `structlog`, `tiers` | ~230 | ~1,000 |

About **10,300 runner minutes a month** in all, once all three run. The repository is
public, and GitHub-hosted runners are free for public repositories, so this costs
nothing. (A private repository on the Free plan has 2,000 minutes a month: CI alone would
use them up. It would then need `ci.yml` limited to pull requests that are ready for
review, the nightly runs weekly, and the sweep monthly.)

## Where the workflows run: the default branch

The repository's default branch is `main`, which has not moved since the September 24
data commit; all work lands on the development branch `claude/mtg-rules-engine-lkr27h`,
which has an open pull request into `main` (#1). GitHub's rules for that layout:

* **`ci.yml` runs on every landing.** A push to the development branch updates pull
  request #1, and the `pull_request` event runs the workflow file of the pull request's
  branch: no merge into `main` is needed. This holds while #1 stays open and can be
  merged (GitHub doesn't run `pull_request` workflows for a pull request with merge
  conflicts; `main` is an ancestor of the development branch, so there are none). If #1
  is merged or closed, landings stop being tested until another pull request is open, or
  until `push.branches` in `ci.yml` lists the development branch.
* **`nightly.yml` and `every-card.yml` don't run yet.** GitHub runs scheduled workflows
  from the default branch only, and offers to run a workflow by hand (the "Run workflow"
  button, `gh workflow run`, the `workflow_dispatch` API) only when the file is on the
  default branch. Until these files reach `main`, neither workflow runs at all. Either
  of two repository decisions starts them: merging #1 into `main` (the nightly and weekly
  runs then test `main`, as of its last merge), or making the development branch the
  default branch (Settings, General, Default branch; they then test each night's
  development branch, and `ci.yml` keeps testing landings through #1). Once a file is on
  the default branch, a run by hand can pick any branch. Which of the two (or neither,
  for now) is the user's decision, pending: until it is made, none of the nightly jobs
  (`properties`, `random-decks`, `layers-diff`, `fuzz`) runs, and neither does the weekly
  sweep.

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
every other pull request, on pushes to `main`, and by hand once on the default branch. A
newer run for the same pull request or branch cancels the one it supersedes
(`concurrency`).

| Job | Runs | Timeout | Estimate |
|---|---|---:|---:|
| `fmt` | `cargo fmt --all --check` | 10 min | ~1 min |
| `test` | `cargo build --workspace --all-targets` (benchmarks included: compiled, not run, see docs/BENCHMARKS.md); `cargo test --workspace` (which includes the interpretation-register check `cargo test -p mtg-data`, `manual-check` through its engine test, the protocol v1 corpus, and the check that this document has the workflow files verbatim); `mtg-tools manual-check`, `interpretations --check` (docs/INTERPRETATIONS.md and docs/DECISIONS.md up to date), `rulings-coverage --check` (citations and exemptions consistent) | 120 min | ~15 min: build ~4–6, tests ~7–9, checks under 1, setup ~1 |

Per month: the development branch landed 61 times in the week to December 11
(first-parent commits of `claude/mtg-rules-engine-lkr27h`), so ~250 runs a month, ~4,000
minutes (fewer when superseded runs are cancelled).

## `nightly.yml`: randomized runs

Every night at 03:17 UTC, and by hand (with the number of games as inputs), **only once
the file is on the default branch** (see above; the user's decision, pending). Each job
uses a different seed every night (`github.run_number`; `layers-diff` plays the games of
the seeds S, S + 1, ..., so its S is a million times the run number), so the nights cover
new games; a failure prints the command that reproduces it (`layers-diff` names each
disagreeing state's game seed and uploads the states, each replayed with `mtg-tools
layers-diff --state FILE`). The jobs run in parallel: `properties` and
`random-decks` each build `mtg-sim` in release (~8 min), `layers-diff` builds `mtg-tools`
in release; `fuzz` builds the fuzz targets with nightly Rust (~12 min) and uses
libFuzzer's own random seed.

| Job | Runs | Timeout | Estimate |
|---|---|---:|---:|
| `properties` | `mtg-sim --properties --games 200 --jobs 4` (seat symmetry, snapshots, rollback, determinism, replay: docs/PROPERTIES.md) | 180 min | ~20 min: build ~8, run ~10 s of property time a game × 200 / 4 jobs ≈ 8–11 |
| `random-decks` | `mtg-sim --random-decks --games 2000` | 180 min | ~25–30 min: build ~8, run 0.44 s a game × 2000 ≈ 15–19 |
| `layers-diff` | `mtg-tools layers-diff --stress --games 1000 --seed <run number × 1,000,000> --jobs 2 --quiet --dump target/layers-diff`: the engine's layer system against the clean-room reference `crates/mtg-layers-ref` on 45 stress boards and every priority pass of 1,000 random layer-heavy games (docs/agents/reports/nversion-layers-2.md); fails on a disagreement no registered reading or named harness limit explains, a reference error or a panic; the disagreeing states are uploaded as `layers-diff` | 60 min | ~12 min: build ~8, run 3 (measured here: 2 m 59 s with seed 11, 111,425 game states and the 45 boards, all agreeing; 2 m 52 s with the first night's seed, 1,000,000, 111,767 states, all agreeing) |
| `fuzz` | `cargo +nightly fuzz run` of `oracle`, `protocol`, `game` and `game_fast` (the game target without its property games, about twice the executions a second) for 15, 20, 25 and 40 minutes (game_fast reaches the most coverage a minute, item coverage-fuzz-2), two processes, from the committed seeds (`crates/mtg-fuzz/README.md`); fails on any crash, timeout or out-of-memory input (not on slow-unit reports), uploaded as `fuzz-artifacts` | 180 min | ~112 min: build ~12, run 100 |

Per month: ~177 minutes a night (the fuzz job ~112 of them), ~5,300. The fuzz job starts from the committed seeds each night (no corpus is cached between nights); caching `fuzz/corpus` would let it go deeper.

## `every-card.yml`: the every-card sweep and card tiers

Sundays at 04:23 UTC, and by hand, once on the default branch. The regeneration recipe of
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

## Not in CI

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
`actions/download-artifact` v8.0.2, `Swatinem/rust-cache` v2.9.3. The Rust toolchain is
the runner's `rustup` with `stable` (the project has no `rust-toolchain` file).
Validated with `actionlint` 1.7.12 (with ShellCheck 0.11.0 for the `run` scripts); every command was run locally (the long ones with
fewer games or cards). The workflows haven't run on GitHub yet: their first runs are the
real test.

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
      - run: cargo fmt --all --check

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
    # disagreement no registered reading or named harness limit explains, a reference error
    # or a panic; the disagreeing states are uploaded as `layers-diff`.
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
        run: >-
          cargo run --release -p mtg-tools -- layers-diff --stress --games "$GAMES"
          --seed "$((SEED * 1000000))" --jobs 2 --quiet --dump target/layers-diff
      - if: failure()
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: layers-diff
          path: target/layers-diff

  fuzz:
    name: coverage-guided fuzzing
    # crates/mtg-fuzz/README.md: libFuzzer through cargo-fuzz (nightly), each target from its
    # committed seeds (game_fast reads game's): oracle 15 minutes, protocol 20, game 25,
    # game_fast 40 (the most coverage a minute), going on after a crash; any crash, timeout
    # or out-of-memory input fails the job and is kept as an artifact (slow-unit reports,
    # inputs over 10 s, don't).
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
      - name: fuzz each target
        working-directory: fuzz
        # In fork mode libFuzzer exits with its last job's status, so a crash just before a
        # target's time is up would stop the loop: every target runs, then the step fails
        # if a run failed or left an input in artifacts/.
        run: |
          failed=0
          for t in oracle:900 protocol:1200 game:1500 game_fast:2400; do
            secs=${t#*:}
            t=${t%:*}
            mkdir -p corpus/$t
            seeds=../crates/mtg-fuzz/seeds/${t%_fast}
            cargo +nightly fuzz run --sanitizer none -a $t corpus/$t "$seeds" -- \
              -fork=2 -ignore_crashes=1 -ignore_timeouts=1 -max_total_time="$secs" -timeout=30 \
              -rss_limit_mb=3072 -max_len=4096 || failed=1
          done
          if find artifacts -type f \( -name 'crash-*' -o -name 'timeout-*' -o -name 'oom-*' \) 2>/dev/null | grep -q .; then
            ls -l artifacts/*; failed=1
          fi
          exit $failed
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

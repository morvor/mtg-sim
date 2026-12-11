# Continuous integration

Three GitHub Actions workflows, in `.github/workflows/`:

| Workflow | When | Jobs | Runner minutes per run | Per month |
|---|---|---|---:|---:|
| `ci.yml` (CI) | every push to `main`, every pull request (each push to its branch), by hand | `fmt`, `test` | ~16 | ~4,000 at ~250 runs |
| `nightly.yml` (Nightly) | every night 03:17 UTC, by hand | `properties`, `random-decks` | ~50 | ~1,500 |
| `every-card.yml` (Every-card sweep) | Sundays 04:23 UTC, by hand | `sweep` ×4, `structlog`, `tiers` | ~310 | ~1,350 |

About **7,000 runner minutes a month** in all. The repository is public, and GitHub-hosted
runners are free for public repositories, so this costs nothing. (A private repository on
the Free plan has 2,000 minutes a month: CI alone would use them up. It would then need
`ci.yml` limited to pull requests that are ready for review, the nightly runs weekly, and
the sweep monthly.)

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
15 GB, `CARGO_BUILD_JOBS=2`), at commit `9c57242`:

| Step | Measured |
|---|---:|
| `cargo build --workspace --all-targets`, from scratch (dev profile) | 413 s |
| the same after a change to `mtg-data` (every crate above it rebuilt) | 232 s |
| `cargo test --workspace` (34,799 tests), already built | 394 s |
| `mtg-tools manual-check` / `interpretations --check` / `rulings-coverage --check` (debug build) | 0.4 s / 0.3 s / 2.0 s |
| `cargo build --release -p mtg-sim -p mtg-tools` (dependencies built) | 436 s |
| `mtg-sim --properties --games 10 --jobs 3` (five properties) | 37 s wall, 100 s of property time |
| `mtg-sim --random-decks --games 100` (one thread) | 44 s |
| `mtg-sim --every-card --threads 3 --count 300` (cards 12000–12299) | 129 s |
| `MTG_STRUCTURE_LOG=… cargo test --workspace`, already built | 405 s |
| `mtg-tools verified --fuzz-from …` (compile and round-trip every card), release | 43 s |
| `mtg-tools card-coverage --write …`, release | 51 s |

GitHub's `ubuntu-latest` runner for a public repository has 4 vCPUs and 16 GB; its cores
are assumed as fast as this machine's, give or take 30%. `Swatinem/rust-cache` restores
the dependencies' build (keyed by `Cargo.lock` and the toolchain); the workspace's own
crates, most of the build, are rebuilt on every run. Peak memory while building and
testing with 2 jobs here was 7.3 GB, so the workflows use `CARGO_BUILD_JOBS=3` on the
16 GB runner (the engine crate compiles as one unit, so more jobs mostly help the test
binaries; 4 jobs would risk running out of memory while linking them). Each job also
spends about a minute on checkout (the data files, 36 MB, are in git: no LFS), the
toolchain and the cache.

## `ci.yml`: build and test

Runs on pushes to `main`, on every pull request (each push to a pull request's branch:
the development branch `claude/mtg-rules-engine-lkr27h` is tested through its pull request
into `main`), and by hand. A newer run for the same pull request or branch cancels the one
it supersedes (`concurrency`).

| Job | Runs | Timeout | Estimate |
|---|---|---:|---:|
| `fmt` | `cargo fmt --all --check` | 10 min | ~1 min |
| `test` | `cargo build --workspace --all-targets` (benchmarks included: compiled, not run, see docs/BENCHMARKS.md); `cargo test --workspace` (which includes the interpretation-register check `cargo test -p mtg-data`, `manual-check` through its engine test, and the protocol v1 corpus); `mtg-tools manual-check`, `interpretations --check` (docs/INTERPRETATIONS.md and docs/DECISIONS.md up to date), `rulings-coverage --check` (citations and exemptions consistent) | 120 min | ~15 min: build ~6–7, tests ~7, checks under 1, setup ~1 |

Per month: the development branch landed about 60 times in the last week (first-parent
commits of `claude/mtg-rules-engine-lkr27h`), so ~250 runs a month, ~4,000 minutes (fewer
when superseded runs are cancelled).

## `nightly.yml`: randomized runs

Every night at 03:17 UTC, and by hand (with the number of games as inputs). Each job
uses a different seed every night (`github.run_number`), so the nights cover new games;
a failure prints the command that reproduces it. The two jobs run in parallel, each
building `mtg-sim` in release (~8 min).

| Job | Runs | Timeout | Estimate |
|---|---|---:|---:|
| `properties` | `mtg-sim --properties --games 200 --jobs 4` (seat symmetry, snapshots, rollback, determinism, replay: docs/PROPERTIES.md) | 180 min | ~20 min: build ~8, run ~10 s of property time a game × 200 / 4 jobs ≈ 8–11 |
| `random-decks` | `mtg-sim --random-decks --games 2000` | 180 min | ~25–30 min: build ~8, run 0.44 s a game × 2000 ≈ 15–19 |
| (placeholder) | Coverage-guided fuzzing: the work item coverage-fuzz-1 hasn't landed; the workflow has a commented placeholder job to fill in from the fuzz crate's README when it does. | | |

Per month: ~50 minutes a night, ~1,500.

## `every-card.yml`: the every-card sweep and card tiers

Sundays at 04:23 UTC, and by hand. The regeneration recipe of CLAUDE.md ("Commands") as
jobs; it pushes nothing: the regenerated `docs/verified-cards.tsv` and
`docs/CARD_COVERAGE.md` (and the full sweep report) are the `card-tiers` artifact, kept
30 days, and the job summary shows the tier counts and the diff stat. To adopt them,
download the artifact and commit the two files.

| Job | Runs | Timeout | Estimate |
|---|---|---:|---:|
| `sweep` (matrix of 4) | `mtg-sim --every-card --threads 4 --from 0/8500/17000/25500 --count 8500 --report …`, uploaded as the artifact `every-card-<from>` (a sweep that finds failing cards exits 1; the job carries on, since recording them is the point) | 240 min | ~70 min each: build ~8; 8,500 cards × 1.3 thread-s a card (measured: 300 cards in 129 s on 3 threads) / 4 threads ≈ 46 min, ×1.3 for a slower runner ≈ 60 |
| `structlog` | `MTG_STRUCTURE_LOG=$PWD/target/structlog cargo test --workspace`, uploaded as the artifact `structlog` | 120 min | ~15 min: build ~6–7, tests with the log ~7, setup and upload ~1 |
| `tiers` (after both) | downloads the chunks and the structure log; `mtg-tools verified --logs target/structlog --report target/every-card.tsv --write`; `mtg-tools card-coverage --write docs/CARD_COVERAGE.md`; uploads `card-tiers` | 90 min | ~11 min: release build of `mtg-tools` ~7–8, `verified` ~1, `card-coverage` ~1, setup ~1 |

The chunks run in parallel (a free account runs up to 20 jobs at once), so a sweep takes
about 85 minutes of wall time (the chunks, then `tiers`), well within the 6-hour limit
of a GitHub-hosted job; the whole sweep in one job would take about 4 hours, which is why
there are four chunks. Per month: ~310 minutes a week, ~1,350.

## Not in CI

* Benchmarks: compiled by `ci.yml` (`--all-targets`), not run, since shared runners are
  too noisy to compare timings (docs/BENCHMARKS.md).
* `mtg-tools cr-coverage --check` fails while any rule is uncovered, which is the normal
  state; the coverage reports are regenerated by hand.
* The new-card-set pipeline (`scripts/new-set.sh`, docs/NEW_SET.md): run by hand when a
  set is released; its download steps need network access to Scryfall and Wizards.

## Scheduled runs and the default branch

GitHub runs scheduled workflows from the default branch (`main`) only, and lists a
workflow for running by hand once it is on `main`. Until the workflows reach `main`,
only `ci.yml`'s pull-request runs happen (pull-request runs use the workflow files of
the pull request's branch); after that, the nightly and weekly runs test `main`. To run
them against the development branch, dispatch them with that branch selected
(`gh workflow run nightly.yml --ref claude/mtg-rules-engine-lkr27h`).

## Pinned actions

Every action is pinned to a commit, with its version in a comment:
`actions/checkout` v7.0.1, `actions/upload-artifact` v7.0.2,
`actions/download-artifact` v8.0.2, `Swatinem/rust-cache` v2.9.3. The Rust toolchain is
the runner's `rustup` with `stable` (the project has no `rust-toolchain` file).
Validated with `actionlint` 1.7.12; every command was run locally (the long ones with
fewer games or cards).

## The workflow files

### `.github/workflows/ci.yml`

Build and test.

```yaml
# Build, test and check every push and pull request (docs/CI.md).
name: CI

on:
  # The development branch is tested through its pull request (a push to a branch with an
  # open pull request would otherwise run twice: once for the push, once for the pull
  # request). Any other branch: run it by hand (workflow_dispatch).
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
          # The dependencies' build, keyed by Cargo.lock and the toolchain (the workspace's
          # own crates are rebuilt every run). Saved when the key is new; a pull request's
          # cache is visible to its later runs, main's to every branch.
          shared-key: debug
      - name: cargo build --workspace --all-targets
        # Builds the benchmarks too (they're compiled, not run: shared runners are too
        # noisy to compare timings; docs/BENCHMARKS.md).
        run: cargo build --workspace --all-targets
      - name: cargo test --workspace
        # Includes the interpretation-register check (cargo test -p mtg-data), the
        # manual-ability check and the protocol v1 corpus (crates/mtg-api/tests).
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
# Longer randomized runs, every night and on demand (docs/CI.md).
name: Nightly

on:
  schedule:
    - cron: "17 3 * * *" # 03:17 UTC
  workflow_dispatch:
    inputs:
      property_games:
        description: Games per property (mtg-sim --properties --games N)
        default: "200"
      random_games:
        description: Random-deck games (mtg-sim --random-decks --games N)
        default: "2000"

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
        # a failure prints the command that reproduces it.
        run: >
          cargo run --release -p mtg-sim -- --properties
          --games ${{ inputs.property_games || '200' }} --jobs 4
          --seed ${{ github.run_number }}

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
        # A different seed each night covers new games.
        run: >
          cargo run --release -p mtg-sim -- --random-decks
          --games ${{ inputs.random_games || '2000' }}
          --seed ${{ github.run_number }}

  # Coverage-guided fuzzing (work item coverage-fuzz-1) hasn't landed yet. When it does,
  # add its nightly commands here from its README, for example:
  #
  # fuzz:
  #   name: coverage-guided fuzzing
  #   runs-on: ubuntu-latest
  #   timeout-minutes: 120
  #   steps:
  #     - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
  #     - run: <toolchain and fuzzer install from the fuzz crate's README>
  #     - run: <each fuzz target for a bounded time>
```

### `.github/workflows/every-card.yml`

The every-card sweep.

```yaml
# The every-card sweep and the card tiers it feeds (docs/CI.md, CLAUDE.md "Commands"):
# weekly and on demand. Uploads the regenerated docs/verified-cards.tsv and
# docs/CARD_COVERAGE.md as an artifact; nothing is pushed.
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
        # Exits 1 when some card fails, which is what the report is for: the tier file
        # records the failures, so the job goes on.
        run: |
          set +e
          cargo run --release -p mtg-sim -- --every-card --threads 4 \
            --from ${{ matrix.from }} --count 8500 \
            --report target/every-card-${{ matrix.from }}.tsv
          echo "mtg-sim exited with $?"
          test -s target/every-card-${{ matrix.from }}.tsv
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
            grep -v '^#' docs/verified-cards.tsv | cut -f2 | sort | uniq -c
            echo '```'
          } >> "$GITHUB_STEP_SUMMARY"
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: card-tiers
          path: |
            docs/verified-cards.tsv
            docs/CARD_COVERAGE.md
            target/every-card.tsv
          retention-days: 30
```

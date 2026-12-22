# ci-1 — production engineering: CI, benchmarks, protocol versioning, no panics at the API boundary

Item brief: docs/agents/items/ci-1.md. Implementer's work in the commits `ci-1: …` up to
`6ed3cce`; the workflow files in a commit of their own (landed separately, see the item's
STATUS); the review's fixes after them.

## What was built, and what each part costs

1. **GitHub Actions** (`.github/workflows/`, a verbatim copy and the estimates in
   docs/CI.md, kept in sync by `crates/mtg-data/tests/ci_workflows.rs`):
   * `ci.yml`: `fmt` (`cargo fmt --all --check`, ~1 min) and `test` (`cargo build
     --workspace --all-targets`, `cargo test --workspace`, `mtg-tools manual-check`,
     `interpretations --check`, `rulings-coverage --check`; ~15 min) on every landing
     (through the development branch's pull request #1 into `main`), every other pull
     request and pushes to `main`. ~250 runs a month, ~4,000 runner minutes.
   * `nightly.yml`: `mtg-sim --properties --games 200 --jobs 4` (~20 min) and
     `--random-decks --games 2000` (~25–30 min), a new seed each night; ~1,500 minutes a
     month. The coverage-guided fuzzing job is a commented placeholder (coverage-fuzz-1
     hasn't landed).
   * `every-card.yml`: the sweep as a matrix of four chunks (`--threads 4`, ~50 min each),
     the structure log (~15 min) and the tiers (`verified --write`, `card-coverage
     --write`, uploaded as the `card-tiers` artifact; nothing is pushed; ~11 min), weekly;
     ~230 minutes a run, ~1,000 a month.
   * About 6,500 runner minutes a month, free for a public repository. Swatinem/rust-cache
     caches the dependencies' build; actions are pinned to commits.
   * **Scheduled and manual runs need the files on the default branch** (`main`, which
     hasn't moved since September 24): until #1 is merged or the development branch is
     made the default, `nightly.yml` and `every-card.yml` don't run at all; `ci.yml` runs
     on each landing through #1's `pull_request` events.
2. **Benchmarks** (criterion 0.8 without default features, `crates/mtg-engine/benches/`,
   docs/BENCHMARKS.md): `engine` (~1 min: a random game 143.6 ms; `recompute()` on a
   43-permanent layered board 1.41 ms; `can_pay_cost` of a hybrid cost from 24 sources
   418 µs, unpayable 379 µs; paying it 1.87 ms; combat damage with 10 attackers and 16
   blockers 1.70 ms) and `card_pool` (~5 min: loading the oracle cards 746 ms, compiling
   32,159 cards 26.6 s). Compiled by CI, not run (shared runners are too noisy).
3. **Protocol versioning** (docs/AGENT_PROTOCOL.md, Versioning): one version number,
   raised only by a breaking change (removing, renaming or retyping a field, rejecting an
   answer the version accepts, changing the framing or what an index means); compatible
   changes (new fields, kinds, answer forms) keep it and go in a changelog. Clients ignore
   unknown fields, answer `{"default": true}` to unknown kinds and stop on an unknown
   version; answers need no version but may carry `"version": N`, checked against
   `SUPPORTED_ANSWER_VERSIONS` (`[1]`); a deprecation process keeps the previous version's
   answers accepted for a release. `crates/mtg-api/tests/protocol_v1.rs` keeps a version 1
   corpus (`tests/protocol-v1/`: 24 answers, the doc's examples, a request of each of the
   22 decision kinds) that must keep parsing, with every field the engine sent.
4. **API boundary** (`crates/mtg-api/tests/api_robustness.rs`, 24 tests): see "Panics
   fixed" below.
5. **New-card-set pipeline** (`scripts/new-set.sh`, `scripts/new_set.py`,
   docs/NEW_SET.md, CLAUDE.md "Commands"): downloads the Scryfall bulk data and the CR (or
   `--offline` with files replaced by hand), builds, lists the new card names, diffs the CR
   and runs `cr-coverage`, computes the tiers with the new data (`verified --fuzz-from`),
   sweeps the new cards (`--names`) and writes `target/new-set/REPORT.md` (tiers before and
   after, new cards by tier, tier changes, new rules without tests, removed rules still
   cited). About 9 minutes offline, 7 of them for the structure log when there is none.
   The Scryfall download is untested (api.scryfall.com was blocked here).

## Panics fixed at the API boundary

Each has a test that fails without the fix (the review reverted each fix and saw its test
fail, except the unbounded allocation, which would abort the machine's test run):

* implementer (9): a divide answer whose numbers overflow when summed (a panic in debug
  builds, a wrap-around to a "valid" total in release builds); the same in combat damage
  answers; a decklist count too large to allocate ("capacity overflow"); a session with no
  decks (the game thread panicked and the session ended as if the game had); a starting
  player or first-turn chooser outside the game (the same, in the turn order); `replay`
  with no decks (a panic in the caller's thread); `random_answer` dividing among no
  options (an empty random range) and asking for a number above `i64::MAX - 2` (overflow);
  an answer line without an end (memory grew until the process died: now 16 MiB at most).
* review (4): `random_answer` on a "choose many" request with repeats and no upper bound
  collected up to four billion picks (an allocation that aborts the process) and summed
  costs past `u32::MAX` (a panic); `parse_decklist` capped each line at 10,000 copies but
  not the list, so a few hundred kilobytes of text could ask for gigabytes (now 10,000
  cards in all, `DeckError::TooManyCards`); `hidden::check_game` and `check_start` (the
  hidden-information property checks) panicked on no decks or a starting player outside
  the game.

Other boundary fixes: a line that isn't UTF-8 closed the agent's connection for the rest
of the game (now an invalid answer, asked again); an engine panic in a session's game
thread looked like an ordinary end (`Session::failure()` now says what failed); a session
with more or fewer seats than decks was accepted silently; an optional per-answer timeout
(`ChildTransport::set_timeout`) stops an agent that never answers (off by default); and
(review) a JSON array was accepted as an answer, read field by field in the order of the
Rust struct, so adding `version` silently turned `[null, null, 0]` from `{"index": 0}` into
a version 0: answers must now be JSON objects, as the protocol document always said.

## Review (adversarial reviewer, Dec 11)

Checked: every workflow trigger, job, step and expression against GitHub's documented
semantics; the pinned commits against `git ls-remote` of each action (checkout v7.0.1
and upload-artifact v7.0.2 and download-artifact v8.0.2 are lightweight tags pointing at
the pinned commits; rust-cache v2.9.3 is annotated, pinned to the commit it points to,
correct); the inputs of each action at its pinned commit; rust-cache's key derivation at
its pinned commit; every CLI command of the workflows run here with tiny sizes
(`--properties --games 2 --jobs 4 --seed 5`, `--random-decks --games 5 --seed 5`,
`--every-card --threads 4 --from 25500 --count 40 --report …`, `verified --logs … --report
… --write`, `card-coverage --write …`, the three `mtg-tools` checks in debug); actionlint
1.7.12 on the revised files; the open pull requests and the default branch through the
REST API (#1: `claude/mtg-rules-engine-lkr27h` into `main`, mergeable, `main` 0 commits
ahead). Protocol: the corpus test fails on a renamed request field (`source_name`) and on
a renamed answer field (`indices`), each tried and reverted. API: 12 of the 13 panic
fixes were reverted, in three groups, and each one's test failed (the unbounded
allocation wasn't: it would abort the test run). Benchmarks: the `engine` binary re-run
here on the merged code (`--warm-up-time 1 --measurement-time 3`): 138 ms, 1.34 ms,
416 µs, 348 µs, 1.89 ms and 1.81 ms against the baseline's 143.6 ms, 1.41 ms, 418 µs,
379 µs, 1.87 ms and 1.70 ms, within the noise the document describes.

Problems found and fixed:

* **The weekly sweep could pass a partial sweep.** The sweep step ran `set +e`, printed
  the exit code and then succeeded whenever the report wasn't empty, so a sweep stopped
  early by hung games (which writes a report of the cards done so far and exits 1, like
  an ordinary failing card) would feed a partial report to the tiers job, demoting every
  card it missed (shown here: a 40-card report gives 25 verified cards). `mtg-sim
  --every-card` now exits 2 when it stops early (unit test), and the step fails on any
  exit code but 0 and 1; `scripts/new-set.sh` does the same, and CLAUDE.md's recipe says
  what 2 means.
* **The schedule and the default branch.** docs/CI.md suggested dispatching the nightly
  with `gh workflow run … --ref <development branch>`, which GitHub refuses until the file
  is on the default branch; CLAUDE.md said nightly and weekly runs happen. Rewritten: what
  runs now (`ci.yml` on landings, through #1, while #1 is open and mergeable), what
  doesn't (the scheduled workflows, until `main` has them), and the two repository
  decisions that start them.
* **Cache keys.** `every-card.yml` lacked `RUST_BACKTRACE`, and rust-cache hashes every
  `CARGO_*`/`RUST*` variable into its key, so the weekly jobs could never reuse the CI and
  nightly caches; the variables are now the same everywhere.
* **Estimates.** The every-card estimate counted the minute of pool compilation in each
  card's time (300 cards in 129 s on 3 threads, 1.3 thread-s a card); measured here
  without it, 0.75–0.93 thread-s a card, and the whole sweep's 2.5 hours on 3 threads
  give 0.83: ~50 minutes a chunk, not ~70, ~1,000 minutes a month, not ~1,350; and one
  job would take ~2.5 hours, not ~4.
* Smaller workflow fixes: `workflow_dispatch` inputs are numbers passed through the
  environment (not spliced into the script); the structure log and tier uploads fail when
  empty (`if-no-files-found: error`); the summary's tier counts no longer count the header.
* **land.sh** classified an HTTP 403 ("unable to access …: The requested URL returned
  error: 403", "RPC failed; HTTP 403") as network trouble, because "unable to access" and
  "RPC failed" were network words: a permission refusal would have looped through 12
  rounds of build and tests (over an hour) instead of exiting 5. Refusals (rejected refs,
  "denied", "refusing to allow", GH0xx errors, HTTP 4xx but 408 and 429) are now checked
  first; tested on 19 sample messages (workflow scope for OAuth and GitHub Apps, protected
  branch, rule violations, large files, 403 three ways, DNS, reset, TLS, timeouts, 429,
  502, fetch first, non-fast-forward, empty, unknown). The message after retries no
  longer says origin moved when it didn't. Success and moved-origin paths unchanged.
* **API**: the four panics and the JSON-array answers above; the reader thread's spawn
  failure left the agent process running (now killed); `set_timeout`'s documentation says
  what stopping kills (the process started: an agent under `sh -c`, which forks it, should
  `exec`).
* **Tests** (3 errors): the timeout test's `sh -c "sleep 30"` left an orphaned `sleep`
  holding the test binary's stderr for 30 seconds after the test (now `exec sleep 30`);
  the divide test's "wraps around to exactly 3" case was rejected by the
  minimum-per-recipient check before the sum, so it tested nothing about overflow (now
  three recipients, `[i64::MAX, i64::MAX, 5]`, which does wrap to 3); the overlong-line
  test passed without the length cap, its long line being invalid JSON anyway (now a
  valid answer padded with spaces past the limit, which the default 16 MiB limit
  accepts).
* **new-set.sh**: downloads went to `data/.download` and replaced each data file as it
  arrived (a failed second download left the data half new): now staged in
  `target/new-set/download/` and moved in once all are in; a bulk-data type merely
  containing "tag" (an art-tag file, say) would have been saved as the oracle tags (now
  `oracle_tags` or a type naming both); the script refuses to download over uncommitted
  changes in the data directory (`--force` to overwrite); `--offline` rewrote both
  manifests even with no file changed (now only when one did); relative `--data-dir`,
  `--prev-data`, `--logs` and `--out` were taken relative to the repository instead of the
  current directory; an option without its value failed on an unbound variable (now a
  usage error). The offline path was run here end to end with a simulated new set (five
  cards removed from the previous data).

Not changed: the protocol corpus and policy (coherent; the code matches the document);
the benchmarks (each timed closure holds what its name says: `recompute()` always
recomputes, the combat bench clones the game outside the timing and runs both damage steps
with their priority passes, state-based actions and triggers); the reader thread (no leak
or deadlock for agents that exit: it ends at end of file, when the process is stopped, or
when the transport is dropped; a well-behaved agent sees no difference).

## Remaining gaps

* The workflows have never run on GitHub; their first runs are the real test. The nightly
  and weekly ones need the files on the default branch (a repository decision: merge #1
  or make the development branch the default).
* The coverage-guided fuzzing job is a placeholder until coverage-fuzz-1 lands.
* The Scryfall download of `new-set.sh` is untested (blocked here); oracle tags have no
  documented bulk download and are refreshed by hand.
* `ChildTransport::set_timeout` is off by default and kills only the process it started.
* A newer CR (November 6, 2026) renumbers most of rules 712–732 (meld moves to a new
  713): adopting it means renumbering about 116 test citations first (implementer's
  finding, from the new-set dry run).

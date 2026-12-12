# harness-robustness-1: make the comparison harnesses and the fuzz setup survive crashes and hangs

WHY (user approved idea 7, Dec 10): the clean-room comparisons now run nightly and weekly (ci-2..ci-4). Their reviews
listed ways a single bad record or hung game hides everything else (docs/agents/items/ci-4.md STATUS, its report;
coverage-fuzz-2's "LEFT", docs/agents/items/coverage-fuzz-2.md).

## Work
1. `settle-diff`, `layers-diff`, `combat-diff` (and `mtg-replace-compare` if the same holds) `--snapshots`: catch a panic
   per record (catch_unwind), count and dump it, and still print the summary and exit non-zero.
2. Recorders (settle_export, layers_export, combat_export): serialize each record to a String and write it in one call
   (as replace_log does) so a crashed test leaves no truncated line; settle_export's json! deep-copies the steps — move
   them; clear the thread's pending record after a caught panic mid-check (no stale record leaks into the next test).
3. layers-diff snapshot labels: unique per board (several boards from one test no longer overwrite each other's dump).
4. Nightly diffs (layers/combat/settle `--games`): a per-game wall-clock guard (configurable, default generous) that
   reports the game as HANG with its seed, dumps it and continues, instead of hitting the job timeout with no artifacts.
5. Public `Game` entry points still unguarded against nonexistent ids (coverage-fuzz-2: cast_options, can_begin_cast,
   permitted_cards): return the same Illegal/empty result as check_actor_and_object, with a test in
   tests/properties/malformed_answers.rs.
6. Nightly fuzz: cache the corpus between nights (actions/cache with a pinned version, keyed per target, restore-keys
   for the newest) so campaigns go deeper; keep the 180-min job timeout. Validate workflows (actionlint + ShellCheck),
   update docs/CI.md. Don't change the default branch, merge PR #1 or change repository settings.
Each fix with a test that fails without it (a doctored record, a panicking stub, a sleeping game behind a test flag).
Report: what changed, tests, measured overhead. Effort high; reviewer at max. Merge the branch before landing.
`cargo test --workspace` passes; yield row; notify.

STATUS (Dec 11): done. (1) `settle-diff`, `layers-diff`, `combat-diff --snapshots`: each record's comparison runs
under `catch_unwind` (`crates/mtg-tools/src/record_guard.rs`; `snapshots_with` in each harness takes the comparison
as a parameter): a panic is an error of the run (`comparison panicked (<label>): <message>`, so the run exits 1 after
printing its summary), dumped as `panic_<label>.json`, and the other records are still compared.
`mtg-replace-compare logs`: the same per group (`Summary::compare_guarded`, "comparisons that panicked", exit 1 after
the summary; under `scripts/replace_compare.sh`'s `pipefail` a failing source still ends the script, as before).
(2) Recorders: `crates/mtg-engine/src/record_file.rs` serializes a record whole and writes it with one `write_all`
(the three `write_line`s used `writeln!(f, "{value}")`, which writes a `Value` token by token); the settle record
moves its steps into the record (`json!` serialized a deep copy); `settle_export::begin` returns a `Started` guard
whose drop (a panic unwinding through the settle loop) closes its record, so none stays open on the thread
(`settle_export::is_recording`). The combat recorder needed no change: its pending attack/damage records are replaced
at the next declaration and `start` resets it per game. (3) `layers-diff --snapshots` labels: a test's second and
later boards are `<test> #2`, `#3` (the first keeps the plain name, so existing labels don't change). (4)
`--game-timeout SECS` (default 300) for the three harnesses' `--games` (`crates/mtg-tools/src/game_guard.rs`): each
game on a thread of its own, its worker waiting at most that long; then a `HANG: game N ...` line (seed, last
decision, reproduce command), `hang_seed_N.json` in `--dump`, one error key counting the hangs, exit 1, and the run
goes on. A thread can't be killed: the hung one is left behind, and the agents (wrapped in `Watched`) unwind the game
at its next decision once the guard gave up (a slow game's thread ends; one stuck inside one engine call keeps a core
until the process exits). A cooperative deadline alone wouldn't catch the hangs met so far (inside one call).
Test-only switch: `MTG_DIFF_TEST_HANG_SEEDS=<seeds>` (games sleep at their first decision). Nightly: the three jobs
pass `--game-timeout 300`. (5) `cast_options` and `can_begin_cast` return nothing / false when
`check_actor_and_object` refuses, `permitted_cards` nothing for an absent player. (6) Nightly fuzz: each target's
corpus cached (`actions/cache/restore` + `save` v6.1.0, pinned to `55cc8345…`, a lightweight tag; key
`fuzz-corpus-<target>-<run id>-<attempt>`, restore prefix per target; saved after a failing night too), cut before
fuzzing to its newest inputs (oracle 10,000, protocol 2,000, game 2,500, game_fast 8,000) since libFuzzer replays the
whole corpus within the target's minutes; 180-min timeout kept. docs/CI.md (tables, cache, pins, verbatim copy) and
crates/mtg-fuzz/README.md updated.
Tests (each fails with its fix reverted, checked): `record_guard::tests::a_panicking_record_is_counted_and_the_other_records_are_compared`
and `several_boards_of_one_test_have_labels_of_their_own` (mtg-tools), `game_guard::tests::a_hung_game_is_reported_and_the_run_goes_on`
(hangs without the timeout), `record_file::tests::a_crash_while_writing_leaves_no_truncated_record` (engine unit),
`properties/recorders.rs` (a decision panicking mid-check of the legend rule), `malformed_answers::casting_queries_refuse_what_doesnt_exist`
(each of the three guards reverted alone fails it), mtg-replace-compare `harness.rs::a_comparison_that_panics_is_counted_and_the_run_goes_on`.
Equivalence, before (17189561) and after, same machine: `cargo test -p mtg-engine` with the three snapshot variables
35,065 → 35,068 passing (the 3 new tests), test time 350 → 330 s (sum of the binaries; noise); records and their
sorted-content SHA-256 identical (settle 46,755 lines `9ffedd8a…`, layers 18,832 `7220bd25…`, combat 23,230
`d3e595ab…`); `settle-diff`/`layers-diff`/`combat-diff --snapshots` summaries identical (46,755 loops / 18,569 boards
/ 22,819 records agreeing), 9.9/4.1/11.4 s → 10.0/4.2/11.8 s. Nightly commands, seed 1,000,000 (settle 40 games, layers
100, combat 100, with the stress boards or scenarios): summaries identical, 111/47/26 s → 114/44/23 s. At the nightly
sizes after: layers 1,000 games 271 s (slowest game 8.3 s), settle 300 games 139 s (2.2 s), combat 1,000 games 60 s
(0.4 s), all agreeing. CLI stub runs with two hung seeds (each harness, `--games 6 --game-timeout 3`): both HANG
lines, two dumps, the other games compared, exit 1. Workflows: actionlint 1.7.12 + ShellCheck 0.11.0 clean (the
fuzz step's three unquoted-variable infos fixed); the fuzz step stub-run (3,000 inputs pruned to the newest 2,500,
every target run after a failing one, exit 1 kept), and the three diff steps with a stub `cargo` (seed 7 → 7,000,000,
`--game-timeout 300` passed, the `::error::` line and exit 1 on failure, exit 0 otherwise). After merging the branch (nversion-combat-3's combat-diff `Setup` and combat export,
mana-solver-x-color-hang, verified-gap-2): `cargo test --workspace` 36,062 passing; upstream's and the merged
`mtg-tools` give identical summaries for `combat-diff --scenarios --games 100`, `--games 40 --2hg --brawl --mix
requirements`, `--games 40 --players 4`, `settle-diff --stress --games 40`, `layers-diff --stress --games 100` and
`combat-diff --snapshots` of the merged suite's 23,651 records (23,602 compared, all agreeing); the combat recorder's
only change here is the writer, whose bytes are `Value`'s `Display` (`serde_json::to_writer`, compact) in one call.
Left: the cache and the guard haven't run on GitHub (scheduled
workflows run only on the default branch); the corpus caps are estimates to check against the first nights' logs; a
game stuck inside one engine call keeps its thread (and a core) until the run ends.

## Review (Dec 11)

Checked: the settle record's `Started` guard (dropped normally after `end`, or while unwinding:
it truncates the thread's record stack to its own depth, so a nested settle that unwinds inside
an outer one leaves the outer record alone, and `end` truncates to its depth before popping);
`write_record`'s bytes are `Value`'s `Display` (`to_string` and `Display` both use the compact
formatter), one `write_all` under the same per-process lock on the same append-mode
`<kind>-<pid>.jsonl`; the settle record's fields keep `json!`'s insertion order; the casting
guards change nothing for a live object in any zone (`check_actor_and_object` refuses only an
absent player, an id past the objects and an object that changed zones), and the engine's
own callers pass cards they just listed, checked or are casting; `Watched` forwards both
`Agent` methods; the guard's unwinding uses `resume_unwind` (no panic hook, no output) and is
caught by the game's own `catch_unwind`, its result dropped; a game finishing at the deadline
is a HANG or a result, never both (the receiver is gone); the pinned `actions/cache` commit is the `v6.1.0` (and `v6`) tag's,
`restore/action.yml` and `save/action.yml` exist there (node24), and its tar extraction keeps
file times (no `-m`; `--posix` archives keep them to the nanosecond), so the pruning's "newest"
holds after a restore. Each fix's test reverted against its fix fails (record_file,
recorders, the casting test with each guard reverted alone: `cast_options` and
`can_begin_cast` also answered for an object that had changed zones, `Ok(false)`, not only
panicked).

The review fixed:

- The HANG line's (and `hang_seed_N.json`'s) reproduce command named only the seed: a
  `combat-diff --2hg --brawl` or `settle-diff --variant planechase` game replayed as a
  different game. It now carries the options that shape a game (`--turns`, `--variant`;
  `--players` or `--2hg`, `--mix`, `--brawl`).
- A bug hanging many games still ran the job into its timeout with no summary: each HANG
  holds a worker for `--game-timeout`, and each game stuck in one engine call keeps a core
  busy until the process exits. After 3 HANGs (`game_guard::MAX_HANGS`) a run starts no more
  games: a `STOPPED:` line, and the games left are an error ("games not played").
- A game panicking outside the harness's own checks was reported as "LOST: its thread ended
  without a result": now a `PANIC:` line and an error with the panic's message and the
  reproduce command.
- A game the guard gave up on was still compared once its agents unwound it (settle-diff and
  combat-diff compare a game's records after it), possibly writing dumps no summary counted:
  the three harnesses compare no more of a stopped game and return nothing for it
  (`Progress::stopped`; no test: one would build the harnesses' card pools, minutes in a
  debug build).
- Nightly fuzz: the corpus pruning split names on whitespace and failed the step (xargs,
  under `bash -e`) on a quote in a name; it is NUL-delimited now (stub-run: 3,000 inputs cut
  to the newest 2,500, names with spaces, quotes and newlines pruned right, every target run
  after a failing one, exit 1 kept, the newest input kept the next night).
- Tests: `game_guard::tests::after_max_hangs_no_more_games_start` (also the reproduce command
  in a hang's dump) and `a_game_that_panics_is_an_error_with_its_message`, each failing with
  its fix reverted.
- A test error found by the review's `layers-diff --snapshots` of the merged suite (the one
  disagreement of 18,680 boards, labelled `#64` now that a test's boards are numbered):
  mana-solver-x-color-hang's
  `r107_003a_x_of_colors_payment_search::the_planned_payment_of_an_x_of_colors_is_found_whenever_one_exists`
  set Gauntlet of Power's chosen color directly after placing it, which leaves the computed
  characteristics stale (placing recomputes, a direct field write doesn't set `dirty`): a
  green Avacyn's Pilgrim stayed 1/1 under a Gauntlet naming green, where the reference
  (rightly) had 2/2. The test (and its `white_gauntlet` helper) now recomputes after setting
  the color, as the game does when the color is chosen; its 76 boards agree, and its
  assertions (planner against brute force) are unchanged. Not an engine bug: in a game the
  color is chosen as the Gauntlet enters.

Measured by the review on the final tree (merged with origin at 39ce7dbb), same machine:
`cargo test -p mtg-engine` with the three snapshot variables, 35,136 tests passing (test
time 319 s; 6 min 31 s with the build), records settle 46,878, layers 18,943, combat 23,632
lines, every line whole JSON (the merged items' tests add to the implementer's pre-merge
counts; their post-merge combat count was 23,651, the properties binary's records are the
same run to run); `--snapshots`: settle 46,878 loops all agreeing (10.1 s), combat 23,583
records all agreeing (13.5 s), layers 18,680 boards, 18,679 agreeing (3.9 s), the one the
stale test board above (with the test fixed its 76 boards agree). The nightly commands at
seed 1,000,000 and the nightly sizes: combat 136 scenario and 15,651 game records agreeing,
57.7 s (slowest game 0.4 s); settle 37 stress-board and 2,257 game loops agreeing, 135.6 s
(slowest 2.2 s); layers 50 stress-board and 193,693 game states agreeing, 265.2 s (slowest
8.0 s; the implementer's pre-merge run had 193,683). The guard from the command line with
the hang switch: `layers-diff --games 6` with 2 hung seeds: two HANG lines (`--turns 12` in
their replay commands), two dumps, exit 1; `combat-diff --2hg --brawl --games 10 --jobs 1`
with 4 hung seeds: three HANG lines (`--2hg --brawl --turns 14`), `STOPPED` with 6 of 10 not
played, exit 1; `settle-diff --variant planechase`: its HANG line with `--turns 12 --variant
planechase`. Game 21's replay command gives the run's 20 compared records (the seed-only
command plays another game: 18).

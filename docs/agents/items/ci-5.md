# ci-5: scheduled jobs for the costs comparison and the multiplayer combat configs; formatting coverage

WHY (user approved idea 7, Dec 10): nversion-costs-2 (2fedc8dee; docs/agents/reports/nversion-costs-2.md, "Nightly CI
recommendation" and Review "CI") recommends `costs-diff` nightly and its snapshot pass weekly, after adding
harness-robustness-1's game guard to `costs-diff --games`. nversion-combat-3 (8dd7b8337) added multiplayer, Two-Headed
Giant and requirement-mix configs to combat-diff that no job runs. verified-gap-2 found `cargo fmt --check` doesn't reach
tests/cards/ (build.rs includes those files, so rustfmt never sees them).

## Work
1. `costs-diff --games`: add the per-game wall-clock guard (`--game-timeout`, crates/mtg-tools/src/game_guard.rs, as the
   other diffs do since harness-robustness-1) with a test.
2. Nightly (nightly.yml): `costs-diff --games 1000 --seed "$((run_number * 1000000))" --jobs 2 --quiet --dump
   target/costs-diff --game-timeout 300` (~70 s); and the combat-diff multiplayer configs nversion-combat-3 added (pick a
   rotation or a small count of each so the nightly total stays reasonable; measure). Dumps uploaded on failure,
   reproduce hints in the error line.
3. Weekly `references` job: add MTG_COSTS_SNAPSHOT to its single test-suite run and a `costs-diff --snapshots` step
   (fail first if no record was written). Re-measure the job (time, peak disk) under its 180-min timeout.
4. Formatting: make CI's `cargo fmt --check` cover every Rust file build.rs includes (tests/cards/ and any other such
   directory) — e.g. a script that runs `rustfmt --check --edition 2021` on them, or a mod-tree change that rustfmt
   follows; run it once over the tree and format what it finds in its own commit (formatting only).
5. If nversion-settle-3 has landed and recommends jobs for new configs, add them the same way; otherwise list them in
   docs/CI.md's "Not in CI".
6. Validate (actionlint + ShellCheck; stub-run edited steps), update docs/CI.md (tables, totals, reproduce commands). The
   scheduled workflows only run on the default branch: the user's decision, pending; don't change the default branch,
   merge PR #1 or change repository settings.
Report: jobs added/changed (command, schedule, measured time and disk), the formatting change, validation, what's left.
Effort high; reviewer at max on the workflow diff. Merge the branch before landing (cr-update-2026-11 is renumbering
citations in parallel: merge carefully). `cargo test --workspace` passes; yield row; notify.

STATUS (Dec 12): done. (1) `costs-diff --games` plays each game under the per-game wall-clock guard (`--game-timeout`,
default 300; agents wrapped in `Watched`, a stopped game not compared; HANG line, `hang_seed_N.json` with the replay
command, exit 1), test `costs_diff::games::tests::a_hung_costs_game_is_reported_and_the_run_goes_on` (fails without the
guard; the unit tests use a 14-card pool, `TEST_CARDS`, 10.7 s). Same report before/after at seed 1,000,000; 88–108 s
either way. (2) nightly.yml: `costs-diff` job (`--games 1000 --seed <run × 1,000,000> --jobs 2 --quiet --dump
target/costs-diff --game-timeout 300`, input `costs_games`, ~11 runner min); the combat-diff job also runs the six
configurations of nversion-combat-3 (`--players 3`, `--players 4`, `--2hg`, `--mix requirements --brawl` alone, with
`--players 4` and with `--2hg`), 200 games each (input `combat_variant_games`), 368 s measured, all agreeing; job
timeout 150 min (seven guarded runs). (3) weekly.yml `references`: MTG_COSTS_SNAPSHOT on the suite, then
`costs-diff --snapshots` (fails first with no record), `costs-diff-snapshots` artifact; measured from an empty target/
≈46 min (builds 607 + 448 s, suite 656 s, replace script 484 s, combat/settle/layers 16/10/4 s, costs 529 s), peak
11.0 GB under target/, costs records 134 MB; everything agrees (costs 49,548 records). (4) `scripts/fmt.sh [--check]`:
rustfmt over every Rust file git knows of; ci.yml's fmt job and land.sh run the check; the 2,185 files cargo fmt never
reached (src/kw, src/kwa, src/oracle/patterns, tests/*) formatted in their own commit (717dc3953; coverage tools'
outputs identical). (5) nversion-settle-3 landed during the work: no new runs recommended, no new settle-diff options (docs/CI.md "Not in CI" says so, with nversion-stack-2's coming stack-diff). (6) actionlint 1.7.12 +
ShellCheck 0.11.0 clean; stub runs of every edited step (review).
FOUND (for triage, not fixed here): costs-diff at the first night's seed fails, game 1,000,674 records 9 and 12
(Sarevok's Tome, `paid`: the auto-payer tapped Victory Chimes, "a player of your choice adds {C}", the random agent
chose the opponent, and the payment failed with {R}{B}{B} floating and an untapped Mountain left; engine payment bug or a
choice the harness should leave uncompared): `mtg-tools costs-diff --games 1 --seed 1000674`. combat-diff
`--2hg --mix requirements --brawl` game 1,000,235 record 23 (beyond the nightly 200 games): engine says Funnel-Web
Recluse attacking alone is illegal, the reference legal (Phyrexian Marauder's attack cost, magnet counters):
`combat-diff --games 1 --seed 1000235 --2hg --mix requirements --brawl`.
LEFT: the scheduled workflows wait for the default-branch decision; branches started before ci-5 land with their old
land.sh (no fmt check) until they merge it, and the formatting commit conflicts with in-flight test edits (take the
other side for files in 717dc3953, then scripts/fmt.sh).

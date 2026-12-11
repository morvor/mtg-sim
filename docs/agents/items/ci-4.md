# ci-4: scheduled jobs for the settle comparison and the layer snapshots

WHY (user approved idea 7, Dec 10): nversion-settle-2 (dbac7c6; docs/agents/reports/nversion-settle-2.md "NIGHTLY")
recommends a nightly `settle-diff` over random games and a weekly pass over the engine test suite;
nversion-layers-2 recommended a weekly `layers-diff --snapshots` pass over the test suite. ci-3 (0e98b89) built the
weekly `references` job (one test-suite run with several recorders) these can join.

## Work
1. Read docs/CI.md, .github/workflows/{nightly,weekly}.yml, docs/agents/items/ci-3.md and the two reports' recommendations.
2. Nightly: `cargo run --release -p mtg-tools -- settle-diff --stress --games 300 --seed "$((run_number * 1000000))"
   --jobs 2 --quiet --dump target/settle-diff` (~2–3 min), dump uploaded on failure, reproduce hint in the error line.
3. Weekly `references` job: add MTG_SETTLE_SNAPSHOT and MTG_LAYERS_SNAPSHOT to its single test-suite run (check the
   recorders coexist: memory, disk, per-pid files), then `settle-diff --snapshots` and `layers-diff --snapshots` (each
   failing first if no record was written, as ci-3 did for combat). Measure the job again (time, peak disk) and keep it
   under its 180-min timeout.
4. Validate (actionlint + ShellCheck), stub-test edited steps, update docs/CI.md (tables, totals, reproduce commands,
   "Not in CI" list). The scheduled workflows run only once on the default branch: the user's decision, pending; don't
   change the default branch, merge PR #1 or change repository settings.
5. If the weekly job's replace comparison still fails on ci-3's 8 disagreements and they haven't been triaged by then,
   leave it as is (replace-triage-1 owns them); say so in the report.
Report: jobs added/changed (command, schedule, measured time and disk), validation, what's left. Effort high; reviewer at
max on the workflow diff. Merge the branch before landing. `cargo test --workspace` passes; yield row; notify.

STATUS (Dec 11): done. Nightly (`nightly.yml`): `settle-diff` job, `mtg-tools settle-diff --stress --games N --seed <run
number × 1,000,000> --jobs 2 --quiet --dump target/settle-diff` (N from the new `settle_games` input, 300 on schedule),
dump uploaded on failure, reproduce hint in the error line; measured here 162 s with the first night's seed (37 stress
loops, 2,263 game loops, all agreeing); ~12 runner minutes a night. Weekly (`weekly.yml`, `references`): the one test
run adds MTG_SETTLE_SNAPSHOT and MTG_LAYERS_SNAPSHOT (directories of their own), then `settle-diff --snapshots` and
`layers-diff --snapshots`, each failing first if no record was written, disagreeing records uploaded; measured from an
empty target/ ≈28.5 min (release 507 s, test build 375 s, suite 488 s, replace script 309 s, combat/settle/layers 13/10/5
s), peak 10.4 GB under target/ (settle records 484 MB, layers 105 MB); after merging nversion-replacement-3 (1ec6e0b:
its third game source) again: suite 546 s, script 587 s, comparisons 27 s, ≈34 min with the builds, peak 10.7 GB. At
05bfe35 the replacement comparison still failed on ci-3's 8 corpus-deck disagreements; nversion-replacement-3 triaged and
fixed them, and at 1ec6e0b the whole job passes (0 to triage; settle 46,879 loops, layers 18,546 boards, combat 22,736
records agree; 35,748 tests pass). Validation:
actionlint 1.7.12 + ShellCheck 0.11.0, stub runs of every edited step (implementer and review). Left: harness robustness
follow-ups in docs/agents/yield.tsv's ci-4 note; the scheduled workflows wait for the default-branch decision.

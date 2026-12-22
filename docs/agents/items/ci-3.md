# ci-3: CI jobs for the comparison harnesses the clean-room references recommend

WHY (user approved idea 7, Dec 10): the clean-room references only keep catching regressions if they run on a
schedule. nversion-replacement-2 and nversion-combat-2 each recommend jobs (reports in docs/agents/reports/).

## Work
1. Read docs/CI.md, .github/workflows/{ci,nightly,every-card}.yml, docs/agents/items/ci-2.md, and the "nightly"/
   "weekly" recommendations in docs/agents/reports/nversion-replacement-2.md and nversion-combat-2.md.
2. Nightly (nightly.yml): `combat-diff --scenarios --games 1000 --seed <run-seeded, a million apart as ci-2 did for
   layers-diff> --jobs 2 --quiet --dump target/combat-diff`, dump uploaded on failure (measured ~80 s for the games).
3. Weekly (a new workflow file, or a weekly schedule in an existing one): `scripts/replace_compare.sh` (~1 hour) and the
   combat snapshot pass (`MTG_COMBAT_SNAPSHOT=<dir> cargo test --workspace --no-fail-fast`, then `combat-diff --snapshots
   <dir>`). If both need the engine test suite run with a log/snapshot variable, run the suite once with both set if the
   harnesses allow it. Mind GitHub's 6-hour job limit and the disk the logs take (replace log ~2 GB).
4. Each job exits non-zero on any unexplained disagreement, and its failure output says how to reproduce locally.
5. Measure every new job locally once (time, disk), validate the workflow files (actionlint + ShellCheck as ci-2 did),
   update docs/CI.md (job table, monthly minute estimate, how to reproduce). The nightly/weekly workflows only run once
   they're on the default branch: that is the user's decision, pending; don't change the default branch or merge PR #1.
6. If nversion-settle-2 has landed by then and recommends a scheduled job for its harness, add it the same way;
   otherwise leave a line in docs/CI.md's "pending" list.
Report: jobs added (command, schedule, measured time), validation, anything left. Effort high. Merge the branch before
landing. `cargo test --workspace` passes; yield row; notify.

STATUS (review, Dec 11): done. Nightly (`nightly.yml`): `combat-diff` job, `mtg-tools combat-diff --scenarios --games N
--seed <run number × 1,000,000> --jobs 2 --quiet --dump target/combat-diff` (N from the new `combat_games` input, 1000
on schedule), dump uploaded on failure, the failure message names the reproduce commands; measured here 91 s with the
first night's seed (136 scenario records and 15,574 game records, all agreeing); ~12 runner minutes a night. Weekly (new
`weekly.yml`, Saturdays 05:41 UTC, job `references`): the test suite run once with `MTG_REPLACE_LOG` and
`MTG_COMBAT_SNAPSHOT` both set (the recorders are independent; the combat one only on the test step, since outside a
`TestGame` its records stay in memory), then `scripts/replace_compare.sh` on that log (new `REPLACE_COMPARE_TESTS_LOG`
option: skips the script's own `cargo test -p mtg-engine`; unchanged without it), then `combat-diff --snapshots` (the
step fails if no record was written); both comparisons run, and the job fails if either did or a test failed; measured
here ≈37 min from an empty target/ (release build 666 s, test build 577 s, the suite with both logs 553 s, the script
404 s, combat 17 s), ~10 GB peak under target/ (test build deleted before the games' 2 GB of logs); ~220 runner minutes
a month. Validation: actionlint 1.7.12 + ShellCheck 0.11.0 on all four workflows and ShellCheck on the script; the
review stub-tested every edited step under `bash -e`. docs/CI.md: job tables, measurements, monthly total ~10,400,
reproduce instructions, verbatim copies. FIRST RUN FAILS: the corpus-deck games of `scripts/replace_compare.sh` (seed 1,
300 games) have 8 disagreements to triage (Worship keeping life our side lost ×3; Essence of the Wild with Clone or
Phyrexian Metamorph ×2; Kalitas, Traitor of Ghet with Leyline of the Void / Doubling Season ×3); everything else agrees
(tests' log 2,024 compared, 0 to triage; combat snapshots 22,624 agree). They need the replacement comparison's triage
(nversion-replacement-3 or a follow-up); `scripts/replace_compare.sh` reproduces them. Left: settle-diff (nversion-
settle-2 not landed) and nversion-layers-2's weekly `layers-diff --snapshots` pass are in docs/CI.md's "Not in CI";
the weekly job uses the `debug` cache (restored on a scheduled run only if saved on the default branch); the
nightly/weekly workflows wait for the default-branch decision.

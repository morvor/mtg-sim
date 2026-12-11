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

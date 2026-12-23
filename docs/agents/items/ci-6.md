# ci-6: the stack comparison in CI, and the scheduled runs

1. Add `stack-diff` to nightly.yml and its snapshots to weekly.yml, with the commands in `docs/agents/reports/nversion-stack-2.md` ("CI"); measure them; update
   docs/CI.md (and the test that checks it) as ci-4 and ci-5 did.
2. The workflow files have been on the default branch (`main`) since Dec 22, 23:46 UTC, but no `schedule` run had started by Dec 23, 05:40 (nightly is due 03:17 UTC). Check
   with `gh api 'repos/morvor/mtg-sim/actions/runs?event=schedule'`; if the files or their cron lines are at fault, fix them; if GitHub simply hasn't started
   them, say so. Look at any scheduled run that did finish and list its failures by cause (costs-diff seed 1000674 is diff-triage-1's).
3. Don't change repository settings or the default branch, and don't merge pull requests.
Reviewer at effort max. Yield row; notify.

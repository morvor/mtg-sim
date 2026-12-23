# ci-6: the stack comparison in CI, and the scheduled runs

1. Add `stack-diff` to nightly.yml and its snapshots to weekly.yml, with the commands in `docs/agents/reports/nversion-stack-2.md` ("CI"); measure them; update
   docs/CI.md (and the test that checks it) as ci-4 and ci-5 did.
2. The workflow files have been on the default branch (`main`) since Dec 22, 23:46 UTC, but no `schedule` run had started by Dec 23, 05:40 (nightly is due 03:17 UTC). Check
   with `gh api 'repos/morvor/mtg-sim/actions/runs?event=schedule'`; if the files or their cron lines are at fault, fix them; if GitHub simply hasn't started
   them, say so. Look at any scheduled run that did finish and list its failures by cause (costs-diff seed 1000674 is diff-triage-1's).
3. Don't change repository settings or the default branch, and don't merge pull requests.
Reviewer at effort max. Yield row; notify.

STATUS (Dec 23): done. (1) nightly.yml: `stack-diff` job (`--scenarios --games 1000 --seed <run × 1,000,000> --jobs 2
--game-timeout 300 --quiet --dump target/stack-diff`, input `stack_games`, 60-min timeout): 78 s with the first night's
seed, 0 disagreements; ~10 runner min. weekly.yml `references`: MTG_STACK_SNAPSHOT on the suite, then `stack-diff --snapshots`
(fails first with no record), `stack-diff-snapshots` artifact: 76,701 records (422 MB), all agreeing, compared in 9 s; the whole
job 55 min here (~60 estimated). The six recorders and both builds took target/ to 12.2 GB of the runner's 14, so the release
build now comes after the test build is deleted (~10.7 GB). (2) No scheduled run by Dec 23, 07:39 UTC, and the files aren't at
fault (docs/CI.md, "Where the workflows run"). (3) No setting, branch or pull request changed.
FOUND: `settle-diff --snapshots` had 1 disagreement of 46,077 loops, a test nversion-replacement-4 added after ci-5's run:
umbra armor and a Kalitas exile in one check, a harness limit (the engine is right; the reference models neither). `known.rs`
now recognizes the two together. Review: the rule for a replaced destruction it rested on (any move of an attached or
enchanted permanent) also explained away engine bugs planted in such a check, such as the Aura staying or the creature
destroyed too; it is now the exact shape, one Aura moved for each permanent kept, with three tests.
LEFT: the scheduled runs use `main`: the user merges #4 to bring stack-diff, the settle-diff fix and any engine fix there.
Beside umbra armor alone, `settle-diff` still puts any difference of triggers down to it (`explain` in `known.rs`): an
ability that shouldn't have triggered in such a loop isn't reported.
costs-diff seed 1000674 is diff-triage-1's. CLAUDE.md's CI paragraph still says the scheduled runs wait for the default
branch, and its commands don't list `stack-diff`.

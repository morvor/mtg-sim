# replace-ref-update: bring the clean-room replacement reference up to the CR of 2026-11-06

DONE Dec 24 (docs/agents/reports/replace-ref-update.md).

`crates/mtg-replace-ref` only. Clean-room rule (its README): the code and tests are written by a subagent that has read only that crate, `data/` and `crates/mtg-data`'s macros, never the engine, other
reference crates, docs/interpretations or docs/agents. Give it rules-only briefs.
1. 614.13a as the CR of 2026-11-06 words it (objects entering *or leaving any zone* at the same time; only choices of objects that will change zones), with its examples; the old 614.13b is merged into it.
2. The two tests of docs/agents/items/nversion-replacement-ref-tests-1.md, "Work" section only.
3. README reading 3's known defect (a permanent leaving in the step no longer applies to what a replacing sequence puts onto the battlefield, against 614.4 and Rhythm of the Wild's ruling), if it can be done as
   one simultaneous step without a rewrite; otherwise say what it needs.
4. Reading 13 ("the first one they draw" counts a failed draw) and the loss-only reading of Worship: check them against the CR (120.4d's Worship example) and correct the reference where the CR decides.
Then run `scripts/replace_compare.sh` over every source and triage every disagreement (our bug, reference bug, reading, harness limit). Rows 93 and 16 of the user's answers change the engine in
user-decisions-dec23-a at the same time: merge before the final run. Reviewer at effort max. Yield row; notify.

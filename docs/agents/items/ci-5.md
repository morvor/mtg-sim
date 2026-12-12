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

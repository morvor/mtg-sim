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

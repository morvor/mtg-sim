# coverage-fuzz-2: deeper coverage-guided fuzzing — longer campaigns, the inputs the first round couldn't reach

WHY (user approved idea 5, Dec 10): coverage-fuzz-1 found 2 engine bugs (plus 1 in its review) and ci-2 added the
cheaper `game_fast` target (~7.8 execs/s, 2x `game`). Its report says longer runs with a cached corpus are the way to
go deeper, and the game targets only reach what their deck and setup generators can produce.

## Work
1. Read crates/mtg-fuzz/README.md, docs/agents/items/coverage-fuzz-1.md and ci-2.md first.
2. Widen what the game targets can reach (keep `game` and `game_fast` reading the same seed format, or version it so
   committed seeds still replay): let the header bytes pick (a) decks biased toward rare mechanics (cards whose
   abilities use structures `docs/STRUCTURE_COVERAGE.md` lists as unexercised, verified cards only); (b) more than two
   players and the variants the engine supports for random play (multiplayer, Commander) if the setup allows it;
   (c) a starting board (permanents put onto the battlefield before turn 1, `TestGame`-style) so games reach
   interactions without having to cast into them. Measure coverage (cov/ft) before and after on the same time budget.
3. Campaigns: `game_fast` at least 2 x 60 min with the corpus kept between runs, `game` 60 min, `protocol` and
   `oracle` 30 min each (`-fork=2`, never more than 2 processes; nothing else heavy alongside). Minimize every crash,
   timeout and OOM; fix each with a regression test on real cards citing the rule (or an API/robustness test), commit
   its minimized seed, re-run the target.
4. Fix `keyword_impls::perform_special_action` (public) panicking on an object id the game never had when called
   directly (ci-2 found it; `perform_action` checks first): return the same Illegal result `play_land`/`cast_spell`/
   `activate_ability` now return (`check_actor_and_object`), with a test in tests/properties/malformed_answers.rs.
   Sweep the other public `Game` entry points taking an ObjectId or PlayerId for the same panic.
5. Update crates/mtg-fuzz/README.md (campaign table, what the new header bytes do) and, if the nightly job should change
   (targets, minutes per target within the 180-min job timeout), .github/workflows/nightly.yml and docs/CI.md.
Report: coverage before/after, campaigns, crashes found and fixed, any new or changed provisional entry in full.
Effort high; reviewer at max on every engine fix. Merge the branch before landing. `cargo test --workspace` passes;
yield row; notify.

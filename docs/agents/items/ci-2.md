# ci-2: nightly layer comparison, and the leftovers of coverage-fuzz-1

WHY: nversion-layers-2 (2b953bf) recommends a nightly `layers-diff` run (~3 min, deterministic per seed, exits 1 on an
unexplained disagreement); coverage-fuzz-1 (b31ffdc) added the nightly `fuzz` job and left three small gaps.

## Work
1. Add to .github/workflows/nightly.yml (and its verbatim copy in docs/CI.md, kept in sync by
   crates/mtg-data/tests/ci_workflows.rs): `mtg-tools layers-diff --stress --games 1000 --seed "$SEED" --jobs 2 --quiet
   --dump target/layers-diff`, uploading the dump on failure. If nversion-replacement-2 or nversion-combat-2 have
   landed with a nightly recommendation by the time you finish, add theirs the same way. Note in docs/CI.md that
   nightly jobs run only once the workflow is on the default branch (the user's decision, pending).
2. "Pay any amount of mana" (Chorus of the Conclave and similar) clamps an over-announcement to the mana available
   instead of reversing the action as an unpayable cost (CR 601.2h, 733.1). Make it consistent with
   `x-announced-beyond-a-million-is-unpayable` (reverse), with a test on the real card citing the rules and its rulings,
   or, if the rules leave it open, register the clamp as a provisional entry quoting every ruling of the cards.
3. The public `cast_spell`, `activate_ability` and `play_land` calls assume the objects they name exist: make them
   return Illegal for nonexistent or dead ids, as `perform_action` now does, with robustness tests.
4. A cheaper `game` fuzz variant without the per-input property game (the README's follow-up), if it's small; run it
   10 minutes and report execs/s.
Effort high; reviewer at max. Check EVERY ruling of the cards involved before calling anything provisional. Parallel
sessions: several. Merge the branch before landing. `cargo test --workspace` passes; yield row; notify the coordinator.

STATUS (review, Dec 11): done. (1) Nightly `layers-diff` job in `.github/workflows/nightly.yml` and its verbatim copy
in docs/CI.md: `mtg-tools layers-diff --stress --games N --seed <run number × 1,000,000> --jobs 2 --quiet --dump
target/layers-diff` (N from the new `layers_games` input, 1000 on schedule), the dump uploaded on failure; ~12 runner
minutes a night (measured here: seed 11, 2 m 59 s, 111,425 game states and the 45 stress boards, all agreeing; the
first night's seed 1,000,000, 2 m 52 s, 111,767 states, all agreeing). The review spaced the seeds: the harness plays
the seeds S, S + 1, ..., so the run number as S would have replayed 999 of the previous night's 1,000 games. docs/CI.md
says the nightly jobs run only once the workflow is on the default branch (the user's decision, pending); the monthly
estimate is ~9,800 runner minutes (the old total, ~6,500, didn't add up its rows). actionlint 1.7.12 with ShellCheck
0.11.0 is clean on all three workflows (the review quoted the fuzz loop's seeds directory). nversion-replacement-2
landed recommending its harness weekly, not nightly, so no nightly job was added for it; nversion-combat-2 hasn't landed.
(2) Chorus of the Conclave's "you may pay any amount of mana": the amount announced is added to the total cost and the
casting reversed only if that total can't be paid (CR 601.2b, 601.2f–h, 733.1), an amount past 1,000,000 at once
(register `x-announced-beyond-a-million-is-unpayable`, extended, still provisional). It was stopped at the mana
available: Memnite ({0}) was cast paying three of four announced, and neither convoke (Chorus's 2005-10-01 ruling) nor a
cost reduction (Etherium Sculptor, found by the review) could pay for more than the mana available. Tests:
`tests/cr/r118_008_offered_additional_costs.rs` (`an_amount_of_mana_that_cant_be_paid_reverses_a_free_spell`,
`a_cost_reduction_applies_to_the_amount_of_mana_announced`), `tests/rulings/chorus_of_the_conclave_convoke.rs` (also
Siege Wurm's total-cost ruling); each fails with the clamp restored. Every ruling of Chorus (3), Siege Wurm (6) and
Memnite (none) read: none is about the amount. (3) `Game::play_land`, `cast_spell` and `activate_ability` refuse a
player not in the game and an object that doesn't exist or has left its zone (they panicked, index out of bounds);
test `tests/properties/malformed_answers.rs` (`the_public_action_calls_refuse_objects_and_players_that_dont_exist`;
with the check disabled it fails: a dead Lightning Bolt's id is cast). (4) `game_fast` fuzz target (`game`'s checked
game without its property games; corpus replay `game_fast_replays_the_game_seeds`): 10 minutes each with two
processes from `seeds/game`, `game_fast` 4,573 executions (~7.8 a second, cov 109,026), `game` 2,354 (~3.8, cov
100,121), no crash; in the nightly fuzz loop (job timeout 180 minutes). Left: a weekly job for nversion-replacement-2's
`scripts/replace_compare.sh` (about an hour; its recommendation) and nversion-combat-2's `combat-diff` once it lands;
`keyword_impls::perform_special_action`, public too, still panics on an object id the game never had when called
directly (`perform_action` checks first); the nightly and weekly workflows wait for the default-branch decision.

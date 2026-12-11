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

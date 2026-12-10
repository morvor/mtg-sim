# gaps-fixes-6: the real-card engine gaps verified-refresh-final left

Implementation item (effort high; review at max). Background: docs/agents/items/verified-refresh-final.md,
"Remaining" (found by its review, Dec 10), and the register entry `land-play-replaced-by-its-own-instead-is-played`
(provisional). Each fix is shown by a test with the real cards, citing the rule. Quote every CR rule and ruling you
rely on verbatim; check EVERY ruling of the cards involved, of every date, before calling anything provisional. A
reading you choose is registered provisional (the user decides), not decided.

In this order:
1. **Land Equilibrium's sacrifice can come too early.** Riders that run after a replacement ("puts that land onto the
   battlefield, then sacrifices a land of their choice") are kept in one game-wide queue; with Land Equilibrium applied
   before Heart of Yavimaya's own replacement, the move made by Heart's Forest sacrifice runs the queue and does Land
   Equilibrium's sacrifice before Heart enters. Make each rider belong to the event it modifies (CR 614.6, 616.1, and
   Land Equilibrium's rulings, all of them). It is a replacement-pipeline change every such rider uses: find them all
   (`grep` the rider queue's users), keep each one's existing tests passing, and add tests for the Heart of Yavimaya +
   Land Equilibrium orders.
2. **Lightstall Inquisitor + Heart of Yavimaya:** "Each land played this way enters tapped" travels with the land
   play's own move, which Heart's replacement discards, so Heart enters untapped, and the engine never offers the
   other order (CR 616.1, 614.5, 614.12). Decide from the CR and every ruling of both cards (and Lightstall
   Inquisitor's Oracle text) whether the tapped term is a replacement effect the player orders (616.1) or applies to
   the land wherever it ends up entering; fix accordingly; register the reading (provisional) if the CR leaves it open.
3. **Together choices**, from the review of 749c39f: a Default answer to the first question takes candidates in the
   caller's order — make it seat-independent (APNAP, as `together-choice-completed-by-the-player` lists them). Leave
   the 10,000-step budget (no real card) and engine-filled together targets (an alternative in the register entry, for
   the user) as they are; say so.
Not: the face-down land's play cost (only Glade of the Pump Spells, legal nowhere: leave it listed); the replaced land
play that goes to the graveyard (for the user); range.rs's passages (register-sweep-7, which may run at the same time).

Mark each gap fixed in engine-gaps.md / the item's Remaining with its commit; list what's left. Re-run the every-card
sweep for every affected card (`--names`) and commit tier changes; report any card whose tier drops. Run seat symmetry
and snapshot/rollback at 200 games on the final code. New readings go in the register (provisional), then
`mtg-tools interpretations --write`.

Parallel sessions: register-sweep-7. Merge the branch before landing.

`cargo test --workspace` passes; yield row; follow worker.md's one-item-per-session rule and notify the coordinator.

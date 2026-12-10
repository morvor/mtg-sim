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

## Result (worker, Dec 10; landing commit: the reviewer's)

1. **Riders belong to their event (fixed, `a666198`).** The rider queue (`Game::post_replacement_effects`)
   is filled by `ReplacementAction::Then` riders ("... instead. When you do, ...", Land Equilibrium's "then
   sacrifices"), `Also` riders, regeneration riders, prevention follow-ups and replaced effects that draw
   (CR 121.7), and drained by every primitive action (`run_post_replacement_effects`). It stays one queue,
   with a floor (`Game::rider_floor`): `Game::rider_scope` runs the instructions of a replacement effect's
   "instead" (`ReplacementAction::Instead`) and its "As this enters" choices with the riders queued so far
   below the floor, so the events they cause (Heart of Yavimaya's Forest sacrifice, the move putting Heart
   onto the battlefield) run only the riders they leave themselves; `put_damage_counters`' own save/restore
   of the queue is now a rider scope. Land Equilibrium applied first now has its player sacrifice after
   Heart (or Lotus Vale) enters, Heart itself among the choices (CR 614.6, 616.1, 616.1f; Land Equilibrium's
   rulings of 2009-10-01). Tests: `tests/cr/r614_006_rider_belongs_to_its_event.rs` (both orders, Heart of
   Yavimaya and Lotus Vale; the Land Equilibrium-first order of each fails without the fix). Register
   `rider-order` (decided) extended with the scoping. Not changed: the performance of a modified event
   (`execute_repl_event`) isn't scoped: no card found where an event performed runs another event's drain
   before it's done (Steam Vents' and Gemstone Mine's entry with Land Equilibrium were probed; they were
   already right).
2. **Lightstall Inquisitor + Heart of Yavimaya (fixed, `1a071c7`).** "Each land played this way enters
   tapped" reads "[Objects] enter ...", so it's a replacement effect (CR 614.1d), ordered by the player who
   will control the land (CR 616.1, 616.1e); Spelunking's ruling (2023-11-10) separates such an effect from
   a land "simply put onto the battlefield tapped". The term is now a replacement effect made for the land
   play (`kw/play_permission_terms.rs`, `lands_enter_tapped`), locked to the land, removed after the play:
   applied first, Heart's effect replaces the event it modified and it doesn't apply again (614.5, 614.6):
   Heart enters untapped; applied second, it applies to the land Heart's effect puts onto the battlefield:
   tapped. It's also ordered with Spelunking's "enter untapped" now. Register
   `land-played-this-way-enters-tapped-is-ordered` (provisional; the tapped result of the second order rests
   on the provisional `land-play-replaced-by-its-own-instead-is-played`). Tests:
   `tests/cr/r616_001_land_played_this_way_enters_tapped.rs`.
3. **Together choices' Default answer (fixed, `e613747`).** The first question of a choice of objects that
   must go together lists its candidates by owner in APNAP order, then creation order
   (`target_groups::order_together_candidates`, used by `choose_together`, `Sel::Choose` and
   `pay_any_number`), as the questions completing it already did, so a Default answer is seat-independent.
   Searches (`library.rs`, `search_rules.rs`) keep their order: their candidates are one player's cards.
   Tests: `tests/cr/r702_024a_together_choice_default_in_apnap_order.rs` (Night Soil, Jötun Grunt, each
   with either seat active). Left as they are, as the brief says: the search's 10,000-step budget (no real
   card reaches it) and targets that must go together filled in by the engine in APNAP order (an
   alternative in `together-choice-completed-by-the-player`, for the user).

Sweep: 2,424 cards re-swept (every card with a replacement effect, an "As ... enters"/"enters with"
effect, a prevention or regeneration rider, a lands-enter-tapped term or a together choice, plus the
cards above), 0 failures; no tier changes (Essence Burn's fuzz-cast check now passes; it stays round-trip;
`c79f95d`). Properties at 200 games, `--jobs 2`: seat, snapshot and rollback held, no violations, panics
or slow games.

### Remaining
- The face-down land's play cost (Glade of the Pump Spells, legal nowhere) and the replaced land play
  that goes to the graveyard (for the user): not in this item, still listed in verified-refresh-final.md.
- For the user: `land-played-this-way-enters-tapped-is-ordered` (provisional).
- The 10,000-step budget and engine-filled together targets (above).

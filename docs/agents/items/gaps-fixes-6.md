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

## Result (worker, Dec 10; landed with the review, `3a55674`)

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

## Review (Dec 11; review commit `3a55674`)

Each fix was reverted alone and the tests run on the unfixed engine (the rider scope of "instead"
instructions, the one of "As this enters" choices, the land play's tapped term, and each of the three call
sites of `order_together_candidates`): every new test fails without its fix. Found and fixed:

- **Engine bug: riders a state-based action check left could wait for the next action (CR 704.3, 701.19a,
  603.12).** `check_sbas` replaces its destructions and runs the queue only through its zone changes'
  `move_objects`; with none (Matopi Golem regenerating from lethal damage, nothing else dying), "When it
  regenerates this way, put a -1/-1 counter on it" waited for whatever action next ran the queue (an older
  bug). The fix made it reach one more case: with Serra Angel saved by Hyena Umbra in the same check, the
  Aura's destruction had run it, and the rider scope of umbra armor's "instead" now sets it aside. The check
  now runs the queue once it's done (`sba.rs`):
  `a_regeneration_rider_runs_after_the_state_based_actions_that_moved_nothing` (alone and with the Angel;
  fails without it). Register `rider-order` (decided) states it as a consequence of its "after the whole
  event".
- **Parts of the fixes no test pinned.** The rider scope around "As this enters" choices: no real land's
  "As this land enters" choice makes an event that runs the queue (Steam Vents' life payment and the reveal
  lands' don't; probed), so a custom land that sacrifices a creature as it enters pins it
  (`land_equilibriums_sacrifice_comes_after_a_land_whose_as_enters_choice_sacrifices_enters`, failing without
  the scope). `pay_any_number`'s ordering: Fabrication Foundry with a stolen artifact, either seat active
  (`fabrication_foundry_default_exiles_the_active_players_own_artifact_whatever_the_seat`). More than two
  players: three players, P1 active, so APNAP order (P1, P2, P0) differs from seat and creation order
  (`night_soil_default_with_three_players_follows_turn_order_from_the_active_player`).
- **Kaldring, the Rimestaff changed with the fix, untested and not in the register.** Its "If you do, it
  enters tapped" compiles to the same permission term, so a snow land played with its permission is now
  ordered with Spelunking too
  (`a_snow_land_played_with_kaldrings_permission_enters_tapped_or_not_with_spelunking_as_ordered`, failing
  without the fix); the register entry names it, quotes its Oracle text and nearest ruling (none of its
  rulings is about the card entering tapped). It is the only other card with such a term. A leak check: Heart
  played this way with no Forest goes to the graveyard, counts as the land play, and the effect is gone
  (`heart_of_yavimaya_played_this_way_without_a_forest_goes_to_the_graveyard_and_the_effect_ends`).
- **Test errors (2).** The new Heart of Yavimaya test cited Lightstall Inquisitor's "Playing the exiled card
  follows all normal timing restrictions." without testing a restriction (dropped; `r_s31_owner_may_play.rs`
  tests it). `r_s31_owner_may_play.rs`'s Lightstall test cited 614.1c ("[This permanent] enters with ...")
  for "Each land played this way enters tapped", which is 614.1d (corrected there and in
  `play_permission_terms.rs`'s docs).
- **Register.** `land-played-this-way-enters-tapped-is-ordered`: Spelunking has two rulings of 2023-11-10 (the
  entry said one; the other quoted, not about this), Land Equilibrium three (the other two are about its
  sacrifice), Kaldring added, Archelos, Lagoon Mystic among the "enter untapped" effects, all four tests
  listed; every quotation checked verbatim against the CR, Oracle and rulings files. `rider-order` and
  `together-choice-completed-by-the-player`: the new tests. Index regenerated.
- **Docs.** `Game::rider_floor` and `Game::rider_scope` said the performance of a modified event was scoped;
  it isn't.

Checked, unchanged: the floor is a field of `Game`, so the properties' copies (made between steps, the queue
empty) and an illegal action's reversal (`roll_back` of a clone taken and restored at the same scope nesting)
carry it with the queue. A scope restores the floor it found; the riders it sets aside stay queued and run at
the drain of the primitive whose replacement opened it (each caller of `replace()` drains after,
`move_objects` even with no move left; `check_sbas` didn't, fixed above), so none is stranded; a drain takes
riders off the queue, so none runs twice; riders queued while a rider runs still come first. The order of
existing riders changes only where an "instead" instruction's event ran riders queued before it (Then riders
of the same effect, earlier effects' riders on the same event, earlier events' in an unheld batch), now after
the event, as `rider-order` says. `execute_repl_event` left unscoped: performing a modified event runs the
riders queued so far only in a destruction's move to the graveyard (before its Destroyed event), a move to a
zone with counters (`put_counters`) and devour's sacrifices; no card was found with a rider then waiting for
an event not yet done (Delay exiles with counters but has no rider, Transcendent Dragon has one but no
counters, a land entering has no such step). The temporary replacement is locked to the played card's object,
so no other land entering meanwhile and not the land once it has left and returned, and it's removed after the
land play's move whatever became of it. Library searches keep their order rightly: their candidates have one
owner, whose cards are listed the same way in either seating.

Final code (`f29d608`): the 2,424 cards re-swept (`--threads 2`, 4,848 games): 0 failures, no tier change
(19,913 verified, as the base; Essence Burn's fuzz-cast note is back, never cast in its games as in the full
sweep at d03c61d, round-trip either way); the workspace's 34,643 tests pass; seat, snapshot and rollback at 200
games, `--jobs 2`, held (449,857, 456,221 and 234,662 decisions; 11,808 reversed actions checked). The worker's
sweep of the same cards had 12 more abilities used and Essence Burn cast; the final code's sweep is the same
when run again and the new state-based action drain ran no rider in those cards' games, so that sweep's
binary probably predated the worker's last edits (its numbers are superseded).

### Remaining
- The face-down land's play cost (Glade of the Pump Spells, legal nowhere) and the replaced land play
  that goes to the graveyard (for the user): not in this item, still listed in verified-refresh-final.md.
- For the user: `land-played-this-way-enters-tapped-is-ordered` (provisional), Kaldring included.
- The 10,000-step budget and engine-filled together targets (above).
- Not scoped (no card found): the riders run while a modified event is performed (above).

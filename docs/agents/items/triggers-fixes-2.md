# triggers-fixes-2: what triggers-fixes left, real cards first

Implementation item (effort high; review at max). Background: docs/agents/engine-gaps.md, "Done by triggers-fixes"
(its "Left" paragraph), the register entries `lookback-intervening-if-sees-the-board-before`,
`range-combat-conditions-combined` and `range-damage-received-events`, and docs/MUTATION.md ("triggers.rs half 2", M1-M5).
Quote every CR rule and ruling you rely on verbatim; check EVERY ruling of the cards involved, of every date, before
calling anything provisional. Standing policies (user): "an opponent chooses" means the controller picks the opponent
unless text/ruling/CR says otherwise; rulings that predate battles give way to the CR; pre-Dominaria "a player" rulings
are outdated in that part; a ruling contradicting Oracle text with no dated change gives way to the Oracle text.

In this order:
1. Drizzt Do'Urden and a dying Elesh Norn, Grand Cenobite (a real card case): the look-back check of an intervening
   "if" sees which permanents there were, not how those that stayed looked, so Drizzt compares Norn's 4 power with his
   own power after she left (3), not before (5). CR 603.10: "the game “looks back in time” to determine if those
   abilities trigger, using the existence of those abilities and the appearance of objects immediately prior to the
   event." Make the trigger-time check (and the event object's values) use the characteristics immediately before
   the event; Drizzt's rulings decide what resolution then sees. Update the entry's limit text.
2. Delayed triggered abilities' intervening "if" (Fight for the Throne's "if you control your commander", checked only
   as it resolves, a compiler approximation): compile the "if" as an intervening "if" checked as the delayed ability
   triggers and as it resolves (CR 603.4), and find the other cards the folding affects (check their rulings).
3. The "When you do" reflexive triggers in kw/exert.rs, kw/enlist.rs, kw/miracle.rs and mana_abilities.rs aren't
   stamped with their trigger time (`Game::stamped_now`): stamp them, as the others now are (CR 603.12, 611.2b).
4. `Game::info_sel` routing: DistinctAmong, Extreme and CountSel don't fall back to the trigger event's last known
   information; route them (CR 608.2h), and make the fallback never read a card that was never public when the event
   has no LKI.
5. The conservative limits: M4's qualifier limit (a combat condition under a qualifier other than the turn ones keeps
   every party), an alternative list inside an alternative, a batch whose events matched different alternatives; GI13's
   form with a batched alternative that has a condition on its whole batch, or two batched alternatives grouped
   differently (never triggers for the batched alternatives). Fix what can be fixed without a card-less guess; register
   or list the rest. M1-M3 and M5: fix if small, else leave with a note.

Each fix with a regression test that fails before it (a real card where one exists, else `CardDef::custom`), citing its
rule. Mark each gap fixed in engine-gaps.md with its commit; list what's left. Re-run the every-card sweep for any
affected card (`--names`) and commit tier changes; report any card whose tier drops. New readings go in the register
(provisional, alternatives, every ruling of the cards in the Rules field), then `mtg-tools interpretations --write`.

Parallel sessions: mutation samples of resolve.rs and actions.rs (tests and small fixes), compile-manual-triggers-memory-3.
Merge the branch before landing.

`cargo test --workspace` passes; yield row; follow worker.md's one-item-per-session rule and notify the coordinator.

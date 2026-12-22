# triggers-fixes-3: the two reachable trigger gaps register-sweep-5 handed over

Implementation item (effort high; review at max). Background: docs/agents/engine-gaps.md, "Handed over by
register-sweep-5" ("Reachable, not small"), and the register entry `lookback-intervening-if-sees-the-board-before`.
Quote every CR rule and ruling you rely on verbatim; check EVERY ruling of the cards involved, of every date, before
calling anything provisional. Standing policies (user): "an opponent chooses" means the controller picks the opponent
unless text/ruling/CR says otherwise; rulings that predate battles give way to the CR; pre-Dominaria "a player" rulings
are outdated in that part; a ruling contradicting Oracle text with no dated change gives way to the Oracle text.

In this order:
1. Vigorous Charge (CR 603.4: "When the trigger event occurs, the ability checks whether the stated condition is true.
   The ability triggers only if it is; otherwise it does nothing."): a delayed triggered ability on a "one or more"
   batch keeps its intervening "if" in its body only, so unkicked it triggers and goes on the stack each time the
   creature deals combat damage. Make `delayed_batches::triggered_by_batch` check a `Where` condition for each group it
   triggers for, and `referent_trigger` fold the "if" for batches too. Find every other card the change affects (dump
   the compiled delayed batch abilities) and check their rulings.
2. Kraven the Hunter (CR 603.10: "using the existence of those abilities and the appearance of objects immediately prior
   to the event"): a look-back trigger condition comparing a creature with permanents that stayed sees them as they look
   after the event unless an intervening-if ability keeps their appearance (Kraven with an opponent's lord that pumped
   only the surviving creature, dying beside the creature). Keep the appearance whenever a look-back trigger condition
   that reads other permanents' characteristics functions (not for every look-back ability: `may_look_back`), and make
   such conditions read it. Measure the cost (games per second in `mtg-sim --games 200`) before and after; report it.
3. If both are done: the "later batch" limit (a permanent that left in a later batch of the same events is seen as it
   last existed then) — fix it if small, else leave it stated.

Each fix with a regression test that fails before it (the real card), citing its rule and rulings. Mark each gap fixed
in engine-gaps.md with its commit; list what's left. Update the register entry's engine-limit text. Re-run the
every-card sweep for any affected card (`--names`) and commit tier changes; report any card whose tier drops.

Parallel sessions: mutation samples of layers.rs and casting.rs (tests and small fixes). Merge the branch before landing.

`cargo test --workspace` passes; yield row; follow worker.md's one-item-per-session rule and notify the coordinator.

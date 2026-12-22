# register-sweep-3: every behavioral difference written since Dec 2 18:00 registered or fixed

WHY: finish-line criterion C8 ("every behavioral difference in an item's 'Remaining' section registered or fixed").
register-sweep-2 (landed d7c7ceb62) swept everything up to Dec 2 18:00; about a dozen items have landed since. Same
method as docs/agents/items/register-sweep-2.md and its report. Investigation item at effort max; changes no engine
behavior except small fixes of plain bugs. Quote every CR rule and ruling verbatim; check EVERY ruling of the cards
involved, of every date, before calling anything provisional. Standing policies (user): "an opponent chooses" means the
controller picks the opponent unless text/ruling/CR says otherwise; rulings that predate battles give way to the CR;
pre-Dominaria "a player" rulings are outdated in that part; a ruling contradicting Oracle text with no dated change
gives way to the Oracle text.

## Work

1. **Known readings, not yet registered** (each: register it, or cite the entry that already covers it, with an
   `interp!` test):
   - Who shuffles for "reveal ~ and shuffle it into its owner's library instead" (Darksteel Colossus and the like)
     when the effect's controller isn't the owner (engine: the owner) — gaps-inventory.
   - Where Hardened Scales' extra counter goes when several players put counters and Vorinclex halves one player's
     part (engine: the controller's part; now only inside the deviation `entering-counter-modifiers-after-enters-with`)
     — gaps-inventory.
   - Celestial Dawn's "only as though colorless" against a permission to spend mana as any color (Quicksilver
     Elemental; CR 609.4a vs 101.2) — mutation-2 mana.rs.
   - Indominus Rex, Alpha's hexproof counters, if gaps-fixes-2 hasn't registered it.
   - Opposition Agent's and Panglacial Wurm's exact-wording patterns, and "it wasn't cycled" read as "discarded to pay
     one of its own abilities" — compile-manual-casting-costs.
2. **Sweep.** Every "Remaining", "Not done", "unless noted", "deviation", "approximation", "reading", "we chose" and
   "equivalent for today's cards" passage written since Dec 2 18:00 (`git log --since="2026-12-02 18:00"` on
   docs/agents/items, docs/agents/reports, docs/MUTATION.md, docs/agents/engine-gaps.md and docs/agents/yield.tsv). For
   each behavior a reasonable judge could read differently, or that knowingly deviates from the CR: a register entry
   (provisional, CR quoted, alternatives, every ruling of the cards in its Rules field) or a citation of an existing one,
   pinned by an `interp!` test. A difference the CR settles plainly is a bug: fix it if small, else add it to
   engine-gaps.md for gaps-fixes-3.
3. **Report** (docs/agents/reports/register-sweep-3.md): every passage read with its outcome; the new provisional
   entries in full for the user.

Regenerate with `mtg-tools interpretations --write`. `cargo test --workspace` passes; yield row; follow worker.md's
one-item-per-session rule and notify the coordinator.

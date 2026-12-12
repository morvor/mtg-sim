# register-sweep-2: every behavioral difference written since Nov 10 registered or fixed

WHY: docs/agents/reports/finish-line-review-1.md, criterion C8's second clause ("every behavioral
difference in an item's 'Remaining' section registered or fixed") and plan step 5.
register-sweep-1 swept everything up to Nov 10; nothing since. Investigation item at effort max;
changes no engine behavior except small fixes of plain bugs. Quote every CR rule and ruling
verbatim; check EVERY ruling of the cards involved, of every date, before calling anything
provisional. Standing policies (user): "an opponent chooses" means the controller picks the
opponent unless text/ruling/CR says otherwise; rulings that predate battles give way to the CR;
pre-Dominaria "a player" rulings are outdated in that part; a ruling contradicting Oracle text
with no dated change gives way to the Oracle text.

## Work

1. **Sweep.** Read every "Remaining", "Not done", "unless noted", "deviation", "approximation",
   "we chose", "reading" and "equivalent for today's cards" passage written since Nov 10:
   docs/agents/items/*.md (`git log --since=2026-11-10 -- docs/agents/items`), docs/MUTATION.md's
   "Second round, Nov 2026" (survivors called equivalent because no card does X), docs/ROUNDTRIP.md,
   docs/PROPERTIES.md, docs/EVERY_CARD.md, docs/agents/reports/*.md since Nov 10, and yield rows.
   For each behavior a reasonable judge could read differently, or that knowingly deviates from
   the CR: add a register entry (provisional, CR text quoted, alternatives, every ruling of the
   cards in its Rules field) or cite the existing one, and pin it with a test citing
   `interp!("<id>")`. A difference the CR settles plainly is a bug: fix it if small, else hand it
   to gaps-inventory (engine-gaps.md entry). Coordinate by pulling often: gaps-inventory runs in
   parallel.
2. **decisions-log-1 leftovers.** The 68 entries naming no decider: set who decided from git
   history and the items (worker, reviewer, user call N); where it can't be found, say "worker
   (unreviewed)".
3. **Report** (docs/agents/reports/register-sweep-2.md): every passage read with its outcome
   (registered as X, cited X, fixed in commit Y, handed to gaps-inventory, not a difference and
   why); the new provisional entries, each with the CR and every ruling quoted verbatim, for the
   user.

Regenerate with `mtg-tools interpretations --write` (also writes docs/DECISIONS.md).
`cargo test --workspace` passes; yield row; follow worker.md's one-item-per-session rule and
notify the coordinator.

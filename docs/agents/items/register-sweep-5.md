# register-sweep-5: every behavioral difference written since Dec 4 09:51 registered or fixed

WHY: finish-line criterion C8 ("every behavioral difference in an item's 'Remaining' section registered or fixed").
register-sweep-4 (landed ab422a6d) swept up to Dec 3 04:48 plus its own; since Dec 4 09:51 register-sweep-4,
gaps-fixes-5, triggers-fixes, triggers-fixes-2, compile-manual-triggers-memory-3 and the mutation samples of resolve.rs
and actions.rs have landed. Same method as docs/agents/items/register-sweep-4.md and its report. Investigation item at
effort max; changes no engine behavior except small fixes of plain bugs. Quote every CR rule and ruling verbatim; check
EVERY ruling of the cards involved, of every date, before calling anything provisional. Standing policies (user): "an
opponent chooses" means the controller picks the opponent unless text/ruling/CR says otherwise; rulings that predate
battles give way to the CR; pre-Dominaria "a player" rulings are outdated in that part; a ruling contradicting Oracle
text with no dated change gives way to the Oracle text.

## Work

1. **Known, not yet settled:**
   - Stolen Uniform's delayed ability is compiled `once: true`, though "this turn" and its 2025-06-06 ruling ("will
     trigger any time you lose control of that Equipment this turn") say it can trigger repeatedly (engine-gaps.md,
     triggers-fixes-2). A plain bug: fix it, with a test citing the ruling, and look for other "this turn" delayed
     abilities compiled the same way.
   - The conservative limits triggers-fixes-2 left (M3, M5, M4's qualifier limit, nested and mixed alternatives,
     GI13's two forms): each registered (if a reading) or confirmed listed in engine-gaps.md as a latent gap.
   - resolve.rs sample's "found, not fixed": `lock_filter_amounts` not locking game-information amounts (CR 608.2h);
     a payment that does something itself and also has an alternative counted as an optional action in loops
     (Rhystic Lightning, Imprison, Transmute Artifact, Crooked Scales, the Adversaries). Register or list.
   - Decided entries a worker added without the user since Dec 4 09:51 (e.g. `put-onto-the-battlefield-flipped-any-card`,
     actions.rs sample): check each is a plain consequence of the CR (then say so in its Decision) or else make it
     provisional for the user.
2. **Sweep.** Every "Remaining", "Left", "Not done", "Found, not fixed", "unless noted", "deviation", "approximation",
   "reading", "we chose", "engine limit", "conservative" and "equivalent for today's cards" passage written since
   Dec 4 09:51 (`git log --since="2026-12-04 09:51"` on docs/agents/items, docs/agents/reports, docs/MUTATION.md,
   docs/agents/engine-gaps.md and docs/agents/yield.tsv). For each behavior a reasonable judge could read differently,
   or that knowingly deviates from the CR: a register entry (provisional, CR quoted, alternatives, every ruling of the
   cards in its Rules field) or a citation of an existing one, pinned by an `interp!` test. A difference the CR
   settles plainly is a bug: fix it if small, else add it to engine-gaps.md.
3. **Report** (docs/agents/reports/register-sweep-5.md): every passage read with its outcome; the new or changed
   provisional entries in full for the user.

Parallel sessions: mutation samples of layers.rs and casting.rs (tests and small fixes). Merge the branch before landing.

Regenerate with `mtg-tools interpretations --write`. `cargo test --workspace` passes; yield row; follow worker.md's
one-item-per-session rule and notify the coordinator.

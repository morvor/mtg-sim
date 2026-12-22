# register-sweep-6: every behavioral difference written since Dec 4 16:27 registered or fixed

WHY: finish-line criterion C8 ("every behavioral difference in an item's 'Remaining' section registered or fixed"),
the last sweep before verified-refresh-final. register-sweep-5 (landed 2bd516a0) swept up to Dec 4 16:27; since then
register-sweep-5 itself, triggers-fixes-3 and the mutation samples of layers.rs, casting.rs and combat.rs have landed,
and the multiplayer/range.rs sample runs alongside this item. Same method as docs/agents/items/register-sweep-5.md and
its report. Investigation item at effort max; changes no engine behavior except small fixes of plain bugs. Quote every
CR rule and ruling verbatim; check EVERY ruling of the cards involved, of every date, before calling anything
provisional. Standing policies (user): "an opponent chooses" means the controller picks the opponent unless
text/ruling/CR says otherwise; rulings that predate battles give way to the CR; pre-Dominaria "a player" rulings are
outdated in that part; a ruling contradicting Oracle text with no dated change gives way to the Oracle text.

## Work

1. **Known, not yet settled:**
   - casting.rs sample's "found, not fixed": `can_play_land_now` is dead code (delete it); an activated ability's
     offered X isn't narrowed by its non-mana cost parts (Martyr of Spores with one green card is offered X up to 5;
     the payment refuses an unpayable X) — fix if small, else list; an uncapped "blight X"-like part keeps the
     practical bound of 20 (no card) — list.
   - triggers-fixes-3's "Left" (an ability starting to function within the events; a batch using the appearance of
     its first zone change; `reads_other_permanents` blind spots; a once-only batch ability taking the first group
     without its controller choosing, CR 603.7b): each registered (if a reading) or confirmed listed as latent.
   - combat.rs sample: `requirement-search-budget` (provisional) now names a real case; check its text and Affects.
   - Any decided entry a worker changed or added without the user since Dec 4 16:27: a plain consequence of the CR
     (say so in its Decision) or made provisional for the user.
2. **Sweep.** Every "Remaining", "Left", "Not done", "Found, not fixed", "unless noted", "deviation",
   "approximation", "reading", "we chose", "engine limit", "conservative" and "equivalent for today's cards" passage
   written since Dec 4 16:27 (`git log --since="2026-12-04 16:27"` on docs/agents/items, docs/agents/reports,
   docs/MUTATION.md, docs/agents/engine-gaps.md and docs/agents/yield.tsv). Pull before finishing: if the
   multiplayer/range.rs sample has landed, sweep its passages too; if not, say so in the report. For each behavior a
   reasonable judge could read differently, or that knowingly deviates from the CR: a register entry (provisional,
   CR quoted, alternatives, every ruling of the cards in its Rules field) or a citation of an existing one, pinned by
   an `interp!` test. A difference the CR settles plainly is a bug: fix it if small, else add it to engine-gaps.md.
3. **Report** (docs/agents/reports/register-sweep-6.md): every passage read with its outcome; the new or changed
   provisional entries in full for the user.

Parallel sessions: the multiplayer/range.rs mutation sample (tests and small fixes). Merge the branch before landing.

Regenerate with `mtg-tools interpretations --write`. `cargo test --workspace` passes; yield row; follow worker.md's
one-item-per-session rule and notify the coordinator.

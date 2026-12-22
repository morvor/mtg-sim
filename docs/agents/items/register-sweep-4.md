# register-sweep-4: every behavioral difference written since Dec 3 04:48 registered or fixed

WHY: finish-line criterion C8 ("every behavioral difference in an item's 'Remaining' section registered or fixed").
register-sweep-3 (landed b77094b64) swept up to Dec 3 04:48; since then compile-manual-combat, compile-manual-procedures,
compile-manual-triggers-memory-2, gaps-fixes-3, gaps-fixes-4 and the mutation samples of eval.rs, stack.rs and
triggers.rs half 2 have landed. Same method as docs/agents/items/register-sweep-3.md and its report. Investigation item
at effort max; changes no engine behavior except small fixes of plain bugs. Quote every CR rule and ruling verbatim;
check EVERY ruling of the cards involved, of every date, before calling anything provisional. Standing policies (user):
"an opponent chooses" means the controller picks the opponent unless text/ruling/CR says otherwise; rulings that predate
battles give way to the CR; pre-Dominaria "a player" rulings are outdated in that part; a ruling contradicting Oracle
text with no dated change gives way to the Oracle text.

## Work

1. **Known, not yet settled:**
   - The five register entries naming no decider (register-sweep-3's report): set who decided each from git, as
     register-sweep-2 did.
   - compile-manual-procedures' "Left": The Mimeoplasm choosing itself as it enters from a graveyard (needs a reading:
     register it or fix it); Sylvan Library's put-back order (no separate order question: a gap or a reading?); Ezuri's
     Predation's pairing when fewer tokens than creatures exist. Register what is a reading; hand what is a plain gap
     to gaps-fixes-5 in engine-gaps.md (gaps-fixes-5 runs at the same time: write it under a new heading "Handed over by
     register-sweep-4" and say so in your report).
   - stack.rs' extension of the decided `default-first-listed-choice` ("you may choose two", Shadrix Silverquill): check
     it is recorded as an extension of a decided policy and needs no user confirmation, or list it for the user.
2. **Sweep.** Every "Remaining", "Left", "Not done", "unless noted", "deviation", "approximation", "reading", "we chose",
   "engine limit" and "equivalent for today's cards" passage written since Dec 3 04:48 (`git log --since="2026-12-03
   04:48"` on docs/agents/items, docs/agents/reports, docs/MUTATION.md, docs/agents/engine-gaps.md and
   docs/agents/yield.tsv). For each behavior a reasonable judge could read differently, or that knowingly deviates from
   the CR: a register entry (provisional, CR quoted, alternatives, every ruling of the cards in its Rules field) or a
   citation of an existing one, pinned by an `interp!` test. A difference the CR settles plainly is a bug: fix it if
   small, else add it to engine-gaps.md.
3. **Report** (docs/agents/reports/register-sweep-4.md): every passage read with its outcome; the new provisional entries
   in full for the user.

Parallel sessions: mutation samples of resolve.rs and actions.rs, triggers-fixes, compile-manual-triggers-memory-3,
gaps-fixes-5. Merge the branch before landing.

Regenerate with `mtg-tools interpretations --write`. `cargo test --workspace` passes; yield row; follow worker.md's
one-item-per-session rule and notify the coordinator.

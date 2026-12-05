# triggers-fixes: the triggers.rs gaps held for the mutation run, and its findings

Implementation item (effort high; review at max). The triggers.rs half-2 mutation run has landed (`d4ef10b41`), so the
work held for it can start. Background: docs/agents/engine-gaps.md ("Left for gaps-fixes-5" item 1, "Left for
gaps-fixes-3" item 1, "Cleanup"), docs/MUTATION.md ("triggers.rs half 2", its M4 and the found-not-fixed 608.2h bug)
and docs/agents/items/mutation-2.md. Quote every CR rule and ruling you rely on verbatim; check EVERY ruling of the
cards involved, of every date, before calling anything provisional. Standing policies (user): "an opponent chooses"
means the controller picks the opponent unless text/ruling/CR says otherwise; rulings that predate battles give way to
the CR; pre-Dominaria "a player" rulings are outdated in that part; a ruling contradicting Oracle text with no dated
change gives way to the Oracle text.

In this order:
1. Narci, Fable Singer's "that Saga's mana value" is 0 once the Saga is in another player's hand or a library before
   Narci's ability resolves: no fallback to the trigger event's last known information (`Sel::TriggerLki`), which CR
   608.2h calls for. A compiled card; fix it and look for other values read from a trigger event's object with the
   same missing fallback.
2. Lifeline when every creature dies at once: the trigger-time check of an intervening "if" about the game state is
   made after the event (CR 603.10a, 603.4; Lifeline's ruling of 2010-03-01).
3. GI13 (C1's `FirstTimeEachTurn` form), GI15 (triggers.rs L4), the delayed-trigger stamps
   (`first-time-is-about-the-trigger-event`, ruling-conflicts-12's "Noticed").
4. GI22's first part: reflexive, delayed and state triggers start their "for as long as" period as they're put on the
   stack; record their trigger time.
5. The M4 limit (`range-combat-conditions-combined`, `range-damage-received-events`): an ability with an alternative
   of another kind keeps every party in the event whichever alternative matched (Cryoshatter's "becomes tapped or is
   dealt damage"). Fix it if the event can carry which alternative matched; else say why, and keep the entries' limit
   text accurate.
6. The cleanup list (engine-gaps.md "Cleanup": `keyword_has_trigger`, `check_triggers`, the `Event::Sacrificed` arm of
   `looks_back`, the no-op filter of the initiative pre-check), plus any dead code the half-2 report names.

Each fix with a regression test that fails before it (a real card where one exists, else `CardDef::custom`), citing
its rule. Mark each gap fixed in engine-gaps.md with its commit; list what's left. Re-run the every-card sweep for any
affected card (`--names`) and commit tier changes; report any card whose tier drops. New readings go in the register
(provisional, alternatives, every ruling of the cards in the Rules field), then `mtg-tools interpretations --write`.

Parallel sessions: mutation samples of resolve.rs and actions.rs (tests and small fixes), compile-manual-triggers-memory-3,
register-sweep-4, gaps-fixes-5 (which stays out of triggers.rs). Merge the branch before landing.

`cargo test --workspace` passes; yield row; follow worker.md's one-item-per-session rule and notify the coordinator.

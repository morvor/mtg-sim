# user-decisions-dec23-c: implement the user's answers on the Dec 23 list, items 1-5 and 8-10

The answers with the user's words are in docs/agents/items/user-decisions-dec23.md, "answered in fives" (never edit it); the evidence, the "cleaner form" to implement and the reach are in
docs/agents/reports/online-research-dec23-2/ (skeptic files, then arch_2.md). Set each entry to "Decided by the user, Dec 23" with their words and the sources; keep the old reading under Alternatives.
1. **First, it's met in ordinary games:** hybrid halves are announced before reductions (skeptic_2, case 1): 13 cards, and the check for whether a spell can be cast must try each half. Goes with row 29's
   Trinisphere, already in. If leftovers-dec23-1 has added the costs-diff check for every legal hybrid total, remove its known difference.
2. `choices-for-each-player-made-in-turn` (skeptic_1, case 4): one chooser for several players: every choice first, then all at once. Searching at once stays. **Tempt with Immortality waits** (item 22 of the
   user's list): leave it one after another, and say so in the entry.
3. A mana ability that moved cards to or from a library isn't reversed (skeptic_1, case 1): three entries; payments for the spell itself stay as they are.
4. Lotus Vale and Scorched Ruins with too few lands (skeptic_1, case 5). research-settled-1 changes the same code (Lotus Vale's "instead"): merge it first.
5. Infect and toxic counters: one event for each recipient and each player giving them (skeptic_1, case 6a). **Counters put by different players (6b) wait** (item 27).
8. A phased-out source: last known information (skeptic_4, case 2). 9. Reanimate and its six like cards (skeptic_4, case 3a). 10. Deicide (skeptic_4, case 3b).
Reviewer at effort max. Land in chunks, item 1 first. Re-sweep the cards touched (`--names`, --threads 2). Notify.

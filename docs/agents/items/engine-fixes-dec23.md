# engine-fixes-dec23: the known small engine gaps

Every one is written up; fix each with a regression test on real cards where one exists (cite rule and rulings), and strike it from its list.
1. docs/agents/engine-gaps.md, Mana Reflection and Nyxbloom Ancient with "any combination" and several-mana sources (Relic of Sauron, Gilded Lotus, Sage of the Maze).
2. The settle follow-ups in docs/agents/reports/nversion-settle-3.md: Aboleth Spawn owned by the leaving player but controlled by another; phased-out Aura or Equipment whose object left (702.26i/j).
3. engine-gaps.md, "CR 2026-11-06 follow-ups": 614.13a for "as enters" costs and for redirected entries; the merged permanent with a double-faced token component; the duplicated list in
   `as_enters_moves_objects`; round-trip rendering of assimilate, the 903.5e static and the dilemma condition. (Its dilemma tests are user-decisions-dec23-a's; its reference update is replace-ref-update's.)
4. docs/agents/items/library-reveal-fixes.md, what's left: a position event for cards rearranged within a library (mtg-api shows "put on the bottom" again), the random bottom
   order from the player's own randomness, a guard against finding a card twice in one open search.
5. The two found while writing the decisions brief: The Aetherspark ("can't be attacked") isn't offered to a creature that enters attacking (row 67: 508.4c and the "affect only the declaration of
   attackers" rulings say restrictions on declaring don't apply); Cursed Mirror's "As this artifact enters, you may have it become a copy ..." and "As ~ is turned face up / transforms" are still
   compiled as self-replacement effects (docs/agents/reports/nversion-replacement-4.md, left).
Reviewer at effort max on every fix. Re-sweep the cards touched (`--names`, --threads 2). Yield row; notify.

## Done (Dec 23)

All five parts are fixed, each struck from the list that named it. What's left, new or found on the way:
- `docs/agents/engine-gaps.md`: "What's left of the mana that pays a filter's cost" and the two type-dependent triggered mana
  abilities on a source with more than 16 ways (both underestimates of the payment planner, both there before).
- The position event for a revealed card put back into a library names a hidden card, the new object, and not the card that
  was revealed.
- Random choices other than a random order in a library still use the game's randomness, not a player's own (a random card
  taken by a dig, a random order in a graveyard).

# verified-gap-6: raise the verified count, the remaining triggered abilities

Verified is 26,756 of 32,111 (83.3%). Method, rules and pitfalls: verified-gap-1.md, verified-gap-2.md and verified-gap-4.md in this directory (read all three; verified-gap-4's list of the review's
most frequent test errors above all). This item takes points 1, 2 and 6 of verified-gap-4's "Next ranking": 1,189 triggered cards and 22 others, each blocked by one structure. Rank again first.

Three or four chunks of 300-400 cards, each reviewed and landed on its own:
1. Return, draw, other counters.
2. Life, search, destroy, exile.
3. Look at the top, tap and untap, mill, surveil and scry, sacrifice, discard, costs.
4. Other or mixed, the 7 cards verified-gap-4's families gained since, the 22 cards of the other kinds, and the cycle triggers of Complicate, Deem Worthy and Resounding Roar.

Every test uses a real card, asserts what the Oracle text and the CR give, and has a decoy where a filter, condition or choice could be wrong. A failing test is a finding: fix the engine or the test. Every ruling
of a card is read, and the question researched online, before a reading is called open; one you choose is provisional. Leave the never-cast cards and Phoenix Fleet Airship to engine-fixes-dec23-5.
At the end regenerate the tier file and coverage reports and write the next ranking (the 771 cards with two or more structures). Reviewer at effort max samples at least 30 tests a family and mutates
expected values. Yield row; notify after the last chunk.

## Progress

Ranked again on Dec 30 (32,674 cards): 1,467 cards each blocked by one structure, all taken, in four chunks of 358 to 383 cards (two halves each).
- Chunk 1 (Jan 1): triggered abilities that return things, put or count counters, draw: 358 cards (`tests/cards/vg6a_*`, `vg6b_*`).

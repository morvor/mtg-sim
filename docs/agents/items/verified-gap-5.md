# verified-gap-5: raise the verified count, spells and static abilities

Verified is 24,114 of 32,111 (75.1%). Method, rules and pitfalls: docs/agents/items/verified-gap-1.md and verified-gap-2.md (read both, and verified-gap-2's
"Next ranking"). This item takes the **spell, static, activated and mana** structures of that ranking, largest families first (pumps, keyword grants, damage, tokens, counters);
verified-gap-4 takes the triggered abilities at the same time. Stay in your part. Rank again first: the list is from Dec 11.

Work in chunks of 200-400 cards, each reviewed and landed on its own. Every test uses a real card, asserts what the Oracle text and the CR give, and has a decoy where a filter, condition
or choice could be wrong. A failing test is a finding: fix the engine or the test. Every ruling of a card is read before a reading is called open.
At the end regenerate the tier file and coverage reports (don't hand-merge them against verified-gap-4) and write the next ranking. Memory: verified-gap-1 was OOM-killed
once; one full build at a time. Reviewer at effort max samples at least 30 tests a family and mutates expected values. Yield row; notify after the last chunk.

## Done (Dec 23)
Five chunks (1,574 cards, 1,574 rows; 85 files `tests/cards/vg5_*.rs`, table-driven rows on real cards), each written by
implementers at high effort, reviewed at max effort and landed on its own, then this final step.

| Chunk | Cards | Landed | Bugs | Test errors: implementers | Review (cases) |
|---|---:|---|---:|---:|---:|
| 1 | 338 | a2cbe7f | 0 | 24 | 136 |
| 2 | 312 | 3c7dbbc0b | 6 | 32 | 165 |
| 3 | 333 | 50974a8b8 | 3 | 43 | 158 |
| 4 | 333 | bd2ba2f83 | 8 | 45 | 159 |
| 5 | 258 | cf9358fd0 | 12 | 46 | 70 |
| Final step | re-sweep | this landing | 1 | | |
| **Total** | **1,574** | | **30** | **190** | **688** |

- **Verified:** 24,115 when the item started (24,114 in the tier file) -> **26,182 of 32,111 (81.5%)**. 2,068 cards moved up to
  verified; 1,573 of them are this item's, the others come from tests other items landed meanwhile (chiefly verified-gap-4's
  chunks), and four from the round-trip list, which hadn't been regenerated. No card lost a tier.
- **Structures exercised:** 22,567 -> 24,641 of 28,784 (85.6%): spell 77.9% -> 96.6%, static 81.9% -> 93.1%.
- The one card of the 1,574 not verified is **Phoenix Fleet Airship**: every structure is tested, but one of its two sweep games is
  too slow (engine-gaps.md, "Left by verified-gap-5").
- **Re-sweep:** 2,229 names the fixes touch (2,220 in the pool), 2 games each. It found the 30th bug.
- **Bugs fixed**, each with a regression test (rules in the tests):
  - Chunk 2: Leeches dealt 0 damage; Mogg Jailer, Orgg and Goblin Mutant looked only at the first opponent (802.3a); Tanglewalker
    judged per attacker (508.5a); Aven Warcraft's protection was empty (607.5a); Yare, Blaze of Glory, False Orders, Arcum's Sleigh and
    Kjeldoran Guard knew only the first defending player (508.5a); the rendering of the recompiled cards.
  - Chunk 3: objects no legal choice includes were offered (601.2c, 115.7e, 608.2d); "sacrifice those tokens" later did nothing if one
    was no longer controlled (701.21a, 609.3); delayed payments and "that token" (Satya, Ashling, Echoing Assault, Firion, Foggy Swamp
    Visions; 118.12a, 603.7).
  - Chunk 4: unpayable optional costs offered (118.3, 601.2h); unpayable modes with costs (700.2h); a card in a graveyard could be
    left unfound (701.23b); offered maxima (201.2b, 608.2d, 700.2a); Push // Pull; Reviving Vapors; Rogues' Gallery and All Suns' Dawn
    could choose one target twice (115.3); questions that didn't name their object.
  - Chunk 5: questions with debug text; "you may" with nothing to do (608.2d); unpayable choices of additional costs (118.3);
    a reduction for a target that isn't there (601.2h); a spell paying for itself (601.2a, 701.4a); Scorching Lava, Carbonize and
    Disintegrate exiled planeswalkers (115.4); crew, saddle and teamwork with no creatures (702.122a); cards ordered before a
    shuffle (401.4, 701.24a); a discard asked twice; Metamorphic Alteration's structure log; target texts of 504 cards; identical
    draw replacements told apart.
  - Final step: Hierophant Bio-Titan's counters were offered without a maximum, and it was listed as castable with any number of
    lands (118.3, 601.2h).
- **Review's most frequent test errors:** a keyword or ability only shown to be present, never used; no decoy, or one of the wrong
  kind, for a filter; no bystander for a mass effect; "N or more" tried only at N; the minimum and maximum offered not asserted;
  "can't be regenerated" not shown with a regeneration shield; what a granted ability's controller is.
- **Register:** new provisional `graveyard-match-must-be-found`; changed: `together-choice-completed-by-the-player` (provisional),
  `together-targets-replaced-by-the-first-group` and `castability-is-optimistic` (decided: the user is asked to confirm the added
  sentences). New discrepancy: Nissa's Encouragement (2017-07-14) against 701.23b.
- **Left open:** docs/agents/engine-gaps.md, "Left by verified-gap-5", with five older defects the review of the last fix
  found (Awaken the Blood Avatar, Jötun Grunt and Psychic Vortex first).

## Next ranking (Dec 23)
2,604 round-trip cards aren't verified. By number of unexercised structures: one 1,789, two 707, three 68, four 3; the other 37 have
none. (3,290 compiled cards fail the round trip: the roundtrip-pairs items.)
1. **Triggered abilities: 1,754 cards blocked by one structure** (1,747 structures) - the rest of verified-gap-4's part. By family:
   +1/+1 counters 223, keyword grants 200, pumps 189, returns 152, draw 110, looking at the top of a library 100, other counters 95, life 89,
   search 87, destroy 84, tap and untap 66, exile 62, mill and scry 58, sacrifice 38, discard 38, others 163.
2. **This part is done but for 19 cards** that had two blocking structures (or failed the round trip) before: static - Wingrattle and Watchwing Scarecrow
   (one structure), Favor of the Overbeing, Skeleton Key, Whiplash Wordsmith, Malevolent Hermit, This Town Ain't Big Enough,
   Security Bypass, Hundred-Handed One; activated - Gallia, the Merrymaker, Sanar, Unfinished Genius, Aethertorch Renegade, Minion
   of Tevesh Szat, Cooking Campsite; spell - Thing Swing, Explore the Underdark, Haunting Misery, Tears of Rage; keyword -
   Lashwrithe.
   A list for one short chunk together with 3 (`verified --gain 50 --gain-tsv` has them all).
3. **778 cards blocked by two or more structures**: rank them after 1 has landed, since most have a triggered ability.
4. **36 cards are blocked only because the sweep never cast them** (35 never legal, one never chosen): counterspells and removal for a
   color (Blue and Red Elemental Blast, Flashfreeze, Combust, Encase in Ice, Mind Harness), narrow targets (Hex, Feast of Blood,
   Despark, Regicide, Daybreak Coronet, Chained to the Rocks), very expensive ones (It That Betrays, Earthquake Dragon). Decks in
   `every_card.rs` that hold what the card needs would verify them without a new test; the cheapest cards left.
5. **Phoenix Fleet Airship**: speed of `recompute` with many copies.

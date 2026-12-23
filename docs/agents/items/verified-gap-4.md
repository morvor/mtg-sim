# verified-gap-4: raise the verified count, triggered abilities

Verified is 24,114 of 32,111 (75.1%). Method, rules and pitfalls: docs/agents/items/verified-gap-1.md and verified-gap-2.md (read both, and verified-gap-2's
"Next ranking"). This item takes the **triggered-ability** structures of that ranking, largest families first (tokens, damage, +1/+1 counters, pumps, keyword
grants); verified-gap-5 takes spells, statics and the rest at the same time. Stay in your part. Rank again first: the list is from Dec 11.

Work in chunks of 200-400 cards, each reviewed and landed on its own. Every test uses a real card, asserts what the Oracle text and the CR give, and has a decoy where a filter, condition
or choice could be wrong. A failing test is a finding: fix the engine or the test. Every ruling of a card is read before a reading is called open.
At the end regenerate the tier file and coverage reports (don't hand-merge them against verified-gap-5) and write the next ranking. Memory: verified-gap-1 was OOM-killed
once; one full build at a time. Reviewer at effort max samples at least 30 tests a family and mutates expected values. Yield row; notify after the last chunk.

## Done (Dec 23)
The five families the item names (tokens, damage, +1/+1 counters, pumps, keyword grants), 1,048 cards in four chunks, each written
by implementers at high effort, reviewed at max effort and landed on its own, then this final step. Tests: `tests/cards/vg4{a..k}_*.rs`,
table-driven cases on real cards.

| Chunk | Cards | Landed | Engine bugs | Compiler bugs | Test errors: implementers | Review |
|---|---:|---|---:|---:|---:|---:|
| 1 Tokens | 275 | ac1ba92 | 1 | 0 | 18 | 186 |
| 2 Damage | 209 | 976f2cd | 1 | 1 | 16 | 153 |
| 3 +1/+1 counters | 209 | fd4431df | 3 | 3 | 16 | 125 |
| 4 Pumps, keyword grants | 355 | 484744aa | 5 | 4 | 47 | 156 |
| **Total** | **1,048** | | **10** | **8** | **97** | **620** |

- **Verified:** 24,115 when the item started (24,114 in the tier file) -> **26,756 of 32,111 (83.3%)**, with verified-gap-5's 1,573. All
  1,048 cards of this item are verified; no card lost a tier.
- **Structures exercised:** 22,567 -> 25,217 of 28,784 (87.6%), again both items together; triggered 71.2% -> 80.3% (8,325 -> 9,391).
- **Re-sweep** on the final code before the last merge: the 2,309 names the fixes touch or the tests use (2,293 in the pool), 2 games each,
  0 failures. Intervene, Keep Safe, Psychic Rebuttal and Rebound found no legal target in their two games and were swept again with
  `--games-per-card 12` (48 games, 0 failures, all four cast).
- **Engine bugs**, each with a regression test:
  - Chunk 1: Decree of Justice's "you may pay {X}" never asked for X (107.3e, 107.3f, 702.29c).
  - Chunk 2: an Aura's or Equipment's "defending player" was the first one, not the one its creature attacks (Kusari-Gama, Latulla's
    Orders; 508.5, 802.2a). In the harness, `TestGame::set_step` kept a combat it had left.
  - Chunk 3: the power of a creature returned to a hand was read from the card (First Responder; 608.2h), also for commanders,
    unearthed and melded permanents; a melded commander that splits up counted as not moved (903.9c); dividing counters
    panicked when an earlier instruction had moved a target (Rhino, Terrible Trampler; 115.3, 400.7).
  - Chunk 4: "a spell that targets a creature" matched creature cards in graveyards and creature spells (Inkshape Demonstrator and
    about 60 others; 109.2, 115.9b); the same for "a creature becomes the target" (Gargos, Vicious Watcher and 22 others), Esior's
    tax (903.3d) and Battlefield Thaumaturge's reduction (601.2f); "you may sacrifice two" with one (Strefan; 118.12, 608.2d).
- **Compiler bugs:** Kusari-Gama's "each other creature"; Vampiric Embrace's "that creature"; "other target creature" after a target of
  another kind (Rhino, Kinetic Ooze, Amy Rose); "[lands] returned this way" (Charge Across the Araba and three more); Livaan's
  "that spell's mana value"; one "until end of turn" for two changes (Moku, Agrus Kos); Festering Newt's "instead"; an unreadable
  list of trigger events took exponential time (Syr Konrad's Squire, Chira).
- **Review's most frequent test errors:** no near miss for a trigger's qualifier; effects on other players or objects, or who is asked,
  unchecked; an amount or threshold that coincides with another reading, or tried on one side only; a filter without a decoy
  that differs in one quality; an intervening "if" checked only by the result (603.4: nothing may go on the stack).
- **Register, all new and provisional (the user decides):** `other-than-damaged-and-equipped-creature`,
  `vampiric-embrace-counter-on-the-enchanted-creature`, `other-target-than-the-last-of-its-kind`,
  `sentence-after-a-declined-may-still-applies`. No ruling discrepancy.
- **Left open:** docs/agents/engine-gaps.md, "Left by verified-gap-4".

## Next ranking (Dec 23)
2,035 round-trip cards aren't verified. By number of unexercised structures: one 1,230, two 700, three 68, four 3; the other 34 have none.
(3,285 compiled cards fail the round trip: the roundtrip-pairs items.) Families as in verified-gap-2's table.
1. **Triggered abilities: 1,189 cards, each blocked by one structure.** Other or mixed 189 (copies, control, transform, proliferate, connive,
   manifest dread, "can't be blocked", putting cards onto the battlefield), return 133, draw 115, other counters 108, life 90, search 87, destroy 84,
   exile 80, look at the top 75, tap and untap 75, mill, surveil and scry 60, sacrifice 42, discard 39, costs 5; and the 7 that verified-gap-4's
   families have gained since: Additive Evolution, Adrenaline Jockey, Ornery Tumblewagg, Kassandra, Eagle Bearer, Invasion of
   Karsus, Sardian Avenger, Fire Nation Occupation. Three to four chunks.
2. **The other kinds: 22 cards** (static 9, activated 7, spell 4, keyword 1, mana 1): verified-gap-5's list, without the cards done since,
   and with Bristly Bill, Spine Sower, Preston, the Vanisher and Redshift, Rocketeer Chief. A tail for the last chunk of 1.
3. **771 cards blocked by two or more structures** (700 by two): rank them once 1 has landed.
4. **33 cards are blocked only because the sweep never cast them.** Four such cards were cast as soon as they had 12 games instead of 2:
   try `--every-card --names FILE --games-per-card 12` on all 33 first, then decks in `every_card.rs` for the rest.
5. **Phoenix Fleet Airship:** speed of `recompute` with many copies.
6. Complicate, Deem Worthy and Resounding Roar: no test names their cycle triggers, and they never triggered in chunk 1's sweep (the last two
   are verified, since other cards exercise the structures).

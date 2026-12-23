# research-settled-2: the other readings settled from evidence (Dec 23)

Same terms as research-settled-1 (which says how to record them). The skeptic file and case are named; its "cleaner form" is the one to implement.
1. skeptic_3 1a, 1b: Camouflage: a lone creature doesn't block an attacker with menace; from a pile too big for "can't be blocked by more than one creature" the defending player keeps one (1b's evidence is thin:
   register that part provisional).
2. skeptic_3 1d, 1e: Grafdigger's Cage and the like look at the card in its old zone: Yedora is stopped; Magar, Yarus, Missy and Cybership aren't for noncreature cards (say in the entry that no source names
   them); manifest and cloak stay stopped.
3. skeptic_3 1f: Scars of the Veteran checks "if it's a creature" as it resolves. 2c: the player is asked the order of cost reductions only when the totals differ, the cheapest as default. 3b: Captain
   America divides before paying (601.5; order only).
4. skeptic_3 5a: "your commander" on Commander's Plate is the Plate's controller's. 5b: War's Toll, Viashino Bey, Ekundu Cyclops, Magnetic Web with an attack tax or a limit on attackers.
5. skeptic_5 1: a dependency loop starts when its oldest remaining member depends on nothing outside it (`pick_next_effect`); change `crates/mtg-layers-ref` too (reading 5(b)), by a clean-room subagent.
   skeptic_5 3: under banding the attacking player assigns combat damage first (703.4k, 101.4).
6. skeptic_1 7: with shared team turns, "that player" in "whenever a player attacks you" is the player who attacked (ten cards; engine-fixes-dec23-3 may have done part). Norn's Decree waits for the user.
7. skeptic_4 5b, 5c: Helm of Obedience with Leyline of the Void or Rest in Peace: the owner must let Darksteel Colossus be exiled in the end; Grindstone with Painter's Servant goes on past one shuffle-back card.
   The draws (two such cards, Wheel of Sun and Moon) wait for the loops work: register them as deviations.
8. Kept as they are, now decided: every row the reports call SETTLED-KEEP, and 24, 21, 49, 75, 99, 8, 35, 77, 84, 9, 106 (106 stays a deviation: the entry must say the engine departs from the rule); row 38
   too (Grip of Chaos doesn't trigger Psychic Battle: the Scourge FAQ, May 19, 2003). Bring their entries up to date with the sources and the "register text to correct" lists in every file, and add the
   discrepancy-log entries out_a5, out_a4, out_d6 and arch_1 name (Thieves' Auction's two rulings contradict each other: don't call one outdated).
Still the user's: rows 1, 63, 22, 30, 50, 109, the Hero half of 40, and everything on the list in user-decisions-dec23.md.
Reviewer at effort max. Re-sweep the cards touched. Land in chunks. Notify.

**Added Dec 23, 12:15 UTC:** diff-triage-1 landed (ea96c2569) with point 4's War's Toll part: entry `conditional-attack-requirements-in-force` (provisional). Merge it first and don't write a second mechanism.
Its reading gives every answer skeptic_3 5b quotes (Stephenson and DeLaney, Apr 5, 2007; Milne; Cranial Insertion 58 and 348): add those sources and mark it decided, settled from evidence. Its difference from
skeptic_3's wording (its alternative 2: with a limit on attackers, may Grizzly Bears take the place of a creature with a conditional requirement?) has no source: say so in the entry and leave that sentence
provisional.

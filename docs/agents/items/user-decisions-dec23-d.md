# user-decisions-dec23-d: implement the user's answers on the Dec 23 list, items 6, 7, 11-77, A and B

The answers with the user's words are in docs/agents/items/user-decisions-dec23.md, "answered in fives" (never edit it; implement every row there that no earlier item has, items 1-5 and 8-10 being
user-decisions-dec23-c's); the evidence, the "cleaner form" and the reach are in docs/agents/reports/online-research-dec23-2/ (skeptic files, then arch files). Set each entry to "Decided by the user, Dec 23"
with their words and the sources; keep the old reading under Alternatives.
6. `exile-by-your-replacement-effect-isnt-your-ability-exiling` (skeptic_2, case 8): an ability whose replacement effect does the exiling exiles it: Hero of Bretagard and Ranar with your own Rest in Peace or
   Kalitas. "Causes" cards stay as row 40.
11. `cast-grant-have-after-cast` (skeptic_2, case 2): Shadow the Hedgehog's grant ends when Shadow leaves and reaches spells already on the stack. Blitz stays as it is.
12. Priority Boarding (skeptic_2, case 5a), the premise of `linked-this-way-includes-copies`: a reflexive trigger, which works after the enchantment has left.
13. `conditional-pt-setting-not-cda` (skeptic_1, case 2): Angry Mob and Gaea's Liege have one characteristic-defining ability, in every zone, layer 7a. The layers reference reads the engine's export: if
    layers-diff disagrees, a clean-room subagent decides which side is wrong.
14. `full-text-undefined-mana-cost` (skeptic_1, case 3; arch_2): Volrath's Shapeshifter has the card's missing mana cost, mana value 0 and its colors only.
15. `reflexive-per-counters-put` (skeptic_2, case 6a): fewer than N counters is no trigger; once for every N, rounded down, stays.
16. `alteration-host-of-two-types` (skeptic_2, case 7a). 17. Bolster (skeptic_2, case 5b): with Eye of Doom and Mikey & Mona (item 29).
18. A God returned "as a Zombie" (skeptic_4, case 4b), in the narrower form given there. 19. `jeweled-amulet-several-types` (out_d4, case 16).
20. `if-you-do-any-number-removed` (skeptic_2, case 3, the narrower form) and `impossible-choice-options-not-offered` (skeptic_2, case 5c).
21. Rootweaver Druid's cards enter at once for all players, as Círdan's do (skeptic_3, case 4d). Log both cards' own rulings in docs/RULING_DISCREPANCIES.md.
22. Tempt with Immortality: your extra creatures are all chosen, then return together (docs/agents/reports/tempting-offers-dec23.md; skeptic_1, case 4). user-decisions-dec23-c left it one after another: finish the entry.
23. `commander-tax-in-life-separate-payments`: Liesa's tax is one payment of the total (skeptic_5, case 6; arch_1, row 30).
24. Season of the Witch with a limit on attackers (skeptic_3, case 5c, "Form if changed").
25. Bludgeon Brawl: Equipment replaces the artifact's other artifact subtypes (205.1a; skeptic_5, case 7), so no Treasure, Food or Vehicle; its abilities stay. The user chose this against the recommendation: register it, log the
    ruling of 2011-06-01 in docs/RULING_DISCREPANCIES.md as contradicting 205.1a, and change row 43's Darksteel Garrison example and its test. Check every other effect that sets an artifact subtype without "in
    addition to its other types"; Dan Lewis, Arterial Alchemy and Armed with Proof have those words and stay.
26. Rows 1 and 63 stay as they are, "Decided by the user", marked **unresolvable by the current rules**: add that as a field or phrase the register's index can list (a short section in docs/INTERPRETATIONS.md of entries no
    current rule settles), so a later CR update or ruling makes someone look at them again (mention it in docs/NEW_SET.md's CR step).
27. Counters put by different players at once (skeptic_1, case 6b): one event with a part for each player. 28. Norn's Decree (skeptic_1, case 7): the player whose attack caused the trigger.
29. Eye of Doom and Mikey & Mona (skeptic_2, case 5b). 30. Brazen Cannonade without a combat (skeptic_2, case 6b): ends as the postcombat main phase begins.
31. `entering-counter-addition-goes-to-the-controllers-part`: the entering creature's controller chooses which player's part gets the extra counter when there are two; one part alone takes it, as now.
37. Keep; add the new evidence (docs/agents/reports/until-end-of-turn-triggers-dec23.md) to the entry. 38. Keep, marked unresolvable like 26. 39. and 40. Keep: "Decided by the user".
41. `cipher-copies-only-a-card-still-in-exile`: the trigger copies the encoded card from its last known information (608.2h), the copy created in exile (707.12); rename the entry. The rulings on linked abilities (Isochron
    Scepter, Spellweaver Helix, Prototype Portal; 607.2a) stay as they are. 42-54. Keep: "Decided by the user, Dec 24". 55. Keep; add the Archetype rulings (docs/agents/reports/guardian-beast-dec24.md) to
    the entry. 56-60. Keep; 59 goes with item 19 (say so in both entries).
56b. `exiled-cards-copied-only-while-in-exile`: Baron Helmut Zemo copies the cards its cost exiled from last known information, though one has left exile, like Osgir (`token-copy-of-a-card-the-cost-exiled`) and cipher (item 41).
61-63 and 65. Keep. 64. `source-exiled-or-exerted-for-mana-last`: the automatic payment never activates a mana ability with exert in its cost (Oasis Ritualist, Arena of Glory's second ability): a spell only it could pay for isn't
    offered until the player has activated it, with priority or while paying where the engine lets them. Exiling its own permanent stays. Rename the entry; tests both ways.
66, 67, 69, 70: evidence in docs/agents/reports/items-66-70-dec24.md.
66. `flagbearer-among-the-announced-number`: the user chose this against the recommendation. If a legal choice of targets includes a Flagbearer, the number announced can't be too small to include one ("up to N", "any number of", strive).
    Choices of 601.2b (X, modes, kicker) aren't forced. The entry's other half (a Flagbearer the player couldn't pay for) stays; what follows when that is the only Flagbearer is yours to settle, as provisional.
67. Keep, marked unresolvable like 26 and 38. 68 and 70. Keep; add Nathan Long's answer to 70's entry.
69. `unpreventable-damage-once-per-source`: one application for all the damage dealt to the creature at once, preventable or not; rename the entry. "If a source would deal damage" (Nine Lives) stays one for each source. Log the rulings
    of Unstable Footing and Leyline of Punishment as narrower than stated in docs/RULING_DISCREPANCIES.md. A clean-room subagent updates the replacement reference's reading 26 from a rules-only brief (615.12a, 615.13, 120.4d and the
    cards' rulings).
7, 71-77, A (`together-targets-replaced-by-the-first-group`) and B (`castability-is-optimistic`). Keep: "Decided by the user, Dec 24" (7: both entries of the answers file's row). If research-settled-1 has changed one of 72-76 or its evidence since, keep the user's reading and add the evidence; if the evidence
    contradicts it, say so in the report instead of changing it.
Merge user-decisions-dec23-c first if it has landed. Reviewer at effort max. Land in chunks. Re-sweep the cards touched (`--names`, --threads 2). Notify.

## Done, Dec 24
Every point above has landed: 13, 14, 18, 25 (c1176a934); 6, 11, 12, 15-17, 20, 29, 30, 41, 56b (de8eabeac); 19, 23, 64, 66, 69 (ef75b81f4); 21, 22, 24, 27, 28, 31 (5906edefe); the rest, register only, with this section.
- The user's later answers 102 and 104 (deep-review-dec24.md) take back part of 6 and 18; that item changes the engine and the entries.
- Provisional entries this item added that still need the user: `flagbearer-that-cant-be-paid-for-stops-the-spell`, `tempt-with-discoverys-extra-lands-in-one-search`, `fixed-change-to-several-players-counters-in-one-chosen-part`. (Its other three,
  `type-given-on-returning-goes-with-the-creature-type`, `replaced-spell-or-ability-exiles-the-permanent-too` and `a-cost-isnt-a-spell-or-ability-exiling-a-permanent`, are settled in deep-review-dec24.md.)
- Primal Vigor left the verified tier: a hang with eight in play and Chrome Dome's token copies, as the layer code slows with the cube of the permanents. Cause and proposal in docs/agents/engine-gaps.md.
- Register and README texts left over: points 4 and 5 of register-followups-dec24.md.

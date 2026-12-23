# user-decisions-dec23-d: implement the user's answers on the Dec 23 list, items 6 and 11-20 (and later answers)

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
16. `alteration-host-of-two-types` (skeptic_2, case 7a). 17. Bolster (skeptic_2, case 5b): bolster only; Eye of Doom and Mikey & Mona wait for item 29.
18. A God returned "as a Zombie" (skeptic_4, case 4b), in the narrower form given there. 19. `jeweled-amulet-several-types` (out_d4, case 16).
20. `if-you-do-any-number-removed` (skeptic_2, case 3, the narrower form) and `impossible-choice-options-not-offered` (skeptic_2, case 5c).
Merge user-decisions-dec23-c first if it has landed. Reviewer at effort max. Land in chunks. Re-sweep the cards touched (`--names`, --threads 2). Notify.

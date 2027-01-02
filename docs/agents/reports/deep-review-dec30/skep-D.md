# Skeptic D: ids 145-149 and D6

## Part 1. My own answers, written before opening inv-D.md (first pass: CR of Nov 6 2026, Oracle texts and rulings in data/ only)

- D1. Yes, it triggers. The payment or discard is part of the one event that puts the permanents onto the battlefield (CR 603.6d; War-Leech ruling 2022-09-09 "It happens at the same time"; Rhythm of the Wild ruling 2019-05-03 on Rescuer Sphinx), life loss and discarding are not in
  the look-back list 603.10a-g, so objects existing immediately after the event are checked (603.10): Vilis and Bone Miser are there. A permanent already on the battlefield that leaves in the same event isn't there afterwards: no trigger. LIKELY about 80%. Against: 614.12a, old rulings "right before it enters" (Wood Elemental, Overlaid Terrain, Shimatsu).
- D2. "A source" effects: once per source and recipient (615.10 and its example; Nine Lives and Cover of Winter rulings). "Damage would be dealt to X" and "the next time damage would be dealt to X": once to all the damage of that time (Force Bubble, Oathsworn Knight, Undergrowth Champion, Phantom Nishoba, Mirrorwood Treefolk, Glarecaster, Pariah 2024). 700.1 explains both: SETTLED.
  The mix: affected player orders freely (616.1e); whether the per-source effect may be applied to one source's damage, then the whole-damage effect: nothing in data/ says it; by 700.1 each source's damage is its own event for the first effect, so I lean to "yes, one by one", about 60%.
  Vigor: once per creature, one placing of counters. Redirected damage joins the other damage to the same creature if redirected first: one event for effects that count, about 80%.
- D3. Ashiok first: 616.1g (paying life contains losing life, which contains the total being reduced); so no life is lost, neither Enduring Angel nor Bloodletter applies; the cost is paid (118.11). About 90%. Two life payments in one cost: 601.2h speaks of "costs in any order" and 601.2b of "each of those symbols": several payments, so with cards for one but not all, one is replaced and the
  other paid with life; about 60%.
- D4. No: a waiting marker has no turn, no steps, so nobody receives priority for its stack (117.3a, 807.4 "Each turn marker represents an active player's turn"), and 807.5b lets a player choose only among stacks for which they have priority: it goes on the running turn's stack. About 75%.
- D5. {1} and 2 life: the choice is made in 601.2b, before 601.2f; "the mana in that cost" counts mana, not life. About 88%.
- D6. Three mana plus the life (Trinisphere ruling 2020-08-07 "if the mana component of the spell's cost is less than three mana"). Agrees with D5. About 95%.


## Part 1b. My own answers after my own research, still written before opening inv-D.md

- **D1**: triggers for the permanent that enters, about 80%. The effect of "As ~ enters" is "part of the event that puts the permanent onto the battlefield" (603.6d); the objects that exist right after an event are checked (603.10); life loss and discarding aren't in the look-back list. A permanent that leaves at that time doesn't trigger (same rule). Against: the choice comes before (614.12a) and some old rulings and columns say the payment does too. The best word for "at the same time" is Jess Dunks, 2026-04-24, on devour ("they aren't actually sacrificed until the moment the creature enters"), who two weeks earlier called the rules ambiguous.
- **D2**: which effects apply per source and which once: settled by 615.10, 700.1 and the rulings (Force Bubble, Phantom Nishoba, Pariah, Nine Lives, Cover of Winter). The mix: no official word found. The affected player orders the effects freely (616.1e); whether the doubler can be applied to one source before and to the other after the whole-damage effect: about 60% yes; the strict reading (616.1g, always the whole-damage effect first) about 10%. Vigor: once for all the damage dealt to one creature. Redirected damage: one event with the other damage to the same creature, about 80%.
- **D3**: Ashiok first (616.1g, "paying life" contains "losing life"), 90%; the cost is paid (118.11). Two Phyrexian symbols in one mana cost: about 55-60% one event; life in an additional cost beside them: a separate event, about 80%.
- **D4**: No: it goes on the stack of the turn that is running, 75-80%. The waiting marker has no turn, so no phase and nobody has priority for its stack.
- **D5**: {1} and 2 life, about 88%.
- **D6**: three mana and the life, SETTLED by a rules NetRep (Nathan Long, judge forum 48018, 2019-01-21, Dismember under Trinisphere: "1BB, 2B and pay 2 life, or 3 and pay 4 life"). D5 agrees with it: life isn't mana.



## Part 2. Verdicts, after reading inv-D.md

**How it was checked.** Every ruling quoted in inv-D.md was compared with data/rulings.jsonl.gz: all are word for word, with the right date. Fetched again from the source today, verbatim, with author and date right: the bulletins, FAQ and columns that answers rest on (archive.ormos.uk: 2002-09, 2003-09-20, 2004-01-22, 2004-06-19, 2005-11-05, 2006-02-04, 2011-06-10, 2017-01-20, 2017-04-28, 2021-06-18), the Bluesky posts with their whole threads, the judge forum topics 2413, 4521, 4617, 8542, 15946, 16159, 16936, 38698, 44107, 45775, 46001, 48018, and Cranial Insertion (CI) 48, 52, 197, 213, 240, 283, 332, 634, 680, 727, 1318, 1332, 1638, 2165, 2465, 2487, 2508, 3172, 3557, 3850, 3862, 4259. Only in the investigator's copies: the pages in which nothing was found (Gen Con reports of 2014 and 2015, Garfield's feature of 2011, rules changes of 2007 and 2010).

| Question | Investigator | My verdict |
|---|---|---|
| D1, permanent entering at that time triggers | LIKELY 95 % | **confirmed, lowered: LIKELY 90 %** |
| D1, permanent leaving at that time doesn't | LIKELY 97 % | **confirmed, lowered: LIKELY 93 %** |
| D2a, once per source or once for all: the wording decides | SETTLED | **confirmed: SETTLED** |
| D2b, the mix | OPEN: source by source 75 %, whole-damage effect first 15 %, doubler for all sources or none 10 % | **confirmed OPEN, shares shifted: 75 % / 9 % / 16 %** |
| D2c, Vigor: once per creature, one placement of counters | LIKELY 90 % | **confirmed: LIKELY 92 %** |
| D2d, redirected damage joins the other damage | LIKELY 93 % | **confirmed: LIKELY 92 %** |
| D3a, Ashiok first | LIKELY 85 % | **confirmed: LIKELY 85 %** |
| D3a, the cost is paid whatever replaces it | SETTLED | **confirmed: SETTLED** (118.11) |
| D3b, several symbols of one mana cost = one payment | LIKELY 88 % | **confirmed, lowered: LIKELY 80 %** |
| D3b, a symbol and an additional cost of life | OPEN, one payment 60 % | **CORRECTED: two payments, LIKELY 70 %** |
| D4, nothing goes on the waiting marker's stack | LIKELY 80 % (trigger), 90 % (spell) | **confirmed: the same** |
| D5, {1} and 2 life | LIKELY 97 % | **confirmed: LIKELY 96 %** |
| D6, life isn't mana, the minimum fills up with generic mana | SETTLED | **confirmed: SETTLED**; D5 agrees with it |

### Corrections, and what the investigator missed

- **D1.** The evidence against is stronger than quoted. In the thread of June 2025 Tabak says of an event replaced by two actions: "I can't find any rules to support" that they are simultaneous, they happen "sequentially, just like everything else" (2025-06-27, two posts, https://bsky.app/profile/wotcmatt.bsky.social/post/3lsmaq6bfmk22 and https://bsky.app/profile/wotcmatt.bsky.social/post/3lsmaq6hrps22) and "Multiple verbs always indicate separate actions" (2025-06-28, https://bsky.app/profile/wotcmatt.bsky.social/post/3lsncbsu4722w); then, the same day, "The two actions are still part of the same event." The answer survives because 603.10 asks who is there after the *event*. On 2026-06-04 Tabak withdrew an answer about counting something as a creature enters ("this might be weirder than I initially gave it credit for", https://bsky.app/profile/wotcmatt.bsky.social/post/3mni3le5fzk2j); I found no later one. Three sources given for R1 don't prove it: CI 213 only says that nobody gets priority in between, Kindred Discovery's is an enters trigger, and Saturday School #83 says the Minion is in play when the *trigger resolves*.
- **D2a** attacked hardest. One contrary answer exists: John Carter, 2006-02-04 (https://archive.ormos.uk/en/articles/saturdayschool/2006/02-04-the-gruul-hounds-of-war) let "each source deal their damage to each of the Shielded creatures (as you see fit)". The ruling on Pariah of 2024-04-12 says the opposite ("You can't divide … combat damage dealt by multiple creatures simultaneously") and is newer and official. I found no ruling against the rule; a judge couldn't reasonably dispute it.
- **D2b.** Missed: three posts of Dunks against "the whole-damage effect must come first" (quoted in P2). Also, the author of CI 1332, the best source for "source by source", is Eli Shiffrin, rules manager two years later.
- **D2c.** Undergrowth Champion (2015-08-25) and Phantom Centaur (2022-12-08) have Vigor's own template ("If damage would be dealt to …, prevent that damage and …") and are better evidence than Vizier of Remedies: "its prevention effect will apply once to all that damage."
- **D2d.** One consequence to test: a *prevention* effect used before the redirection applies again to what is redirected (616.1f; only unpreventable damage is excepted, 615.12a), so Vigor or Undergrowth Champion then works twice; a *replacement* effect such as Phytohydra's doesn't (614.5).
- **D3a.** The rulings on Exquisite Blood (2012-05-01, "An opponent paying life also causes loss of life") and Vilis, filed under "one event with two names", fit the other reading at least as well: what causes a thing isn't that thing. Kitachewsky's answer of 2013-06-18 (forum 4617), quoted for free choice, says more when read whole: being put into the graveyard is "a part of destruction", and whoever replaces that part first finds that "the event as a whole is still a destruction, so regeneration is still applicable". With 616.1g (2017) that relation puts the whole first. And even under free choice Ashiok's effect would by this logic still apply after Enduring Angel's, because the event as a whole is still a payment of life: two cards exiled all the same. So the investigator's table is too sure of "nothing exiled, Angel transformed" for reading (B), and the *result* under A is safer than the order.
- **D3b, symbol and additional cost.** Missed: the only official answer I know of on what "in any order" (601.2h) means for effects that count events, Dunks, 2026-01-22 (P7). It is the reason for the correction. For the other side the investigator could have said more: 508.1j has the same "in any order" for costs to attack, and yet Wizards calls those "aggregated and … paid all at once" (Tax Taker, a playtest card, 2024-11-08).
- **D4.** Four more Wizards pages read, none says anything on stacks: Garfield's "Lost in the Shuffle: The Grand Melee" (reprinted 2011-03-14), "The Way of the Melee" (2007-08-10), "Gen Con 2008" (2008-08-26), "The Grandest Melee" (2008-10-02).
- **D5.** The sentence "If this would make an ability cost 0 or less mana to play, it costs {1}, plus any nonmana costs" is Heartstone's card text of 2002 printed in the answer, not Paul Barclay's own words. It still shows what the wording means.
- **D6 and "the cost is paid" (D3a)** attacked: nothing contrary found, and the steps they rest on are unchanged (choice in 601.2b, total in 601.2f; 118.11). A reasonable judge wouldn't dispute either.
- **A trap for D5 and D6 that the investigator doesn't mention: K'rrik, Son of Yawgmoth.** Life paid for a Phyrexian symbol is chosen before the total is worked out; K'rrik's life is paid afterwards, in place of a {B} that stays in the total: "K'rrik's ability doesn't modify or reduce costs you pay. It changes only how you may pay those costs." (2019-08-23). So with K'rrik you may announce {B}: Hex Parasite with X = 2 under Training Grounds then costs {B}, paid with 2 life alone; Dismember under Trinisphere costs {1}{B}{B}, paid with {1} and 4 life. Both are worth a test beside the ordinary cases.
- **Test situations** in inv-D.md: recomputed, all right. For the symbol with an additional cost use real cards: Gut Shot at Terror of the Peaks (P7). For D2b, Dictate of the Twin Gods with one shield of Decorated Griffin and attackers of 2 and 3 tells the whole-damage-first reading (8 only) from the others (8 or 9).


## Part 3. For the person who decides

CR = the rules of 2026-11-06. "Ruling" = Wizards' ruling of that card and date (data/rulings.jsonl.gz). CI = Cranial Insertion, a judges' column, not official. Posts by Jess Dunks (Magic's Game Rules Architect) and Matt Tabak (Wizards, rules manager from 2010) are official when marked #WotCstaff.

### P1 (D1). Life paid as a permanent enters

**Situation.** One Genesis Wave puts Vilis, Broker of Blood ("Whenever you lose life, draw that many cards.") and Phyrexian Processor ("As this artifact enters, pay any amount of life.") onto the battlefield together, and you pay 3 life. Do you draw 3 cards? And do you, if Vilis was already there and goes back to your hand in that same moment (for Rescuer Sphinx, entering beside the Processor)?

**A. The payment is part of the entry: 3 cards for the Vilis that enters, none for the one that leaves.**
For:
- CR 603.6d, on "As this enters": the "effect occurs as part of the event that puts the permanent onto the battlefield"; 603.10: "objects that exist immediately after an event are checked", and losing life or discarding isn't among its exceptions.
- Ruling Bioessence Hydra, 2019-05-03, on counters a planeswalker enters with beside it: "they will cause its last ability to trigger."
- Ruling Monstrous War-Leech, 2022-09-09 ("As this creature enters, … mill four cards"): "It happens at the same time that Monstrous War-Leech enters the battlefield".
- Jess Dunks, Magic's Game Rules Architect, 2026-04-24, on devour: "they aren't actually sacrificed until the moment the creature enters." https://bsky.app/profile/wotcjess.bsky.social/post/3mkb7xjsr6c2j
- For the one that leaves, ruling Dralnu, Lich Lord, 2021-03-19: "Any abilities of the sacrificed permanents that would trigger on that damage don't trigger".

Against:
- No source names a payment of life or a discard.
- Dunks, 2026-04-09: "there may be some ambiguity that needs to be cleaned up." https://bsky.app/profile/wotcjess.bsky.social/post/3mj3ncq4tis2y

**B. The payment comes before the entry: no card for the Vilis that enters, 3 for the one that leaves.**
For:
- Ruling Shimatsu the Bloodcloaked, 2004-12-01: "You sacrifice the permanents before Shimatsu enters"; Overlaid Terrain, 2004-10-04: "right before this enchantment enters".
- Matt Tabak, 2025-06-27, on two actions in one replaced event: "sequentially, just like everything else." https://bsky.app/profile/wotcmatt.bsky.social/post/3lsmaq6hrps22

Against: 603.6d; Tabak a day later in the same thread (this post without #WotCstaff): "The two actions are still part of the same event." https://bsky.app/profile/wotcmatt.bsky.social/post/3lso7qawu3c2w

**Recommendation: A, 90 % for the permanent that enters, 93 % for the one that leaves.**

### P2 (D2b). A doubler for "a source" and an effect on all the damage

**Situation.** You control Furnace of Rath ("If a source would deal damage to a permanent or player, it deals double that damage … instead.") and Phytohydra ("If damage would be dealt to this creature, put that many +1/+1 counters on it instead."). The Hydra is blocked by a creature with power 2 and one with power 3. Can you get 5, 7, 8 or 10 counters, only 5 or 10, or only 5?

**A. Source by source: 5, 7, 8 or 10.**
For:
- CR 616.1: the player "chooses one to apply"; 616.1f: "this process is repeated". CR 615.10, on a "a source" effect: "It will apply separately to damage from other applicable events that would happen at the same time".
- Eli Shiffrin (rules manager from 2016), CI 2014-07-07, a Sliver with absorb blocked by two creatures under Dictate of the Twin Gods: "For each of the two, you may choose to prevent 1 damage, and then double it to 2." https://www.cranial-insertion.com/article/1332
- Rune Horvik on Wizards' site, 2003-09-20: "if damage is dealt by 3 sources, it will apply 3 times." https://archive.ormos.uk/en/articles/saturdayschool/2003/09-20-saturday-school-44

Against: nobody answers this very case.

**B. The doubler is used for all sources or for none: 5 or 10.**
For: CR 614.5: an effect "gets only one opportunity to affect an event"; the rulings speak of "the order in which they apply" (Fiery Emancipation, 2023-09-01), as if each were applied once.
Against: CI 1332, above; for an effect that says "a source" each source's damage is an event of its own (700.1, 615.10).

**C. The effect on all the damage must come first: 5.**
For: CR 616.1g: an effect on "an event contained within the first event … can't be chosen until after the first effect has been chosen."
Against:
- Ruling Dictate of the Twin Gods, 2014-04-26, with a shield against combat damage from any source: "You can either (a) prevent 1 damage first … or (b) double the damage to 6 and then prevent 1 damage".
- Dunks, 2026-01-22, on Esix ("one or more tokens") and Academy Manufactor ("a Clue, Food, or Treasure token"): "You can apply Academy Manufactor's replacement effect first." and "I don't think there should be a prescribed order in this case." https://bsky.app/profile/wotcjess.bsky.social/post/3mczprg3rds2m, https://bsky.app/profile/wotcjess.bsky.social/post/3mczsqumgh22j
- Dunks, 2026-03-24, on two effects on one entry: "I don't think 616.1g applies to any of these situations." https://bsky.app/profile/wotcjess.bsky.social/post/3mht4on325k2w

**Recommendation: A, 75 %** (B 16 %, C 9 %). Players nearly always want 10 (Phytohydra) or 5 (Force Bubble), which A and B both allow, so a wrong choice between those two hardly shows. C would forbid the 10: it is the one to avoid. Worth a question to the rules team.

### P3 (D2c). Vigor and two sources

**Situation.** You control Vigor ("If damage would be dealt to another creature you control, prevent that damage. Put a +1/+1 counter on that creature for each 1 damage prevented this way.") and Hardened Scales. Your Grizzly Bears is blocked by a creature with power 2 and one with power 3. Does it get 6 counters (one placement of 5, plus 1) or 7 (two placements, plus 1 each)?

**A. One application, one placement: 6.**
For: ruling Undergrowth Champion, 2015-08-25, same template: "its prevention effect will apply once to all that damage." Ruling Vizier of Remedies, 2017-04-18, on counters from several creatures' damage: "Its effect doesn't apply separately for each creature dealing damage." CR 615.13: a prevention effect is "applied to one or more simultaneous damage events".
Against: no ruling of Vigor speaks of several sources.

**B. One for each source: 7.**
For: only the comparison with effects that say "a source", which Vigor doesn't.
Against: everything under A.

**Recommendation: A, 92 %.** Two of your creatures damaged at once: one placement on each.

### P4 (D2d). Redirected damage and other damage to the same creature

**Situation.** Your Ripjaw Raptor ("Whenever this creature is dealt damage, draw a card.") wears your Pariah ("All damage that would be dealt to you is dealt to enchanted creature instead."). It blocks a creature with power 2 while one with power 3 is unblocked. Do you draw one card or two?

**A. One event of 5 damage: one card.**
For:
- Callum Milne, CI 2017-10-30, the same two cards with Pyrohemia: the ability "sees the 2 damage all as one instance of damage being dealt, and will therefore trigger only once." https://www.cranial-insertion.com/article/2487
- John Carter, level 4 judge, on Wizards' site, 2005-11-05, Pariah's Shield on Phytohydra under Earthquake: both effects "are trying to apply to one event." https://archive.ormos.uk/en/articles/saturdayschool/2005/11-05-turning-of-the-leaves
- Daniel Kitachewsky, rules NetRep, 2013-06-09: "Damage redirection effects don't modify the number of instances of damage - they just modify the recipients." https://apps.magicjudges.org/forum/topic/4521/

Against: no ruling names redirected damage beside other damage.

**B. The redirected damage is an event of its own: two cards.**
For: nothing found. Against: everything under A.

**Recommendation: A, 92 %.** The order still matters for effects that change the damage: Phytohydra's effect used before Pariah's doesn't apply to what is redirected (614.5), a prevention effect such as Vigor's applies again (616.1f).

### P5 (D3a). Paying life with Ashiok and Enduring Angel

**Situation.** You are at 2 life with Ashiok, Wicked Manipulator ("If you would pay life while your library has at least that many cards in it, exile that many cards from the top of your library instead.") and Enduring Angel ("If your life total would be reduced to 0 or less, instead transform this creature and your life total becomes 3."). You pay 2 life for Gut Shot. Must you exile two cards, or may you let the Angel transform instead?

**A. Ashiok's effect comes first: two cards exiled, 2 life left, the Angel doesn't transform.**
For:
- CR 118.3b: "Paying life is done by subtracting the indicated amount of life from a player's life total": the loss is a part of the payment. CR 616.1g: the effect on the contained event "can't be chosen until after the first effect has been chosen."
- Callum Milne, judge forum, 2015-03-24, on "would be destroyed" beside "would die": "This means the game never gets around to the creature dying, so Anger of the Gods never has a chance to apply." https://apps.magicjudges.org/forum/topic/16936/
- Ruling Ashiok, 2023-09-01: "isn't optional. You can't choose to pay life instead of exiling cards".

Against: Dunks reads 616.1g narrowly (2026-03-24, P2).

**B. The player who pays chooses.**
For:
- CR 119.4: "in other words, the player loses that much life", that is, one event with two names.
- CR 616.1f's example lets a player choose between "would be put into a graveyard" and "would die".
- Daniel Kitachewsky, rules NetRep, 2013-06-18, on destroyed / put into a graveyard: "Both replacement effects are thus eligible". https://apps.magicjudges.org/forum/topic/4617/

Against: 118.3b with 616.1g, a rule of 2017, newer than Kitachewsky's answer. The same answer also says that after the inner effect "the event as a whole is still a destruction", so that the outer one "is still applicable": by that logic Ashiok's effect would apply after the Angel's anyway, and two cards are exiled under B too.

**Recommendation: A, 85 %**, and a little more for its result. With Bloodletter of Aclazotz in the Angel's place it is the same, and nobody would want its doubling first. Settled in either case: the player who pays makes the choice (616.1), never Bloodletter's controller, and "the cost has still been paid" (118.11).

### P6 (D3b). Two Phyrexian symbols in one mana cost

**Situation.** You control Ashiok, are at 20 life and have three cards in your library. You cast Dismember ({1}{B/P}{B/P}) and pay life for both symbols. Is that one payment of 4 life (too many for the library: you lose 4 life and exile nothing) or two of 2 (two cards exiled, then 2 life lost)?

**A. One payment of 4.**
For:
- Ruling Rakshasa Vizier, 2014-09-20, on delve, which also pays "for each" mana: "is a single action. It will cause Rakshasa Vizier's ability to trigger once".
- Justin Hovdenes, CI 2024-07-22, K'rrik cast for three times 2 life beside Vilis: "K'rrik's cost is paid all at once, in one lump sum, so Vilis sees you lose 6 life in one go". https://www.cranial-insertion.com/article/4259
- Matt Tabak, 2026-06-23, on a cumulative upkeep: "All costs are paid at the same time, so the cost becomes "flip three coins," etc." https://bsky.app/profile/wotcmatt.bsky.social/post/3mowdjupbgs2t

Against: the rules under B.

**B. Two payments of 2.**
For: CR 107.4f: each symbol "represents a cost"; 601.2b: the choice is made "for each of those symbols"; 601.2h: costs are paid "in any order". Ruling Norn's Annex, 2011-06-01, on costs to attack: the player "chooses how to pay each cost individually".
Against: 107.4f and 601.2b are about the choice, which comes before the payment; 601.2h speaks of several costs, but no rule says that one mana cost is several.

**Recommendation: A, 80 %.** It also decides whether you may do it at 3 life with a large library: A no (119.4 asks for 4 life), B yes.

### P7 (D3b). A Phyrexian symbol and an additional cost of life

**Situation.** You control Ashiok, are at 20 life and have four cards in your library. You cast Gut Shot ({R/P}) for 2 life at an opponent's Terror of the Peaks ("Spells your opponents cast that target this creature cost an additional 3 life to cast."). Is that one payment of 5 life (too many for the library: 5 life lost, nothing exiled) or two, in the order you choose (exile 3 and lose 2, or exile 2 and lose 3)?

**A. Two payments.**
For:
- Dunks, 2026-01-22, asked whether the parts of "{T}, Tap another untapped creature you control" are paid "in any order" and set off a "one or more" ability twice: "Yes, those costs can be paid separately, and they would cause that ability to trigger. #WotCstaff" https://bsky.app/profile/wotcjess.bsky.social/post/3mczpttz3i22m
- Ruling Falco Spara, Pactweaver, 2022-04-29, two additional costs of one spell: "you can pay the costs in any order, which means that you may remove a counter from a creature then sacrifice it".
- Callum Milne, judge forum, 2018-09-18: "Each such part is a separate component". https://apps.magicjudges.org/forum/topic/45775/

Against: the answer is about an activation cost with two parts, not about a mana cost and an additional cost.

**B. One payment.**
For:
- CR 118.8: an additional cost is one the player "must pay at the same time they pay the spell's mana cost"; ruling Thornscape Battlemage, 2017-03-14: "along with the spell's mana cost at the same time". CR 601.2f adds everything up to one total cost.
- Ruling Tax Taker (a playtest card), 2024-11-08: "Costs required to attack are aggregated and are paid all at once", although 508.1j has the same "in any order".

Against: Falco Spara shows that "at the same time" doesn't forbid one after another.

**Recommendation: A, 70 %**, with the order left to the player. This turns the investigator's answer (B, 60 %) around. Worth a question to the rules team, together with P6.

### P8 (D4). Grand Melee: the stack of a marker whose holder must wait

**Situation.** Eight players, A to H, sit in a circle. B is taking a turn with marker 1 when A, on B's right, receives marker 2 and must wait. A creature dies in B's combat and A's Blood Artist triggers: may A put that ability on marker 2's stack?

**A. No: it goes on marker 1's stack and resolves in B's turn.**
For:
- CR 807.5b gives the choice "If a player has priority for multiple stacks". Priority goes to "the active player … at the beginning of most steps and phases" (117.3a), and A's turn hasn't any yet: "Each turn marker represents an active player's turn" (807.4).
- CR 603.3: the ability goes on the stack "the next time a player would receive priority", which is in B's turn.
- CR 807.4g: a waiting player's marker that is to be removed "is removed immediately", with no word on what would become of its stack.

Against: 807.5b names triggers too, although an ability triggers whether or not its controller has priority, so "has priority" may be meant loosely.

**B. Yes.** Then it waits and resolves in A's upkeep (15 %), or A and both neighbours get priority for it at once (5 %).
For: CR 807.5: "Each turn marker represents its own stack", with no exception for a marker that waits; the condition of 807.5a (the marker is within range) is met for A and both neighbours.
Against: 807.5a says who gets priority "only if"; it grants none. No rule gives anyone priority while no turn runs.

**Recommendation: A, 80 % for a triggered ability, 90 % for a spell or an activated ability** (117.1: only "the player with priority" may cast or activate). This is a conclusion from the rules; no answer by anyone was found. Priority on marker 1's stack then goes to A, B and C, and to H, since A controls an object on it (807.5a). Worth a question to the rules team.

### P9 (D5). Training Grounds and Hex Parasite

**Situation.** You control Training Grounds ("Activated abilities of creatures you control cost {2} less to activate. This effect can't reduce the mana in that cost to less than one mana.") and activate Hex Parasite ({X}{B/P}) with X = 2, announcing 2 life for {B/P}. Do you pay {1} and 2 life, or 2 life alone?

**A. {1} and 2 life.**
For:
- Matt Tabak, rules manager, bulletin of 2011-06-10: "If you choose to pay 2 life to cast Surgical Extraction, for example, you have not spent any mana to do so". https://archive.ormos.uk/en/articles/feature/2011/06-10-june-2011-update-bulletin
- Ruling Training Grounds, 2025-10-02: the generic part can go down to nothing "as long as it still costs at least one mana … If an activation cost is {2}, though, you'd still have to pay {1}."
- Ruling Tazri, Beacon of Unity, 2020-09-25, on symbols that can be paid in two ways: you choose for each, "add up the total cost, apply any additional costs, then apply any cost reductions."

Against: no source names such a card together with a Phyrexian symbol.

**B. 2 life alone.**
For: ruling Biomancer's Familiar, 2019-01-25, read to the letter, counts symbols: "An ability that has only one generic mana and some amount of other mana symbols in its activation cost will have its cost reduced by {1}."
Against: the card says "less than one mana", not one symbol, and life isn't mana (Tabak).

**Recommendation: A, 96 %.** The same for Zirda, Biomancer's Familiar, Heartstone, Power Artifact, Forensic Gadgeteer and Agatha of the Vile Cauldron (same sentence) and Convergence of Dominion ("the mana in that ability's activation cost"). It agrees with D6 (settled): Nathan Long, rules NetRep, 2019-01-21, Dismember under Trinisphere: "1BB, 2B and pay 2 life, or 3 and pay 4 life". https://apps.magicjudges.org/forum/topic/48018/


## Refused, missing, seen by accident

- Refused: forums.tomshardware.com (mirror of a 2004 Usenet thread on two Crumbling Sanctuaries) answered with a bot check: left. www.slideshare.net: robots.txt excludes ClaudeBot: left. blogs.magicjudges.org/ftw/ pages: empty body, as for the investigator. Two bulletin addresses on magic.wizards.com gave 404. None was reached another way.
- Not used, as told: api.stackexchange.com, web.archive.org, media.ormos.uk, essentialmagic.com.
- Seen by accident in search results, not opened and not used: a Forge wiki page title ("Replacements"); titles and summaries of issues of other programs on GitHub (rustmage #586 on Ashiok and Breeding Pool; parun-mtg/parun #15041 on life paid for K'rrik and the order of costs).
- Nothing in the repository was changed, and nothing BRIEF.md forbids was read.

# Skeptic's check of questions L (L1, L2, L3)

Date of the check: 2027-01-01. CR read: data/comprehensive-rules.txt (effective 2026-11-06). Nothing of what this project chose was read.

## My own answers, written before opening inv-L.md (from the CR, the Oracle texts and the rulings in data/ only)

- L1: none; a sector is chosen again (about 80%). 702.158b gives the designation an end ("keeps it until no player controls a permanent with space sculptor or an ability whose source has space sculptor"), durations run out
  for phased-out permanents too (702.26f says so of continuous effects), and the ruling of 2022-10-07 says "all sector assignments are lost". Against: 702.26b (a phased-out permanent "can't ... be affected by anything else in the game" unless a rule
  mentions phased-out permanents; 514.2 does mention them for damage, 702.158b doesn't).
- L2: Rock Hydra's controller chooses which 2 of the 4 damage is prevented (about 92%): 615.7 and 616.1 both give such a choice to the affected permanent's controller, though 615.7 is written for effects of resolved spells and abilities and 616.1 for two or more effects.
  Unpreventable damage: the ability is still applied to it and costs a counter for each 1 (ruling 2008-08-01, 615.12), and the controller may apply it to the preventable damage first, so that no counter is left for the unpreventable (about 80%).
- L3: Chalice: 0 (about 75%): 707.9e's last sentence; what never happens isn't doubled either (614.7). The doubt: the Saboteur's counters stand in an "If you do" sentence and not in the "except" clause 707.9e speaks of (then 6, about 20%).
  Magnet: 6 (about 65%): the Saboteur's two go, the Magnet's own three had been applied and were doubled, and no rule takes them back; else 10, or 0.


"Ormos" = https://archive.ormos.uk, a copy of Wizards' own articles. "JF" = the judge forum, apps.magicjudges.org, forum 73. "CI" = Cranial Insertion.
Rulings without a link are in data/rulings.jsonl.gz. Every source below was opened again by me; "verbatim" means that I compared the words.

---------------------------------------------------------------------------------------------------

## L1 (id 178). Space Beleren: a creature that was phased out while no space sculptor was there

**VERDICT: confirmed. LIKELY, 85 %: the old sector is lost, a sector is chosen again.** (14 %: it still has the old one. 1 %: phasing out itself ends it.)

### The investigator's sources

| Source | Verbatim, author, date | This case? Today? |
|---|---|---|
| 702.158b, c, 704.5u, 702.26b, d, f, 723.3c, 514.2, 708.5, 702.103g, 701.15a, 702.171b, 701.54a | yes | none names the case; all in force |
| Trace of 702.158b (academyruins) | yes: made with Unfinity, changed once, with The Brothers' War | the bulletin and the rules changes of that set (both opened) say nothing of it, as the investigator says |
| Ruling and release note 2022-10-07, "all sector assignments are lost" | yes | nearest official words; older than the change of 702.158b (see below) |
| Unfinity rules changes, 2022-10-18 (Jess Dunks) | yes | only says that sectors are designations |
| July 2009 Update Bulletin (Mark L. Gottlieb), "The effect will just expire as normal" | yes | continuous effects only; still 702.26f |
| Core Set 2020 rules changes, 2019-07-03 (Eli Shiffrin), bestow | yes | similar case, needed a rule of its own |
| Simon Matthee, 2026-08-20; Nathan Long, 2026-05-24; Jess Dunks, 2026-04-28 | yes | none about a sector or about a designation that runs out while its permanent is phased out |

### Corrections and additions

1. **The ruling of 2022-10-07 is no longer exact.** It says "As soon as there are no permanents with space sculptor on the battlefield, all sector assignments are lost". Since November 2022 the
   sectors also last while "an ability whose source has space sculptor" is there (702.158b). This doesn't touch the question; for the test it means that the gap begins later if such an ability is on the stack.
2. **Missed, for A (official):** rulings in which a duration runs out while the permanent is phased out. Renegade Silent, 2023-10-13: "The control-changing effect ends while it is phased out, and it phases in
   under your control". Spectral Adversary, 2021-09-24, and Teferi's Protection, 2017-08-25, say the same. Also CI 2966, 2019-03-25 (Carsten Haese, Nathan Long, Charlotte Sable,
   https://www.cranial-insertion.com/article/2966): "Continuous effects can still end while the permanents they affect are phased out." All are about continuous effects, so this is the same analogy as the investigator's, now with rulings.
3. **Missed, for B:** Coffin Queen, 2004-10-04: "If the Queen left the battlefield while the creature was phased out, the creature phases in as normal." Something that should have happened to the creature, missed
   while it was phased out, isn't made up for. But that is an action (exile) of a triggered ability, not the end of a state.
4. **Missed, for B:** 702.26c, "The game once again treats it as though it exists". One can say that the "until" of 702.158b was never asked of a creature that didn't exist then, and is true again when the creature comes back.
5. The list of rules that end a designation (goaded, saddled, Ring-bearer) is right: no rule that ends a designation mentions phased-out permanents. Under B all of them would fail in the same way. That is the strongest argument for A
   after the ruling; I found nobody who has noted such a gap for goad.
6. Searched again without result: all posts of the four feeds on phasing and on designations, JF (9 searches), the 256 rulings that mention phasing, the release notes of The Lord of the Rings, Doctor Who and Secrets of Strixhaven, CI (11 articles), seven web searches.

### The test board, step by step

Right. P1 assigns the Bears to alpha (704.5u; P1 has no space sculptor and chooses first). Reality Ripple: the Bears phase out. Space Beleren leaves: no permanent and no ability with space sculptor is left. The second one enters: 704.5u
sees only phased-in creatures. P1's untap step: the Bears phase in (502.1). No player gets priority there, so state-based actions are first checked in the upkeep: under A P1 chooses, under B nobody is asked. Then P0's -1 puts a +1/+1 counter on
the Bears only if their sector is the chosen one. Control case without a gap: right.
Two cautions: the second Space Beleren must come after the first has gone (with both under one player the legend rule removes one, and there is no gap); and the gap begins only when no loyalty ability of Space Beleren is left on the stack either.

### For the person who decides

**Situation.** Your opponent has Space Beleren and your Grizzly Bears are in the alpha sector. Reality Ripple phases the Bears out, and while they are gone that Space Beleren leaves the battlefield and another one enters. When the Bears phase in, are they
still in alpha, or do you choose a sector for them again?

**Reading A: no sector, you choose again.**
- For: 702.158b: a permanent keeps its sector "until no player controls a permanent with space sculptor or an ability whose source has space sculptor". For a while that was so.
- For: ruling on Space Beleren, 2022-10-07: "all sector assignments are lost. [...] their new sector assignments are not influenced by any previous sector assignments they may have had."
  (also https://archive.ormos.uk/en/articles/feature/2022/10-07-unfinity-release-notes)
- For: what has an end runs out on a phased-out permanent too. Mark Gottlieb, 2009-07-08: "The effect will just expire as normal" (https://archive.ormos.uk/en/articles/feature/2009/07-08-july-2009-update-bulletin-3); ruling on Renegade Silent,
  2023-10-13: "The control-changing effect ends while it is phased out".
- Against: those are continuous effects; a sector is a designation, and no rule says the same of designations.

**Reading B: still alpha, nobody chooses.**
- For: 702.26b: a phased-out permanent "can't affect or be affected by anything else in the game", except by rules "that specifically mention phased-out permanents". 702.158b doesn't; 514.2, for damage, does.
- For: when the end of bestow was missed in this way, a rule of its own was made: "It didn't "become unattached" since it was phased out [...] but we definitely want the bestow effect to end" (Eli Shiffrin, 2019-07-03,
  https://archive.ormos.uk/en/articles/feature/2019/07-03-core-set-2020-comprehensive-rules-changes). Sectors have no such rule.
- Against: then a creature could also come back goaded or saddled past the time, or as a second Ring-bearer, although "Each player can have [...] only one Ring-bearer at a time" (ruling, 2023-06-16).

**Recommendation: A, 85 %.** Whatever is chosen should hold for every designation with an end written into it (goaded, saddled, Ring-bearer).

---------------------------------------------------------------------------------------------------

## L2 (id 180). Rock Hydra with two +1/+1 counters, 2 damage with lifelink and 2 without at the same time

**VERDICT: confirmed, with a corrected ground. LIKELY, 89 %: two of the four points are prevented, and Rock Hydra's controller chooses which, also one from each source.**
(4 %: all four are prevented. 3 %: the same player, but source by source. 4 %: somebody else decides, or something else.)
**With damage that can't be prevented: confirmed, LIKELY, 80 %:** a counter spent on such a point is lost and prevents nothing; the controller may spend the counters on the preventable points instead.

### The investigator's sources

| Source | Verbatim, author, date | This case? Today? |
|---|---|---|
| 615.5, 615.7, 615.10, 615.12, 615.12a, 616.1, 510.2 | yes | 615.7 is limited to effects of resolved spells and abilities; 615.10 names no chooser; 616.1 speaks of "two or more" effects |
| History of 615.7, 615.10, 615.12 | yes (traces): 615.10 and 615.12 were 615.9 and 615.11 until Hour of Devastation; 615.7 was only reworded (Dominaria) | |
| WotC Rules Team, 1994-01-24, in Stephen D'Angelo's summary of 1995-08-07 | yes | this card, but nothing on several sources; agrees with today's Oracle text |
| Rulings of Cover of Winter, Vengeful Archon, Acolyte's Reward, Divine Deflection, Refraction Trap, Remedy, the Phantoms, Undergrowth Champion and others | yes | similar; only Cover of Winter is a static ability with a limited amount |
| John Carter, 2004-10-16; Rune Horvik, 2003-02-22; Nathan Long, 2013-07-04, 2014-05-29, 2025-12-25; Carsten Haese, 2014-03-03; Matt Tabak, 2026-06-20, and the Magic 2013 bulletin | yes | resolved shields, or two effects on one creature; Carter's page calls Carter "Magic Rules Manager", which the investigator doesn't say |
| Soul Echo, 2004-10-04 | yes, but **only one of its two rulings on this was quoted** | see 1 |

### Corrections and additions

1. **Missed, and against the investigator's first ground (official):** the two cards built most like Rock Hydra are applied **once to all the damage dealt at one time**, not point by point and not source by source.
   Soul Echo ("for each 1 damage that would be dealt to you [...] you remove an echo counter from this enchantment instead"), 2004-10-04, on having more than one: "when damage happens, you decide which one [...] you want the damage to be replaced
   with, but the damage all goes to one of them." Force Bubble, 2004-10-04: "that one replaces all of the damage. You can't split the damage between them. [...] damage from multiple sources that happens at one time (such as combat damage)
   gives one choice, not one per source." (Saving Grace, 2017-07-14, and Gideon's Sacrifice, 2019-05-03, alike: "you can't split the damage between them".)
   So "With four applications waiting for one event, 616.1/616.1f give the order" doesn't hold: by these rulings there is one effect, applied once, and its "for each 1 damage" is worked through inside it.
   (I searched all Oracle texts: only Rock Hydra and Soul Echo say "for each 1 damage that would be dealt".) The result stays: after two points there is no counter
   any more. But the choice then comes only from the principle of 615.7 (as in Cover of Winter's ruling), not from 616.1.
2. The same rulings speak against reading C (source by source): "one choice, not one per source". I put it at 3 % instead of 5 %.
3. **A tension inside the investigator's file.** For L3 it relies on Callum Milne (JF 31843, 2017-01-06): "to "apply" a replacement effect is not to perform the actions it describes, but instead to modify the set of instructions you're about to
   carry out." Taken over to Rock Hydra this helps reading B: while the effect is being applied, no counter has left yet. What stands against B is then the sentence of 1994 and the card's own words "if it has a +1/+1 counter on it", which would be idle under B.
4. Small support against B's use of 615.5: Polukranos, Unchained, 2020-01-24: "the damage is dealt and you'll simultaneously remove that many +1/+1 counters from it". The removal isn't always something that comes afterwards.
5. Unpreventable damage: Excruciator has a ruling that could be held against the loss of counters: "Damage prevention shields that would prevent this damage aren't used up" (2005-10-01). It is about shields, like the last sentence of 615.12;
   Rock Hydra's own ruling is later and names the card: "you still remove a +1/+1 counter from it for each 1 damage dealt" (2008-08-01). So the investigator is right.
6. With two counters, 2 preventable and 2 unpreventable points, the outcome "2 prevented, 2 dealt, no counters left" is the same under A and B. So a test of this part tells them apart only if the controller puts a counter on an unpreventable point.
7. Searched again without result: JF (4 searches, among them "Rock Hydra" and "Cover of Winter"), the four feeds, the rulings on how the damage of one event is divided (20 texts), one web search.

### The test board, step by step

Right. Rock Hydra is 0/0 with two counters and Divine Transformation (+3/+3): 5/5. Ajani's Sunstriker (2/2, lifelink) and Grizzly Bears (2/2) deal 2 each at the same time (510.2). A: both counters go, 2 damage is marked on a 3/3, it survives; P1 gains 0, 1 or 2 life
as P0 divides. B: no damage, no counters, P1 gains 0. C: 0 or 2 life.
Second case with Excruciator (7/7, "Damage that would be dealt by this creature can't be prevented"): 7, 9 or 8 damage marked and 0, 2 or 1 life gained: right. The Hydra needs a toughness of at least 10 without its counters, for example four Divine Transformations (+12/+12).
To tell A from B and C most simply: the split "one from each", so 1 life gained.

### For the person who decides

**Situation.** Your Rock Hydra with two +1/+1 counters attacks and is blocked by Ajani's Sunstriker (2/2, lifelink) and Grizzly Bears (2/2). Each deals it 2 damage at the same time, and the Hydra has counters for only two of the four points.
Whose damage is prevented, who says so, and what if some of it can't be prevented?

**Reading A: two points are prevented, and you, as Rock Hydra's controller, choose which (so the opponent gains 0, 1 or 2 life).**
- For: rules team, 1994-01-24: the Hydra "loses counters instead of taking damage until it runs out of counters. Then damage is applied normally."
  (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/YK3GhuLzaM8)
- For: wherever prevention is limited, the rules give this choice: 615.7 (for resolved spells): "the player or the controller of the permanent chooses which damage the shield prevents"; ruling on Cover of Winter, a static ability like the Hydra's, 2006-07-15:
  "you decide how to divide the prevention effect."
- For: single points may be split: Vengeful Archon, 2010-08-15: "you might choose to prevent 1 damage from the Scroll Thief and 2 damage from the Siege Mastodon." The lifelink case with a resolved spell: Nathan Long, 2013-07-04
  (https://blogs.magicjudges.org/rulestips/2013/07/test-of-faith-and-multiple-blockers/): "the controller of the creature will get to choose which damage is prevented."
- Against: no rule says it for static abilities; 615.10, which is about them, is silent.

**Reading B: every point finds a counter, all four are prevented.**
- For: 615.5: "The prevention takes place at the time the original event would have happened; the rest of the effect takes place immediately afterward." To apply such an effect
  "is not to perform the actions it describes" (Callum Milne, 2017-01-06, https://apps.magicjudges.org/forum/topic/31843/), so no counter has left while the points are gone through.
- Against: the sentence of 1994, and the card's condition "if it has a +1/+1 counter on it", which would then never limit anything within one event.

**Reading C: you choose a source, not single points.**
- For: 615.10: such an effect "will apply separately to damage from other applicable events that would happen at the same time".
- Against: the card counts "each 1 damage", not sources; Force Bubble, 2004-10-04: damage from multiple sources at one time "gives one choice, not one per source."

**Recommendation: A, 89 %.** For unpreventable damage: you may put the counters on the preventable points; a counter put on an unpreventable point is lost and prevents nothing (80 %). Ground: 615.12: prevention effects "are still applied to it", and "any additional
effects they have will take place"; ruling 2008-08-01: "you still remove a +1/+1 counter from it for each 1 damage dealt." No rule forces an order.

---------------------------------------------------------------------------------------------------

## L3 (id 181). Dominion Saboteur as an Everflowing Chalice or a Tumble Magnet, then turned into an Essence of the Wild

**VERDICT, Chalice: confirmed. LIKELY, 85 %: 0 charge counters** (15 %: 6).
**VERDICT, Tumble Magnet: confirmed. LIKELY, 76 %: 6 charge counters** (15 %: 10. 9 %: 0).
The second depends on the first: if 707.9e covers the Saboteur, 6 is about 90 % likely.

### The investigator's sources

| Source | Verbatim, author, date | This case? Today? |
|---|---|---|
| 707.9e, 707.9g, 616.1c, 616.1f, 616.2, 614.5, 614.12, 614.16, 707.5 | yes | 707.9e's words, "include an exception that's an additional effect", don't literally fit the Saboteur's second sentence, as the investigator says |
| Traces: 707.9e from Modern Horizons (as 706.9e), unchanged; 707.9g from Commander 2019 (as 706.9f), reworded with Throne of Eldraine | yes | |
| Eli Shiffrin, 2019-07-03, on 706.9e: "copying something else wipes out the other bonuses of the first copy effect" | yes; rules manager then | the best source there is for the aim; written about Spark Double ("except it enters with ...") |
| Eli Shiffrin, 2019-09-27, on 706.9f | yes | about a triggered ability in a second sentence, Wall of Stolen Identity |
| Nathan Long, JF 50139, 2019-05-14, with the rules manager's words from Twitter; Bluesky, 2026-01-08 | yes | says that before the rule the counters stayed: basis for the Magnet's three |
| Callum Milne, JF 31843, 2017-01-06, and JF 38627; Simon Matthee, 2026-04-29 | yes | general statements on applying such effects |
| Daniel Kitachewsky and James Do Hung Lee, 2013-12-31 | yes | I also read the forum thread on this article (JF 7667): two other examples were taken out as wrong, the one quoted (Triskelion) stayed |
| Rulings of Essence of the Wild, Infinite Reflection, Saboteur; Star Trek release notes and bulletin | yes | none reaches a later copy effect; the bulletin (Eric Levine, 2026-11-06) says nothing about 707.9 |

### Corrections and additions

1. **Missed: two older cards have the same gap in 707.9e.** The Mimeoplasm (2011): "If you do, it enters as a copy of one of those cards with a number of additional +1/+1 counters on it equal to the power of the other card." The Fourteenth Doctor (2023):
   "If you do, it gains haste until end of turn." Neither says "except". So the decision reaches three cards, not one. It is also a small point for B: The Mimeoplasm existed when 707.9e was written, and the rule wasn't worded to include it. I found no ruling
   or answer on either with a later copy effect.
2. **Other languages:** the Saboteur's printed text has a second sentence of its own in all six languages (Gatherer, e.g. https://gatherer.wizards.com/TRK/de-de/54/dominion-saboteur: "Falls du dies tust, kommt sie mit so vielen zusätzlichen Marken [...] ins Spiel";
   French "Si vous faites ainsi", Spanish "Si lo haces", Italian "Se lo fai", Japanese "そうしたなら"). So the separate sentence is no accident of the English wording. It decides nothing.
3. Rule for "what doesn't happen can't be doubled": 614.7: "If a replacement effect would replace an event, but that event never happens, the replacement effect simply doesn't do anything." That excludes 8 (10 - 2) for the Magnet.
4. The loop argument is right, and stronger than stated: with the Saboteur it needs only another Saboteur on the battlefield that copies nothing and has a counter, and it would give any number of any kind of counter (also charge, shield or loyalty counters). Under B that is an endless loop on one
   uncommon, which is exactly what 707.9e was made against in 2019.
5. Weaker than stated, for B: "the listed exception" in the Saboteur's rulings is standard wording; the same release notes use it for other copy cards (Gray and Adira, Mirror Universe Intrusion). It shows what the writers counted as the exception, not that they thought of later copy effects.
6. Searched again without result: the four feeds ("Saboteur", "Mimeoplasm", "Altered Ego", "Spark Double", "Wall of Stolen Identity", "Superior Spider-Man"), JF (9 searches), all rulings on several copy effects or on counters of an entering copy (52 texts), CI, five web searches.

### The test boards, step by step

All four are right, with these numbers: Chalice A 0, B 6. Magnet A 6, B 10, C 0. Without Doubling Season: 0 and 3; 3, 5 and 0. Loop: 1 and 2. Control without Essence of the Wild: 6 and 10.
Order: in the first step the copy effects of the Saboteur and of Essence of the Wild are both applicable (the Saboteur is a creature), and one of them must be taken (616.1c): P0 takes the Saboteur's. The object is now an artifact and no creature, so Essence of the Wild doesn't apply. Then any
order (616.1e) of the Magnet's own ability, Doubling Season and Displaced Dinosaurs. After the Dinosaurs it is a creature, and Essence of the Wild, not yet used (614.5), must be next. Right.
Displaced Dinosaurs and Essence of the Wild must both be on the battlefield before the Saboteur is cast. By the same logic as for the Magnet's counters the result is a 7/7 and also a Dinosaur; the tests needn't check that.
**A cleaner order for the tests:** Saboteur, Magnet, Dinosaurs, Essence of the Wild, and Doubling Season **last**. It gives the same numbers (A 6, B 10, C 0; Chalice A 0, B 6) and avoids the question of how to take back counters that have been doubled already. I would test both orders.
An additional board for correction 1: The Mimeoplasm, with Essence of the Wild on the battlefield, exiles Grizzly Bears (copied) and a creature card with power 4; its own copy effect first, then Essence of the Wild's. A: no extra counters. B: four +1/+1 counters.

### For the person who decides

**Situation.** You cast Dominion Saboteur as a copy of an Everflowing Chalice with three charge counters, so it would enter with three; your Doubling Season makes that six. Your Displaced Dinosaurs turn the entering Chalice into a creature, so your Essence of the Wild now makes it
enter as an Essence of the Wild instead. Does it still get the six counters, and what if the copied artifact was a Tumble Magnet with two, which enters with three more of its own?

**Reading A: what the Saboteur adds is lost, what other effects have added stays (Chalice 0, Magnet 6).**
- For: 707.9e: if another copy effect is applied afterwards, "the exception's effect doesn't happen". Eli Shiffrin, rules manager when it was made, 2019-07-03
  (https://archive.ormos.uk/en/articles/feature/2019/07-03-core-set-2020-comprehensive-rules-changes): "copying something else wipes out the other bonuses of the first copy effect."
- For: otherwise a Saboteur that copies another Saboteur with one counter, again and again, would get any number of counters: what the rule was made to stop ("Spark Double would add a counter each time, and that was just silly").
- For the Magnet's own three: they come from no copy effect. Before the rule was made, even the copy effect's own extra counters stayed: "The counter is not part of the copy effect, so it's not overwritten when you apply the new copy effect" (Nathan Long, 2019-05-14,
  https://apps.magicjudges.org/forum/topic/50139/).
- Against: 707.9e speaks of "an exception"; the Saboteur's counters stand in a sentence of their own ("If you do, ...").

**Reading B: everything stays (Chalice 6, Magnet 10).**
- For: the letter of 707.9e; the Saboteur's rulings (2026-10-07) speak of "the listed exception", which is not being legendary. For the separate sentence of Wall of Stolen Identity a rule of its own was made (707.9g); the Saboteur has none.
- Against: the endless loop, and the aim stated by the rules manager when the rule was made.

**Reading C: entering as an Essence of the Wild wipes out every counter (0 and 0).**
- For: ruling on Essence of the Wild, 2011-09-22: "a creature that would normally enter with counters on it will enter as an Essence of the Wild with no counters."
- Against: the same ruling gives the reason: such abilities "won't be applied because the creature will already be Essence of the Wild at that point". Here the Magnet's ability was applied before.

**Recommendation: A: Chalice 0 (85 %), Magnet 6 (76 %).** The same should hold for The Mimeoplasm and The Fourteenth Doctor.

---------------------------------------------------------------------------------------------------

## Notes

- Refused: nothing. Robots.txt was read before the first request to each site (archive.ormos.uk, api.academyruins.com, public.api.bsky.app, apps.magicjudges.org, blogs.magicjudges.org, magic.wizards.com, gatherer.wizards.com, groups.google.com; www.cranial-insertion.com has none). One
  profile looked up on Bluesky doesn't exist (HTTP 400). No request went to rulesguru.org or to the Stack Exchange API; searchPosts wasn't used.
- Seen by accident, and not used: summaries of web searches described pages of other rules programs (on Rock Hydra, on phased-out Ring-bearers, on Dominion Saboteur), partly with what those programs do. None of these pages was opened.
- Of the repository I read only the three data files and the two allowed sections. Nothing there was changed.
- Nobody in authority was found answering any of the three cases itself. The percentages are judgments, not measurements.

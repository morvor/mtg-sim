# Register entries already decided, checked against outside sources (decided_6.md, 25 entries)

Researched Dec 23, 2026. Every quote was read on the page named (rules, Oracle texts and rulings in the repo's data or the Dec 22 Scryfall files), unless marked (search). Each quote was matched word for word against the saved page. What the engine does was read from its code and tests; nothing was built or run.

| Verdict | Count | Entries |
|---|---|---|
| SETTLED-KEEP | 17 | 1, 3, 4, 5, 6, 8, 10, 11, 12, 14, 15, 16, 17, 19, 22, 23, 24 |
| LEAN-KEEP | 6 | 2, 7, 13, 20, 21, 25 |
| LEAN-SWITCH | 1 | 9 |
| SETTLED-SWITCH | 1 | 18 (one part; its main part is confirmed) |
| OPEN | 0 | |

Against something the user decided: **18** (one part, strong), **9** (medium, by a close CR parallel), **20** (an official ruling that Wizards has since withdrawn), **21** (weak), **13** (weak, two hobby engines).

Sources used often:
- **CI** = Cranial Insertion, weekly judge column, https://www.cranial-insertion.com/article/NUMBER. I searched the text of 1,055 articles.
- **NTR** = "The Name of the Rule", judge blog by Simon Matthee, unofficial, https://blogs.magicjudges.org/nametherule/.
- **ftw** = judge blog "FTW", https://blogs.magicjudges.org/ftw/.
- **Forum** = https://apps.magicjudges.org/forum/topic/NUMBER/. Daniel Kitachewsky answered there as Rules NetRep.
- **Mirror** = github.com/maxmakesmagic/ormos, a copy of Wizards' articles up to 2024 (old magic.wizards.com links are dead).
- **CR archive** = github.com/pit142857/mtg-cr, rules texts from 1999 to April 2026.
- Forge and XMage are hobby engines, the weakest evidence; their current scripts were read on GitHub.

---

## The two that go against the current reading

### 18. reflexive-per-counters-put (one part) - CONTRADICTS-USER, strong
- **Question:** Craig Boone: "put two quest counters on Craig Boone. When you do, [damage]." An opponent's Vorinclex halves that, so only one counter is put. Does "When you do" trigger?
- **Engine and user (Nov 5):** once for every N counters put, rounded down; and still once if at least one but fewer than N were put. So here it triggers. The entry says "no ruling covers this case".
- **The main part is confirmed.** Craig Boone, 2024-06-07: "will trigger once for every two quest counters placed on Craig Boone this way."
- **The shortfall part goes the other way:**
  - Craig Boone's own ruling, 2024-03-08, names the trigger event with its number: the ability "triggers when you put two quest counters on Craig Boone this way." One counter isn't that.
  - Wick's Patrol ("mill three cards. When you do, ..."), 2024-07-26, uses the same phrase, "triggers when you mill three cards this way", and answers the shortfall: "you'll mill as many cards as you can, but the reflexive ability won't trigger."
  - The Royal Scions ("Draw four cards. When you do, ..."), 2019-10-04: "If you draw fewer than four cards while resolving the last ability of The Royal Scions, its reflexive triggered ability doesn't trigger."
  - The engine already follows both rulings for draws and mills. Only counters and tokens differ.
- **The one ruling the other way:** Dream Eater ("surveil 4. When you do, ..."), 2018-10-05: it "triggers even if you have fewer than four cards in your library to surveil." Surveil has its own rule for that: CR 701.25d counts it as done "even if some or all of those actions were impossible." Putting counters has no such rule.
- **Verdict: SETTLED-SWITCH for the shortfall only.** Fewer than N counters put: no trigger.
- **What would change:** `crates/mtg-engine/src/resolve.rs` (counters near line 973, tokens near 1413, and `.max(1)` near 2695) and the (1, 1) check in `tests/rulings/r_p050_timing.rs`, which its own comment calls "the provisional part of the entry".

### 9. end-of-combat-on-your-next-turn-without-combat - CONTRADICTS-USER, medium
- **Question:** Brazen Cannonade: "Until end of combat on your next turn, you may play that card." An opponent makes you skip combat that turn. Can you still play the card in your second main phase?
- **Engine and user (Oct 21):** yes, until that turn ends. The entry rejected an earlier end because "no such moment exists if the phase is skipped".
- **Evidence for ending it earlier, before the second main phase:**
  - CR 506.8e answers the same question for spells limited by a point in combat: "If the stated point doesn’t exist because the relevant combat phase has been skipped, then the spell may be cast only before the precombat main phase ends." 506.8g applies it to activated abilities too. The rule has said this since at least the CR of May 2011 (CR archive).
  - CR 505.1a: the turn still has a second main phase, and it's a postcombat one: "This includes the second main phase of a turn in which the combat phase has been skipped." So the moment does exist.
  - CR 800.4m, for a player who left: durations up to a point in a turn that never comes "last until that turn would have begun."
  - XMage ends this permission as the postcombat main phase begins, with or without a combat.
- **For the decision:** no rule names this duration, and 614.10a ("Anything scheduled for a skipped step, phase, or turn won’t happen") could even make it last longer.
- **Searched:** CI (two Cannonade questions, not this one), forum, the card's rulings, web. No direct answer.
- **Verdict: LEAN-SWITCH, medium.** With combat skipped, the permission would end as the precombat main phase ends. Even if the decision stays, its stated reason needs correcting.

---

## Kept, but not certain

### 20. ability-triggered-cause-is-the-event - CONTRADICTS-USER: a withdrawn official ruling
- **Question:** Strict Proctor taxes abilities that "a permanent entering" causes to trigger. You reanimate a creature and Desecrated Tomb triggers ("creature cards leave your graveyard"). Did the entering cause that?
- **Engine and user (Nov 12):** no, leaving and entering are two separate things. The same goes for Torpor Orb, Hushbringer and Panharmonicon.
- **Against:** Wizards once said the opposite for Hushbringer ("Creatures entering or dying don't cause abilities to trigger"). Throne of Eldraine Release Notes, 2019-09-20 (https://magic.wizards.com/en/news/feature/throne-eldraine-release-notes-2019-09-20, read in the mirror), repeated on Gatherer: "An ability that triggers on a card leaving a zone (such as that of Syr Konrad, the Grim) won't trigger if that card is leaving its previous zone because it's entering the battlefield as a creature."
- **But it was withdrawn.** NTR, May 25, 2025 (…/tdm-uub/): "One ruling has been removed from Hushbringer's Gatherer page", and it is this one. I checked Gatherer on Dec 23, 2026: it's gone. Wizards gave no reason I could find.
- **For the user:**
  - CR 603.10a lists "abilities that trigger when a card leaves a graveyard" as their own kind, since July 2015.
  - A Hushbringer ruling that still stands (2019-10-04) keeps two sides of one move apart: "whenever you sacrifice a creature" still triggers though the creature dying doesn't. (Another that stands doesn't: a "leaves the battlefield" ability won't trigger for a creature that dies. The engine follows both.)
  - CI 3690, Dec 20, 2021, Andrew Villarrubia, on a spell cast from a graveyard (Veyran and Quintorius): "they are different trigger conditions."
  - An mtgsalvation thread (823903, about 2021, search only) found "no solid basis in the comprehensive rules" for the old ruling.
  - The hobby engines split: XMage's Strict Proctor counts only abilities that saw a permanent enter; Forge's also counts the Tomb's.
- **Verdict: LEAN-KEEP, good.** The one official text against it no longer stands. The entry and `docs/RULING_DISCREPANCIES.md` should record it.

### 21. reflexive-trigger-per-specified-token - CONTRADICTS-USER, weak
- **Question:** Faebloom Trick: "Create two 1/1 blue Faerie creature tokens... When you do, tap target creature." With Doubling Season you create four. Does it trigger once or twice?
- **Engine and user (Nov 12):** twice, once for every two. ("If you do" was already switched on Dec 23.)
- **For:** Faebloom Trick, 2024-11-08: it "triggers when you create two 1/1 blue Faerie creature tokens this way", the same form as Craig Boone's, whose ruling counts every two. For one token at a time, Ajani's ruling and CI 4241 (Jun 10, 2024, Justin Hovdenes) confirm once per token. Forge scripts once for every two.
- **Against:** The Royal Scions, 2019-10-04, on draws: it "still triggers only once, even if you draw eight cards." That predates the counting sentence of CR 603.12a (first in the CR of Nov 20, 2020). XMage triggers once.
- **Verdict: LEAN-KEEP.** Counters are the closer parallel and the newer ruling. Neither entry mentions The Royal Scions; both should.

### 13. batch-they-condition-all - CONTRADICTS-USER, weak
- **Question:** Twilight Diviner: "Whenever one or more other creatures you control enter, if they entered or were cast from a graveyard, create a token that's a copy of one of them." One creature comes from your graveyard and one from your hand at the same time. Does it work?
- **Engine and user (Nov 4):** no; "they" means all of them.
- **For:** three other cards say "if one or more of them entered from ..." when some is enough (Celes, Rune Knight; Kotis, Sibsig Champion; Extraordinary Journey).
- **Against:** Forge and XMage both use a third reading that the entry never listed: it triggers if any came from a graveyard, and only those count as "them" (only one of those can be copied).
- **Searched:** the Lorwyn Eclipsed Release Notes (four notes, none on this), CI, NTR, forum, web. No answer.
- **Verdict: LEAN-KEEP, low.** The wording difference favors the decision; the third reading should be added to the entry.

### 2. cast-if-able-hidden-cost-choice (decided in review)
- **Question:** Wild Evocation makes you cast Thunderherd Migration "if able". Its extra cost is "reveal a Dinosaur card from your hand or pay {1}." You have {1}. Must you cast it?
- **Engine:** no; the hidden-zone option excuses you from the whole cast.
- **For:** CR 118.8c excuses a spell whose cost "includes actions involving cards with a stated quality in a hidden zone", with no exception. Kitachewsky, NetRep, Apr 25, 2013 (forum 3915): "you can't be forced to cast it if its cost involves information from a hidden zone."
- **Against:** the rule's purpose is to spare a judge check of your hand (Matt Tabak, Magic 2014 Update Bulletin, 2013-07-12, mirror), and that doesn't touch the "pay {1}" half. An mtgsalvation thread on exactly this ("Wild Evocation and Silvergill Adept", July 2013, search only) disagreed among itself; one poster relayed a ruling, second-hand, that you must take the option you can pay.
- **Verdict: LEAN-KEEP, medium.** The rule's words cover it; its purpose only half does.

### 25. first-time-is-about-the-trigger-event
- **Question:** Vengevine's trigger ("if it's the second creature spell you cast this turn") is waiting and you cast a third creature. Does Vengevine still return?
- **Engine and user (Nov 20):** yes; "it" is the spell that triggered the ability.
- **For:** Magic Rules Tips, Jan 24, 2011 (https://blogs.magicjudges.org/rulestips/2011/01/how-vengevines-triggered-ability-works/) puts the condition as "this spell is the second creature spell that you have cast this turn", and lists only Vengevine staying in the graveyard as needed later. CI 325, Mar 28, 2011, Carsten Haese, words it the same way. Neither Forge nor XMage checks the count again.
- **Against:** CR 603.4 rechecks "the stated condition", and its example rechecks a life total. Hobby engines' issue trackers go both ways (search).
- **Verdict: LEAN-KEEP, good.** Nothing official on the exact case.

### 7. keyword-cost-instruction-casts-that-way (decided in review)
- **Question:** A card like The Face of Boe that said "pay its evoke cost rather than its mana cost": is the creature evoked (sacrificed on entering)? No printed card asks this.
- **Engine:** yes, for evoke, overload, bestow, dash, awaken, mutate, cleave and blitz.
- **For:** CR 118.9b, not cited in the entry: "An effect that allows you to cast a spell may require a certain alternative cost to be paid." That cost is the keyword's own, so its consequences follow. Ninja Teen's rulings (2026-01-27) carry sneak's consequences along in the same way.
- **Verdict: LEAN-KEEP.** Nothing found against it, and nothing to test it on.

---

## Settled for the engine

**1. thaumaturge-counts-each-targeted-creature-once** (user, Nov 19). Turn // Burn, fused, on one creature: does Battlefield Thaumaturge take off {1} or {2}? Engine: {1}.
CI 1356, Aug 4, 2014, Eli Shiffrin (later Wizards' Rules Manager), on that very spell: "Battlefield Thaumaturge counts the number of creatures targeted by the spell, not how many times it's targeted."
SETTLED-KEEP: an exact answer, and it confirms the user.

**3. reveal-as-drawn-chosen-when-revealed.** You draw a card while casting a spell and could reveal it for miracle. When do you choose? Engine: once the spell has been cast.
Gatecrash Update Bulletin, Matt Tabak, 2013-01-28 (mirror): "it's revealed after the spell is cast or the ability is activated." ftw, Dec 31, 2017 ("No Mercy 4"): "Nicole can reveal Terminus after she completes the process of casting Smelt." You can't choose earlier because "you're not supposed to know what the card is" (Return to Ravnica bulletin, 2012-09-26, mirror).
SETTLED-KEEP: the look, and so the choice, can't come before the spell is cast.

**4. defined-x-cost-contains-x.** Can Rosheen's "only on costs that contain {X}" mana pay a cost whose X the card defines (Sphere of Safety)? Engine: yes.
Rosheen Meanderer, 2017-11-17: "If that cost includes the {X} symbol in it, you can spend mana generated by Rosheen on that cost." Its own example, Condescend, has an X fixed earlier by another player. CI 337 (Jun 20, 2011) says the same in general.
SETTLED-KEEP: the ruling looks at the symbol, not at who sets X. Nothing on a text-defined X by name.

**5. flash-permission-conditions-judged-as-casting-begins.** Swift Reckoning, cast from a graveyard with one other instant there: does it count itself? Engine: yes, as casting begins (CR 601.6a).
The only answer the other way, ftw's Guilds of Ravnica digest (Oct 12, 2018), predates the rule of April 2022. NTR, Apr 2, 2025 (…/this-object/) agrees that "This spell has flash as long as ..." abilities "only function on the stack".
SETTLED-KEEP: the current rule and Graveyard Shift's ruling decide it.

**6. self-granted-cascade-functions-on-the-stack.** Does Bloodbraid Marauder's "This spell has cascade as long as ..." work in a library or graveyard? Engine: only on the stack.
Same NTR passage for the matching flash wording. CI 4328 (Dec 9, 2024, Nathan Long) is consistent. Nothing contrary.
SETTLED-KEEP: "this spell" is a card on the stack (CR 112.1, 113.6b).

**8. next-turn-effects-start-with-the-turn.** Engine policy with no visible effect on play; Gideon Jura's and Sphinx's Decree's rulings fit it. SETTLED-KEEP.

**10. delayed-if-not-played-means-still-exiled.** Engine method with the same outcome as the literal reading. SETTLED-KEEP.

**11. until-its-controllers-next-step.** Orcish Farmer turns a land into a Swamp "until its controller's next untap step", then the land changes hands. Whose untap step? Engine: the current controller's.
Official rulings read the same phrase that way on many cards, lands included: Winter's Night, 2008-10-01, "doesn't track the lands' controllers"; Ajani Vengeant, 2008-10-01, "The first ability tracks the permanent, but not its controller"; also Frost Titan.
SETTLED-KEEP.

**12. when-that-permanent-enters-as-it-is-created** (user, Nov 5). Jailbreak: does "When that permanent enters" trigger at once? Engine: yes, as a reflexive ability.
CI 4021, Jun 5, 2023, Carsten Haese: "Jailbreak has a reflexive trigger that triggers when a permanent enters the battlefield."
SETTLED-KEEP: names the card and the kind of trigger. (See the engine note on Strict Proctor below.)

**14. one-or-more-an-opponent-controls-per-opponent** (user, Nov 4). Two opponents' creatures hit you at once in a shared team turn: does Norn's Decree trigger once or twice? Engine: once for each opponent.
CI 2760, Aug 13, 2018, Callum Milne (NetRep), on Coveted Jewel's same wording: "the Jewel's ability will trigger once for each of them."
SETTLED-KEEP: confirms the user.

**15. other-than-trigger-object** (user, Nov 4). Portcullis: "if there are two or more other creatures". Other than which? Engine: other than the one that entered.
CI 2037, Aug 15, 2016, Callum Milne: "are there two or more creatures other than this one on the battlefield?" Portcullis's 2004 ruling, "will not be exiled if the count is 2 or less", counts every creature, so an animated Portcullis too.
SETTLED-KEEP: confirms the user.

**16. choose-for-each-player-distinct-objects.** Nihiloor taps "up to one" creature for each opponent. Can one creature serve for two opponents? Engine: no.
Its ruling (2021-07-23) has you tap them "all at the same time", with one ability "for each creature you tapped". Nothing else found.
SETTLED-KEEP: one creature can only be tapped once.

**17. homicide-investigator-triggers-once** (user, Nov 5). It dies with two others: one Clue or three? Engine: one, by the card's text, against its 2024 ruling.
TappedOut's accepted answer (wallisface, Sep 19, 2024, https://tappedout.net/mtg-questions/homicide-investigator-a-ruling-on-multiple-triggers/) reaches the same view: "I suspect this is just a wording template ... You'll only ever get the 1-trigger per turn". Gatherer still shows the ruling (read Dec 23, 2026).
SETTLED-KEEP: "only once each turn" on the card leaves no room.

**19. loses-the-game-trigger-leaves-with-the-loser** (user, Nov 10). You control an opponent's Share the Spoils and they lose. Does it trigger? Engine: no.
Its own ruling (2021-07-23) says so. I read every ruling that mentions a trigger and a player losing or leaving the game; none disagrees for a "loses the game" ability.
SETTLED-KEEP: confirms the user.

**22. for-as-long-as-checked-continually-from-activation.** Seasinger untaps and retaps while its ability waits: does it still steal the creature? Engine: no.
Seasinger, 2007-09-16: "checked continually, starting when the ability is activated." Five more cards' rulings agree (Preacher, Willow Satyr, Rubinia Soulsinger, Old Man of the Sea, Entrancing Lyre); nothing contrary found.
SETTLED-KEEP.

**23. simultaneous-events-count-as-an-ability-triggers.** Two lands enter together under an opponent: does Tunnel Ignus see each as "another"? Engine: yes, it triggers twice.
Its ruling says so. CI 307, Nov 22, 2010, Carsten Haese: "the ability triggers for each land that gets warped in." RulesGuru question 2206 gives "Two" for Confounding Conundrum.
SETTLED-KEEP.

**24. sequential-investigations-are-separate-events.** "Investigate twice": does a "one or more tokens enter" ability trigger once or twice? Engine: twice.
Tamiyo Meets the Story Circle (2024-06-07) makes the Clues "one at a time"; Valgavoth's Onslaught (2024-09-20) has "one or more" abilities trigger "once for each event."
SETTLED-KEEP.

---

## Engine notes

- **Bug (18):** one counter where two were due still triggers "When you do" on Craig Boone and Dimension X Pizzasaur. The same formula is used for tokens, but no card today creates fewer tokens than asked.
- **Likely bug (9):** with combat skipped, Brazen Cannonade's card stays playable until the turn ends (`crates/mtg-engine/src/next_turn.rs`, `expire_end_of_combat_on_next_turn`, runs only at the end of combat or of the turn).
- **Known gap (12, 20):** Strict Proctor doesn't tax Jailbreak's "When that permanent enters", though by CI 4021 that ability does trigger on a permanent entering. The entry already admits it.
- **Entries to correct:** 18 and 21 (add The Royal Scions, Wick's Patrol, Dream Eater); 9 (add CR 506.8e and 505.1a; the reason given is wrong); 20 (add Hushbringer's withdrawn ruling); 13 (add the third reading); 7 (add CR 118.9b).

## What couldn't be read
- Stack Exchange's API refused this address for the day, so it was searched only through the web search.
- mtgsalvation.com and Reddit: only what a search shows, marked (search).

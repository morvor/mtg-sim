# Research round 2, agent a1: rows 1, 63, 64, 65, 13, 71, 75, 99, 84 of brief 2 (Dec 23, 2026)

**Result:** 2 SETTLED-KEEP (65, 13), 4 LEAN-KEEP (64, 75, 99, 84), 3 LEAN-SWITCH (1 and 63 together, 71), 0 OPEN, 0 SETTLED-SWITCH.
**Against something the user decided:** nothing. None of these nine rows has a decision by the user on record. Row 99 touches one by analogy only (see there).
**The main find:** a NetRep answered row 64's question in May 2002. The engine's result on brief 2's board matches that answer. But the engine's rule goes further than the answer, and on another published board its result differs from the published one.
**Five results differ from what brief 2 recommends:** 64 and 99 (brief: switch), and 1, 63 and 71 (brief: keep). Only 64 rests on moderate evidence; the others are weak, or weak to moderate.

How to read this
- "Read" = I opened the page or the data and copied the words. "(search)" = seen only in a web search's result, because the site refuses automated reads.
- "Official ruling" = Wizards' ruling on the card, from the repo's rulings data. CR = the repo's rules text (Nov 6, 2026).
- NetRep = someone Wizards appointed to answer rules questions. David DeLaney did it for the rules newsgroup (from Jan 20, 1997, when Wizards announced "the new, official Wizards of the Coast NetRep", to Jan 2006); Scott Marshall, Callum Milne and Nathan Long did it later.
- CI = Cranial Insertion, a weekly rules column mostly by judges (I searched 1,055 articles). RG = RulesGuru, a question database reviewed by judges.
- What the engine does comes from the entries, the tests and the code. Nothing was built or run in the repo and nothing in it was changed. For rows 64 and 65 I ran a small model of my own (`a1tool/layer4.py` and `a1tool/loops.py`, next to this file); it models only the rule, not the engine.

---

## Rows 1 and 63, decided together

### 1. `entry-types-added-after-what-the-effect-says-it-is` — LEAN-SWITCH, weak (OPEN if it stood alone)
### 63. `entering-counters-after-what-the-effect-says-it-is` — LEAN-SWITCH, weak

**Question.** An effect returns a creature and says what it is; another permanent changes how it enters. Which of the two applies last, and so wins?
- Row 1: Otherworldly Escort comes back as "a Spirit Detective" while Master Biomancer makes creatures enter "as a Mutant in addition to its other types".
- Row 63: Xu-Ifit brings a creature back with "no abilities" while Tayam makes it enter with a vigilance counter.

**Engine.** The change to how it enters wins: a Spirit Detective Mutant; the creature has vigilance. **Alternative.** The returning effect wins: only a Spirit Detective; the counter is there but gives nothing.

**Nobody answers either case**, and a judge blog says the rules don't (read): "the relative order between the effect and other permanents (and maybe even other effects) is still unclear" (Simon Matthee, Name of the Rule, Sept 5, 2025, https://blogs.magicjudges.org/nametherule/eoe-uub/).

For the alternative
- **What Wizards wanted (official, read).** The bulletin that added 611.2e's and 613.7n's wording for Xu-Ifit, Aug 21, 2025: "This lets Xu-Ifit, Osteoharmonist reanimate creatures with no risk of abilities sneaking in as the creature returns to the battlefield as a Skeleton." And on 613.7n: "Xu-Ifit is happier when the returned creatures can't grant themselves abilities after she went to all the trouble to take those abilities away." (https://magic.wizards.com/en/news/announcements/edge-of-eternities-update-bulletin). The first sentence fits a vigilance counter that arrives with the creature. But the second is plainly, and the first by its context, about the creature's *own* abilities.
- **Xu-Ifit's official ruling (2025-07-25)** promises only that an ability gained "after being returned to the battlefield" is kept. A counter it enters with isn't gained after.
- **CR 613.2a, which neither entry cites**, is the one place where the CR orders a change made as something enters: if it sets power and toughness it is part of layer 1, so it comes *before* the returning effect. Displaced Dinosaurs ("As a historic permanent you control enters, it becomes a 7/7 Dinosaur creature...") is the same kind of ability as Master Biomancer's, and the engine already puts it first (`layers::as_enters_copiable`, called from `actions.rs`; read, not run).
- **For row 1 only:** Callum Milne, CI, Sept 30, 2013 (read, https://www.cranial-insertion.com/article/1052) calls it "The continuous effect from Master Biomancer's ability". If it is that ability's effect, 613.7a gives it Master Biomancer's own, older timestamp. Milne wasn't asked about order.

For the engine
- CR 122.1b: a keyword counter "causes that object to gain that keyword", and "has no abilities" doesn't say the creature can't gain any.
- The engine's starting point, that the creature already is what the effect says as it enters, is right. A fan article (aboshan, Sept 17, 2026, read, https://note.com/escargo/n/nfd6cc933656e) reports that MTG Arena was changed around February 2026 so that a creature returned by Valkyrie's Call as an Angel gets Giada's +1/+1 counter. It also quotes the former Rules Manager, Jess Dunks, handing the job to Eric Levine: "will you please get around to fixing my issues with rule 614.12?" So a rule change in this area is possible. But neither point says which effect is later.

Searched without a hit: the judge forum (Xu-Ifit, Tayam, Displaced Dinosaurs; seven Master Biomancer and Grave Betrayal topics read), the judge tumblr, RG, all 1,055 CI articles, release notes, Draftsim. Two MTG Salvation threads notice the same kind of tie (Displaced Dinosaurs with a God; Dance of the Manse with Starfield of Nyx; search), and Isaac King's list of gaps in the rules calls it "undefined" (Dance of the Manse with Heliod, read, https://outsidetheasylum.blog/rules-issues/). All are older than 613.7n, which settled only ties with the permanent's own abilities.

**Reason.** The only official word is about purpose, and it wants the returning effect to have the last say over what happens as the creature enters. **Contradicts the user?** No decision on record. **To ask:** "Does what the returning effect says also override what other permanents add as the creature enters?" One answer for both rows.
Cards the brief doesn't list: Retched Wretch and Hellcat, Undying Vigilante also return and lose all abilities, so with Tayam they raise a similar question ("loses" isn't among the words 611.2e lists). I didn't establish what the engine does with them.

---

## Rows 64 and 65: dependency

### 64. `dependency-loop-waits-as-a-whole` — LEAN-KEEP on brief 2's question, moderate; but the engine's rule is wider than the evidence, so narrow it to (C)

**Question.** Life and Limb and Blood Moon depend on each other (a loop). Life and Limb also depends on Prismatic Omen, which is outside the loop and newest. You control Gavony Township and Tropical Island, an opponent a Saproling token. What is the Township?

| Reading | Order | Gavony Township |
|---|---|---|
| Engine now: the loop waits as a whole for anything outside that any member depends on | Omen, Life and Limb, Blood Moon | Saproling creature land, only a Mountain |
| **(C)** The loop applies oldest first. A member waits for what it depends on outside the loop, and its *younger* loop-mates wait behind it; older ones don't. Not among the entry's alternatives | the same | the same |
| (A) Each effect waits only for its own outside dependencies. The engine before `nversion-layers-2` | Blood Moon, Omen, Life and Limb | Saproling creature land with every basic land type |
| (B) Effects in a loop wait for nothing. Brief 2's lean | Life and Limb, Blood Moon, Omen | noncreature land with every basic land type |

**The NetRep answered exactly this question in May 2002** (David DeLaney; read; not found by round 1)
- May 4, 2002 (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/5ZT2WeRBx38), with effects A to E in timestamp order, A, B and C in a loop, and C also depending on E: "C still depends on E, and that's not part of the loop... so C still has to be 'after' E." The result: "So we end up A,B,D,E,C again." DeLaney notes that "how much of the loop has to move, and to where" was under discussion at that moment, and states the rule as: "the loop stays where it is, except for pieces that are either dependent on something outside the loop, or pieces that are being "pushed" by earlier-timestamped pieces that are thus dependent". That is (C).
- The report to Wizards for the week ending May 12, 2002 (posted May 28, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/ZcTOhjPXPjM), under "the answers I think we've agreed on" on the rules experts' mailing list: "dependency loops, if something in them depends on an outside continuous effect, move that something, plus everything in the loop timestamped after it, to after the outside effect, while keeping the loop in relative timestamp order". On our board: Life and Limb goes behind the Omen and takes the younger Blood Moon with it. **That is the engine's answer.**
- Limits: the report calls itself "_Not_ a list of Official Answers, Rulings, etc." and asks "Paul" (Paul Barclay, then in charge of the rules at Wizards) to correct it. I found no correction, but also no official ruling that repeats it. The rule then read "If several dependent effects form a loop, or if none depends on another, they're applied in "timestamp order.""; today's sentence dates from the CR of Oct 1, 2005, but the order it gives inside a loop is the same.

Other sources
- CI, Oct 31, 2005 (Thijs van Ommen, read, https://www.cranial-insertion.com/article/42): independent effects first; "If there are no such effects, you're dealing with a loop". On this board, the engine's order.
- For (A): "Step By Step: Dependency" by Isaac King, who made RulesGuru (undated, now read, https://outsidetheasylum.blog/dependency/). King says "The CR doesn't answer any of these questions, and Wizards has not clarified the ambiguity.", infers "all dependencies in those loops are ignored", and adds "We can't be sure that this is what Wizards intends". King's steps do give (A) on this board, so round 1's "(search)" claim is confirmed. Forge, another engine, works the same way (its `GameAction.java`, read). DeLaney's shorter answer of Mar 14, 2001 (thread C7YwJJ6PxYk) also reads like (A): "you simply ignore the dependencies _in the loops_, and order them as if those dependencies didn't exist." The 2002 answers are later and are about how much of the loop moves.
- Against (B): King's question 13, "We ignore the loop and therefore apply Amoeboid Changeling first."; (B) would apply Life and Limb first. I found no published answer that needs (B).

**Where the engine goes too far.** It also makes the loop's *older* effects wait for something only a younger one depends on.
- DeLaney's example above: the engine's reading gives D, E, A, B, C instead of A, B, D, E, C.
- On real cards, CI, May 14, 2007 (Ted Dickinson, read, https://www.cranial-insertion.com/article/123): Conspiracy naming Saproling, Life and Limb, Blood Moon, in that order, with Stomping Ground and Kobolds of Kher Keep. Published: "Both become 1/1 Creature Land - Saproling Mountain." The engine's reading puts Blood Moon first: Stomping Ground is a noncreature Mountain and the Kobolds a Forest. (C) gives the published answer. (The article's reasoning has a slip: it counts Blood Moon as part of the loop from the start.)
- In my model, (C) reproduces every published worked answer I found except one: the first step of an abstract five-effect example in King's article, which follows King's own rule (A).

**Reason.** A NetRep's two answers on this exact point, the second reporting what the rules experts had agreed, put the Omen first; the same answers say the wait covers only the dependent effect and its younger loop-mates. **Contradicts the user?** No decision on record. It goes against brief 2's lean (plain timestamp order). **To ask:** "If one effect of a loop also depends on something outside it, does it wait for that, and hold back only the younger effects of the loop?"

### 65. `dependent-effect-waits-without-jumping-ahead` — SETTLED-KEEP

**Question.** Life and Limb (newest) depends on Prismatic Omen (oldest). Lignify, in between, has nothing to do with either. Does Life and Limb jump ahead of Lignify to apply "just after" the Omen? **Engine.** No: Omen, Lignify, Life and Limb; Dryad Arbor is a Treefolk Saproling.
- CR 613.8b says a dependent effect *waits*, and 613.8c says the order is worked out again after each effect. Once the Omen has applied, Life and Limb depends on nothing, so age decides.
- **Wizards' Rules Manager ruled that dependency only holds an effect back** (Beth Moursund, July 27, 1999, quoted by DeLaney on Mar 30, 2002, read, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/OCXYKXGUEPo): "the dependent effect moves to after the one it depends on, not the other way around. For example, if effects A, B, and C are in play and effect A depends on effect C, then the ordering is B, C, and then A." DeLaney there: "start out with timestamp order, move stuff to where it needs to get moved to". On May 4, 2002, of an effect already behind the one it depends on: "B's already being applied 'after' A... but C has to move". Life and Limb is already behind the Omen.
- Both published step-by-step procedures give the engine's order here: King (read), "Find the first effect on the list that isn't dependent on anything else. Apply that effect. Go back to step 1."; CI, Oct 31, 2005 (read), "Apply this first one, but don't apply the others yet." and then "Repeat from step 1". (Round 1's quotes from King were slightly paraphrased; these are the exact words.)
- Nothing found the other way, and no source on this exact board. **Reason.** The rule delays an effect; nothing in it moves one forward.

---

## 13. `departed-players-next-turn` — SETTLED-KEEP

**Question.** You cast something that lasts "until your next turn", have a "skip your next turn" waiting (Chronatog), and leave the game. Does the effect end when the skipped turn would have come? **Engine.** No, at the first turn you'd really have taken.
- **Two official rulings on one card, missing from the entry** (Hope of Ghirapur, 2017-02-09). Skipping: "If you skip your turn, the affected player will be unable to cast noncreature spells until you actually start a turn." Leaving: such effects "will last until that turn would have begun". Sorin Markov (2009-10-01) and CR 724.1b treat "next turn" the same way when a turn is skipped.
- For a player who has left, the test is what would have happened had they stayed. Callum Milne, CI, Aug 7, 2017 (read, https://www.cranial-insertion.com/article/2400): "until that turn would have begun, had that player still been involved in the game". The same in CI 4206 (Carsten Haese, 2024) and from Nathan Long (Nov 10, 2018, https://apps.magicjudges.org/forum/topic/46833/). Had they stayed, the skipped turn wouldn't have begun.
- Against: an unnamed author on an MTGGoldfish deck page (search; https://www.mtggoldfish.com/deck/3184363): "whether or not you would have skipped your next turn, the effect ends". No reason or source given.
- **Reason.** Each half is official; no source treats skipping and leaving together, so this is a combination, not a direct answer.

## 71. `banded-attackers-damage-counts-for-trample` — LEAN-SWITCH, weak to moderate

**Question.** Colossal Dreadmaw (6/6 trample) and Typhoid Rats (deathtouch) attack; Palace Guard (1/4) blocks both and Benalish Hero (banding) also blocks the Rats, so the defending player assigns the Rats' damage. May the Dreadmaw's controller count on the Rats' damage to Palace Guard and send all 6 to the player? **Engine.** Yes: the defending player assigns the Rats' damage first. **Alternative.** The attacking player goes first and can't count on it: 4 to Palace Guard, at most 2 through.
- **CR 703.4k, which neither the entry nor the brief cites**, orders this by player: "Immediately after the combat damage step begins, each player in APNAP order announces how each attacking or blocking creature they control assigns its combat damage." (APNAP: the active player, then the others in turn order.) With 101.4 and 101.4b (the active player chooses first; later players know the earlier choices), the defending player's choice comes second.
- **The only published statement on the order that I found (read):** Stephen D'Angelo's General Rulings Summary, July 20, 1998, C.8.7, directly after the two entries on banding changing who divides the damage: "The attacking player always chooses how to assign the damage they are assigning before the defending player chooses. [Fifth Edition, Page 56]" (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/5mH_xi-FYJ4). The summary lists D'Angelo as "the Rules Summary network representative" and says it collects official rulings but is "not officially issued by Wizards of the Coast". These are Fifth Edition rules, before trample and banding were rewritten, and I couldn't get the rulebook page itself.
- For the engine: 510.1 has all attacking creatures' damage announced first, and 702.22j changes only *who* chooses for the Rats. 703.4k also says "they control", and the Rats are the attacker's. So the text can be read either way.
- Searched without a hit: the judge forum, all CI articles on banding, the tumblr's two banding posts, the newsgroup, old CR texts from 1999 to 2015, MTG Salvation (search).
- **Reason.** I found nobody who has the defending player choosing first; one old summary says the reverse, and the CR's rules on order fit it better. **Contradicts the user?** No decision on record. **To ask:** "When both players divide attackers' damage, does the attacking player choose first?"

## 75. `copy-of-a-trigger-never-put-on-the-stack` — LEAN-KEEP, weak

**Question.** An opponent's Elvish Visionary triggers, but they lose the game before the ability goes on the stack. Does your Aboleth Spawn still copy it? **Engine.** Yes, without any choices nobody made: you draw a card; a Man-o'-War copy has no target and does nothing.
- Nothing on point anywhere: judge forum (Aboleth Spawn, Strict Proctor, Firebender Ascension: no topics), CI 3787 and 3802 (other questions), Name of the Rule, RG 45 and 59 (they only confirm that a departed player's ability isn't put on the stack), MTG Salvation (search).
- Mild support, official: a copy is made even if the original is gone in any way. Dual Strike (2021-02-05): "A copy is created even if the spell you cast has been countered or otherwise left the stack". Lose Focus (2021-06-18): "even if the original spell is no longer on the stack". All of these were on the stack once; this ability never was.
- **Reason.** "Copy that ability" refers to one that did trigger, and nothing says it must have reached the stack. **Contradicts the user?** No decision on record.

## 99. `once-only-delayed-trigger-waits-past-a-false-intervening-if` — LEAN-KEEP, weak to moderate (brief 2 and round 1 leaned switch)

**Question.** A spell sets up a one-time "When an opponent casts a spell, if you control an artifact, draw a card." The first spell comes while you have no artifact. Is the ability used up, or does it wait? **Engine.** It waits and triggers once, the first time the "if" is true. **Alternative.** Used up: that was "the next time its trigger event occurs" (603.7b).
- **New: a digital card does ask this, and it only works the engine's way.** Underbridge Warlock (Alchemy, Oct 2023, in the repo's data): "you get a one-time boon with "At the beginning of your end step, if three or more creatures died this turn, each opponent loses 5 life and you gain 5 life."" Its next ability gives you something at each of your end steps "if you have a boon". That makes sense only if the one-time ability survives end steps where too few creatures died.
- Wizards' own definition (read, June 22, 2022, https://magic.wizards.com/en/news/mtg-arena/mtg-arena-announcements-june-22-2022): "boon is a way to represent delayed triggers, similar to an emblem, but once they trigger, they disappear." A review describes playing it that way: "tension between continuing to draw cards and draining your opponent for five" (J2SJosh, Oct 10, 2023, read, https://mtgazone.com/alchemy-eldraine-limited-guide-and-set-review/).
- Limits: boons are digital only, aren't in the CR, and say "one-time" rather than "the next time".
- Against: 603.7b's words. Scott Marshall (NetRep, Jan 24, 2013, read, https://apps.magicjudges.org/forum/topic/2665/): "since Sneak Attack specifies "the NEXT end step" in its ability, it won't trigger again on subsequent turns". But that ability had already triggered.
- I searched the printed cards again: the nine I found with a delayed ability like this and an "if" all name a step that comes once ("the next end step", "your next upkeep") or repeat on purpose, so no printed card shows the difference.
- **Reason.** Where Wizards has made such an ability, it waits. **Contradicts the user?** Not directly. The user's die-roll decision (the next roll uses up a "the next time" effect) is about a different kind of effect; brief 2 used it as an analogy for switching. If the user wants all "next time" wordings to work alike, that is a reason to switch in spite of this evidence. No printed card changes either way.

## 84. `each-player-shared-damage-counted-once` — LEAN-KEEP (no printed card)

**Question.** If three players' parts of one instruction each deal 1 damage to the same Craw Wurm at once, how much did each part deal? **Engine.** 1 each, 3 together; an increase counts for the first player, prevented damage comes off the last.
- For counting the total once, official by analogy: Culmination of Studies (2021-04-16), "If multiple red cards are exiled, all of the damage is dealt as a single event", and Kazarov, Sengir Pureblood (2018-04-27), on damage "for each" of something: "that damage is dealt as one event". RG 3630 agrees.
- **Against one detail:** rulings on doubling divide first and double afterwards (Furnace of Rath, 2004-10-04: "divide up the damage before applying this effect"; Fiery Emancipation, 2020-06-23, the same for tripling). They speak of damage to different things, but by analogy each part's 1 would become 2 (2/2/2). The engine gives 4/1/1.
- I scanned the Oracle texts again for instructions that deal damage per player and then use the amount: no card has two parts damaging the same thing. Judge forum: four searches, nothing.
- **Reason.** Nothing contradicts the main point, and no card reaches it. Not worth the user's time.

---

## Rows that aren't SETTLED-KEEP

| Row | Verdict | Strength | Reason | Contradicts the user? |
|---:|---|---|---|---|
| 1 | LEAN-SWITCH (with 63) | weak | Wizards' stated purpose and 613.2a let the returning effect have the last word; nobody answers the case | no decision on record |
| 63 | LEAN-SWITCH (with 1) | weak | same: "no risk of abilities sneaking in as the creature returns" | no decision on record |
| 64 | LEAN-KEEP on the board asked (the pair waits for the Omen), not brief 2's timestamp order; narrow the rule: older effects of the loop don't wait | moderate | a NetRep's answers on this exact point, May 2002 (older wording); CI's 2007 board | no decision on record |
| 71 | LEAN-SWITCH | weak to moderate | 703.4k and 101.4 order it by player; a 1998 rulings summary says the attacking player always chooses first | no decision on record |
| 75 | LEAN-KEEP | weak | nothing on point; copies are made even when the original is gone | no decision on record |
| 99 | LEAN-KEEP | weak to moderate | Wizards' one card of this kind (digital) works only if the ability waits | no; the die-roll decision is an analogy pointing the other way |
| 84 | LEAN-KEEP | no printed card | "for each" damage is one event | no decision on record |

## Engine points to check (from reading code; nothing was run)
1. **Row 64, likely a wrong result.** `Game::pick_next_effect` (`crates/mtg-engine/src/layers.rs`) lets a loop start only when *no* member depends on anything outside. By DeLaney's 2002 answers it should start when its *oldest* remaining member doesn't. Test board: Conspiracy naming Saproling, Life and Limb, Blood Moon (in that order), Stomping Ground, Kobolds of Kher Keep; both should end as Mountain Saproling creature lands. The clean-room reference shares the engine's reading, so the two agreeing doesn't clear it.
2. Row 84, `claim_damage` in `crates/mtg-engine/src/simultaneous.rs`: a doubling effect's whole increase goes to the first part (4/1/1 instead of 2/2/2). Shows only with invented cards.
3. Rows 1 and 63 against Displaced Dinosaurs: the engine applies one "as it enters" change before the returning effect (613.2a) and the others after it. Not a bug by the CR, but the inconsistency is worth a line in the entries.
4. No other bug found.

## For entries outside my rows
- **Row 69 (keep): an official statement that names trample**, not in round 1 or in `out_a3.md`. Answers by Beth Moursund, then Wizards' Rules Manager, posted by DeLaney on Nov 29, 1999 (read, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/PCREEuH-EVA): "Thorn Elemental's ability, like Trample, gives whoever is assigning the damage additional options as to how the damage may be assigned." It goes on to name a blocker with banding: "that player decides whether Thorn Elemental/Lone Wolf will assign damage straight to defending player or not". DeLaney, Feb 12, 2000 (read, thread zB2LvSSLroY), on a banding blocker: "if the attacker has Trample, defender decides if any "blows over" to him".
- Sources to add to the entries: 13 (Hope of Ghirapur's two rulings, Milne 2017), 64 (DeLaney's two answers of May 2002, King, CI 42 and 123, and reading (C) as an alternative), 65 (Moursund 1999, King, CI 42), 71 (703.4k, D'Angelo 1998), 99 (Underbridge Warlock), 1 and 63 (613.2a, the Aug 21, 2025 bulletin, Name of the Rule).
- Old CR texts from 1999 to 2015 can be read at https://hudecekpetr.cz/old-magic-rules/, which helps date a rule's wording.

## What I couldn't read
MTG Salvation, MTGGoldfish's deck page and one MTGNexus thread (403), the Fifth Edition rulebook's page 56 (only its frames are archived), and the source of Petr Hudeček's layer simulator (GitHub access isn't enabled for this session). I didn't work around any of these.

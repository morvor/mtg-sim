# Skeptic 5: rows 64, 1, 63, 71, 75, 99, 30 and Bludgeon Brawl (Dec 23, 2026)

"Read" = I opened the page or the data myself. "(search)" = seen only in a search result. CR = the repo's rules text (Nov 6, 2026). "Official ruling" = Wizards' ruling on the card.
Nothing in the repo was built, run or changed. Engine results come from its code and tests. For row 64 I wrote my own small model of the rule (`s5tools/l4.py`, `l4check.py`, `l4nexus.py`, next to this file); it isn't the engine.
Percentages say how sure I am.

## 1. Row 64, dependency loops: CONFIRMED, implement the narrower rule

**Question.** Two effects that each change what the other applies to form a loop, and a loop applies oldest first (613.8b). If one of them also has to wait for a third effect outside the loop, which of the two are held back?
**The two boards by hand** (effects listed oldest first)

| | Board A: Life and Limb, Blood Moon, Prismatic Omen | Board B: Conspiracy (Saproling), Life and Limb, Blood Moon |
|---|---|---|
| What waits for what at the start | Life and Limb and Blood Moon wait for each other (Tropical Island stops being a Forest; the Saproling becomes a nonbasic land). Life and Limb also waits for the Omen (Gavony Township becomes a Forest) | Conspiracy and Life and Limb wait for each other (Stomping Ground becomes a creature; the Kobolds a Saproling). Life and Limb also waits for Blood Moon. Blood Moon waits for nothing yet |
| Engine: the whole loop waits | Omen, Life and Limb, Blood Moon: Township is a creature land, only a Mountain | Blood Moon, Conspiracy, Life and Limb: Stomping Ground a noncreature Mountain, the Kobolds a Forest creature |
| **Narrower rule**: a loop starts when its oldest remaining member waits for nothing outside it | the engine's order and result | Conspiracy, Life and Limb, Blood Moon: both end as Mountain Saproling creature lands |
| Outside the Asylum (ignore only the loop's own links) | Blood Moon, Omen, Life and Limb: creature land, all five land types | as the narrower rule |
| Plain timestamp order (brief 2's lean) | Life and Limb, Blood Moon, Omen: not a creature, all five types | as the narrower rule |

- **What DeLaney settles** (NetRep, May 3, 2002, read, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/5ZT2WeRBx38). His worked example has Board B's shape, the *youngest* member waiting: "So we end up A,B,D,E,C again"; the engine gives D,E,A,B,C. Board A follows only from his general sentence (the loop stays "except for pieces that are either dependent on something outside the loop, or pieces that are being "pushed" by earlier-timestamped pieces that are thus dependent") and from the rules experts' list two weeks later: "move that something, plus everything in the loop timestamped after it" (read, .../c/ZcTOhjPXPjM, "_Not_ a list of Official Answers").
- **Does it hold today?** Yes, but by argument, not by quotation. He explained an older sentence. "Then this rule is ignored" came on Oct 1, 2005, and 613.8c (work the order out again after each effect) in the CR of Feb 4, 2011. Both procedures published since keep the outside link: CI 42 (Oct 31, 2005, https://www.cranial-insertion.com/article/42) and King (https://outsidetheasylum.blog/dependency/, question 13: "We ignore the loop and therefore apply Amoeboid Changeling first."). So plain timestamp order has no published procedure behind it, though "this rule is ignored", read alone, would allow it.
- **Why narrower than the engine.** Nothing in 613.8 makes an older effect wait for something it doesn't depend on. I tried all 4,164 dependency patterns of 2 to 4 effects: wherever the engine and the narrower rule start with a different effect (254), plain timestamps and King's procedure both agree with the narrower rule.
- **Best case against.** CI 42's recipe (first any effect that depends on nothing, a loop only when there is none) gives the engine's order on *both* boards; the first researcher doesn't say so. CI 123's published result for Board B proves nothing: it counts Blood Moon as part of the loop, and without that slip its own method gives the engine's result. On Board A, King's procedure and Forge give a third order, against "the effects in the dependency loop are applied in timestamp order".
- **Reach.** Commander corner cases: Life and Limb with Maskwood Nexus, Arcane Adaptation or Conspiracy, plus a newer Yavimaya, Dryad of the Ilysian Grove, Prismatic Omen or Blood Moon. A clearer example for the user: Maskwood Nexus, Life and Limb, Yavimaya (newest), a Bear and a Plains. By the engine's rule the Plains becomes a creature only if a basic Forest is also in play; by the narrower rule, never.
- **I'd implement the narrower rule** (80% that older members don't wait; 70% on Board A). In `pick_next_effect`, an effect may go first when it has no older loop-mate left and depends on nothing outside its loop: `!(0..i).any(|k| in_loop(i, k)) && (0..n).all(|j| !dep[i][j] || in_loop(i, j))`. Change the reference with it (`mtg-layers-ref`, reading 5(b)). The existing test's result stays; add Board B and the Yavimaya board.

## 2. Rows 1 and 63, what a returned creature is: JUDGMENT, slight lean to the change (55% and 60%)

- **Question.** An effect returns a creature and says what it is, while another permanent changes how it enters. Which wins? Otherworldly Escort returns as "a Spirit Detective" while Master Biomancer makes it enter "as a Mutant in addition to its other types"; Xu-Ifit's creature "has no abilities" while Tayam gives it a vigilance counter.
- **Now:** the other permanent wins (Spirit Detective Mutant; has vigilance). **Proposed:** the returning effect wins (Spirit Detective only; the counter gives nothing).
- **For the change.** (a) Where the CR does order this, the returning effect wins: over the creature's own static abilities (613.7n), over another permanent's older static ability (Arcane Adaptation naming Mutant loses to "It's a Spirit Detective", 613.7a-b), and over "as it enters" changes that set power and toughness (613.2a). (b) Wizards, Aug 21, 2025, on 611.2e: "no risk of abilities sneaking in as the creature returns" (read, https://magic.wizards.com/en/news/announcements/edge-of-eternities-update-bulletin). (c) Xu-Ifit's official ruling promises only that an ability gained "after being returned to the battlefield" is kept.
- **For the engine.** The bulletin and 613.7n are about the creature's *own* abilities ("can't grant themselves abilities"), and a judge blog calls the order against other permanents "still unclear" (Simon Matthee, Sept 5, 2025, read, https://blogs.magicjudges.org/nametherule/eoe-uub/). "In addition to its other types" and a counter that gives its keyword read naturally the engine's way.
- **Displaced Dinosaurs.** Not an engine bug: 613.2a puts its 7/7 Dinosaur in layer 1, so The Master, Transcendent still returns a legendary creature as a 3/3 Mutant. But it is the CR's one ordered case of another permanent's "as it enters" change, and there the returning effect wins, so it undercuts the entry's reason (that the change is applied on top of what the returning effect says).
- **Reach.** Row 63 is one pair of cards (Xu-Ifit with Tayam). Row 1 is Otherworldly Escort and the new Borg Queen ("It's a Borg artifact creature and loses all other creature types") with Master Biomancer. The Master, Transcendent, which the entry and the brief list, isn't affected: it makes a Mutant anyway. Ordinary games never meet either.
- **Cleanest form if changed:** one rule for both rows: "what the returning effect says applies after everything else that applies as the permanent enters". Not worth more than one short question to the user.

## 3. Row 71, damage order under banding: CONFIRMED, the attacking player assigns first (75%)

- **Question.** Colossal Dreadmaw (6/6 trample) and Typhoid Rats attack; Palace Guard (1/4) blocks both, Benalish Hero (banding) also blocks the Rats, so the defending player assigns the Rats' deathtouch damage. May the Dreadmaw count on it and send all 6 to the player?
- **Now:** yes, the engine asks the defending player first. **Proposed:** no, the attacking player assigns first: 4 to Palace Guard, at most 2 through.
- **For the change.** CR 703.4k: "each player in APNAP order announces how each attacking or blocking creature they control assigns its combat damage" (active player first). 101.4 and 101.4b say the same of any choices made at the same time, and 802.5, for multiplayer games, "Combat damage is assigned in APNAP order". D'Angelo's rules summary, July 20, 1998, right after the two entries on banding: "The attacking player always chooses how to assign the damage they are assigning before the defending player chooses. [Fifth Edition, Page 56]" (read, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/5mH_xi-FYJ4).
- **For the engine.** 510.1 announces all attacking creatures' damage first, 702.22j changes only who chooses, and 703.4k says "they control" (the Rats are the attacker's). But even if both choices belong to that first announcement, 101.4 puts the active player's ahead. No rule or source puts the defending player's first.
- **Limits.** The 1998 summary is from an official network representative but predates today's trample and banding rules, and I couldn't read the rulebook page either (only its frames are archived). Judge forum, newsgroup and Cranial Insertion: nothing on the order.
- **Reach.** Needs trample, a blocker that blocks two attackers and a banding blocker. Ordinary games never meet it.
- **Clean form.** Put attackers whose damage another player assigns after all the others in `trample_assignment_order`, and leave their damage out of `later_capacity`.

## 4. Row 75, copying a trigger that never reached the stack: keep, JUDGMENT (55%)

- **Question.** An opponent's Elvish Visionary triggers, but that player loses before the ability goes on the stack. Does your Aboleth Spawn still copy it, so that you draw a card? **Now and proposed:** yes, without modes or targets.
- **For keeping.** The card says to copy "that ability", which did trigger (603.2), and many official rulings make a copy though the original is gone, such as Krark, the Thumbless (2020-11-10): "the copy is still created".
- **Against, missed by the brief and the researcher.** Last known information "captures that object's last existence in that zone" (CR glossary); this ability never was on the stack, so there is none. For tokens, 111.12 makes nothing from "a copy of a nonexistent object". So the entry's words "copied from its last known information" are its weak spot, and "nothing says it must have reached the stack" is too strong.
- **Reach.** One card, when an opponent dies at that exact moment. The sister case does come up: an opponent's Gravedigger with an empty graveyard, where the copy has no target and does nothing; the rulings on targets support that. Don't ask the user.

## 5. Row 99, one-time ability with a false "if": keep, JUDGMENT (60%)

- **Question.** An invented one-time ability: "When an opponent next casts a spell, if you control an artifact, draw a card." The first spell comes while you have no artifact. Used up, or does it wait? **Now and proposed:** it waits. Brief 2 leaned to "used up".
- **For keeping.** Checked: Underbridge Warlock's "one-time boon" ("At the beginning of your end step, if three or more creatures died this turn, ...") makes sense only if it survives end steps that fail the "if", since its other ability pays you at each end step "if you have a boon". Wizards, June 22, 2022: a boon is "a way to represent delayed triggers ... but once they trigger, they disappear" (read, https://magic.wizards.com/en/news/mtg-arena/mtg-arena-announcements-june-22-2022).
- **Against.** 603.7b's letter: "the next time its trigger event occurs" is the first spell, and 603.4 treats the event and the "if" as separate things. Boons are a digital mechanic (on paper only a playtest card has one) and aren't in the CR.
- **Reach.** No printed card can show it (my scan agrees). Don't ask the user.

## 6. Row 30, Liesa's life payments: I disagree with "keep". JUDGMENT, lean to one payment (70%)

- **Question.** You cast Liesa from the command zone for the third time: "pay 2 life that many times". Is that two payments of 2, or one of 4? With Vampire Scrivener ("Whenever you lose life during your turn, put a +1/+1 counter"), two counters or one?
- **Now:** two (since Dec 3; one before). **Proposed by the researcher:** keep, low. **I'd change it back to one.**
- **Official rulings the researcher missed.** Rakshasa Vizier (2014-09-20), on delve, one cost paid in many units: "a single action. It will cause Rakshasa Vizier's ability to trigger once". Tax Taker (2024-11-08, a playtest card), on paying {2} for each attacker: "aggregated and are paid all at once, so Tax Taker's ability will trigger only once". Wax-Wane Witness (2024-07-26): life lost "for each" of something is lost "as one event".
- **Also for one.** CI 4259 on K'rrik paid with 2 life three times: "paid all at once, in one lump sum, so Vilis sees you lose 6 life in one go" (Justin Hovdenes, L2, July 22, 2024, read, https://www.cranial-insertion.com/article/4259); the CR examples in 107.4f and 702.24b; the engine's own handling of both. Forge and XMage also charge Liesa one sum (code read).
- **For two.** The words "that many times", and Wizards on Sylvan Library: "really paying 4 life twice, so Font of Agonies will trigger twice" (Alex Werner, Apr 6, 2026, read, https://magic.wizards.com/en/news/mtg-arena/dev-diary-sylvan-library). That is an effect with a separate choice for each card, not one cost.
- **Fits the user's own answers:** "for each" amounts are one event (Nov 20), and one loss of life for damage dealt together (row 93, Dec 23). Two *different* costs stay two events (Conspiracy Unraveler's ruling, 2024-02-02).
- **Reach.** One card, a real commander. It shows from her third cast on, and only with cards that count each loss of life (in her colors, for example, Vampire Scrivener or Wax-Wane Witness).

## 7. Bludgeon Brawl and other artifact subtypes (unregistered): JUDGMENT, lean keep (60%), but register it and ask

- **Question.** Bludgeon Brawl says each noncreature artifact "is an Equipment". Is your Treasure token still a Treasure, for Magda's "Sacrifice five Treasures"? **Now:** yes. **Alternative:** no; it keeps its mana ability, but its only artifact type is Equipment.
- **For keeping.** The card's official ruling (2011-06-01, unchanged on Gatherer today): "The affected artifacts retain their other types and abilities." In the CR "type" can mean card type, subtype and supertype (glossary; 205.1b), and Dan Lewis carries the same ruling, where subtypes are plainly included.
- **For the alternative.** 205.1a: a set subtype "replaces any existing subtypes from the appropriate set (... artifact types ...)", in force when the ruling was written. An official ruling applies it to artifacts: Swift Reconfiguration (2022-02-18), an Equipment "becomes a Vehicle and loses the Equipment subtype". Newer cards add "in addition to their other types" (Arterial Alchemy, Dan Lewis, Armed with Proof). Judges on this very card: "they are overwritten" (Ft. Wayne judges' meeting, Dec 2014, read, https://shinedex.wordpress.com/2014/12/10/ft-wayne-judges-meeting-2014-12-09/; almost the same words in RulesGuru 603, read; a 2012 MTG Salvation thread agrees, search). Neither of the two I could read mentions the ruling.
- **Why ask.** The user's Nov 5 policy (Oracle text beats a ruling that contradicts it) points to the alternative; the card's own ruling, which a judge at the table would read first, points to keeping.
- **Reach.** One rarely played card, but any game with it and Treasures, Food, Clues or Vehicles. Switching would also change row 43's Darksteel Garrison example and its test.

## Table

| Row | Verdict | Now | I'd do | Sure | Ordinary games? |
|---:|---|---|---|---|---|
| 64 | CONFIRMED (narrower rule) | the whole loop waits | a loop starts when its oldest remaining member waits for nothing outside it | 80%; 70% on row 64's own board | rare Commander boards |
| 1 | JUDGMENT, slight lean change | Master Biomancer's Mutant stays | the returning effect applies last | 55% | no: two cards with Master Biomancer |
| 63 | JUDGMENT, slight lean change | the counter gives vigilance | the returning effect applies last (same rule) | 60% | no: one pair |
| 71 | CONFIRMED | defending player assigns first | attacking player assigns first | 75% | no |
| 75 | keep (JUDGMENT) | copied, no choices | nothing; fix the entry's reason | 55% | no |
| 99 | keep (JUDGMENT) | it waits | nothing | 60% | no printed card |
| 30 | JUDGMENT, against the researcher's keep | separate payments of 2 | one payment of the total | 70% | Liesa decks, from her third cast |
| Bludgeon Brawl | JUDGMENT, lean keep | other subtypes kept | register it, ask the user | 60% | any game with that card and Treasures |

## What the researchers got wrong or left out

1. **Row 64 (a1).** "The NetRep answered exactly this question" goes too far: DeLaney's worked example is the other shape, and only his general sentence covers row 64's board. CI 123's result is counted against the engine although it rests on a slip. CI 42's recipe backs the engine on Board B too, and the file doesn't say so. The conclusion (narrow the rule) still stands.
2. **Rows 1 and 63 (a1).** The Master, Transcendent isn't affected; Borg Queen is. Hellcat ("loses all abilities and gains haste") arguably doesn't raise the question: by 611.2e a "gains" effect starts after the creature is on the battlefield, so Tayam's counter is older and loses either way. Retched Wretch is less clear.
3. **Row 71 (a1).** Quote and source check out. It left out 802.5, and that 101.4 decides it even on the engine's own reading of 510.1.
4. **Row 75 (a1).** Missed the glossary's definition of last known information and 111.12, both on the other side.
5. **Row 30 (a3).** Missed three official rulings (Rakshasa Vizier, Tax Taker, Wax-Wane Witness) and the user's two related answers. They turn "lean keep" into a lean the other way.
6. **Bludgeon Brawl (a3).** Missed Swift Reconfiguration's ruling, and that RulesGuru's answer repeats a 2014 judges' meeting almost word for word, so the two aren't independent.
7. **In the repo.** `docs/agents/items/user-decisions-dec23.md` (note on row 63) gives "no risk of abilities sneaking in" as 613.7n's aim; the bulletin says it of 611.2e. And Gatherer's ruling on Xu-Ifit was extended on 2025-10-02 (a returned Clone doesn't enter as a copy); the repo's data still has the July text. I didn't check what the engine does with Xu-Ifit and Clone.

Not readable: the Fifth Edition rulebook's page 56, Judge Academy's article on dependency (connection reset), MTG Salvation (search only).

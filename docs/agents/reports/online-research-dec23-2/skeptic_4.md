# Skeptic check 4 (Dec 23, 2026)

How to read this. Every quote was opened and read today, and checked against the saved page, unless marked (search). CR = data/comprehensive-rules.txt (Nov 6, 2026). A card name with a date is a Wizards ruling from the repo's data. "New" = not in the researchers' reports.
- **ORMOS** = public copy of Wizards' old articles, https://github.com/maxmakesmagic/ormos, folder `content/en/articles/`.
- **CI** = Cranial Insertion, weekly judge column, https://www.cranial-insertion.com/article/NUMBER. **Forum** = judge forum, https://apps.magicjudges.org/forum/topic/NUMBER/. **NG** = rules newsgroup, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/THREAD.
- **NetRep** = a judge whose answers Wizards treated as official. Deck counts are Commander decks on EDHREC, read today.
- **A source nobody here had used:** https://mjmj.info/data/obsolete/faq.html, the archive of Kaoru Yonemura, Wizards' NetRep for Japan: nearly 100 official set FAQs, from the late 1990s to 2022, in Japanese (27 of the older ones in English too). They hold answers that never reached Gatherer. One settles case 4a.

Nothing was built or run: what the engine does is read from its code, tests and register.

## 1. Catalyst Stone with a tax or an extra cost (a7's 9): CONFIRMED (about 85%). Goes against two answers of the user (Nov 11 and Nov 12)
Register: `keyword-cost-reduction-on-an-alternative-cost-after-increases`, `alternative-keyword-cost-reduction-reduces-additional-costs`.
- **Question.** "Flashback costs you pay cost {2} less." Thalia taxes Deep Analysis, flashback {1}{U} and 3 life. **Now** the mana is {U}: the second half of the discount cancels the tax. **Proposed** {1}{U}: a flashback cost with one generic mana can lose only one, and the rest is wasted. Likewise Capsize given flashback {1}{U}{U}, cast with buyback {3}: now {2}{U}{U}, proposed {3}{U}{U}.
- **Does the Fluctuator bulletin decide it? Nearly.** Mark Gottlieb (rules manager), Sept 30, 2009, ORMOS `feature/2009/09-30-late-september-2009-update-bulletin-2.md`. Fluctuator then said "Cycling costs you pay cost up to {2} less", which "had the inadvertent effect of making its ability affect only cycling costs. This could make a difference if Suppression Field is out, for example". A tax can only make a difference if the unused discount is lost. He had chosen that text in April 2009 "to match the wording seen on Catalyst Stone and Auriok Steelshaper".
- **The way out, and why it fails.** Cycling is an ability, so the user's reason (CR 118.9d: increases "are applied to that alternative cost") doesn't cover it. But the same bulletin draws the same line for a spell, on Memory Crystal: "this ability specifically applies to buyback costs only (as opposed to, say, spells cast with buyback)". And 118.9d said the same in the July 2009 rules, before the bulletin.
- **For the user.** 118.9d; CR 601.2f knows one total and takes "all cost reductions" off it; the usual ruling is "add any cost increases, then apply any cost reductions"; the hobby engines Forge and XMage take Catalyst Stone off the total. Nobody was found answering Catalyst Stone with a tax directly.
- **Reach.** Three cards: Catalyst Stone, Warbringer (dash), Henzie (blitz), and only when the discount is bigger than the generic mana in that cost and a tax or extra cost applies. Rare.
- **Like cards.** Memory Crystal is already right. Auriok Steelshaper ("Equip costs you pay cost {1} less") should lose its excess too: with Suppression Field, Lightning Greaves (equip {0}) should cost {2}; by the code it costs {1}. Cards that say "Equip abilities you activate cost {1} less to activate" are right as they are. Inquisitive Glimmer (unlock costs) and Exiled Doomsayer (morph) don't change.
- **Cleaner form.** One rule for "[keyword] costs (you pay) cost {N} less": it comes off the generic mana of that cost alone, after X is chosen and after increases of that same cost (an opponent's Catalyst Stone), and before anything that applies to the whole spell or ability. What is left over is lost. Three register entries become one.

## 2. `phased-out-source-still-acts` (a7's 17b): CONFIRMED (95%)
- **Question.** Spikeshot Elder ("deals damage equal to its power") is 2/2 under Glorious Anthem and phases out in response to its own ability. **Now** 1 damage. **Proposed** 2.
- **For.** Marvel Super Heroes Update Bulletin, Jess Dunks (rules manager), June 30, 2026, https://magic.wizards.com/en/news/announcements/marvel-super-heroes-update-bulletin: "As far as the game is concerned, the phased-out permanent isn't there anymore". The rules for deathtouch, lifelink, explore and others now say "is no longer on the battlefield", so last known information counts. CR 113.7a, 608.2h, 702.2e, 702.15c.
- **New: the card's own ruling** (2011-01-01) uses the very same words: "If Spikeshot Elder is no longer on the battlefield at that time, its last existence on the battlefield is checked to determine its power." CI 3782 (Andrew Villarrubia, judge, May 30, 2022) also names phasing out.
- **Against.** CR 702.26b: a phased-out permanent "can't affect or be affected by anything else in the game". That would mean no damage at all, which the user already rejected. Nothing supports 1.
- **Against the user?** Only against a limitation they accepted, not a reading they chose.
- **Reach.** Any source that got its power, lifelink or deathtouch from another permanent. Counters already work. Teferi's Protection is in about 793,000 decks and Clever Concealment in 281,000, so it comes up now and then.
- **Cleaner form.** When a permanent phases out, take the same snapshot as when one leaves the battlefield. Once it has phased back in, read it as it is now.

## 3a. `returned-card-values-by-wording`, Reanimate when the creature never arrives (a7's 16b): CONFIRMED (95%)
- **Question.** You Reanimate a Hill Giant (mana value 4). Containment Priest exiles it, or Grafdigger's Cage keeps it in the graveyard. **Now** you lose nothing. **Proposed** 4 life.
- **For.** Reanimate (2025-09-19): "The amount of life you lose is determined by the mana value of the card in your graveyard, not the creature once it's on the battlefield." The same kind of sentence after a first step that failed: Feed the Swarm (2024-11-08), "If the target is legal but not destroyed (most likely because it has indestructible), you do lose life." About a dozen more rulings say the same; only cards that say "this way" differ (Noxious Gearhulk, Kaya's Wrath). CR 609.3.
- **Against.** No ruling is about a return that fails. The user accepted 0 as an open gap, not as a reading.
- **Reach.** Seven cards: Reanimate, Grave Researcher, Phyrexian Delver, Sheoldred's Restoration, Life // Death, Queen's Bay Paladin, Sister Hospitaller. Reanimate is in 1.13 million decks, the Cage in 81,000, the Priest in 35,000: real games meet it.
- **Narrower form.** Read the value from the target card as it last was in the graveyard. "Up to one target" with none chosen stays 0. "That creature's" (Cleric Class) stays nothing.

## 3b. The same entry, Deicide's searched name (a7's 16c): CONFIRMED (95%, more than a7's "medium")
- **Question.** Deicide exiles The Prismatic Bridge, the back of Esika, God of the Tree. Which cards does it search for? **Now** cards named The Prismatic Bridge, and no library holds one. **Proposed** Esikas.
- **For.** Its text: "If the exiled card is a God card, search ... for any number of cards with the same name as that card". Ruling (2014-04-26): "Deicide looks at the card in exile, not the permanent that was exiled". CR 712.6a: off the battlefield a double-faced card "has only the characteristics of its front face". Nathan Long (NetRep), May 2, 2014, Forum 9838, on the God check. The End, in contrast, says "that permanent".
- **Against.** Ritual of the Returned's "that card" reads the card in the graveyard. But there it is the target; here the same sentence says "the exiled card".
- **New: no copy effect is needed.** a7 and the register say the names differ only for a copied God. They also differ for the Bridge (42,509 decks; also legal in Modern and Pioneer) and for Heliod, the Warped Eclipse.
- **Reach.** One card (548 decks). **Narrower form.** Only the name comes from the card in exile; whose library is searched stays as it is.

## 4a. Rootwater Matriarch (14b): REFUTED, keep the user's reading (97%)
- **Question.** "{T}: Gain control of target creature for as long as that creature is enchanted." You target a creature with no Aura and flash one onto it in response. **Now** nothing happens. **a7** would give you the creature.
- **New and decisive: Wizards answered this on this card.** Tenth Edition FAQ, compiled by Mark Gottlieb, June 18, 2007, read in the Japanese NetRep's copy, https://mjmj.info/data/obsolete/faq/faq_10e_j.html: 「もし、能力の解決前に、そのクリーチャーがエンチャントされていない時点があった場合、この能力は何もしない――このクリーチャーが能力の解決時にはエンチャントされていたとしてもである。」 In my translation: if at any point before the ability resolves the creature isn't enchanted, the ability does nothing, even if the creature is enchanted when it resolves. The English original (search, MTG Salvation thread 270023) matches: "even if the creature is enchanted by the time the ability resolves".
- The FAQ's next line says the ability can target any creature but, as said above, does nothing to one that isn't enchanted. That is what the short 2004 ruling on Gatherer means.
- **Also new.** NG fuwcn1WTGw8, July 13 and 15, 2007: two NetReps, David DeLaney and Zoe Stephenson, repeat it. DeLaney thereby dropped his 2004 view, a7's main evidence. In the 2004 thread a7 quotes (MMG3gLSWyvE), Stephenson had already said that if the condition "was not true throughout the whole of that period of time, the effect does nothing"; a7 noted this but left it out.
- **For a7.** CR 611.2b read by the letter, and Paul Barclay as NetRep in 1998, "Just on resolution" (NG cUOX7Ma1sPM), under rules long replaced.
- **It also settles 14a** (the condition held, failed and holds again), where the user was "not very sure": the FAQ says the check runs all the time from activation. The register can cite it for both halves and take the entry off the Revisit list.
- **Reach.** One card (978 decks), practically never met.

## 4b. A God returned "as a Zombie" (1b): CONFIRMED in a narrower form (about 80%; a7 said weak)
- **Question.** Rise from the Grave ("That creature is a black Zombie in addition to its other colors and types") returns Heliod, God of the Sun while your devotion is too low for him to be a creature. Later it reaches five. **Now** he is never a Zombie. **Proposed** he is one while he is a creature.
- **For.** CI 1082 (Callum Milne, L2 judge, Oct 28, 2013): Erebos, brought back as a Nightmare, is exiled with the Nightmares "Only if you have enough devotion to black to make Erebos a creature". He looks at devotion now, not at the return. **New:** CI 1144 (Milne, Dec 23, 2013): "When Erebos becomes a creature again, it'll be ready and waiting."
- **New: CR 613.7n** (2025), made for returns like this. Edge of Eternities Update Bulletin, https://magic.wizards.com/en/news/announcements/edge-of-eternities-update-bulletin: "the continuous effect from the object's own static ability applies first". So "isn't a creature" is checked first, every time, and with enough devotion nothing stops "is a Zombie".
- **Against.** The register's argument: the effect starts as he enters, when he isn't a creature. And Shadow Puppeteers (2023-09-01): "Since it's not a creature, it won't gain the Dragon subtype". But that effect says "become" and hits a permanent already in play; CR 611.2e keeps the two wordings apart.
- **Against the user? Not their own words** (Nov 19: "the target is not a creature on resolution"). A God in a graveyard is one: "It's always a creature card in other zones" (Heliod, 2020-01-24). The register entry stretched their answer to this case.
- **Narrower form.** Keep the user's rule for permanents already in play. For what a spell or ability says a permanent it puts onto the battlefield "is", check the type continuously. Don't adopt the judges' timestamp method a7 describes under 1a: it breaks the 2023 rulings ("until it becomes a creature again, if applicable").
- **Reach.** About 22 return effects with about 20 Theros Gods; rare.

## 5a. Helm of Obedience against Wheel of Sun and Moon, or a library of only Colossi: CONFIRMED on the rules, a draw (95%)
- **Question.** Every card Helm mills goes to the bottom of the library. **Now** Helm stops after one pass and the game goes on. **By the rules** the game is a draw.
- **For.** CR 104.4b, 733.4. **New:** CI 1984 (Milne, June 20, 2016), on Helm itself with Blightsteel Colossus as the only creature: "There's no way out of the loop at that point, so the game will end in a draw." a7's notes filed it as agreeing with the engine.
- **Against.** Nothing. The register already calls it a known deviation, waiting for the loops work. Very rare (Wheel 4,897 decks); leave it there.

## 5b. Helm with Leyline of the Void or Rest in Peace against Darksteel Colossus: CONFIRMED (98%)
- **Question.** Each time the Colossus is milled, its owner may apply its shuffle or Leyline's exile. **Now** they may shuffle every time, and Helm stops with the Colossus still in the library: a card to draw. **Proposed** they must exile it in the end.
- **For.** Daniel Kitachewsky (NetRep), Feb 16, 2013, Forum 2903: "Player B is forced to make another choice and to ultimately exile Progenitus." Milne, Jan 9, 2015, Forum 15307, Rest in Peace with the Wheel: "he's still going to end up with an empty library". Toby Elliott (judge), Nov 5, 2018, Forum 46733: "They cannot. Eventually, they have to make a different choice and lose." CR 733.3.
- **Against.** Nothing. The user never decided this.
- **Reach.** Helm is in 8,650 decks, Rest in Peace 75,481, Blightsteel Colossus 173,336. A known winning combo that judges are asked about often.
- **Narrower form** (`kw/mill_until.rs`). Once only cards this process already milled are left, and they came back by a choice between two effects, apply the exile. No loop detection needed.

## 5c. Painter's Servant and Grindstone: CONFIRMED. Two shuffle-back cards are a draw (95%); with one, the process goes on until only it is left (90%)
- **Question.** With Painter's Servant every two cards share a color, so Grindstone should empty the library. The library holds one Darksteel Colossus, or two. **Now** Grindstone stops the first time a Colossus is milled, with most of the library intact: `Game::mill` drops the card that went back, so "two cards that share a color were milled" comes out false.
- **For.** Wizards' coverage of GP Washington, Nov 16, 2013 (ORMOS `uncategorised/2013/11-16-grand-prix-washington-d-c-2013-interactions-to-watch.md`): a single Progenitus "ends up as the last card left in the deck"; with several, "the game will end in a tie with an unresolvable loop". CI 3192 (Charlotte Sable, judge, Dec 30, 2019) says the same of two. CI 3067 (Carsten Haese, former judge, July 22, 2019): "Since Nexus of Fate was revealed, the game can check whether it and the other card share a color".
- **out_d2.md's doubt** (are answers from before the 2020 "mill" wording still good?) **is answered. New:** Oracle Changes, Eli Shiffrin (rules manager), June 23, 2020 (ORMOS `feature/2020/06-23-oracle-changes.md`), "Milling About (Non-Functional)": it doesn't "represent a functional change". And after it, Hackworth, May 25, 2021, on Grist and Darksteel Colossus, still a draw: https://boardgames.stackexchange.com/a/54804.
- **Against.** CR 701.17c finds a milled card only "as long as that zone is a public zone". But that is about finding the card, not about the color everyone saw, and it came with the same non-functional change.
- **Reach.** The most ordinary of the group: the two-card combo is in 12,014 decks and is Legacy's Painter deck. Also Grist, Sphinx's Tutelage, The Tale of Tamiyo, Predict.
- **Narrower form.** The color, type or name of a milled card counts even if a replacement effect that reveals it sent it elsewhere; only moving it needs a public zone. This part stands alone and fixes the one-Colossus case. The endless case needs the loops work (`MAX_PASSES` in `repeat_process.rs`).

## 6. `settle-loop-is-a-draw` with a limited range of influence (6b): CONFIRMED on the rules (98%), lowest priority
- **Question.** In a Grand Melee, someone controls a Lich's Mirror they don't own and has ten poison counters: an endless loop. **Now** the whole table draws. **By the rules** only those with an object in the loop and the players in their range (CR 104.4f, 801.16).
- **For.** July 2010 Update Bulletin, Gottlieb, July 14, 2010 (ORMOS `feature/2010/07-14-july-2010-update-bulletin-4.md`): "The people halfway across the table get to keep playing." The engine already does this for loops at priority (`draw_for`).
- **Against.** Nothing. The register calls it a deviation; the user hasn't ruled on it (Revisit list). Practically never met.
- **Not quite a "small fix".** The settle loop doesn't record whose objects are in the loop, so that has to be added first.

## Table

| Case | Now | Proposed | Verdict | Sure | Cards; ordinary games? | Against the user? |
|---|---|---|---|---|---|---|
| 1 Catalyst Stone, Thalia, Deep Analysis | {U} | {1}{U} | CONFIRMED | 85% | 3, plus Auriok Steelshaper; rare | yes, Nov 11 |
| 1 Catalyst Stone, Capsize with buyback | {2}{U}{U} | {3}{U}{U} | CONFIRMED | 85% | same cards; rare | yes, Nov 12 ("for now") |
| 2 Phased-out Spikeshot Elder with Anthem | 1 damage | 2 | CONFIRMED | 95% | any source boosted by another permanent; now and then | only a limitation they accepted |
| 3a Reanimate, creature never arrives | lose 0 | lose its mana value | CONFIRMED | 95% | 7; yes | only a gap they accepted |
| 3b Deicide's searched name | the permanent's | the exiled card's | CONFIRMED | 95% | 1; The Prismatic Bridge | only a gap they accepted |
| 4a Rootwater Matriarch (14b) | nothing happens | you gain control | REFUTED, keep | 97% | 1; no | no, the user was right |
| 4b God returned as a Zombie (1b) | never a Zombie | while he's a creature | CONFIRMED, narrower | 80% | ~22 effects, ~20 Gods; rare | not their own words |
| 5a Helm, Wheel of Sun and Moon | game goes on | draw | CONFIRMED, with the loops work | 95% | very rare | known deviation |
| 5b Helm, Leyline or Rest in Peace, Colossus | may shuffle forever | must exile in the end | CONFIRMED | 98% | known combo; yes | no |
| 5c Painter, Grindstone, one Colossus | stops at once | goes on until only it is left | CONFIRMED | 90% | popular combo; yes | no |
| 5c Painter, Grindstone, two Colossi | stops at once | draw | CONFIRMED, with the loops work | 95% | same | no |
| 6 Settle loop, limited range | everyone draws | only those in range | CONFIRMED, lowest priority | 98% | no | no |

## What the researchers got wrong or missed
- **a7, 14b (Rootwater Matriarch): wrong.** Wizards' 2007 FAQ on this card and two NetReps go the user's way. a7 said "No official answer" and left out the contrary statement in the thread it quotes. 14a is settled by the same FAQ, not just leaning.
- **a7, 16c, and the register:** Deicide's names differ without any copy effect (The Prismatic Bridge; Heliod, the Warped Eclipse), so the case is stronger than its "medium" and not only for odd copies.
- **a7, suspected bug 3:** Grindstone against two Progenitus or the Wheel doesn't run 1,000 passes. It stops at the first pass that sends a card back, so even one Colossus breaks the combo.
- **a7, 5a:** missed CI 1984, a draw on Helm itself, which its notes filed as agreeing with the engine.
- **a7, 17b:** missed Spikeshot Elder's own ruling. "CONTRADICTS-USER (strong)" is too much for 17b and 16b: the user accepted a limitation and a gap.
- **a7, 1b:** missed CI 1144 and CR 613.7n, so its evidence is better than "weak". Its timestamp method under 1a clashes with the 2023 rulings.
- **a7, 6b:** "small fix" is optimistic.
- **d2, Grindstone:** the doubt about answers from before 2020 is settled by Wizards' own note that the "mill" change was non-functional.
- **d5, entry 27 (Nov 11, LEAN-KEEP):** written without the 2009 bulletins. It should follow a7.
- The quotes I checked from a7, d2 and d5 were on their pages and said what was claimed.

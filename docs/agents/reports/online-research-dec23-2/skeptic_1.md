# Skeptic check 1 (Dec 23, 2026)

Seven cases where outside evidence goes against something the user decided. I opened every source below myself. Engine behaviour comes from the code, the tests and the register; nothing was built, run or changed.
The percentages are my own confidence. "JF n" = https://apps.magicjudges.org/forum/topic/n/ ; "NG id" = https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/id ; "official ruling" = Wizards' ruling on the card, in the repo's data. "NetRep" = someone Wizards appointed to answer rules questions.

## 1. A mana ability that touched a library, when the cast is taken back: CONFIRMED (95%)
- **Question.** While casting Fling you sacrifice Darksteel Colossus to Ashnod's Altar for mana, and it's shuffled into your library. Then you can't finish the cast. Is the mana gone, and did "whenever you sacrifice" trigger?
- **Now:** the Colossus stays in the library, the mana is gone, and "whenever you sacrifice" doesn't trigger. **Proposed:** the whole mana ability stands: cost paid, mana in the pool, everything triggers.
- **For.** Wizards' Magic Rules Blog, Eliana Rabinowitz, Nov 19, 2026 (https://magic.wizards.com/en/news/feature/magic-rules-blog-mana-abilities): "Because Selvala's ability includes drawing a card, the mana ability cannot be reversed", and the next try uses "the floating mana from Selvala's ability". Deranged Assistant, official ruling, 2025-01-24, where the cost did it: "it can't be reversed for any reason ... You'll still have any mana the ability produced".
- **For, not in the research.** Nathan Long, NetRep, July 30, 2014, JF 11420: "you rewind everything except Selvala's ability". Nearest to the engine's own example: Tapped Out, accepted answer, Aug 11, 2016, author's standing unknown (https://tappedout.net/mtg-questions/panglacial-wurm-and-mana-sources-interaction/): Millikin "flipped a Darksteel Colossus, which caused the library to be shuffled so that can't be reversed either", with its mana still in the pool.
- **Against.** No official text has a replacement effect as the thing that touched the library, and 734.1 says "actions", not "abilities". Simon Matthee's blog comes closest (Nov 11, 2026, https://blogs.magicjudges.org/nametherule/pra-hob/) but says only that the rules "address how to revert affected mana abilities, if necessary".
- **The triggers follow.** 734.1 silences only "an undone action", and this one isn't undone. That goes against the entry accepted on Nov 4 (one of 25 accepted together), and fits the user's Oct 21 choice to follow 734.1 exactly.
- **Cards:** the 22 in the register, and only when a cast or activation is begun and can't be finished, so ordinary games almost never meet it. From the code, one of the engine's own agents with Lich and Pristine Talisman could retry a failing cast and draw a card each time, three tries at most each time it gets priority. The agent API offers only casts that work.
- **Cleanest form.** The unit is the mana ability, whole, plus the abilities whose mana paid for it (734.1 says so). Include one whose triggered mana ability touched the library (my inference, no source). Leave payments for the spell itself as decided: no source covers them.

## 2. Angry Mob and Gaea's Liege: CONFIRMED (90%)
- **Question.** Angry Mob is 2 plus opposing Swamps on your turn, and 2 otherwise. Does that hold in every zone, or only on the battlefield?
- **Now:** only on the battlefield, as a setting effect (layer 7b); in a graveyard it's 2/2. **Proposed:** one characteristic-defining ability: every zone, layer 7a.
- **For.** Both rules representatives of the newsgroup, May 8, 2007, NG 9JtuiK2OtnQ. Zoe Stephenson quoted the exclusion the user relied on, then gave Angry Mob's value "neither in play nor on the stack: if it's its owner's turn, */* where * is 2 + number of swamps". David DeLaney, the earlier one: "Has a CDA, which thus doesn't care whether the creature card is in play or not". The card then said "As long as it's your turn ... As long as it's not your turn", so the condition was in plain sight.
- **For.** From May 2007 to Jan 2018 the CR had a Two-Headed Giant rule on a "characteristic-defining ability that refers to the "defending player"" (old texts: https://github.com/pit142857/mtg-cr). I searched every card: only Gaea's Liege fits.
- **For, not in the research.** CR 208.2a today: such an ability "sets its power and/or toughness according to some stated condition", worded "power and toughness are each equal to". Duplicant, official ruling, 2020-08-07: "Abilities that define a * in a creature's power and toughness apply while that card is in exile".
- **Against.** 604.3a(5), read sentence by sentence, and the fan-written MTG Wiki ("can not be triggered, activated, or conditional"). But each card's text is one paragraph, so one ability (113.2c), and that ability always sets a value.
- **Cards:** these two, both old and rarely played. It shows in other zones, under an older effect that makes creatures 1/1 (Godhead of Awe), and in a copy that is "except it's a 4/4" (The Scarab God): the copy wouldn't have the ability (707.9d).
- **Cleanest form.** Compile each pair of sentences as one defining ability with the condition inside its value.

## 3. Volrath's Shapeshifter over Dryad Arbor: CONFIRMED (80%)
- **Question.** Dryad Arbor (no mana cost, green) is on top of your graveyard. What are the mana cost and color of your Volrath's Shapeshifter ({1}{U}{U})?
- **Now:** {1}{U}{U}, mana value 3, blue and green. **Proposed:** no mana cost, mana value 0, green.
- **For.** CR 612.6: the full text "changes the text that represents its name, mana cost, color indicator, power, and toughness", with no exception. Its reminder text: "This creature has that card's name, mana cost, color, ...". Its other 2004 ruling: it "uses the listed characteristics, including color". Nothing supports a blue Shapeshifter here.
- **Where the ruling behind the decision comes from (checked).** Paul Barclay, Feb 27, 1998, NG pPTDtxbrJtQ: "... those characteristics are not copied. For example, Primal Clay does not have a power/toughness." Beth Moursund, Magic Rules Manager, Mar 31, 1998, NG 2JMGrMoj8EM, on the same clause: "the copied card has undefined power and toughness". It was about */* creatures, nine years before Dryad Arbor.
- **Against.** The ruling is still published, and its words can cover a missing mana cost. The research plays down one thing: the ruling was reworded for the newer card text ("not copied" became "not acquired"), so someone kept it on purpose, though before any legal creature card lacked a mana cost.
- **Searched, no answer on this exact case:** newsgroup, judge forum, Cranial Insertion, RulesGuru, web.
- The project already sets aside rulings older than a dated rules change. This one is from 1998, reworded by 2004; 612.6's list first appears in the CR of July 2009.
- **Cards:** the Shapeshifter with Dryad Arbor or Asmoranomardicadaistinaculdacar, the only two legal creature cards without a mana cost (I checked them all). Almost never met.
- **Cleanest form.** Take the card's mana cost and colors as they are, a missing cost included.

## 4. One player choosing for each of several players: general rule CONFIRMED (90%), Tempt with Immortality JUDGMENT (60% for the change)
- **Question.** Krenko's Buzzcrusher: "for each player, destroy up to one nonbasic land that player controls." Are the lands destroyed together, or one player's after another's?
- **Now:** one after another. **Proposed:** make every choice first, never the same object twice, then do it all at once.
- **For.** Official rulings on this wording. Goldwardens' Gambit, 2023-02-04: "You choose which Equipment to attach to each token, then attach those Equipment all at once". Nihiloor, 2021-07-23: "you choose up to one creature for each opponent, and tap them all at the same time". Reckless Crew, 2021-02-05, says the same. CR 608.2f (since Nov 2020): "In most cases, each such action is processed simultaneously." The Gambit also answers the entry's reason, that an object can be used only once.
- **Against.** Wizards' own bulletin of Sept 21, 2026 (https://magic.wizards.com/en/news/announcements/reality-fracture-update-bulletin) says Sylvan Primordial's "For each permanent destroyed this way, search ... and put that card onto the battlefield" "was unclear about whether the Forests ... should enter the battlefield simultaneously or sequentially". It was settled as "simultaneously". Instructions of several steps for each one (Soulfire Eruption, Sivriss) do go one by one, by their rulings: keep those.
- **Row 48 fits.** The entry has two halves. Searching at once, one search and one shuffle for each player, is what out_a5.md confirmed, and it stays. Only the half about one chooser changes: Buzzcrusher's lands are destroyed together, then the searches go as now.
- **Five of the six cards.** Buzzcrusher, Valki and The Weaver King (not in the pool yet) have a separate set for each player, so nothing could be picked twice and the entry's reason never applied. Liberated Livestock and Inventory Management are the Gambit's case.
- **Tempt with Immortality, for leaving it in turn.** Its ruling (2013-10-17, one note written for the whole cycle): "the effect happens again for you a number of times". Charlotte Sable, a judge, on Tempt with Discovery: one land at a time (May 12, 2017, https://magicjudge.tumblr.com/post/160581217286), "multiple, sequential searches" (Aug 4, 2023, https://magicjudge.tumblr.com/post/724740766476500992).
- **For doing it together.** Tempting Contract, official ruling, 2021-04-16, on the same sentence ("For each opponent who does, you create ..."): "Then you create your Treasure tokens all at the same time." Callum Milne, NetRep, Dec 4, 2014, JF 14129, on Tempt with Glory: "three counters ... once, not one counter three times". And the user's Nov 20 answer for this cycle's tokens and counters. I lean this way, mostly so the cycle works one way; leaving this one card out is defensible.
- **Cards:** five in the pool, one to come. Ordinary Commander games meet them, but the order rarely shows, except with Tempt with Immortality (in turn, a returned Clone can copy the creature returned just before it).
- **Cleanest form.** Treat one chooser like several: ask for every choice, leaving out what's already picked, then act once. Destroying and attaching have to join the actions the engine can do at once. Keep the in-turn path for instructions of several steps.

## 5. Lotus Vale with one untapped land: CONFIRMED (92%)
- **Question.** You play Lotus Vale ("sacrifice two untapped lands instead") with only one untapped land. Do you lose that land too?
- **Now:** yes, both go to the graveyard. **Proposed:** only Lotus Vale goes. With two untapped lands you must still sacrifice them.
- **Decisive, and not in the research.** CR 118.12: in "[Do something]. If [a player] [does, doesn't, or can't], [effect]", the action "is a cost". CR 118.3: "A player can't pay a cost without having the necessary resources to pay it fully." The user already chose to follow 118.12 on Dec 23 (row 46).
- **Official rulings.** Egon, God of Death, 2021-02-05: "If there's only one card in your graveyard, you won't exile it." Hecatomb, 2004-10-04: "you do not partially sacrifice. You pay 4 creatures or none."
- **On these cards.** David DeLaney, NetRep, Apr 23, 2003, NG SYLam0r6qNI, on Lotus Vale and Scorched Ruins entering together: "if you have three or two, you sacrifice two of them"; with "one or no lands, the Ruins and Vale both go to the graveyard".
- **Against.** 609.3 ("it does only as much as possible"), and 118.12 names spells, activated and triggered abilities, while Lotus Vale's is a replacement effect. No source states the one-land case outright.
- **The engine disagrees with itself.** It already exiles nothing for Egon, and nothing for Frankenstein's Monster, which isn't a triggered ability either ("exile X creature cards ... If you can't, ...").
- **Cards:** Lotus Vale and Scorched Ruins. Commander decks play them, rarely with a single untapped land.
- **Cleanest form.** Sacrifice only if the whole number can be sacrificed. When both enter together with three untapped lands, two go and one of them enters.

## 6a. Infect and toxic poison counters: CONFIRMED (80%)
- **Question.** Sheoldred's Headcleaver (toxic 2) with Glistening Oil (infect) hits you for 2 while you control Winding Constrictor ("that many plus one"). Do you get 5 poison counters or 6?
- **Now:** 6, as two placements (infect's, then toxic's). **Proposed:** 5, as one.
- **For.** All Will Be One, official rulings, 2023-02-04: it triggers on "combat damage from a source with toxic, infect, or wither", and several toxic creatures' counters "are placed as a single event". Charlotte Sable, Feb 9, 2023 (https://magicjudge.tumblr.com/post/708801530591166464): "there's only one set of counters being given to each damaged opponent"; lifelink differs only "because there's a rule saying so". Callum Milne, NetRep, Oct 3, 2014, JF 12965: counters with two causes at the same moment are "one instance of placing counters".
- **The user's own row 93 answer.** All damage dealt at once is one loss of life, because only life gain has a rule that counts each source. The entry's reason is that same lifelink comparison, so it no longer holds.
- **Against.** 120.3b and 120.3g are separate results ("in addition to the damage's other results"), and no source has both abilities together.
- **Wider than its title.** The engine also makes two placements when an infect creature and a different toxic creature hit together. Commander poison decks do meet this: Triumph of the Hordes gives toxic creatures infect, and All Will Be One then triggers twice instead of once.
- **Cleanest form.** Put toxic's counters in the same batch as infect's: one event for each recipient and each player giving them.

## 6b. Damage counters put by different players: JUDGMENT, lean to the change (65%)
- **Question.** Two-Headed Giant: each opponent blocks your creature with a wither creature, and you control Vizier of Remedies ("that many -1/-1 counters minus one"). One counter fewer in all, or one fewer for each opponent?
- **Now:** one fewer for each. **Proposed:** one fewer in all.
- **For.** Vizier's official ruling, 2017-04-18: "only one counter fewer ... Its effect doesn't apply separately for each creature dealing damage." The card doesn't say who puts the counters ("would be put"), while Vorinclex does ("an opponent would put"). An effect gets one chance at an event (614.5). The engine already treats counters on an entering creature this way.
- **Against.** CR 120.3d has each source's controller put its own counters, and the ruling was probably written with one opponent in mind. Nobody has answered it.
- **Cards:** about the same few, and practically only in Two-Headed Giant.
- **Cleanest form.** One event with a part for each player: Vizier and Winding Constrictor apply once; Vorinclex, Hapatra and Nest of Scarabs see their own player's part.

## 7. "That player" with shared team turns: CONFIRMED (97%)
- **Question.** Two-Headed Giant: both opponents attack you, and you're the monarch with Emberwilde Captain ("Whenever an opponent attacks you ..., this creature deals damage to that player"). Whom does each of the two triggers hit?
- **Now:** you choose, so both can hit one opponent, even one who attacked only your teammate. **Proposed:** each hits the opponent whose attack caused it.
- **For.** Emberwilde Captain, official rulings, 2020-11-10: "triggers once for each player who attacks you" and "The player who attacked you will be dealt damage". Not in the research: Struggle for Project Purity, 2024-03-08: what "the attacking player gets" is "based on the number of creatures they declared as attackers". CR 508.3e agrees.
- **Against.** CR 805.10c: "If there are multiple attacking players that could be chosen, the controller of the spell or ability chooses one." But a trigger about one player's attack can mean only that player. Contested Game Ball's ruling (you choose) is about damage from a team's attack, and stays right.
- **Not the user's decision.** The Oct 21 item asks only for 805.10c and "the attacking player"; the worker added these cards.
- **Cards:** ten: the seven in out_d3.md, plus Jolene, the Plunder Queen, Combat Calligrapher and Ellie, Brick Master. Only in team games with shared turns (Two-Headed Giant, Archenemy).
- **One more to ask about.** Norn's Decree: "Whenever a player attacks, ... the attacking player draws a card." The register lets its controller choose, and its test has a player who attacked nobody draw. The same logic says the player who attacked (75%), but here the card does say "the attacking player".
- **Cleanest form.** Record in the trigger who attacked, and use that player.

## Table

| Case | Now | Proposed | Verdict | Sure | Cards | Ordinary games? |
|---|---|---|---|---:|---:|---|
| 1. Mana ability that touched a library | undone, mana gone, no sacrifice trigger | stands whole, mana and triggers included | CONFIRMED | 95% | 22 | no, only failed casts |
| 2. Angry Mob, Gaea's Liege | battlefield only, layer 7b | every zone, layer 7a | CONFIRMED | 90% | 2 | hardly |
| 3. Volrath's Shapeshifter over Dryad Arbor | {1}{U}{U}, blue and green | no mana cost, green | CONFIRMED | 80% | 1, with 2 others | no |
| 4. One chooser "for each player" | one after another | choose all, then act at once | CONFIRMED | 90% | 4, and 1 to come | yes, but it rarely shows |
| 4. Tempt with Immortality | one after another | together | JUDGMENT, lean change | 60% | 1 | yes, in Commander |
| 5. Lotus Vale with one untapped land | that land is lost too | it stays | CONFIRMED | 92% | 2 | rarely |
| 6a. Infect with toxic | two placements | one | CONFIRMED | 80% | a few counter effects, with about 90 infect and toxic cards | Commander poison decks |
| 6b. Counters put by different players | one event for each player | one event in all | JUDGMENT, lean change | 65% | the same few | only Two-Headed Giant |
| 7. "That player" with team turns | controller chooses | the player who attacked | CONFIRMED | 97% | 10 | only team games |

None is REFUTED.

## What the researchers got wrong or missed
- **out_a5.md, row 48.** It cites Simon Matthee's post of Dec 7, 2026 (https://blogs.magicjudges.org/nametherule/uub-fra/) as saying the order "can't matter" for Buzzcrusher. As I read it, the post is ironic: it mocks Wizards' claim that no other card has a template like Sylvan Primordial's, and dismisses Tempt with Discovery because "nothing in the Multiverse cares whether non-Forest cards enter the battlefield simultaneously or sequentially". Its point is that these cards share the unclear wording. Drop that quote; the verdict stands on 701.23i and the other rulings.
- **out_d3.md, case 13 (my 4).** It treats Tempt with Immortality as following from the rest. It missed Sable's 2017 step-by-step answer (against) and Tempting Contract's 2021 ruling (for).
- **out_d3.md, case 20 (my 5).** It missed CR 118.12 with 118.3, the best evidence there is, and that the user chose to follow 118.12 the same day.
- **out_d3.md, case 27 (my 6a).** It didn't notice that the engine also splits the counters of two different creatures.
- **out_d3.md, case 4 (my 7).** Its card list is three short, and it didn't raise Norn's Decree.
- **out_d4.md, cases 12 to 14 (my 1).** Its "can be repeated" has a limit: the engine makes the player pass after three failed tries in a row. The July 2001 rule text it quotes was widened two months later from mana abilities to "actions", so it shows where the sentence started, not that it covers only them.
- **out_d1.md, case 3 (my 2).** It missed CR 208.2a and the Duplicant ruling.
- **out_d1.md and out_a2.md (my 3).** Both underplay that the old ruling was reworded for the newer card text. The history is right, but the ruling isn't simply a leftover.

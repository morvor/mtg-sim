# Skeptic check 3 (Dec 23, 2026)

**How to read this.** I opened and read every quote today unless it's marked (search). What the engine does comes from reading its code and tests; nothing was built or run. "New" marks a source the researcher didn't have.
A card name with a date is a Wizards ruling from the repo's data. CR = data/comprehensive-rules.txt (Nov 6, 2026). NetRep = a judge Wizards appointed to answer rules questions.
- CI n = Cranial Insertion, weekly judge column, https://www.cranial-insertion.com/article/n
- NG id = the old rules newsgroup, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/id
- JF n = judge forum, https://apps.magicjudges.org/forum/topic/n/
- AMJ n = Ask a Magic Judge (run by judges, not official), https://magicjudge.tumblr.com/post/n
- Archive path = Wizards' own old articles in a public copy, https://archive.ormos.uk/en/articles/path

---

## 1a. Camouflage with menace (row 7): CONFIRMED, about 95%
- **Question.** Camouflage deals your creatures into random piles. One creature lands in front of Boggart Brute (menace). Does it block? **Now** yes. **Proposed** no, nothing blocks the Brute.
- **For.** The exact case, Tom Wylie (NetRep), Dec 5, 1994, NG M01z7msFVI4, on Goblin War Drums: "That block would be nullfied since it turns out to be illegal; the attacker would sail on through. I'll double check that, too."
  Paul Barclay (rules manager), Oct 2002, quoted in NG ENFWoPB3M1U: the piles wording "produces the same results as its old wording". **New:** the 1998 text, NG Qp0Djpd16M4: "For each creature that was assigned to block a creature illegally, retroactively cancel that blocking assignment."
  AMJ 141044338790, Mar 14, 2016: "it won't be blocked by any of them."
- **Against.** "Each creature in a pile that can block" looks at creatures one at a time, menace's rulings are about declaring blocks, and XMage lets it block. When Wizards reworded the card in 2010 it said nothing about such limits.
- **Reach.** 1 card; ordinary games never meet it.

## 1b. Camouflage, too many blockers: JUDGMENT, lean "the defending player keeps one", 60–65%
- **Question.** Charging Rhino ("can't be blocked by more than one creature") faces a pile of two. **Now** both block, which is wrong whichever answer is right.
- **One blocks, the defending player picks:** three answers at https://boardgames.stackexchange.com/questions/32921, and Forge. **Nobody blocks:** the only judge answer, which I could read only as quoted there, "Neither creature is blocked because neither set of blockers is legal"; the 1998 text leans that way too.
- **Reach.** Same card. Not worth a question of its own; decide it with 1a.

## 1c. Work out the whole entry first, then do it (rows 14 and 108): CONFIRMED, about 95%
- **Question.** Thromok the Insatiable devours Corpsejack Menace (doubles +1/+1 counters). One counter or two? **Now** one. **Proposed** two. Likewise an opponent's Thalia, Heretic Cathar dies alone to your Kalitas: the Zombie should enter tapped; now it doesn't.
- **For.** Callum Milne (NetRep), Jan 6, 2017, JF 31843: "to "apply" a replacement effect is not to perform the actions it describes, but instead to modify the set of instructions you're about to carry out." **New:** CI 1470 (Milne, Dec 8, 2014): devoured creatures
  "won't be put into the graveyard until your Mycoloth and Ghoul are actually put onto the battlefield"; CI 2156 (Nathan Long, NetRep, Dec 12, 2016), the Thalia case: "it enters the battlefield tapped!" (again in JF 40342); CR 614.13a, objects chosen during an entry "will also change zones".
- **Against.** Tapped Out, Mar 25, 2020, accepted (https://tappedout.net/mtg-questions/corpsejack-menace-and-devour/): the Menace is "no longer on the battlefield". Two rulings say "before" (Shimatsu 2004-12-01, Wood Elemental 2004-10-04). Neither deals with Milne's point.
- **The user.** Their Nov 20 answer (effects apply whatever happens to their source) stands, but they marked it low confidence, to be revisited. Examples written into that entry flip: Thief of Blood shrinking Master Biomancer, Ixidron with Clone, Sutured Ghoul with Golgari Grave-Troll. Tell them.
- **Reach.** About 30 cards (devour, "as this enters, sacrifice or return"), plus Kalitas against Thalia, Imposing Sovereign, Urabrask or Kinjalli's Sunwing. Ordinary games can meet the Kalitas one.
- **Form.** An object can still be used only once (Thief of Blood, 2015-11-04). The Kalitas half is a small fix under an entry already settled: `open_batch_statics` leaves out events that happen alone.

## 1d. Yedora with Grafdigger's Cage (row 15): CONFIRMED, about 95%
- **Question.** The Cage says creature cards in graveyards can't enter. May Yedora return Grizzly Bears face down as a Forest? **Now** yes. **Proposed** no.
- **For.** Eli Shiffrin (rules manager), Jan 11, 2018, which I read whole (the researcher had it second-hand), Archive feature/2018/01-11-rivals-of-ixalan-oracle-changes: "if the card in the old zone is a creature card, it can't move. It doesn't matter what it would look like on
  the battlefield—this effect applies to creature cards in the old zone." Also the Cage 2019-07-12, Kunoros 2020-01-24, Weathered Runestone 2021-02-05, and CR 109.2a.
- **Against.** CR 708.3 (turned face down before entering), and Shiffrin's next sentence, which the researcher's quote dropped: "Remember that manifest uses the face-down-creature characteristics to determine what values the card has". But manifest has its own rule: the card becomes a creature card first (701.40a).
- **Reach.** Yedora against four cards: the Cage, Kunoros, Weathered Runestone and Soulless Jailer. Commander only, now and then.

## 1e. The same test the other way: JUDGMENT, lean change, 80%
- **Question.** Magar puts an instant card from your graveyard onto the battlefield face down as a creature. Does the Cage stop it? **Now** yes. **By 1d's test** no: it isn't a creature card. Also Yarus, and **new** Missy and Cybership.
- **For.** Shiffrin, same page: some confusion was about "effects that make things creatures but only after they've changed zones". **Against.** No source names these cards, and the manifest sentence pulls the other way. Manifest and cloak stay stopped.
- **Form.** It comes free with 1d if the check looks at the card in its old zone. Say so in the entry.

## 1f. Scars of the Veteran (row 18's detail): CONFIRMED, about 90%
- **Question.** "If it's a creature, put a +0/+1 counter on it for each 1 damage prevented this way at the beginning of the next end step." When is "if it's a creature" checked? **Now** at the end step. **Proposed** as the spell resolves, so Jade Statue, animated for one combat, still gets its counters.
- **For. New:** Mark Gottlieb (rules manager), July 9, 2008, Archive feature/2008/07-09-july-2008-update-bulletin-2: "Its template should match Sacred Boon. This isn't a functional change." Sacred Boon has no later check. Dragon Whelp (2022-09-09) reads the same sentence shape this way. CR 608.2c, 603.7c.
- **Against.** Only Forge, which checks at the end step. **Reach.** 1 card; never in ordinary games.

## 1g. Ogre Enforcer (row 19): CONFIRMED, about 95%
- **Question.** It dies only to lethal damage "dealt by a single source" that is "marked on it". A creature with wither deals it 2, then two others deal 1 each. Destroyed? **Now** yes. **Proposed** no: count only damage still marked, source by source.
- **For.** CR 702.80a and 702.90c (wither and infect damage isn't marked), 120.6 (regenerating removes it). **New:** Gottlieb, Apr 22, 2009, Archive feature/2009/04-22-april-2009-update-bulletin-2, on this card and wither: "it should get a -1/-1 counter"; "the printed card tracks accumulated damage from a single source".
- **Against.** Nothing but simplicity. **Reach.** 1 card; never in ordinary games.

---

## 2a. Grip of Chaos with Psychic Battle (row 38): REFUTED, keep the engine, about 95%
- **Question.** Psychic Battle triggers when a player chooses targets. Grip of Chaos picks a new target at random. Does Psychic Battle trigger again? **Now** no. **Proposed** yes.
- **For keeping. New, official:** Scourge FAQ (Paul Barclay, David DeLaney, Jeff Jordan), May 19, 2003, Archive faq/2003/05-19-scourge-frequently-asked-questions: "Reselecting a target at random doesn't trigger any abilities that trigger on choosing targets, such as a Coalition Honor Guard ability."
  The exact pair, Rune Horvik on Wizards' site, Aug 2, 2003, Archive saturdayschool/2003/08-02-saturday-school-37, has one trigger of each and no second one: "you decide whether to randomly select target, then reveal cards to decide who changes it, or vice versa".
- **For the change.** Tapped Out, Dec 14, 2021 (https://tappedout.net/mtg-questions/interaction-regarding-psychic-battle-grip-of-chaos/), and MTG Salvation 275529 (search). Neither knew the FAQ, and nothing later reverses it.
- **Reach.** 1 card. **Do instead:** cite the FAQ in the entry.

## 2b. "Enters tapped" with Heart of Yavimaya and Mox Diamond (row 90): CONFIRMED; about 85% for tapped, 95% for copies
- **Question.** Your opponent has Manglehorn ("Artifacts your opponents control enter tapped"). You cast Mox Diamond, whose own text replaces its entering. Can you apply Manglehorn's effect first and have it enter untapped? **Now** yes. **Proposed** no: tapped sticks.
- **For.** An earlier change survives the card's own "instead". CI 820 (James Bennett, Mar 25, 2013) on Vesuva copying Lotus Vale: "either sacrifice two untapped lands or put your Vesuva/Vale into its owner's graveyard". The same in CI 3606 (Carsten Haese, Aug 9, 2021), AMJ 171603847055 and AMJ 72507816486.
  CR 614.12 looks at the permanent "taking into account replacement effects that have already modified how it enters". On "tapped" itself: MTG Salvation 826462 and 264119 (search; links in out_a2.md), both tapped.
- **Against.** No official answer on "tapped". Read alone, 614.6 says a replaced event "never happens", and 614.11b drops extra instructions from a replaced draw. But by that reading Vesuva would enter untapped and as nothing, which nobody holds.
  (In April 2003, NG SYLam0r6qNI, judges had Clone get around such text altogether, but that was Clone's old "as it comes into play" wording.)
- **Reach.** Nine cards that replace their own entering. Mox Diamond meets Manglehorn, Root Maze, Kismet and Blind Obedience in Commander and Legacy. In the engine Vesuva also loses the copy of Lotus Vale, and Phyrexian Metamorph that of Mox Diamond.
- **Cleaner form.** Everything already settled about how it enters (tapped, copy, counters, controller) carries over to that entry. Keep the choice of order against Spelunking and Archelos.

## 2c. Order of cost reductions (row 96): CONFIRMED, about 90%
- **Question.** Hydroid Krasis with X = 5 under Morophon and Aang costs {0} or {2}, depending on which reduction goes first. Must the engine ask? **Now** always the cheapest. **Proposed** ask when the totals differ, with the cheapest as the default.
- **For.** CR 601.2f. Nathan Long (NetRep), Jan 22, 2015, JF 15603: "The player gets to choose the order to apply the effects." **New:** CI 3284 (Long, May 4, 2020): "It's your choice, either one or zero mana"; CI 3294; CI 4311 (Justin Hovdenes, Nov 4, 2024). Paying more matters against "if no mana was spent" (Vexing Bauble, Lavinia).
- **Against.** Only convenience: the cheapest is nearly always wanted. The project's `questions-only-for-a-choice` covers that, since it asks only when it matters. **Reach.** Rare.

---

## 3a. "Put that card there and the rest here" is one move (row 91): CONFIRMED, about 97%, and the open scope is settled
- **Question.** Oath of Druids reveals Dragon Breath, then Emrakul. Is Dragon Breath in the graveyard in time to trigger? **Now** no, two moves. **Proposed** yes, one move.
- **For. New, official:** Gottlieb (rules manager), Jan 28, 2010, Archive feature/2010/01-28-january-2010-update-bulletin-5, on Oath: "the last sentence has one instance of the word "puts," meaning all the putting is a single simultaneous action."
  Wizards' rules team called the engine's result a bug, by the Magic Online developer's word, June 3, 2024, https://forums.mtgo.com/index.php?threads/dragon-breath-fangs-scales-etc-doesnt-work-as-intended-with-oath-of-druids.2194/
- **Texts that repeat the verb are two moves. New:** Gottlieb, same page: two instances of "puts" make "putting the creature card onto the battlefield come before putting the other cards into the graveyard". John Carter on Wizards' site, Dec 10, 2005, Archive saturdayschool/2005/12-10-year-of-the-rising-sun:
  "Gamekeeper doesn't trigger a simultaneously revealed Dragon's Breath ... Those two verbs instead of one divides the effect into discreet actions."
- **Against.** Collision of Realms (2022-02-18) says "Then ... Then ..." on one-verb wording, but nothing visible depends on it there. Log it.
- **Reach.** By my text search, 252 cards with one verb; 4 that repeat it (Gamekeeper, Avenging Druid, Over the Top, Abundance); 294 with "then" or a separate sentence, which stay two moves. It shows with Oath, Animal Magnetism or Cavalier of Thorns and the Scourge Dragon Auras, Dryad Militant or Nexus of Fate. Rare.

## 3b. `division-after-cost-amount`, Captain America (row 56): CONFIRMED as what the rules say; order only, low priority
- **Question.** The cost unattaches an Equipment and the damage divided is its mana value. When do you divide? **Now** after paying. **Proposed** before paying, once you've chosen the Equipment.
- **For.** CR 601.5. Jess Dunks (rules manager), June 30, 2026, https://magic.wizards.com/en/news/announcements/marvel-super-heroes-update-bulletin: "you have to choose which Equipment you'll unattach before you divide the effect ... Now, it's explicitly covered."
- **Against.** No result changes; you could at most learn something from a mana ability in between. **Reach.** 1 card.
- **Form.** Ask for the Equipment, then divide, then pay, holding the player to that Equipment. Or keep the order as a known deviation, but then cite 601.5: the entry reasons as if no rule covered it.

---

## 4a. `entering-counter-modifiers-after-enters-with`: CONFIRMED, about 95%
- **Question.** You control Doubling Season and Master Biomancer (power 2), and Thing in the Ice enters with four ice counters. May Doubling Season go between the two? **Now** no: always 8 ice and 4 +1/+1. **Proposed** yes: also 8 and 2, or 4 and 4.
- **For.** Milne (NetRep), Jan 6, 2017, JF 32325, this very case; and June 25, 2018, JF 44107: "the player may choose to apply whichever one they prefer". AMJ 709336877444005889, Feb 15, 2023: "you can apply Doubling Season in between other effects".
- **Against, CR 616.1g:** an effect on an event inside another must wait. **New, where it comes from:** Shiffrin, Apr 28, 2017, Archive feature/2017/04-28-amonkhet-update-bulletincomprehensive-rules-changes: "you have to double token creation before you apply "as this enters the battlefield" effects". It's about tokens and doesn't mention
  counters, and Milne's 2018 answer came after it. RulesGuru 616 calls the point "Unclear".
- **The user** accepted the engine's way on Nov 12 "for now, to be fixed later", so the fix follows them. On Dec 23 they asked to settle row 22 (4b) together with it.
- **Reach.** Anything entering with two counter effects: an opponent's Vorinclex (Spike Feeder under Master Biomancer: 2 now, 3 possible). Ordinary Commander games can meet it.
- **Form.** Each effect once for the whole entry, all kinds of counters together; `entering-counters-one-event` now says once per kind.

## 4b. Whose counter is Hardened Scales' extra one with tribute (row 22): JUDGMENT, lean keep, 65–70%
- **Question.** You have Hardened Scales, an opponent pays tribute on your Fanatic of Xenagos, and Vorinclex cares who puts counters. Is the extra counter yours? **Now** yes. **Alternative** you may add it to the opponent's share.
- **For keeping.** CR 122.6a: when the effect names no player, "the object's controller puts those counters on it". **Against.** No outside answer exists. And with only tribute counters, the engine gives the extra one to the opponent's share, which this reasoning doesn't support.
- **Reach.** Never in ordinary games. The user asked to decide it with 4a, so put it to them.

## 4c. Thieves' Auction's two rulings (row 49): CONFIRMED, about 90%
- **Question.** May a player pick an Aura that nothing can wear yet? **Now** no. **Proposed** keep that, and log the ruling dated 2005-08-01 as outdated.
- **For.** MagicCards.info's dates, copied by FranAvalon, Nov 17, 2012, https://slightlymagic.net/forum/viewtopic.php?f=104&t=8788: the "2005" ruling is "[MM FAQ 1999/09/22]"; the other is "[D'Angelo 2003/12/13]" and cites the rule that is now 608.2d, "The player can't choose an option that's illegal or impossible".
  Vault 101: Birthday Party (2024) agrees.
- **Against.** The dates come from a third party's copy; I couldn't find the 1999 FAQ. **Reach.** Nothing changes in play.

## 4d. Rootweaver Druid and Círdan the Shipwright (row 50): JUDGMENT for both, lean "all at once", 60%
- **Question.** Several players may each put cards onto the battlefield. At once, or one after another? **Now** Rootweaver Druid one after another, Círdan at once. **Proposed** Rootweaver at once too.
- **One after another:** each card's own ruling. Rootweaver (2020-11-10): "Each opponent will know what players before them did". Círdan (2023-06-16): "Then each other player in turn order does the same." Long (NetRep), Apr 19, 2019, JF 49709: "Judges should accept them as an official clarification of how cards work."
  The user followed a card's ruling over the CR for Chaotic Transformation (Nov 19).
- **At once:** CR 101.4, 608.2e, 701.23i, and Show and Tell (2008-04-01), Iwamori, Kynaios and Tiro on the same instruction.
- **The point.** One principle should cover both, and today the engine follows one ruling and not the other. With Círdan it shows: later players see earlier permanents, and Clone can copy them.
- **Reach.** 2 cards, both Commander cards. Ask the user, in one question for both. Until then change nothing.

---

## 5a. Commander's Plate on a creature someone else controls: CONFIRMED, about 85%
- **Question.** An opponent steals your creature wearing your Commander's Plate ("protection from each color that's not in your commander's color identity"). Whose commander counts? **Now** the thief's. **Proposed** yours.
- **For.** CR 109.5: "your" on an object is its controller, here the Plate's. Cliffside Rescuer (2019-08-23), with the same unquoted wording, "protection from each of your opponents": it stays yours "including its new controller". Pledge of Loyalty has the same shape, and the engine already uses the Aura's controller there; DeLaney (NetRep),
  Sept 24, 2000, NG o8WnO2fHmWM: "This ability continually tracks all the permanents you control". Forge and XMage agree.
- **Against.** Armory Automaton (2016-11-08): when an Equipment "says that the equipped creature has an ability, the word "you" in that ability refers to you, the controller of the creature". That fits abilities granted in quotes; the Plate's words are its own. No source has this exact case.
- **Reach.** 1 card, only when control changes; Commander games meet it now and then. The test `commanders_plate_uses_the_equipped_creatures_controllers_commander` would flip.

## 5b. War's Toll with an attack tax or a limit on attackers: CONFIRMED, 97% for the tax, 90% for the limit
- **Question.** War's Toll: if one creature attacks, all attack if able. You also have Ghostly Prison, and the opponent has four creatures and 5 mana. May two attack? **Now** no, all or none. With Silent Arbiter (one attacker at most), a player with two or more creatures may not attack at all. **Proposed** yes in both.
- **For. New, exact and official:** Zoe Stephenson (NetRep), Apr 5, 2007, NG uX6fXlslSSM: "He can attack with up to two creatures. This isn't a combo that means he has to attack with all of the creatures or none at all." DeLaney says the same there. So Isaac King's "unable to find a single official ruling" (https://outsidetheasylum.blog/declaring-attackers) missed one. Also CI 2723 (Milne, July 16, 2018).
- **For the limit.** CI 348 (Sept 5, 2011), War's Toll with Silent Arbiter: "whether you attack with one guy or none, so either is okay". CI 58 (Thijs van Ommen, Feb 20, 2006). **New:** Horvik on Wizards' site, June 14, 2003, Archive saturdayschool/2003/06-14-saturday-school-32, Grand Melee with Dueling Grounds: "only one creature will be able to attack".
- **Against.** Nobody defends the engine's result. The rules never say how such conditions count (508.1d).
- **Form: the researcher's is right.** A creature disobeys such a card only if the condition holds, it stays home, and it could have joined without breaking a limit or paying an unpaid cost. The researcher says this gives every published answer; it doesn't match CI 58's Errantry question or King's method, where another creature may not take the one attack.
  **New, for the researcher's form:** Tom Wylie's emailed answers, posted by DeLaney (both NetReps), July 4, 1997, NG hPpy0BQg83M: "if the Cyclops is Errant, it can attack alone, or other things can attack without it."
- **Reach.** 4 cards (War's Toll, Viashino Bey, Ekundu Cyclops, Magnetic Web). War's Toll with Ghostly Prison or Propaganda is a natural Commander pair, though where another player can be attacked for free the others really must attack.

## 5c. Season of the Witch: a lone creature CONFIRMED, 95%; a limit on attackers JUDGMENT, lean change, 70%
- **Question.** It destroys creatures that didn't attack, "except for creatures that couldn't attack". Your only creature is Mogg Flunkies ("can't attack or block alone"). **Now** destroyed. **Proposed** spared.
- **For.** Season's ruling (2013-09-20) destroys what "could have been declared as an attacker", and no legal attack included it. The entry's own words exclude creatures "prevented by restrictions", so this is a bug. If two Flunkies stay home, both die.
- **The limit.** With Silent Arbiter one creature attacks. Do the others die? **Now** yes. **To spare them:** DeLaney (NetRep), Aug 23, 2004, NG q0nYyhMhsvk: "all creatures active player controls except the one that -does- attack couldn't attack"; the same for Errantry, Aug 28, 1998, NG oBi0FnO1xqw. **New:** the 1998 Oracle text, NG YWh9dql_EcQ, split it that way:
  after an attack, those that "could have attacked but did not"; otherwise all "that would be able to attack if an attack were declared".
- **To destroy them:** the 2013 ruling's words, later than DeLaney, and Tapped Out on Crawlspace (Apr 25, 2022, accepted, https://tappedout.net/mtg-questions/interaction-between-season-of-the-witch-and-crawlspace/). AMJ 710666940568518656 (Mar 2, 2023): "There are valid arguments for both options", then leans to sparing them.
- **Form if changed.** A creature could attack if it could have joined the attack actually made, alone or with others that stayed home. If nobody attacked, all that could have are destroyed.
- **Reach.** 1 card, with about 15 "not alone" creatures and 8 limits. Rare. It sits next to the user's Dec 23 answer on Propaganda (an unpaid tax means it couldn't attack), so ask it as a follow-up.

---

## Table

| Case | Now | Proposed | Verdict | Sure | Cards; ordinary games? |
|---|---|---|---|---|---|
| 1a Camouflage, menace | lone creature blocks | doesn't | CONFIRMED | 95% | 1; no |
| 1b Camouflage, too many blockers | all block | defending player keeps one | JUDGMENT, lean that | 60–65% | same card; no |
| 1c work out the entry, then do it (rows 14, 108) | devoured or dying card's effect lost | still applies | CONFIRMED | 95% | about 30, and Kalitas; sometimes |
| 1d Yedora, Grafdigger's Cage | gets past | stopped | CONFIRMED | 95% | 1, against 4 cards; Commander, sometimes |
| 1e Magar, Yarus, Missy, Cybership | stopped | noncreature cards get past | JUDGMENT, lean change | 80% | 4; rare |
| 1f Scars of the Veteran | checked at the end step | as it resolves | CONFIRMED | 90% | 1; no |
| 1g Ogre Enforcer | all damage this turn | damage still marked | CONFIRMED | 95% | 1; no |
| 2a Grip of Chaos, Psychic Battle | no trigger | trigger | REFUTED, keep | 95% | 1; no |
| 2b tapped or copy with Mox Diamond, Lotus Vale | can be lost | sticks | CONFIRMED | 85%; copies 95% | 9; yes, Mox Diamond |
| 2c order of cost reductions | cheapest, no question | ask if totals differ | CONFIRMED | 90% | few pairs; rare |
| 3a "put that there and the rest here" | two moves | one; a repeated verb is two | CONFIRMED | 97% | 252 cards; shows rarely |
| 3b Captain America | divide after paying | before | CONFIRMED, order only | 95% | 1; no result changes |
| 4a counters as a permanent enters | fixed order | player's order | CONFIRMED | 95% | many; Commander, sometimes |
| 4b Hardened Scales with tribute | controller's | either share | JUDGMENT, lean keep | 65–70% | 1–2; no; user wants it with 4a |
| 4c Thieves' Auction | can't pick it | keep, log the old ruling | CONFIRMED | 90% | 1; nothing changes |
| 4d Rootweaver Druid, Círdan | in turn; at once | at once for both | JUDGMENT, lean that | 60% | 2; Commander; ask |
| 5a Commander's Plate | creature's controller | Plate's controller | CONFIRMED | 85% | 1; when stolen |
| 5b War's Toll with a tax or a limit | all or none; no attack | those able and paid for | CONFIRMED | 97% / 90% | 4; Commander, sometimes |
| 5c Season, lone Mogg Flunkies | destroyed | spared | CONFIRMED, a bug | 95% | 1, with about 15 creatures; rare |
| 5c Season, Silent Arbiter | the rest destroyed | spared if one attacked | JUDGMENT, lean change | 70% | 1, with 8 limits; rare; ask |

## What the researchers got wrong or missed
- **Row 38 (a2) should not be changed.** It quoted another line of the Scourge FAQ from a partial copy and said "No official answer". The full FAQ answers the question.
- **Row 91 (a4).** "No source covers" texts that repeat the verb: two official ones do. My counts differ too (252 cards with one verb, not "about 320").
- **Row 15 (a2).** Called the Wizards page gone; it's in the archive. Its quote stops before the sentence on manifest that helps the engine. Missed Missy and Cybership.
- **Entry counters (a5).** Called the April 2017 bulletin unreadable; it's in the archive, and helps the change.
- **Row 50 (a5).** Círdan as "SETTLED-KEEP (strong)" is too sure: its own ruling says the opposite, and the difference shows in play.
- **Row 48 (a5), a source to drop.** The Name of the Rule's line "nothing in the Multiverse cares whether cards of different players enter the battlefield simultaneously or sequentially" is ironic where it stands. It isn't evidence.
- **War's Toll (d1).** Missed the two NetRep answers on the exact board and the 1997 rulings. The claim that its form gives every published answer isn't right (CI 58's Errantry question).
- **Rows 14, 18, 19, 96 (a2).** Right, but missed the official or judge sources marked new above.
- **Common cause.** a2, a4, a5 and d1 didn't search the copy of Wizards' old articles already on this machine (`d67/dl/ormos/content/en/articles`).
  It overturned one of my 20 results and firmed up six more, so other rows marked settled are worth a pass through it. To search it: `python3 -I s3/tools/wz.py -b 300 -a 900 -m 10 "REGEX"`.

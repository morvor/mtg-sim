# Research round 2, agent a5: rows 48, 49, 50, 22, the entering-counters deviation, and the ruling discrepancy log (Dec 23, 2026)

How to read this. "Read" = the page or the data was opened and the words copied from it. "(search)" = seen only in a web search's result. CR = `data/comprehensive-rules.txt` (Nov 6, 2026).
CI = Cranial Insertion, the weekly rules column by judges (Nathan Long and Callum Milne, both NetReps, are among its authors in the years cited). AAMJ = Ask a Magic Judge, Charlotte Sable, L3 (magicjudge.tumblr.com).
RG = RulesGuru, a question database reviewed by judges (read through its public API). NTR = The Name of the Rule, Simon Matthee, retired judge, not official (blogs.magicjudges.org/nametherule).
Rulings quoted without a link are in the repo's data. Not readable today: reddit, mtgsalvation.com, web.archive.org, GameFAQs, the April 2017 Amonkhet Update Bulletin (404 at Wizards).

Verdicts, 21 cases: 16 SETTLED-KEEP, 1 SETTLED-SWITCH (`entering-counter-modifiers-after-enters-with`), 3 LEAN-KEEP (row 22, Araumi, Chaotic Transformation), 1 LEAN-SWITCH (Rootweaver Druid, in row 50), 0 OPEN.

---

## A. The brief-2 rows and the register entry

### Row 48. Krenko's Buzzcrusher — SETTLED-KEEP (strong)
**Question.** Buzzcrusher destroys a nonbasic land of each of three players; "For each land destroyed this way, its controller may search ... put it onto the battlefield tapped, then shuffle." Do the players search and put their lands down at once, or one after the other?
**Engine.** At once (`choices-for-each-player-made-in-turn`, the user, Nov 19). **The answer: at once. That entry governs; `processes-of-several-players-one-after-another` (row 11) doesn't cover searches.**
- CR 701.23i has a rule for exactly this ("If multiple players search at once ..."), and 608.2f makes simultaneous the normal case.
- Official rulings on "each opponent / each friend searches ... puts it onto the battlefield": Tempt with Discovery (2013-10-17) "After each opponent has decided, the effect happens simultaneously for each one who accepted the offer."; Pir's Whim (2018-06-08) "Then all the lands are
  put onto the battlefield at the same time."; Borderland Explorer (2016-08-23) "all basic land cards searched for are set aside, then revealed simultaneously."
- AAMJ, Aug 4, 2023, https://magicjudge.tumblr.com/post/724740766476500992 (read), on Tempt with Discovery: "Every opponent who chose to search for a land does so simultaneously and puts it onto the battlefield."
- The card by name: NTR, Dec 7, 2026, https://blogs.magicjudges.org/nametherule/uub-fra/ (read), finds the template of Buzzcrusher, From the Ashes and Wave of Vitriol unclear but says it can't matter: "nothing in the Multiverse cares whether cards of different players enter the battlefield
  simultaneously or sequentially."
- For the "one search per player" half: Wizards' Reality Fracture Update Bulletin (Jess Dunks, Sep 21, 2026, https://magic.wizards.com/en/news/announcements/reality-fracture-update-bulletin, read) changed Sylvan Primordial "to make it clear that you'll only search once and that all the Forests will enter simultaneously".
- Against: only Rootweaver Druid's ruling (row 50) and Divergent Transformations' (which reveals, it doesn't search).

### Row 49. Thieves' Auction and an Aura with nothing to enchant — SETTLED-KEEP (strong), but the brief's "no log entry needed" is wrong
**Question.** The auction's pool holds Giant Strength and no creature is back yet. May a player pick Giant Strength (and waste the pick)?
**Engine.** No; it is offered again once something could be enchanted. **The answer: right. The two rulings do contradict each other, and the one the engine follows is the newer one, although Gatherer's dates say the opposite.**
- The "2005" ruling ("If you choose an Aura ... it remains exiled, and it can still be chosen ... later") is the Mercadian Masques FAQ of Sept 22, 1999. The "2004" one ("You can't pick a card that can't legally be returned") is D'Angelo's of Dec 13, 2003, and cited the rule that is today's 608.2d. Both dates are in
  MagicCards.info's copy: "[MM FAQ 1999/09/22]", "You cannot pick a card that cannot legally be returned to play (see Rule 413.2c). ... [D'Angelo 2003/12/13]" (FranAvalon, Nov 17, 2012, https://slightlymagic.net/forum/viewtopic.php?f=104&t=8788, read).
- The answers from before 2003 follow the old position, as they would: David DeLaney (NetRep), Sept 9, 2000, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/YjF5BB5BT9s (read): "in this case, the Giant Strength stays removed from the game as you choose it".
- Every later ruling on a single choice agrees with 2003: Vault 101: Birthday Party, Armored Skyhunter, Knickknack Ouphe "If the Aura can't legally be attached to anything, you can't choose to put it onto the battlefield at all."; Dimensional Breach has the 2003 ruling's words too.
- Against: forum threads that read the "2005" ruling as the newer one (mtgsalvation 799550 and 299466 (search); Snacko, slightlymagic, Nov 18, 2012, read: "yes you can chose auras which don't have valid targets, but you can't create a loop").
- **To do:** log the "2005" ruling as outdated, with these two dates; cite 608.2d and the dates in `unenterable-aura-not-chosen`, whose "read together" reasoning isn't needed. That entry can be decided.

### Row 50. The "each player" rulings that act one player at a time
**The general answer.** No conflict case is needed; the sources give one rule. When an instruction is for each player or each opponent, the choices are made in turn order and then everybody acts at once (101.4, 608.2e). Wizards writes the exceptions out: "Starting with you, each player ..."
(Reality Shaping, Eureka, Hypergenesis: "The permanents enter the battlefield sequentially."), card draws (121.2c), villainous choices (701.55d, "an exception to rule 608.2e"). Of the 284 ruling texts in the data that mention turn order, 187 say the actions are simultaneous, and the rest are choices, votes, draws,
triggers, those written-out exceptions, and the cards below.

**50a. Círdan the Shipwright — SETTLED-KEEP (strong).** Engine: the players who got no votes put their permanents onto the battlefield at once, against the ruling's "Then each other player in turn order does the same."
- It is Show and Tell's instruction, and every other ruling on that instruction says at once: Show and Tell (2008-04-01) "After all choices are made, the cards are put onto the battlefield simultaneously."; Iwamori of the Open Fist, Kynaios and Tiro of Meletis and The Great Aurora in like words. Círdan's own release has it for Sail into the West's "each player returns": "Then all those cards are returned from graveyards to hands simultaneously."
- Nathan Long (NetRep), June 28, 2013, https://apps.magicjudges.org/forum/topic/4808/ (read): "Each player chooses a card, then we reveal all choices ..., then we put them onto the battlefield."; CI 3795, June 20, 2022 (read) and RG 161, 300, 771 say the same.
- **To do:** log the ruling as inconsistent and exempt its last two sentences; its draw half is right (121.2c).

**50b. Rootweaver Druid — LEAN-SWITCH, to at once (medium).** Engine: one opponent searches and puts lands down, then the next decides, as the card's own ruling says ("Each opponent will know what players before them did when deciding what they are going to do.").
- For switching: 608.2e and 701.23i; the rulings and the AAMJ answer of row 48 on the same kind of instruction; the Battlebond notes ("Friends perform their actions simultaneously with other friends"); the card doesn't say "Starting with ...".
- Against: the ruling is explicit, is in the Commander Legends Release Notes (Nov 6, 2020), and is still on Gatherer (checked today). A NetRep on such rulings (Nathan Long, Apr 19, 2019, https://apps.magicjudges.org/forum/topic/49709/, read): "Judges should accept them as an official clarification of how cards work."
- What changes in a game: only what later opponents know before deciding (basic lands, tapped). Searched for comment on this ruling: judge forum, CI (only 3518, on a player leaving), AAMJ, RG: none.
- If the user prefers a card's own explicit ruling, as with Chaotic Transformation, then Círdan must follow its ruling too. Following one and not the other is what can't be defended.

**50c. Veteran Explorer and Noble Benefactor — SETTLED-KEEP.** Their 2008 ruling has one player search, then the next; 701.23i (in the CR since July 2018) has them look at the same time and decide in turn order. The engine does that and nothing visible differs. A note in the log is enough.

### `entering-counter-modifiers-after-enters-with` — SETTLED-SWITCH (strong): do the fix. **CONTRADICTS-USER only as to "for now"**
**Question.** You control Doubling Season and Master Biomancer (power 2) and Thing in the Ice enters. Its own "enters with four ice counters" and Master Biomancer's two +1/+1 counters are two effects; may you apply Doubling Season between them?
**Engine.** No: every "enters with" effect first, then the effects on the number of counters. So always 8 ice and 4 +1/+1 counters. The user accepted this as a deviation "for now, to be fixed later" (Nov 12).
**The answer: yes, in any order, each effect once for the whole entry.**
- This very case: Callum Milne (NetRep), Jan 6, 2017, https://apps.magicjudges.org/forum/topic/32325/ (read): 8 ice and 4 +1/+1, or 8 and 2, or 4 and 4; "This final option is probably going to be the one the active player will want to have happen." The engine can't give it.
- The same shape with one kind of counter: Milne, June 25, 2018, https://apps.magicjudges.org/forum/topic/44107/ (read), Bramblewood Paragon, then Primal Vigor, then the other Paragon: "If they want to apply the effects in that order, they can do so."
- An answer to someone who described the engine's order as the right one ("Doubling Season only applies after the final count of additional counters is calculated"): AAMJ, Feb 15, 2023, https://magicjudge.tumblr.com/post/709336877444005889 (read): "Except you can apply Doubling Season in between other effects. ... The extra counters aren't separate events, they're just modifications to the original event like Doubling Season is."
- Also CI 3141, Oct 21, 2019 (two Metallic Mimics and Hardened Scales: "we once again have two replacement effects that want to apply: the other Mimic, plus the Scales"); Milne, May 15, 2016, topic 27002 (Epochrasite: "either three or six +1/+1 counters, whichever Alex wants").
- **The best argument for the engine, which the entry doesn't mention: CR 616.1g** (added April 28, 2017, after the first Milne answer). An effect on an event contained within another event "can't be chosen until after" the effect on the outer event. If the counters are an event inside the entering, the engine's order is the only
  legal one. RG 616 therefore calls a case like this "Unclear": "it's undefined whether "receiving a +1/+1 counter" is an event contained within "entering the battlefield"". Isaac King, a judge and RG's creator, treats it as contained (https://outsidetheasylum.blog/replacement-effect-lookahead/, read).
  But the answers given to players since the rule was added all say any order: Milne 2018, CI 2019, AAMJ 2023 (with the reason above, that the counters are not a separate event), RG 447 and 1660, and CI 4273, Aug 19, 2024 (Haese, Long, Hovdenes; read), for compleated with Innkeeper's Talent: both effects "modify how Vraska
  enters the battlefield", and "It's perfectly legal to choose the doubling effect first and the compleated effect second".
  That is also the user's own decided `compleated-is-ordered-with-other-replacements` (Nov 19), so the engine already reads 616.1g this way for compleated.
- **When it matters** (the entry says only for reducers or a player who wants fewer): any permanent entering with two kinds of counters when the player wants only one doubled (ice, stun, -1/-1 counters beside +1/+1), and an opponent's Vorinclex (Spike Feeder with Master Biomancer: 2 in the engine, 3 by the rules).
- **How:** offer the counter-changing effects with the "enters with" effects as soon as the permanent would enter with a counter; each applies once to the whole entry, all kinds together (Milne, topic 12965: "Hardened Scales sees all of them as one instance of placing counters"). `entering-counters-one-event` now says once per kind.

### Row 22. `entering-counter-addition-goes-to-the-controllers-part` — LEAN-KEEP (weak; no outside answer exists). Decide it inside the fix above
**Question.** P1 pays tribute 1 on P0's Fanatic of Xenagos, P0 has Master Biomancer (2) and Hardened Scales, P1 has Vorinclex. Whose counter is Hardened Scales' extra one? **Engine.** Always P0's: 4 or 3 counters. The alternative (P0 may add it to P1's part) gives 5. The user deferred it to this fix.
**The answer: the controller's, which is what the engine does.** The brief leaned the other way because no source supported the engine; one does.
- CR 122.6a, for counters given as an object enters: "If the effect doesn't specify a player, the object's controller puts those counters on it." Hardened Scales gives the extra counter and names no player. Vorinclex's ruling repeats that sentence.
- That a replacement effect counts as putting the counters is official: 614.16, and Nathan Long (NetRep), July 10, 2018, https://apps.magicjudges.org/forum/topic/44425/ (read): once Pir's effect has applied, "Doubling Season can now apply to that event".
- 616.1 lets the controller choose which effect applies next, not whose counters the result is.
- Weak point: read strictly, the extra counter is the controller's also when only the opponent puts tribute counters; there the engine gives it to the opponent's part.
- Searched, nothing: judge forum (Vorinclex, Fanatic of Xenagos, tribute, Hapatra, Nest of Scarabs), CI (the same and Winding Constrictor), AAMJ, RG (Fanatic of Xenagos, Vorinclex, rule 122.6a), Stack Exchange, web search.

---

## B. The ruling discrepancy log: entries that rest on a judgment call

**Checked for all of them.** 253 of the log's 254 quoted rulings are word for word the same in Scryfall's data of Dec 22, 2026; the other, The Golden-Gear Colossus, Wizards has corrected since. I opened Gatherer today for Gnoll War Band, Araumi, Arbiter of Knollridge, Fiery Annihilation, Headliner Scarlett, Chaotic
Transformation, Homicide Investigator, Comet Storm, Grudge Keeper, Swift Reckoning, Círdan, Rootweaver Druid and Thieves' Auction: **every one is still published; none was withdrawn.**

**What Wizards says about such rulings** (Nathan Long, NetRep, Apr 19, 2019, topic 49709, read): "Gatherer rulings are intended to always be accurate rulings. Judges should accept them as an official clarification of how cards work. ... if a ruling appears to be factually inaccurate, inform us and we'll fix it. Telling a player or
another judge to simply not trust Gatherer rulings is not correct." So each ruling the user set aside against the CR is still the official text until Wizards changes it. The CR outranks it, but the log should say so, and reporting them is the route Wizards names.

- **Gnoll War Band — SETTLED-KEEP** (user, Nov 5: opponents who left the game count). Chandra's Incinerator (2020-06-23), also a cost reduction from damage this turn, counts them; Wizards repeated the principle on Oct 7, 2026 (melee, Glory to the Empire!): "It also doesn't matter if the opponent you attacked is still in the game." No outside comment on the card.
- **Araumi of the Dead Tide — LEAN-KEEP; CONTRADICTS-USER weakly** (user, Nov 5: X is 0 for the encore cost). CI 1030 (Sept 9, 2013) said X is 0 for scavenge at a card's mana cost; CI 1037 a week later, "By Eli Shiffrin, Carsten Haese, James Bennett, and Callum Milne" (read), took it back: "Yes, you can pay more than [{G}{G}]
  if you really want to ... you're not getting anything out of paying more". Shiffrin later compiled the release notes with Araumi's ruling, so it was probably meant (107.3a), not a flashback note copied by mistake, as the log guesses. For the engine: 107.3h (2015, after CI 1037) and the newest ruling on the template (Young Deathclaws, 2024, "X is 0").
  At stake is only whether a player may overpay for nothing. Correct the log's "likely origin".
- **Arbiter of Knollridge — SETTLED-KEEP** (user, Nov 5: its controller's range of influence). 801.10 and 801.11 say so; nothing outside on it (judge forum, CI, newsgroup, AAMJ).
- **Fiery Annihilation — SETTLED-KEEP, supports the user** (Nov 7: Equipment still attached to a creature that became an illegal target is exiled). Same structure, after the 2015 rule change: Scott Marshall (Hall of Fame judge, forum moderator), Feb 22, 2018, https://apps.magicjudges.org/forum/topic/41641/ (read): the opponent gains hexproof in response to
  Searing Blaze; is their creature still killed? "Yes.", citing 608.2b.
- **Headliner Scarlett — SETTLED-KEEP, supports the user** (Nov 12: you may keep looking). Nathan Long (NetRep), June 5, 2019, https://apps.magicjudges.org/forum/topic/50274/ (read): 406.3 "lets you look at a face down card in exile as long as you were allowed to look at it before"; AAMJ, Mar 24, 2018 (post 172203944509): "you can always look at face down cards
  in exile if an effect ever allowed you to look at those cards."
- **Chaotic Transformation — LEAN-KEEP** (user, Nov 19: follow the ruling; each player orders the processes of their own exiled permanents). The CR's words are against the ruling (608.2f gives the order to the spell's controller), as the user knew. For the ruling: Wizards' newer rules for the same situation go its way (701.44d, explore: the permanents' controllers choose), and NTR on that rule
  (https://blogs.magicjudges.org/nametherule/tdm-uub/, read) says it "overwrites the more general rule 608.2f", so 608.2f is still the general rule. No outside answer on the card.
- **Homicide Investigator — SETTLED-KEEP.** TappedOut, accepted answer, Sept 19, 2024 (https://tappedout.net/mtg-questions/homicide-investigator-a-ruling-on-multiple-triggers/, read): "that gatherer ruling is either terribly worded and/or just plain incorrect. You'll only ever get the 1-trigger per turn from this card."
- **Citanul Druid — SETTLED-KEEP; origin found.** In 1995 the ruling was "you choose one opposing player on casting and it only affects that one player" (D'Angelo's summary, June 5, 1995, "[Duelist Magazine #4, Page 64]", newsgroup thread uaI3UYciPZA, read). The 2004 note replaced that, so "all players" means every opponent. Add this to the log.
- **Seraph — SETTLED-KEEP.** The Oracle text of July 1, 1998 already put the creature "into any graveyard" and exiled nothing (D'Angelo's summary, Jan 20, 1999, thread Qp0Djpd16M4, read).
- **Swift Reckoning cast from a graveyard — SETTLED-KEEP.** Nathan Long, Aug 4, 2015, https://apps.magicjudges.org/forum/topic/20232/ (read), shows the old rule behind the ruling: the check came with the card already on the stack. 601.6a (2022) changed that.
- **Grudge Keeper — SETTLED-KEEP, fits the user's reading** (Nov 19). CI 4011 (May 22, 2023) and CI 1308 judge it by whether the opponent voted "for a choice that you didn't vote for".
- **Comet Storm and 16 multikicker cards — SETTLED-KEEP.** The line is the general kicker note of the Foundations Release Notes (read), pasted onto multikicker cards, against 702.33c–d. Make it a template-error entry.
- **Avatar Aang (airbend) — SETTLED-KEEP.** 701.65b's words decide; no game tells the two apart.
- **Jade Statue — SETTLED-KEEP, now with official support.** Wizards corrected the same mistake on The Mechanist, Aerial Artisan, whose ruling now reads "retains any types, subtypes, and supertypes other than creature types" (in the repo's data). NTR (https://blogs.magicjudges.org/nametherule/uub-tmt/, read) names Jade Statue's as still wrong.

**Not researched further.** The other entries are a plain typo, a wrong name or an attachment to the wrong card, or carry a dated Oracle or rules change with archived texts (I reread the evidence of the 16 that looked doubtful: Stone Calendar, Souls of the Faultless, Aetherplasm, Overabundance, Singing Tree, Lich, The Fallen, Dance of the Dead, Cyclopean
Tomb, Blitz Hellion, Manticore of the Gauntlet, Clarion Ultimatum, Sarkhan the Mad, Valki, Lignify, Akroma). NTR independently calls The Destined White Mage and Shredder, Shadow Master typos, and Deranged Assistant, the Eggs and Charmed Pendant outdated. Share the Spoils left the log on Nov 10 (the user follows its ruling). Of the log's "Not yet investigated" notes, Comet Storm and Kaboom! can become template-error entries; the others are misspellings or loose words that change nothing in a game.

---

## C. Wrong rulings the log doesn't have

The first three are backed by a correction Wizards made to the same sentence on another card.
1. **Peregrin Took (2023), Quina, Qu Gourmet (2025), Donatello, the Brains (2026):** "you do have to be the one creating the tokens". The cards say "created under your control". Wizards corrected Chatterfang's identical ruling on 2025-01-24: "nor do you have to be the one creating the tokens ... As long as the tokens are being created under your control".
   Three tests cite the wrong words (`tests/rulings/r_p146_plunder.rs`, `r_p172_tokens.rs`, `r_p115_commanders.rs`); the engine goes by whose control the tokens are created under, which is right.
2. **Kenku Artificer (2022) and Tezzeret, Cruel Captain (2025):** the artifact keeps its "subtypes". By 205.1b a new creature type replaces the old ones; same mistake as Jade Statue's and The Mechanist's. `tests/rulings/r_p098_misc.rs` cites Tezzeret's.
3. **Leyline of the Void (2024):** creatures "your opponents control won't die". It should be "own"; Wizards corrected Dauthi Voidwalker's identical ruling on Gatherer (NTR, uub-tmt, read; not yet in Scryfall's data).
4. **Settle the Wreckage (2017, repeated 2026):** a commander "didn't end up in exile"; outdated since commanders go to exile first (903.9a, 2020). **Plague of Vermin (2008):** a Two-Headed Giant team's life total "is adjusted in between"; by 805.6 teammates pay together.

## D. Corrections to the register and the log
- `entering-counter-modifiers-after-enters-with`: quote 616.1g with the argument above; its Why ("applying every "enters with" effect first gives the most counters, as a player would choose") fails with two kinds of counters.
- `entering-counter-addition-goes-to-the-controllers-part`: 122.6a is the reason; it isn't only "the part the engine proposes first".
- `compleated-is-ordered-with-other-replacements` (user, Nov 19): confirmed by AAMJ (2023) and CI 4273 (2024); add them.
- `destruction-replacements-before-zone-change-replacements`: RG 62 gives the same answer from 616.1g (umbra armor before Carbonize).
- `chosen-permanents-to-destroy-can-be-destroyed` (user, Nov 20): CI 4229 (May 13, 2024; Haese, Long, Hovdenes) confirms it on Krenko's Buzzcrusher: "you can't choose to destroy something that's indestructible".
- The Golden-Gear Colossus: "confirmed" at the next data refresh. Kellan, the Kid's cost is fixed in the new data.

## E. Engine problems I suspect (from reading the code; nothing was run)
1. Entering counters: the interleaving above (`actions.rs`, `perform_move`). Wrong results with ordinary cards.
2. `attach::could_enter_unspecified` rejects only Auras. A card that can't enter for another reason is still offered: with Worms of the Earth out, a land can be picked for Show and Tell or, once Worms is back, in Thieves' Auction, whose loop then also ends early if nobody's pick enters. 608.2d and the Thieves' Auction ruling forbid the pick. `Game::cant_enter` exists.
3. Krenko's Buzzcrusher's choice is stored before the destroy instruction, so `destroyable_choice` doesn't see it and an indestructible land can be chosen. No effect on a game with this card ("up to one").
4. Tribute with Hardened Scales when only the opponent puts counters (row 22's weak point).

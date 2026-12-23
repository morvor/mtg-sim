# Research round 2, agent d3: the 34 decided entries of decided_3.md (Dec 23, 2026)

**Result:** 26 SETTLED-KEEP, 3 LEAN-KEEP (3, 14, 19), 3 LEAN-SWITCH (20, 26, 27), 1 SETTLED-SWITCH (13), 1 OPEN (12). Two kept cases have a weaker part: in 4 the extension to "that player" is contradicted, and in 30 the tempting offers are only LEAN-KEEP.
**Against something the user decided:** 13 (strong), 20 for a lone land (strong), 4 for "that player" (strong, but the worker who implemented the decision added that part), 27 (medium), 26 (weak to medium), 3, 12 and 19 (weak).

How to read this
- Cases are numbered in the order of decided_3.md. "(user)" = decided by the user, "(worker)" or "(review)" = decided by an agent and accepted in review.
- "Read" = I opened the page or the data and copied the words. "(search)" = seen only in a web search's result. "Official ruling" = Wizards' ruling on the card, read in the repo's rulings data unless a link is given. CR = the repo's rules text (Nov 6, 2026).
- CI = Cranial Insertion, a weekly rules column written by judges; I searched 1,055 of its articles.
- NetRep = someone Wizards appointed to answer rules questions: David DeLaney (newsgroup, around 1998 to 2006), Callum Milne (from September 2014) and Nathan Long (judge forum). Beth Moursund was a NetRep and from 1998 Wizards' Rules Manager. Eli Shiffrin wrote for CI and later became Wizards' Rules Manager. Charlotte Sable is a judge who writes "Ask a Magic Judge" (magicjudge.tumblr.com) and wrote for CI.
- What the engine does comes from the entries, the tests and the code. Nothing was built or run, and nothing in the repository was changed.

---

### 1. simulation-limits (worker): SETTLED-KEEP
Pure engine policy: a game past the turn or decision limit is a draw. The CR has no such limit, so there is nothing outside to check.

### 2. concede-with-priority (worker): SETTLED-KEEP as a policy
A known deviation from CR 104.3a ("A player can concede the game at any time.") and 724.6, not a reading of them. One thing the entry leaves out: in a multiplayer game the exact moment can matter to the other players, for example conceding partway through a resolution.

### 3. conspiracy-draft-needs-three-players (user): LEAN-KEEP, CONTRADICTS-USER weakly
**Question.** After a Conspiracy draft, may two players play each other one-on-one? **Engine and user (Oct 21).** The Conspiracy Draft setup refuses two players.
- For: CR 905.3, "A Conspiracy Draft game is a multiplayer game.", with 100.1b (a multiplayer game begins with more than two players).
- Against: Wizards' own format page gives the number of players as "1v1 or free-for-all multiplayer games" (https://magic.wizards.com/en/formats/conspiracy, read, undated). The 2014 release notes point both ways: it "works best as an 8-player draft that then breaks into two separate 4-player games, but it can be enjoyed with any number of players", yet after drafting players "play in one or more Free-for-All multiplayer games" (https://media.wizards.com/2026/downloads/CNS_Release_Notes/EN_MTGCNS_RELEASENOTES.pdf, read). Eli Shiffrin, CI, June 9, 2014, takes it as given that people do it: "Even if you play one-on-one after drafting" (https://www.cranial-insertion.com/article/1308, read).
- Little is at stake. From the code, an ordinary two-player limited game already accepts conspiracies (CR 315), so one-on-one can be played; only the Free-for-All setup refuses it.
- **Reason.** The CR's words support the refusal; the format page is a player's guide, not a rule. Worth adding to the entry: how to set up the one-on-one game.

### 4. attacking-player-with-shared-team-turns (user): SETTLED-KEEP for "the attacking player"; its extension to "that player" is contradicted
**Question.** In Two-Headed Giant, which opponent does "the attacking player" mean? **Engine and user (Oct 21).** The one whose creature is blocked; if several could be meant, the ability's controller chooses.
- CR 805.10c says exactly that. Contested Game Ball, official ruling 2023-11-10: "you'll choose which member of the attacking team gains control of it". Souls of the Faultless' 2006 ruling ("you may choose either member of the attacking team") is older than the rule and already logged as outdated; the entry doesn't mention it. Nothing found on Invasion Plans.
- **Contradicted part.** The entry also lets the controller choose who "that player" is in "whenever an opponent attacks you ... that player" (Emberwilde Captain, Archnemesis, Struggle for Project Purity, and "that attacking player" of Curse of Chaos, Curse of Inertia, Curse of Shallow Graves and Breena). That isn't a reference to "an attacking player" in general. CR 508.3e makes these abilities trigger for each player who attacks. Emberwilde Captain, 2020-11-10: "triggers once for each player who attacks you" and "The player who attacked you will be dealt damage". Curse of Chaos, 2013-10-17: "only once per attacking player".
- In the engine two attacking opponents give the Captain two triggers (right), but its controller may aim both at the same opponent, even at one who attacked only the teammate. See bug A.
- **Reason.** 805.10c settles the main reading. The user's decision was to apply 805.10c in full; the worker who implemented it added the "that player" cards.

### 5. range-combat-trigger-events (user): SETTLED-KEEP
With limited range of influence, does "whenever a creature attacks" need the attacked player to be in range too? Engine and user (Oct 21): no, only what the trigger names. CR 801.7's own example draws this line for "becomes blocked" against "becomes blocked by a creature", and 508.3a and 509.3a to 509.3d are worded in parallel. Searched CI, the judge forum and the old newsgroup: nothing on the other triggers.

### 6. venture-limit-looks-at-whole-turn (user): SETTLED-KEEP
Does Keen-Eared Sentry count a venture made earlier in the turn, before it arrived? Engine and user (Oct 28): yes. Nothing exists on the Sentry itself, but the official rulings on the same wording ("can't ... more than one ... each turn") all agree: Rule of Law, Eidolon of Rhetoric, Archon of Emeria and others. The closest isn't in the entry: Narset, Parter of Veils, 2019-05-03, sees "cards drawn by opponents earlier in the turn she entered the battlefield".

### 7. history-counts-players-who-left (user): SETTLED-KEEP, stronger than before
Does "for each opponent who was dealt damage this turn" count one who has since lost? Engine and user (Nov 5): yes, setting aside Gnoll War Band's 2022 ruling. Two newer rulings, not in the entry, side with the user:
- Own the Day ("costs {1} less to cast for each opponent you attacked this turn", nearly Gnoll War Band's text) and seven more cards, 2026-10-07: "Opponents you attacked this turn that left the game later in the turn are still counted by battlefront abilities." (https://magic.wizards.com/en/news/feature/star-trek-release-notes, read)
- Drill Bit and ten more spectacle cards, 2024-01-12: "if an opponent loses life and later that turn leaves the game, you can cast a spell for its spectacle cost".

### 8. arbiter-of-knollridge-uses-controllers-range (user): SETTLED-KEEP
With limited range, whose range decides which life totals Arbiter of Knollridge compares? Engine and user (Nov 5): its controller's. The only evidence against is the card's own 2007 ruling, which the user knowingly set aside. CR 801.10 and 801.11 (with the Coat of Arms example) support the user. Searched CI, the judge forum and the newsgroup: nobody defends the old ruling.

### 9. greatest-card-unique-player (worker): SETTLED-KEEP
If two cards tie for the greatest mana value, who is "the player who exiled the card with the greatest mana value"? Engine: nobody. Both cards with this wording (Timesifter, Psychic Battle) say themselves what a tie does, and Timesifter's ruling (2004-12-01) agrees that a player who exiled nothing can't be that player: "If a player fails to exile a card, they can't take the extra turn."

### 10. player-named-twice-draws-twice (user): SETTLED-KEEP
Diviner Spirit's damage is redirected to its own controller: one draw of twice as many cards, or two draws? Engine and user (Nov 7): one. Angel of Destiny, official ruling 2020-09-25, on the same shape: "you gain twice that much life as a single life-gaining event". Callum Milne (NetRep), June 27, 2019, counts instructions by whether cards are drawn "using a single 'draw' verb" (https://apps.magicjudges.org/forum/topic/51099/, read). Nothing against.

### 11. a-commander-you-own-is-chosen (user): SETTLED-KEEP
Stinging Study with two commanders: which one sets X? Engine and user (Nov 10): the one you choose. Official ruling on the card, 2021-04-16: "you choose one of them as Stinging Study resolves to determine the value of X".

### 12. subgame-variants-dont-decide-who-goes-first (user): OPEN, leaning to switch for Archenemy only; CONTRADICTS-USER weakly
**Question.** Shahrazad is cast in an Archenemy game. Does the archenemy take the subgame's first turn? **Engine and user (Nov 18).** No: a randomly chosen player picks who goes first, whatever the variant.
- For: CR 730.2 itself says "Randomly determine which player goes first." for subgames, and Shahrazad's 2004 ruling has the random player choose.
- Against: CR 904.6, "Rather than a randomly determined player, the archenemy takes the first turn of the game.", is written to replace exactly that random step. A subgame is "a completely separate Magic game" (730.1a) that follows "all other rules in rule 103", and 103.1b repeats the archenemy exception. Justin Hovdenes (level 2 judge), CI, Dec 7, 2020: "The subgame will be started like any normal game of that format" (https://www.cranial-insertion.com/article/3435, read), though not about who goes first.
- For Team vs. Team and Emperor nothing contradicts the user: 808.4 and 809.4 are random methods themselves.
- Searched CI, the judge forum, the Name the Rule blog, Stack Exchange, the newsgroup and the web (twice): nobody has asked this.
- **Reason.** Two rules each claim the point and no authority has compared them. The archenemy rule is the more specific one. Practically never comes up.

### 13. choices-for-each-player-made-in-turn (user): SETTLED-SWITCH for the general rule; CONTRADICTS-USER, strong
**Question.** "For each opponent, sacrifice a creature of your choice." Do you choose all the creatures first and then sacrifice them together, or finish one opponent's part before choosing for the next? **Engine and user (Nov 19).** In turn.
- Against, official rulings on the same wording:
  - Goldwardens' Gambit ("For each of those tokens, you may attach an Equipment you control to it."), 2023-02-04: "You choose which Equipment to attach to each token, then attach those Equipment all at once. You can't move the same Equipment around to each of the tokens as the ability resolves." One player, one shared pool, nothing chosen twice, everything at once: this is the alternative the entry rejected.
  - Nihiloor ("for each opponent, tap up to one untapped creature you control"), 2021-07-23: "you choose up to one creature for each opponent, and tap them all at the same time."
  - Reckless Crew (the Gambit's text), 2021-02-05: "All Equipment you decide to attach to tokens become attached at the same time."
  - Also Sepulchral Primordial ("for each opponent, you may put up to one target creature card from that player's graveyard onto the battlefield under your control"), 2013-01-24: "The creature cards enter simultaneously." And Every Hope Shall Vanish, 2010-06-15: "First you choose a nonland card in each opponent's hand (if they have any). Then all the chosen cards are discarded at the same time."
- CR 608.2f: "In most cases, each such action is processed simultaneously." The rulings that do go one by one are about processes of several steps (Soulfire Eruption, Sivriss, Divergent Transformations), not single actions.
- For the engine: only the tempting offers. Tempt with Immortality, 2013-10-17 (repeated for Tempt with Bunnies in 2024): "Then, the effect happens again for you a number of times equal to the number of opponents who accepted." Charlotte Sable, Aug 4, 2023, on Tempt with Discovery: "Technically these are multiple, sequential searches" (https://magicjudge.tumblr.com/post/724740766476500992, read). But the user has already read those same words as one event for this cycle's tokens and counters (case 30, Nov 20), and CR 701.23h now joins repeated searches into one.
- The entry's argument is that an object can be used only once, so the choices can't be simultaneous. The Gambit's ruling answers it: choose different ones.
- The engine already follows the rulings for Nihiloor, the Gambit, Reckless Crew, Revival Experiment and Glyph of Reincarnation, each through its own code. Only the general path goes in turn.
- **Correction to the entry.** "No compiled card in the pool" has this shape is wrong. From the code, five go in turn: Tempt with Immortality (creatures return one after another), Krenko's Buzzcrusher (lands destroyed one after another), Valki, God of Lies (exile), Liberated Livestock (Auras) and Inventory Management (Auras and Equipment). A sixth, The Weaver King (Nov 9, 2026; in the data but not yet in the pool), says "for each opponent, put a creature card from that player's graveyard that was put there from their library this turn onto the battlefield under your control".
- What would change: creatures put onto the battlefield together don't see each other as they enter (Clone can't copy one of them), and whether each Aura or Equipment can be attached is judged before any of them moves.
- **Reason.** Three official rulings on this wording and the CR's default agree. If it switches, one question is left: whether Tempt with Immortality follows its 2013 wording (one by one) or the user's Nov 20 decision for the cycle (together). I'd go with together.

### 14. mixed-each-player-instruction (user): LEAN-KEEP
**Question.** "Each player: if it's your turn, mill a card, then draw a card; otherwise, lose 1 life." Do the others still lose life together when one player's part takes several steps? **Engine and user (Nov 19).** Yes.
- No printed card does this and nobody has asked. New support from rulings on instructions whose players do different things: Torment of Hailfire, 2017-07-14, "each opponent in turn order makes their choice once, then all of the actions occur simultaneously"; Decoy Gambit, 2020-04-17, all the draws first, then "the appropriate creatures are all simultaneously returned to their owners' hands". CR 608.2f speaks of "each such action", not of the whole instruction.
- **Reason.** Everything found points the engine's way, but nothing covers a multi-step part beside single actions.

### 15. opponent-with-several-votes-counts-both-ways (user): SETTLED-KEEP
An opponent with two votes votes once like you and once not: do both parts of Erestor of the Council count them? Engine and user (Nov 19): yes. Official ruling on Erestor, 2023-06-16: "it's possible for them to count as both an opponent who voted for a choice you voted for and an opponent who voted for a choice you didn't vote for". Eli Shiffrin, CI, June 9, 2014, says the same of Grudge Keeper (https://www.cranial-insertion.com/article/1308, read).

### 16. shared-color-source-locked (worker): SETTLED-KEEP
Protective Sphere was activated with black mana: when it checks the source again as damage is dealt, does it still look for black? Engine: yes, the colors are fixed as the ability resolves. David DeLaney (NetRep), Oct 29, 2000, on the card: "You paid a black mana, so when the ability resolves you have to choose a source that's black or part-black" (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/3UmSEk4X_18, read). Justin Hovdenes, CI, May 8, 2023, also checks the source against the original color when it deals damage (https://www.cranial-insertion.com/article/3998, read). Nothing on Mourner's Shield; it follows by analogy.

### 17. per-source-prevention-division (worker): SETTLED-KEEP
Cover of Winter prevents X of the damage one source deals to you and your creatures: who divides it? Engine: its controller, for each source. Official ruling on the card, 2006-07-15: "you decide how to divide the prevention effect".

### 18. words-target-on-activation (user): SETTLED-KEEP
Words of War's target is gone when you would draw: do you still skip the draw? Engine and user (Nov 4): yes, and nothing is dealt damage.
- When the target is chosen: Thijs van Ommen, CI, July 25, 2005: "This damage will be aimed at the target that was chosen when the ability was played." (https://www.cranial-insertion.com/article/27, read)
- If it's gone: Refraction Trap has the same structure (target chosen early, damage later as part of a replacement). Official ruling 2010-03-01: "it will still prevent damage. It just won't deal any damage itself."

### 19. runesword-damage-this-turn (user): LEAN-KEEP, CONTRADICTS-USER very weakly on one point
**Question.** Does Runesword work like a trigger, and does it cover damage its target dealt before the ability resolved (first strike)? **Engine and user (Nov 4).** Not a trigger, and earlier damage counts.
- Not a trigger: confirmed by Wizards at the time. Beth Moursund, Mar 4, 1997, as recorded in Stephen D'Angelo's rulings summaries: "The removal from the game happens immediately upon receiving lethal damage and even before the chance to regenerate is given." (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/jwsCqCS-bSk, read), and in the June 1998 summary: "Although worded like a triggered ability (see Rule A.8), the ability works so that upon lethal damage being dealt ... it gets removed from the game before the Rule Effect (see Rule T.13) can put it in the graveyard." (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/Ps32k2CFygY, read). Not in the entry.
- Earlier damage: no authority. A forum thread of February 2013 (search; https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/312489-runesword) reads the two sentences apart: the exile covers damage already dealt, but "If the creature deals damage to a creature this turn" seems to look only forward. The search showed no answer from anyone with standing.
- **Reason.** The main point is confirmed. The doubt is only about regeneration after damage dealt before the ability resolved, which is very rare.

### 20. enter-sacrifice-instead-partial (user): LEAN-SWITCH for a lone land, strong; CONTRADICTS-USER on that point
**Question.** You play Lotus Vale with only one untapped land. Do you lose that land too? **Engine and user (Nov 4).** Yes: it's sacrificed and Lotus Vale goes to the graveyard. With two lands you must sacrifice them.
- Against losing the lone land:
  - David DeLaney (NetRep), Apr 23, 2003, on Lotus Vale and Scorched Ruins entering together: "if you have three or two, you sacrifice two of them, then put one of the Ruins/Vale into play and the other into the graveyard; if you only had one or no lands, the Ruins and Vale both go to the graveyard". So with three lands the third one stays. Can one land go to each card? "Nope. Both go to one, or both to the other." (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/SYLam0r6qNI, read)
  - Same thread, Daniel W. Johnson: "You can not sacrifice just one land to the effect of Scorched Ruins; it says "sacrifice two untapped lands", so either you do that or you don't." Lee Sharpe (level 2 judge) also has only two, four or no lands sacrificed.
  - Egon, God of Death ("exile two cards from your graveyard. If you can't, sacrifice Egon and draw a card."), official ruling 2021-02-05: "If there's only one card in your graveyard, you won't exile it." The engine follows this ruling, so it treats "If you can't" and "If you don't" differently.
- For the engine: CR 609.3 ("it does only as much as possible") and rulings such as Stormfront Riders, 2021-03-19 ("If you control only one creature as the triggered ability resolves, you return it to its owner's hand."). Those cards have no "if you do" or "if you don't" that depends on doing all of it.
- The compulsory part is confirmed: DeLaney, "neither the Ruins nor the Vale are optional replacement effects"; Victimize, 2020-11-10, "you must sacrifice a creature if able. You can't change your mind". The only voice against is James Bennett, CI, Mar 25, 2013: "You don't have to, but you'll need to if you want it to stick around" (https://www.cranial-insertion.com/article/820, read).
- **Reason.** The official representative's answer on these very cards and the official ruling on the closest modern text both make it all or nothing. It stops short of settled because no source states the one-land case in so many words, and DeLaney's answer is from 2003.

### 21. next-time-damage-batch (user): SETTLED-KEEP
Glarecaster: does "the next time damage would be dealt" cover all the damage dealt at once? Engine and user (Nov 5): yes. Official rulings, 2004-10-04: Glarecaster, "the redirection will apply to both chunks of damage"; Mirrorwood Treefolk, "damage from all of those sources is redirected". Eli Shiffrin, CI, July 13, 2009: "All of the Pyroclasm damage is dealt at once, so it's all "the next time."" (https://www.cranial-insertion.com/article/237, read).

### 22. shield-divided-among-recipients (worker): SETTLED-KEEP
Harm's Way when Pyroclasm hits all your creatures: who picks which 2 damage? Engine: you, split as you like. Official rulings on Harm's Way (2009-10-01: "You choose which 2 damage is redirected."), Divine Deflection (2012-05-01) and Refraction Trap (2010-03-01) say so, as do CI's answers on Shining Shoal (2005 to 2008, https://www.cranial-insertion.com/article/206 and others, read).

### 23. entering-counters-one-event (review): SETTLED-KEEP, now with an exact answer
Hardened Scales, with a creature that enters with its own counters and more from Master Biomancer: one extra counter or two? Engine: one. The entry says no ruling names this combination; a NetRep answered it. Callum Milne, Oct 3, 2014: "Hardened Scales sees all of them as one instance of placing counters, and will only apply once. The fact that two different replacement effects are causing those counters to be placed doesn't matter." (https://apps.magicjudges.org/forum/topic/12965/, read). Nathan Long, CI, Oct 21, 2019, agrees (https://www.cranial-insertion.com/article/3141, read).

### 24. entering-would-be-controller-chooses (user): SETTLED-KEEP
Who orders the effects on a permanent as it enters? Engine and user (Nov 12): the player who would control it. Official rulings on Gather Specimens (2008-10-01: "the creature's would-be controller ... chooses") and Crafty Cutpurse (2018-01-19). Land Equilibrium, 2009-10-01: "the player who will control that land chooses which replacement effect to apply". That one covers a land put onto the battlefield from a hand, a card with no controller yet, so the entry's "No ruling addresses a card from a zone where it has no controller" isn't right. Carsten Haese, CI, Aug 19, 2024, and May 17, 2010, also say the would-be controller (articles 4273 and 280, read).

### 25. simultaneous-damage-counters-one-event (worker): SETTLED-KEEP
Two infect creatures hit the same creature at once: is that one placing of counters? Engine: yes. Vizier of Remedies, official ruling 2017-04-18: "causes only one counter fewer to be put on that creature. Its effect doesn't apply separately for each creature dealing damage." All Will Be One, 2023-02-04, says the same of toxic: "those counters are placed as a single event".

### 26. damage-counters-put-by-different-players-are-separate-events (user): LEAN-SWITCH, weak to medium; CONTRADICTS-USER
**Question.** Two-Headed Giant: your creature is blocked by wither creatures of both opponents, and you control Vizier of Remedies. One -1/-1 counter fewer in all, or one fewer for each opponent? **Engine and user (Nov 19).** One fewer for each.
- Against: the Vizier ruling quoted in case 25 speaks of "multiple creatures" and makes no exception for different controllers. The engine itself already treats counters that different players put on an entering permanent the other way: an effect that adds one applies once in all, while Vorinclex sees each player's part (register entry `entering-counter-modifiers-after-enters-with`). That answers this entry's main argument, that Vorinclex would no longer know whose counters they are.
- For: CR 120.3d has each source's controller put its own counters.
- Searched CI, the judge forum, Stack Exchange, Ask a Magic Judge and the web (twice) for the case of two controllers: nothing.
- The user's Dec 23 switch on row 93 (all damage dealt at once is one loss of life for each player) goes the same way.
- **Reason.** The ruling's own words cover it, and one event with a part for each player satisfies both cards.

### 27. infect-and-toxic-poison-counters-are-separate-events (user): LEAN-SWITCH, medium; CONTRADICTS-USER
**Question.** A creature with infect and toxic hits you while Winding Constrictor or Vorinclex is out. Are its poison counters one event or two? **Engine and user (Nov 19).** Two: infect's counters, then toxic's.
- Against:
  - Charlotte Sable, Feb 9, 2023, on toxic and Vorinclex: "it's all lumped together and then dealt at once. This means that there's only one set of counters being given to each damaged opponent and as such, Vorinclex and other counter-affecting replacement effects only affect that final number." And "lifelink only counts as separate instances of gaining life for each creature because there's a rule saying so", which rejects the entry's own comparison with lifelink. (https://magicjudge.tumblr.com/post/708801530591166464, read)
  - All Will Be One, official ruling 2023-02-04: counters from several toxic creatures "are placed as a single event". Callum Milne's 2014 answer in case 23: two effects putting counters at the same time are still one placing.
  - CR 120.4c and 120.4d turn the damage into all its results inside one damage event. The user's Dec 23 switch on row 93 rests on the same rules.
- For: CR 120.3b and 120.3g list the two results separately. Nothing else.
- No source has one creature with both abilities. Other hobby engines are split (Forge adds the two numbers together, XMage gives them separately), which is weak evidence either way.
- **Reason.** Everything about simultaneous counters says one placing unless a rule says otherwise, and none does. Test case: Sheoldred's Headcleaver (toxic 2) with Glistening Oil and Winding Constrictor would give 5 poison counters instead of 6.

### 28. compleated-is-ordered-with-other-replacements (user): SETTLED-KEEP
Compleated and a doubling effect: which first? Engine and user (Nov 19): the controller chooses. Carsten Haese, CI, Aug 19, 2024: "As Vraska's would-be controller, your opponent chooses the order in which those two replacement effects apply." (https://www.cranial-insertion.com/article/4273, read). Charlotte Sable, Feb 10, 2023: "your choice of (6*2)-2=10 or (6-2)*2=8" (https://magicjudge.tumblr.com/post/708883006201446400, read).

### 29. entering-cards-may-be-revealed (rulings): SETTLED-KEEP
May a card that enters at the same time be revealed for another card's "as this enters"? Engine: yes. Official rulings on both kinds of card: Arsenal Thresher, 2009-05-01, "you may reveal that other artifact for Arsenal Thresher"; Game Trail, 2016-04-08, "you may reveal the other land to have Game Trail enter untapped".

### 30. for-each-tokens-counters-life-one-event (user): SETTLED-KEEP; for the tempting offers alone LEAN-KEEP
"For each opponent, create a token": one creation or several? Engine and user (Nov 20): one.
- New support: Eli Shiffrin, CI, Dec 15, 2014: "In Magic, unlike in software coding, "for each" doesn't represent a loop unless it absolutely has to." (https://www.cranial-insertion.com/article/1471, read; again May 25, 2015, article 1617). Charlotte Sable, Aug 11, 2023, on Clown Car: "a single instance of token creation and a single instance of adding +1/+1 counters" (https://magicjudge.tumblr.com/post/725374925944340480, read).
- The tempting offers stay disputed. Sable, same post: "The only exception is with weird cards like Tempt with Discovery that have to work differently because of their templating." The official wording ("a number of times") reads that way too. The user decided knowing that wording, and Milne's 2014 answer (in the entry) supports them.

### 31. leaving-the-stack-exile-among-other-replacements (review): SETTLED-KEEP
Flashback's exile against another effect that wants the card (Dauthi Voidwalker): who picks? Engine: the spell's controller. Tom Fowler, CI, May 21, 2007, on flashback with buyback: "Since you control the affected object, you get to order the replacement effects however you want." (https://www.cranial-insertion.com/article/124, read). Feather, the Redeemed, official ruling 2021-03-19: "you may choose to apply Feather's replacement effect first". Nothing found on Voidwalker or Valgavoth with flashback.

### 32. parts-of-one-modified-event-unordered (review): SETTLED-KEEP
Engine policy: the parts of one modified event happen in one step whose order isn't pinned. By CR 614.6, 603.3 and 603.3b nothing visible depends on it.

### 33. ability-damage-cant-be-prevented-while-it-resolves (worker): SETTLED-KEEP
Does Volcano Hellion's "The damage can't be prevented." cover its later combat damage? Engine: no. Cards that mean all of a creature's damage say so: "Damage that would be dealt by this creature can't be prevented." (Excruciator, Malignus). Searched CI (three questions on the Hellion, none about this), the judge forum and the newsgroup: nobody has asked.

### 34. would-enter-checks-the-permanent-as-it-would-exist (review): SETTLED-KEEP
Don't Blink: is "creatures" judged by the card in exile or by the permanent it would become? Engine: the permanent. Callum Milne (NetRep), Aug 16, 2015, on Hallowed Moonlight, an instant worded the same way: "614.12 applies to Hallowed Moonlight exactly the same as it applies to Imposing Sovereign." (https://apps.magicjudges.org/forum/topic/20533/, read). Nathan Long (NetRep), Sept 17, 2019, says the same of Containment Priest (https://apps.magicjudges.org/forum/topic/52082/, read). The entry says there is only one official answer for this kind of effect; these are two more by NetReps.

---

## Suspected engine bugs (from the code; nothing was run)
- **A. Two-Headed Giant, "whenever an opponent attacks you ... that player".** The trigger records who was attacked but not who attacked (`crates/mtg-engine/src/triggers.rs`, `TriggerCond::PlayerAttacked`, around line 1843), so "that player" (`oracle/patterns/triggers_attacks.rs`, around line 60) becomes a choice among all attacking players (`teams.rs`, `attacking_player_candidates`). It should be the player whose attack caused that trigger (case 4).
- **B. "For each ..., you ..." on printed cards** goes in turn for the five cards named in case 13, against the rulings on the same wording: four through the general path (`simultaneous.rs`: `plannable`, `chosen_by`; destroying and attaching are never planned at all, whoever chooses), and Tempt with Immortality as a repetition (`oracle/patterns/each_opponent_may.rs`, `for_each_opponent_who_does`). The entry in `docs/interpretations/players-multiplayer.md` is wrong that no card has this shape.
- **C. Lotus Vale and Scorched Ruins entering together with three untapped lands**: the engine would take all three; DeLaney's answer takes two (case 20, `replacement_bodies.rs`, `enter_only_if_sacrificed`).
- **D. A known deviation loses its excuse.** `entering-counter-modifiers-after-enters-with` (accepted by the user "for now") says its fixed order gives what a player would choose when effects add or double. Not always. Callum Milne (NetRep), Jan 7, 2017: with Doubling Season and Master Biomancer, Thing in the Ice may enter with four ice counters and four +1/+1 counters, and "This final option is probably going to be the one the active player will want to have happen." (https://apps.magicjudges.org/forum/topic/32325/, read). The engine can't offer it.

Checked and fine: Doubling Season doesn't double wither or infect counters from damage (Nathan Long, NetRep, Mar 24, 2016, https://apps.magicjudges.org/forum/topic/25757/); the engine does this and tests it.

## Corrections and sources to add to the register
- 13: the claim "no compiled card in the pool"; add the Goldwardens' Gambit, Nihiloor and Reckless Crew rulings. 4: mention the Souls of the Faultless ruling; take the "that player" cards out. 24: the claim that no ruling addresses a card without a controller.
- Sources to add: 6 (Narset), 7 (Own the Day, spectacle), 16 (DeLaney 2000), 18 (CI 27, Refraction Trap), 19 (Moursund 1997), 23 (Milne 2014), 30 (Shiffrin 2014), 31 (CI 124), 34 (Milne 2015, Long 2019).

## Not used
- mtgnexus.com refused (403); mtgsalvation.com only through searches. A public dataset of Reddit's r/mtgrules questions and answers exists on Hugging Face (Javier-Jimenez99/reddit-mtgrules-qa). I left it alone, because Reddit refuses automated reads and the brief says not to work around a refusal; whether to use it is the user's call.
- Wizards started an official Magic Rules Blog on Sept 21, 2026. Its posts so far (an introduction and one on mana abilities, Nov 19) don't touch these cases.

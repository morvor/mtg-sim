# Readings the user wants to revisit, checked against outside sources (revisit.md: 17 entries, plus the loops item C4/D4)

Researched Dec 23, 2026. What the engine does comes from the register and from reading its code; nothing was built or run. Every quote was read on the page or in the repo's data unless marked (search).

Some entries hold more than one question, so there are 26 verdicts.

| Verdict | Count | Questions |
|---|---|---|
| SETTLED-KEEP | 9 | 2, 6a, 8, 10, 13b, 15, 16a, 17a, 18 |
| LEAN-KEEP | 5 | 1a, 4, 12, 13a, 14a |
| LEAN-SWITCH | 4 | 1b, 9, 14b, 16c |
| SETTLED-SWITCH | 8 | 3, 5a, 5b, 6b, 7, 11, 16b, 17b |
| OPEN | 0 | |

3, 5a, 7 and 11 are deviations the user already knows about. SETTLED-SWITCH there means the rules are clear and the engine differs. Whether that is worth fixing is said in each.

**Against something the user decided:**
- **9, strong.** Catalyst Stone. The same source also goes against the user's Nov 11 decision on cost increases, which another report has as LEAN-KEEP.
- **17b, strong.** A phased-out Spikeshot Elder under Glorious Anthem should deal 2, not 1.
- **16b, strong.** Reanimate should cost its life even if the creature never arrives. (The user accepted 0 as an open gap.)
- **16c, medium.** Deicide should search for the exiled card's name. (Also an accepted gap.)
- **14b, weak.** Rootwater Matriarch when the creature is enchanted in response.
- **1b, weak.** A God returned "as a Zombie" before it is a creature.

**Sources**
- **Older Wizards articles (2004 to 2013)**: mostly the official rules and Oracle update bulletins by Wizards' rules managers. The pages are gone from Wizards' site (404 today). I read them in the public copy at https://github.com/maxmakesmagic/ormos, folder `content/en/articles/`. Earlier work read single bulletins there. This time I searched all 16,404 articles, which gave the strongest finds here (9, 10, 6b).
- **CI** = Cranial Insertion, weekly judge column, https://www.cranial-insertion.com/article/NUMBER.
- **Forum** = judge forum, https://apps.magicjudges.org/forum/topic/NUMBER/. Daniel Kitachewsky and Nathan Long signed there as NetReps (Wizards' appointed answerers); Callum Milne answered as a moderator of the rules section.
- **NG** = rec.games.trading-cards.magic.rules, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/THREAD. David DeLaney was its NetRep.
- **Sable** = Charlotte Sable, L3 judge, https://magicjudge.tumblr.com. **Matthee** = Simon Matthee, judge blog The Name of the Rule, https://blogs.magicjudges.org/nametherule/.

---

## A. Evidence for a change

### 9. `alternative-keyword-cost-reduction-reduces-additional-costs` — LEAN-SWITCH, strong. CONTRADICTS-USER (strong)
- **Question.** Snapcaster Mage gives Capsize flashback {1}{U}{U}. You cast it with flashback and its buyback {3} while you control Catalyst Stone ("Flashback costs you pay cost {2} less"). The flashback cost has only {1} to reduce. Does the rest of the reduction come off the buyback cost?
- **Engine and user** (Nov 12, "for now"). Yes: {2}{U}{U} in all. The other answer is {3}{U}{U}.
- **Against, official, on this exact wording.** Late September 2009 Update Bulletin, Mark Gottlieb (rules manager), Sept 30, 2009 (`feature/2009/09-30-late-september-2009-update-bulletin-2.md`), on Fluctuator, whose text was then "Cycling costs you pay cost up to {2} less":
  "it had the inadvertent effect of making its ability affect only cycling costs. This could make a difference if Suppression Field is out, for example, so Fluctuator is getting a new wording that's based on abilities that reduce the cost to cast spells." (Suppression Field: "Activated abilities cost {2} more to activate".)
  He had given Fluctuator that text five months earlier "to match the wording seen on Catalyst Stone and Auriok Steelshaper" (April 2009 Update Bulletin, Apr 22, 2009, `04-22-april-2009-update-bulletin-4.md`). So "[keyword] costs you pay cost {N} less" reduces the keyword's own cost and nothing added from outside.
- **Also against.** The same bulletin on Memory Crystal (see 10). Warbringer's ruling (2015-02-25): "If a card's dash cost includes one generic mana, that cost will be reduced by {1}."
- **For the user.** CR 118.9d: additional costs and increases "are applied to that alternative cost". But that rule was already in the July 2009 CR, before the bulletin. The bulletin's example is a cycling cost, which 118.9d doesn't cover, so this isn't fully settled. Two hobby engines (Forge, XMage; card files read) take Catalyst Stone off the whole cost, though Forge does the same for Memory Crystal, against its rulings.
- **Reason.** Wizards' rules manager said what this wording does and reworded a card because of it. A buyback cost is no more part of "the flashback cost" than an outside increase is.
- **What would change.** The reduction comes off the flashback, dash or blitz cost itself (an X in it included) before increases and additional costs are added, and any excess is lost. That was the engine's reading before Nov 11.
- **It reaches the Nov 11 decision too** (`keyword-cost-reduction-on-an-alternative-cost-after-increases`: with Thalia and Catalyst Stone, Deep Analysis's flashback is {U}). By the bulletin it is {1}{U}. That is the bulletin's own question, so the two entries should be decided together. out_d5.md has that entry as LEAN-KEEP, without this source. If both switch, entries 9 and 10 at last treat like wordings alike.

### 17. `phased-out-source-still-acts`
- **Question.** Glorious Anthem makes your Spikeshot Elder ("{1}{R}{R}: This creature deals damage equal to its power to any target") 2/2. It phases out in response to its ability. Does it still deal damage, and how much?
- **Engine and user** (Nov 12). It does, and deals 1: the engine reads the phased-out card without the Anthem, an accepted limitation.
- **(a) It still deals damage: SETTLED-KEEP.** CR 113.7a. CI 3782 (Andrew Villarrubia, L2, May 30, 2022), on Kilnmouth Dragon: "It still deals 5 damage to your opponent." and "If Mr. Dragon isn't where it's expected to be anymore, like if it phased out or got exiled or died, the game uses the Dragon's last known information."
- **(b) How much: SETTLED-SWITCH, to 2. CONTRADICTS-USER (strong).** The register says nothing addresses a source that phased out. An official text does: Marvel Super Heroes Update Bulletin, Jess Dunks (rules manager), June 30, 2026, https://magic.wizards.com/en/news/announcements/marvel-super-heroes-update-bulletin, section "Phasing and "Last Known Information"":
  "As far as the game is concerned, the phased-out permanent isn't there anymore, but it also didn't technically change zones. This has been corrected by simply changing the words "changes zones" to "is no longer on the battlefield." This change affects mechanics like explore, connive, deathtouch, lifelink, wither, and infect."
  The repo's CR has the new wording (702.2e, 702.15c, 702.80b, 702.90d, 701.44c, 701.50b), and 608.2h uses last known information for any object not where it was expected. Matthee (`/uub-msh/`) agrees: a phased-out permanent "is no longer on the battlefield, but it has not left the battlefield".
- **Reason.** The rules manager named this case and said which information counts.
- **What would change.** Keep the permanent as it was just before phasing out and use that for abilities still waiting. It also matters for lifelink or deathtouch another permanent gave it, and for explore and connive.

### 16. `returned-card-values-by-wording`
- **(a) The main split (Reanimate on a Clone reads the card in the graveyard): SETTLED-KEEP.** The rulings already in the entry; Sable, Jan 19, 2018 (https://magicjudge.tumblr.com/search/reanimate): "You'll lose 4 life. Reanimate looks at the CMC of the card as it existed in the graveyard". The listed gap about "its power/toughness" has no paper card, so there is nothing to do.
- **(b) The card never arrives: SETTLED-SWITCH. CONTRADICTS-USER (strong, though accepted only as an open gap).**
  - **Question.** Containment Priest exiles the creature Reanimate was returning, or Grafdigger's Cage keeps it in the graveyard. Do you lose the life? **Engine.** No, 0.
  - **Official, same sentence pattern.** Feed the Swarm ("Destroy target creature or enchantment an opponent controls. You lose life equal to that permanent's mana value."), 2024-11-08: "If the target is legal but not destroyed (most likely because it has indestructible), you do lose life." Orzhov Charm, 2013-07-01: "you'll still lose life equal to the creature's toughness." Vendetta and Natural End the same way. The rulings that go the other way (Make Yourself Useful, Noxious Gearhulk, Kaya's Wrath) are on cards that say "destroyed this way".
  - **Exactly this question.** A moderator on the MTG Salvation rulings forum, 2013, Reanimate with Grafdigger's Cage (search; two searches agree): you still lose the life, "because the life loss doesn't depend on whether or not the creature actually entered the battlefield from the graveyard". https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/492782-reanimate-and-graftdiggers-cage
  - **Reason.** "You lose life equal to that card's mana value" has no "if you do", CR 609.3 says do as much as possible, and 608.2h still gives the card's mana value. A Hill Giant costs 4.
  - **Cards.** Reanimate, Grave Researcher // Reanimate, Phyrexian Delver, Sheoldred's Restoration, Death, Queen's Bay Paladin, Sister Hospitaller.
- **(c) Deicide's searched name: LEAN-SWITCH, medium. CONTRADICTS-USER (medium, also an accepted gap).**
  - **Question.** Deicide ("If the exiled card is a God card, search ... for any number of cards with the same name as that card") exiles a Thassa that was a copy of another enchantment creature. Search for Thassas, or for the creature she copied? **Engine.** The creature she copied.
  - **Evidence.** Nathan Long (NetRep), May 2, 2014, Forum 9838: "Since it's talking about the exiled card, it's looking at the card as it exists in exile, not on the battlefield." Carsten Haese, CI 1294, May 19, 2014: "once Thassa is exiled she becomes a new object that has no relation to the Weird she was on the battlefield." Both speak of the God check, not the name. Cards that name the permanent instead do use its copied name: Splinter ("that artifact") on a Sculpting Steel copying Uba Mask finds Uba Masks (CI 3718, 2022). Forge and XMage both use the exiled card's name (files read).
  - **Reason.** "That card" is the exiled card in the same sentence. Very rare in play.

### 14. `duration-about-another-object-ends-while-the-ability-waits`
- **(a) The condition held, failed, and holds again: LEAN-KEEP, strong.**
  - **Question.** Old Man of the Sea targets a 2/2. In response it grows past Old Man's power and then shrinks back. Do you get it? **Engine and user** (Nov 20, "not very sure"). No.
  - **Evidence.** Ruling, 2009-10-01: "If Old Man of the Sea stops being tapped before its ability resolves — even if it becomes tapped again right away — you won't gain control of the targeted creature at all. The same is true if the targeted creature's power becomes greater than Old Man of the Sea's power before the ability resolves." DeLaney, Aug 10, 2004 (NG MMG3gLSWyvE): "if the 'as long as' condition becomes -false- - in between announcement and resolution, then the effect never gets to start at all."
  - **Reason.** "The same is true" follows straight on the "even if it becomes tapped again" sentence, but doesn't repeat it.
- **(b) The condition starts only while the ability waits: LEAN-SWITCH, weak. CONTRADICTS-USER (weak).**
  - **Question.** Rootwater Matriarch ("Gain control of target creature for as long as that creature is enchanted") targets an unenchanted creature, and you flash an Aura onto it in response. **Engine and user.** Nothing happens.
  - **Against.** CR 611.2b stops an effect in two cases: the duration "never starts", or it "ends before the moment the effect would first be applied". This one started late and is still running. DeLaney, Aug 11, 2004, same thread, on this card: the rule is "there to prevent "tap-and-hold source abuse"", and "The game (and the game balance) are fine with "target abuse", so to speak". That was his view of how the rule should read; Wizards broadened it in 2008 instead.
  - **For the user.** The card's ruling, "Can target an unenchanted creature but has no effect on that creature" (2004-10-04), doesn't say what happens if it is enchanted in between. Wizards' Saturday School #73 (Apr 10, 2004): such a duration "needs the condition to be true all the time, even if the ability hasn't resolved yet", said of the source staying tapped.
  - **Reason.** The rule's own words fit the effect working, and the only person found discussing this card thought it should. No official answer.

### 1. `subtype-gained-only-if-it-corresponds-as-the-effect-begins`
- **(a) The user's own case: LEAN-KEEP, strong.**
  - **Question.** Shadow Puppeteers' trigger ("become a red Dragon with base power and toughness 4/4 in addition to its other colors and types until end of turn") resolves for a creature that Swift Reconfiguration has just made a noncreature Vehicle. It is crewed later that turn. Is it a Dragon? **Engine and user** (Nov 19, "one of the more low confidence ones"). No.
  - **Official.** September 2011 Update Bulletin (Matt Tabak, Sept 22, 2011), introducing rule 205.3d: "if Phantasmal Image copies an animated land, the copy effect will fail to make it an Illusion because it's not a creature." Pirated Copy's ruling (2022-12-02), also a copy effect: "It won't become a Pirate even if it later turns into a creature from another effect."
  - **The same situation, three judges.** Milne, Oct 23, 2014, Forum 13523 (Grave Betrayal): "the effect fails, and even if a later-timestamp effect animates it, it still won't be a Zombie." Haese, CI 658 comments, Oct 29, 2012: "By the time the object becomes a creature, the other effect has already tried and failed to make it a Zombie." Kitachewsky (NetRep), 2013, Forum 3052 and 5696 (Olivia Voldaren), the same, and he rejects the best counterargument (that one effect depends on the other): "what matters in order to have dependency is if what the effect _attempts to do_ is different."
  - **Reason.** Everything found gives the user's answer here. The judges get there by another road, though: they reapply the effects in timestamp order, where the user's rule locks the type out as the effect begins. That matters in (b).
- **(b) What made it a noncreature goes away: LEAN-SWITCH, weak. CONTRADICTS-USER (weak).**
  - **Question.** Rise from the Grave ("That creature is a black Zombie in addition to its other colors and types") returns Heliod, God of the Sun while your devotion is too low for him to be a creature. Later your devotion reaches five. Is he a Zombie? (Likewise if Swift Reconfiguration is destroyed that turn.) **Engine.** Never. The user's words don't mention this case; the entry added it, following their "can't gain the type to begin with".
  - **Against.** Milne (L2), CI 1082, Oct 28, 2013: Erebos returned by Chainer, Dementia Master, which makes him "a Nightmare in addition"; Chainer leaves. Is Erebos exiled as a Nightmare? "Only if you have enough devotion to black to make Erebos a creature. If you don't, then Erebos doesn't get exiled, because he's not a creature". He looks at devotion now, not when Erebos came back. Timestamp order gives the same.
  - **For the user.** Shadow Puppeteers' ruling says flatly "it won't gain the Dragon subtype". The other 2023 rulings (Terror of Towashi, Archangel Elspeth, Breach the Multiverse), all about something that was a creature at first, add "until it becomes a creature again, if applicable".
  - **Reason.** One direct judge answer on such a God, plus the judges' method. No official word.

---

## B. The four known deviations: what the rules require, and is it worth fixing?

### 5. `mill-until-stops-when-nothing-moves` (Helm of Obedience) — SETTLED-SWITCH, both parts. Worth fixing: yes, with the loops item
- **(a) Known: Wheel of Sun and Moon on the milling player.** Every milled card goes to the bottom of the library, so the process never ends. **Rules:** a draw (104.4b, 733.4). **Engine:** stops after one pass and plays on.
  - The same Wheel against Painter's Servant and Grindstone, CI 173 (Tom Fowler, Apr 28, 2008): "On and on and on, 'til the break-a break-a of dawn so the game enters a loop and ends in a draw."
  - Helm and the Wheel themselves are listed as a forced draw at https://commanderspellbook.com/combo/2660-5065/ ("Draw the game") and https://mtg.cardsrealm.com/en-us/combo-infinite/wheel-of-sun-and-moon-helm-of-obedience.
  - A loop inside one resolution counts. Wizards' event coverage, Nov 16, 2013 (`uncategorised/2013/11-16-grand-prix-washington-d-c-2013-interactions-to-watch.md`), two Progenitus against Grindstone: "the game will end in a tie with an unresolvable loop".
- **(b) Not in the register: Leyline of the Void or Rest in Peace against a card that shuffles itself back.** Each time Darksteel Colossus is milled, its owner may apply Leyline's exile or Colossus's own shuffle. **Engine:** the owner can shuffle every time, and Helm then stops with the Colossus still in the library. **Rules:** the owner must in the end let it be exiled.
  - Kitachewsky (NetRep), Feb 16, 2013, Forum 2903: "Player B is forced to make another choice and to ultimately exile Progenitus." CI 234 (Aaron Stevenson, June 22, 2009): "you can't keep the loop spinning forever if you can make a different choice that will end the loop. You'll eventually have to send Dr. Colossus away." Also Toby Elliott 2018 (46733), Milne 2015 (15307), Long 2013 (5974). Nobody disagrees.
- **Worth it because** players ask judges about (b) again and again, and it needs no loop detection: once only cards that come back by choice are left, the exile applies.

### 7. `entering-counter-modifiers-after-enters-with` — SETTLED-SWITCH. Worth fixing: yes, medium
- **Rules.** After each replacement effect, any that now applies may come next (616.1e, 616.1f, 616.2). So a doubler can go between two "enters with" effects. **Engine.** Doublers always come last.
- **Evidence.** Milne, Jan 6, 2017, Forum 32325, on your own Doubling Season and Master Biomancer with Thing in the Ice: eight ice counters and four +1/+1, or eight and two, or "four ice counters and four +1/+1 counters". "This final option is probably going to be the one the active player will want to have happen." The engine always gives the first. He says the same of two Bramblewood Paragons and Primal Vigor (44107, June 25, 2018).
- **The register undersells it.** It says the order matters only with an opponent's Vorinclex or for a player who wants fewer counters. With two kinds of counters, wanting fewer of one kind is normal, and all the cards are the player's own.

### 11. `x-announced-before-modes` — SETTLED-SWITCH on the order. Worth fixing: low, until people answer the questions
- **Rules.** Modes, then costs and X, then targets (601.2b, 601.2c). Invoke the Firemind's ruling (2006-02-01): "first you choose the mode (draw cards or deal damage), then you choose the value of X." **Engine.** X first.
- **New to the register.** CR 601.4 (June 2022) lets a player look ahead: they may pick a mode that only a later choice makes possible. Jess Dunks, https://magic.wizards.com/en/news/announcements/comprehensive-rules-changes-6-1-22: "Usually, players casting spells make these decisions in the order listed in that rule. For some spells, however, these decisions need to be made in a different order." This backs the entry's claim that the same casts are legal either way.
- **So** only the order of the questions is wrong. It matters for a person at a screen, and for covering that one ruling.

### 3. `requirement-search-budget` — SETTLED-SWITCH on the rule, but keep the budget. Worth fixing: not now
- **Rules.** The true maximum, always (508.1d, 509.1c). **Engine.** Exact on ordinary boards, a bounded search on huge ones.
- **Evidence that a limit is reasonable.** Chatterjee and Ibsen-Jensen, "The Complexity of Deciding Legality of a Single Step of Magic: The Gathering", ECAI 2016, https://research-explorer.ista.ac.at/download/478/4658/IST-2018-950-v1+1_2016_Chatterjee_The_complexity.pdf: checking blocks is "coNP-complete in general", so no method that is always both exact and fast is known or expected.
- **The register's plan needs a correction.** "A matching formulation" can't be exact on every board. The paper shows a standard method (minimum-cost flow) is exact and fast when no attacker has menace or a like ability and there is no Nacatl War-Pride. My inference: running it once for each choice of which menace attackers get blocked would cover real boards.
- **So** the evidence supports the user's Nov 18 acceptance. No known board has gone wrong since the Dec 5 fix.

---

## C. The rest

### 6. `settle-loop-is-a-draw`
- **(a) Ordinary games: SETTLED-KEEP.** CR 104.4b and Lich's Mirror's ruling (2008-10-01): "An involuntary infinite loop will be created, and the game will end in a draw."
- **(b) Limited range of influence (Emperor, Grand Melee): SETTLED-SWITCH. Small fix. Not a user decision.** CR 104.4f and 801.16 make it a draw only for players controlling something in the loop and those in their range; the engine draws the whole game. July 2010 Update Bulletin (Mark Gottlieb, July 14, 2010), on why the rule exists: "only the people able to touch the loop draw the game. ... The people halfway across the table get to keep playing." The engine already does this for loops at priority (`draw_for` in game_end.rs); `endless_settle_loop` doesn't.

### 18. Loops, C4/D4: growing loops, two Charismatic Conquerors a side — SETTLED-KEEP on the result (a draw)
- **The same chain.** CI 4142 (Justin Hovdenes, Dec 4, 2023), three players with a Conqueror each, so that every new token triggers two of them: "If there is no way to break the chain, then the game ends in draw." https://commanderspellbook.com/combo/190-5344/ (Conqueror and Fractured Identity): "a mandatory infinite loop that will cause the game to end in a draw." Isaac King, https://outsidetheasylum.blog/strange-loops/, question 16: the player who could tap "is never required to" and "can let the game be a draw."
- **Official, growing loop.** Scalelord Reckoner (2017-08-25): "the game will immediately end in a draw." The engine reaches the draw late, at the action limit. That is a speed problem only.
- **What a full loops system must also handle, from this research.** Loops inside one resolution (5a and bug 3); a player whose own choice keeps the loop going must end it (5b); limited range (6b).

### 4. `block-count-triggers-at-the-nth-block` — LEAN-KEEP, strong
- **Question.** Sorrow's Path swaps Serra Inquisitors' black blocker for another black creature. Does "becomes blocked by one or more black creatures" trigger again? **Engine and user** (Nov 19, "really not sure"). Yes: it triggers each time the number reaches N.
- **The register says no ruling addresses these cases. Two do.** Lairwatch Giant (2007-10-01), "blocks two or more creatures": it triggers "if it blocks fewer than two creatures when blockers are declared and effects then cause it to block more creatures", but if already blocking two or more it "won't trigger again". Sorrow's Path (2009-10-01), on the swap itself: "It doesn't matter if those abilities triggered when those creatures blocked the first time." Plain "becomes blocked" doesn't trigger again "because they never stopped being blocked creatures", while "whenever a creature blocks one of the attacking creatures" does.
- **Against.** Amphibious Kavu (2004-10-04): "The ability only triggers once per combat." It is an older one-line ruling, and may only mean that several blockers give one trigger.
- **Reason.** Both later rulings look at whether the state changed, not at a once-per-combat limit. Neither names "by one or more black creatures" after a swap.

### 8. `simultaneous-entries-ordered-by-controller`, a source turned face down — SETTLED-KEEP
- **Question.** Ixidron turns Grumgully face down while Grizzly Bears enter with it. Do the Bears still get Grumgully's counter? **Engine and user** (Nov 20, low confidence). Yes.
- **Two judges were asked this about Ixidron, and both agree.** The register had found no source. CI 1487 (Dec 29, 2014): "Ixidron versus Imposing Sovereign: There's no order involved here, so there's no choice for anyone to make. Both effects will apply, and Imposing Sovereign will be turned face down and Ixidron will be tapped." Sable, Aug 23, 2016, https://magicjudge.tumblr.com/post/149340771752/ : "Ixidron will enter the battlefield tapped as all other nontoken creatures including Urabrask are turned face down." In both, the affected creature is Ixidron itself, not one entering with it; the principle is the same.
- Milne, Forum 31843, gives the reason: applying a replacement effect isn't doing it, "but instead to modify the set of instructions you're about to carry out." Nothing found against.

### 13. `phasing-out-ends-a-waiting-for-as-long-as-duration`
- **(a) The source phases out and back in while its ability waits: LEAN-KEEP, strong.** Seasinger's ability is on the stack; she phases out and in. **Engine and user** (Nov 20). The effect does nothing. CR 702.26d treats her as "not under its controller's control while it's phased out", and her ruling asks whether "there's any point at which you don't control Seasinger". The June 2026 bulletin (17b): the phased-out permanent "isn't there anymore". Counterargument: 702.26d's last sentence, on "a phased-in permanent's history". Nobody was found answering this exact case.
- **(b) "Until ~ leaves the battlefield" is not ended by phasing: SETTLED-KEEP.** 702.26d. Matthee, Sept 12, 2026 (`/pra-msh/`), on Secret Invasion: "“Until” durations (other than “until end of turn”) don't follow special rules, so the effect is always created and lasts until the specified event occurs".

### 12. `copied-ability-duration-starts-as-the-copy-is-created` — LEAN-KEEP, thin
- **Question.** Dragonlord Silumgar's trigger ("gain control of target creature or planeswalker for as long as you control Dragonlord Silumgar") is waiting. You lose him, get him back, and then copy the trigger with Strionic Resonator. Does the copy work? **Engine and user** (Nov 20). Yes: its period starts with the copy. The original does nothing.
- **Nobody was found answering this.** Nearest: rulings say copying "creates another instance of that ability on the stack" (Strionic Resonator, Lithoform Engine), which suggests its own period; CI 305 (Eli Shiffrin, 2010): a copied Rust Tick ability and the original both last while Rust Tick stays tapped. CR 707.10 copies characteristics and decisions, and a period is neither.

### 15. `duration-the-resolution-sets-up-is-checked-as-the-effect-begins` — SETTLED-KEEP
- Cyclopean Tomb targets a land whose mire counter is removed in response. Does the new counter make it a Swamp? **Engine and user.** Yes. Foundations Update Bulletin (2024-11-14, already in the entry, on Xolatoyac). DeLaney on this exact card, Aug 11, 2004 (NG MMG3gLSWyvE): AEther Snap in response "doesn't mean the Tomb's ability fails to make the land into a Swamp with the -new- mire counter".

### 2. `base-pt-set-on-a-noncreature-applies-once-it-is-a-creature` — SETTLED-KEEP
- Is the later-crewed Vehicle of case 1 a 4/4? **Engine and user** (Nov 20). Yes. CR 208.3a. March of the Machine Update Bulletin (Apr 2023), https://magic.wizards.com/en/news/announcements/march-of-the-machine-update-bulletin: "effects that set a permanent's power or toughness are also still created and work the same way." So the type and the size really do follow different rules.

### 10. `keyword-cost-reduction-on-an-additional-cost-within-it` (Memory Crystal) — SETTLED-KEEP
- **Engine and user** (Nov 12, "for now"). "Buyback costs cost {2} less" reduces only the buyback cost. Late September 2009 Update Bulletin (see 9): "this ability specifically applies to buyback costs only (as opposed to, say, spells cast with buyback)." DeLaney, June 7, 1998 (NG R49zuol7i0g): "It does _not_ affect the regular casting cost of the spell, or any other added costs." Official, and on this very card, so nothing is left to revisit.

---

## D. Engine bugs suspected (from the code; none run)
1. **Phased-out sources** read their phased-out characteristics instead of last known information (17b).
2. **Helm of Obedience with Leyline of the Void or Rest in Peace**: the owner of a Colossus can keep it by always shuffling (5b, `kw/mill_until.rs`). Not registered.
3. **"Repeat this process" gives up after 1,000 passes and the game goes on** (`repeat_process.rs`, `MAX_PASSES`). Painter's Servant and Grindstone against two Progenitus or a Wheel of Sun and Moon, or Grist against a library of only Darksteel Colossus, should be a draw (sources in 5a). Not registered; out_d2.md found it too.
4. **Auriok Steelshaper and Suppression Field.** "Equip costs you pay cost {1} less" and "Equip abilities you activate cost {1} less to activate" compile to the same effect (`oracle/patterns/k702_001_010.rs`), but the 2009 bulletin in 9 says the two wordings differ. Equipping Lightning Greaves (equip {0}) with both out should cost {2}; by the code it costs {1}. Not registered.
5. **Reanimate and like cards** cost or gain nothing when the card never arrives (16b), and **Deicide** takes the permanent's name (16c). Accepted gaps.
6. **Doublers can't go between two "enters with" effects** (7), and **`endless_settle_loop` draws the whole game under limited range** (6b).

**Register text to correct, whatever is decided:** `block-count-...` ("No ruling addresses these cases"); `phased-out-source-still-acts` ("No ruling addresses a source that phased out"); `simultaneous-entries-...` (two judge answers exist); `entering-counter-modifiers-...` (when the order matters); `x-announced-before-modes` (601.4); `requirement-search-budget` (the plan).

**Not bugs, after a second look:**
- A static ability's creature types on something that becomes a creature later in layer 4 (test `every_creature_type_given_to_a_noncreature_counts_once_it_becomes_a_creature`). The judges' timestamp method says no types; the 2023 rulings' "until it becomes a creature again" fit the engine better.
- Secret Invasion leaving the battlefield before its trigger resolves. By its code the engine makes no copy, as a Gatherer ruling quoted by Matthee (`/uub-msh/`) says. He argues that ruling is wrong by the CR, but it is the official word.

## E. Searched without a direct answer
- **9 and the Nov 11 entry:** judge forum, CI (1,055 articles, 2005 to mid-2025), Rules Tips blog, The Name of the Rule, Sable, the newsgroup, Stack Exchange and six web searches, for Catalyst Stone, Fluctuator, Auriok Steelshaper, Warbringer, Henzie and Suppression Field. Only the two 2009 bulletins speak to it.
- **12:** the same places, plus every ruling of 12 cards that copy abilities or make them trigger again.
- **13a, 14b, 1b:** the same places. What was found is quoted above. (One last Stack Exchange query on 1b was refused: daily limit.)
- **Not used:** tappedout.net and mtgnexus.com (their robots.txt refuses this kind of reader), reddit, and mtgsalvation.com except for the one line a search showed.

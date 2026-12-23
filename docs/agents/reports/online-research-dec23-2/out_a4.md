# Research round 2, agent a4: 32 rows of brief 2 marked high confidence (Dec 23, 2026)

How to read this. Every page cited was opened and its quote checked against it, unless it says "(search)": seen only in a web search's result. What the engine does comes from reading its code: nothing was
built or run. CR = `data/comprehensive-rules.txt` (Nov 6, 2026). CI = Cranial Insertion, the judges' weekly rules column. AMJ = Ask a Magic Judge, judges answering on Tumblr.

Who the people are. Wizards' appointed answerers (NetReps): David DeLaney for the rules newsgroup until January 2006; Daniel Kitachewsky, Callum Milne and Nathan Long on the judge forum. Eli Shiffrin was
later the rules manager. "The Name of the Rule" is judge Simon Matthee's blog on rules updates.

Not readable today: mtgnexus.com (403), mtgsalvation.com.

**Verdicts (32 rows).** 26 SETTLED-KEEP; 1 SETTLED-SWITCH (row 91); row 56 splits: three parts keep, one SETTLED-SWITCH in order only, with no change in results; 4 are process questions with nothing to
look up (53, 59, 60, 61), where I agree with the brief. **Nothing contradicts a decision of the user.** Row 91 contradicts the brief's own "keep, high"; the user hasn't decided it.

---

## The one that should change

### 91. `dig-chosen-then-rest-separate-moves` — SETTLED-SWITCH
**Question.** "Put that card onto the battlefield and the rest into your graveyard": do all the cards move at once, or the chosen card first and the rest after it? Oath of Druids reveals Dragon Breath, then
Emrakul. Is Dragon Breath already in the graveyard when Emrakul enters, so that it triggers and can attach itself?

**Engine.** Two moves in the written order, with a check for triggers between them (`dig_steps.rs`: `Take`, then `Rest`; `trigger_timing.rs`: `action_boundary`). As I read it, Dragon Breath
arrives too late and doesn't trigger. No test has this pair.

**For one move.**
- **Exactly this question, answered by Wizards' rules team.** Magic Online's official bug tracker, May 31 to June 3, 2024,
  https://forums.mtgo.com/index.php?threads/dragon-breath-fangs-scales-etc-doesnt-work-as-intended-with-oath-of-druids.2194/ . Magic Online did what our engine does. The reporter quoted a level 2 judge: "The
  ability of Oath uses the word "and", meaning putting the creature into play and the rest into the graveyard is simultaneous. ... That ability triggers." Another poster argued our reading: "The creature
  revealed with Oath of Druids is put on the battlefield before the other cards revealed this way are placed in the graveyard." The developer MTGO_TonyM then closed it: "Issue has been confirmed by the WotC
  Rules Team as a bug". It is filed under Resolved Bugs. (We have the rules team's answer through the developer, not in its own words.)
- **The general principle, from two NetReps.** Kitachewsky, Jan 10, 2014, https://apps.magicjudges.org/forum/topic/7850/ (Brainstorm): "Usually, one verb corresponds to one atomic action. The game doesn't
  have a state in the middle of the action; it only has a before and an after." Milne, Oct 5, 2017, https://apps.magicjudges.org/forum/topic/38698/ (Decimate): "the actions described by any one verb are
  simultaneous with each other".
- **The same grammar on other cards.** Surveil and Nexus of Fate, Long, Oct 15, 2018, https://apps.magicjudges.org/forum/topic/46286/ : "You're simultaneously shuffling the Nexus into the library and putting
  the other card on top of your library." He cites Shiffrin, then rules manager (tweet seen by search only). Grim Flayer and Progenitus, Milne, Jan 6, 2017, https://apps.magicjudges.org/forum/topic/32312/ , same
  result. Dig Through Time and Courser of Kruphix, Rules Tips, Oct 30, 2014, https://blogs.magicjudges.org/rulestips/2014/10/courser-of-kruphix-and-dig-through-time/ : no card is revealed between the two parts.
- **The engine already does it this way after a search.** Cultivate ("put one onto the battlefield tapped and the other into your hand") moves both cards together (`search_rules.rs`: "The found cards are put
  where they go at the same time"). The clean-room reference moves the cards together for Underrealm Lich's kind of effect too.

**For two moves.**
- Collision of Realms ruling, 2022-02-18, on the words "puts that card onto the battlefield and the rest on the bottom": "Then all creature cards revealed this way enter the battlefield at the same time. Then
  all other cards are put on the bottom of their owners' libraries." This is official, and it is the best argument for the engine. But there the rest goes to the bottom of a library, where the order has
  no visible effect, and the ruling is older than the rules team's answer.
- Animist's Awakening (2015), Dovin, Grand Arbiter (2019), Telling Time (2005) and Moment of Truth (2023) rulings list the parts one after another, again with no visible effect. "Manifest dread" is defined with
  "then" (701.62a), while its reminder text says "Put one onto the battlefield face down ... and the other into your graveyard".

**Where it shows.** Dragon Breath, Fangs, Scales, Shadow and Wings with Oath of Druids or Animal Magnetism (they start triggering). Animal Magnetism finding Dryad Militant (the instant goes
to the graveyard, not to exile). Nexus of Fate or Progenitus among the rest while you keep cards on top, as with Rowan's Grim Search (the kept cards stay on top, 701.24g).

**What to propose.** One verb ("put A here and the rest there") is one move: about 320 cards by a text search. Separate sentences and "then put the rest" stay separate: about 60 cards. **Still open:** texts
that repeat the verb ("put that card onto the battlefield and put all other cards ... into your graveyard", Gamekeeper, Avenging Druid). No source covers them; by the NetReps' principle they are two actions. As the
code reads, the engine has the two kinds the wrong way round: Gamekeeper's cards are checked for triggers together (`library.rs`, `reveal_until`), Oath's aren't.

**Reason.** Wizards' rules team called the engine's result a bug on the same wording, and the official rulings that list the parts in order are about cases where the order makes no difference. **Strength: strong.**

---

## A split row

### 56. The four deviations with no recorded review — three keep, one SETTLED-SWITCH (order only)
- **`default-card-name`, `unbounded-number-ceiling`, `concede-with-priority`: SETTLED-KEEP.** These are policy, declared as deviations. (The rules do let a player concede "at any time", 104.3a; the entry says so.)
- **`division-after-cost-amount`.** Captain America, First Avenger unattaches an Equipment as a cost and divides damage equal to its mana value. When do you announce the division? **Engine.** Right after paying.
  **Official answer.** Before paying, with the Equipment already chosen. CR 601.5 is new since June 2026. Wizards' bulletin on it,
  https://magic.wizards.com/en/news/announcements/marvel-super-heroes-update-bulletin : "you have to choose which Equipment you'll unattach before you divide the effect. ... Now, it's explicitly covered." Gatherer,
  https://gatherer.wizards.com/MAR/en-us/88/captain-america-first-avenger : "You choose the targets and how the damage will be divided as you activate Captain America's first ability."
- **What changes.** No damage result: nobody can act in between. The player could at most learn something from a mana ability before dividing (Chromatic Sphere's draw). But the entry reasons as if no rule covered this, and
  one now does. Either ask for the Equipment first, or keep the order as a known deviation and cite 601.5 and the bulletin.
- **Caution if it is switched.** The Name of the Rule, https://blogs.magicjudges.org/nametherule/uub-msh/ , argues that 601.5's words don't quite do this: read loosely, you could divide for a large Equipment
  and then unattach a small one. The engine must hold the player to the Equipment chosen.

---

## Rules rows that hold (SETTLED-KEEP)

### 20. `as-though-infect-checked-once-for-simultaneous-damage`
**Question.** You're at 1 life with Phyrexian Unlife, and three attackers damage you at once. Does any of it count as infect damage? **Engine.** No, it's all life loss.
- Exact answer, AMJ, Mar 6, 2017, https://magicjudge.tumblr.com/post/158045752143 : "Combat damage is all dealt as a single event, so all of the damage still causes the Unlife player to lose life since they were at a positive life total beforehand."
- **Reason.** One damage event, one look at the life total.

### 28. `exiled-this-way-yours-missing`
**Question.** Triple Triad: your library is empty, so you exile nothing. May you play the others' cards "with lesser mana value than" yours? **Engine.** No.
- CR 107.2 decides it, and the entry doesn't cite it: "If anything needs to use a number that can't be determined, either as a result or in a calculation, it uses 0 instead." No card has less than 0. The Final Fantasy release notes and a web search add nothing.
- **Reason.** The missing number is 0. Add 107.2 to the entry.

### 52. The five decided entries that name no decider — confirm all five
- `power-value-capped`: policy, no rules question.
- `ability-damage-cant-be-prevented-while-it-resolves` (Volcano Hellion): no answer found online. The cards' own wording decides: when Wizards means all of a creature's damage it writes "Damage that would be dealt by this creature can't be prevented" (Malignus, Excruciator); the Hellion says "The damage can't be prevented."
- `state-trigger-for-each-object` (Bomb Squad), exact: DeLaney, Nov 4, 2001, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/x-iWsBBVjO4 : "it triggers off a game state, so can't trigger -again- for that same creature while one 'use' of that ability is still on the stack."
- `with-this-ability-is-this-objects-ability` (Kodama of the East Tree): CI, Nov 16, 2020, Justin Hovdenes, https://www.cranial-insertion.com/article/3420 . Two Kodamas chain through a hand of Rats: "when this resolves you put a Rat onto the battlefield. This triggers Kodama again".
- `shuffle-into-owners-library-by-the-instructions-player`: Green Sun's Zenith's and Elixir of Immortality's rulings and 721.3d. It fits the user's Dec 23 decision on row 45.

### 67. `player-cant-be-attacked-at-declaration`
**Question.** You're protected by Island Sanctuary. May Militia's Pride's token enter attacking you? **Engine.** Yes.
- CR 508.4c: a creature put onto the battlefield attacking "isn't affected by requirements or restrictions that apply to the declaration of attackers". AMJ, Apr 6, 2014, https://magicjudge.tumblr.com/post/81896150742 : "Propaganda only applies when creatures are declared as attackers, not when they enter the battlefield attacking."
- Why the card names you and not the creatures: DeLaney's weekly summary for Wizards, week ending Apr 22, 2001 (by its own words not an official ruling), https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/AwGYUpx1Xq4 , proposes today's wording so that it works "-later when attackers are declared-". So "you can't be attacked" is about the declaration.
- **Reason.** The rule's words. No source names Island Sanctuary together with a creature that enters attacking.

### 68. `block-requirements-once-a-cost-is-paid`
**Question.** You pay Archangel of Tithes's tax for a blocker. Must it then block the creature everyone must block? **Engine.** Yes. This is the user's Nov 5 rule for attackers, applied to blockers.
- Exact answer, Long (NetRep), Nov 30, 2015, https://apps.magicjudges.org/forum/topic/22778/ , with Breaker of Armies: "if you want your Drake to block, it must block the Breaker."
- **Reason.** Direct NetRep answer; supports the user's decision.

### 72. `protector-replaced-while-the-battle-is-attacked`
**Question.** A battle's protector stops being a legal one while the battle is attacked. Is a new one chosen at once? **Engine.** Yes.
- CR 704.5y has no exception for combat (704.5x, for a battle with no protector, does). The Name of the Rule, Nov 11, 2026, https://blogs.magicjudges.org/nametherule/uub-hob/ , calls the new line in 506.4 "a nonfunctional change, since a Siege that's attacked can change its protector only if its controller changes", which already ends the attack. So no printed card shows the difference.
- **Reason.** The rule's words. The only counterargument is 310.11's grammar, where "that isn't being attacked" could be read with both halves.

### 79. `if-you-dont-pay-as-unless-in-loops`
**Question.** Does "you may pay {2}. If you don't, ..." count like "... unless you pay {2}" when deciding whether a loop is a draw? **Engine.** Yes, so nobody is forced to pay to break it.
- CR 118.12a says the two wordings mean the same, and 733.6 says nobody can be forced. Outside the Asylum (judge blog), question 16 (Charismatic Conqueror), https://outsidetheasylum.blog/strange-loops/ : "Anything phrased as "a player may do X, otherwise do Y" counts as an action, not a choice ... He can let the game be a draw."
- **Reason.** Two rules and a judge's answer. (For a plain "you may" with no "if you don't", the same page says it's "unclear"; the engine's reading fits DeLaney, Jan 30, 2004: "if there are optional actions in the loop itself, then it can't draw the game".)

### 80. `highest-life-total-tie-is-part-of-the-win`
**Question.** Two players are tied for the highest life total while Celestial Convergence still has omen counters. Is the game a draw? **Engine.** No, only once the last counter is gone.
- Exact answer, DeLaney, June 1, 2000, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/NBJ9lchyAcs : "the draw only occurs if there's a tie for highest life total -and- there are/were no omen counters on CC."
- **Reason.** Direct NetRep answer from when the card came out.

### 81. `range-combat-conditions-combined`
**Question.** Limited range of influence: your Luminous Wake ("attacks or blocks") is on a creature that attacks someone out of your range. Do you gain life? **Engine.** Yes, only the named creature must be in range.
- CR 801.7's own example separates "becomes blocked" (triggers) from "becomes blocked by a creature" (doesn't): what counts is who the condition names. The user decided the simple conditions the same way on Oct 21. The judge forum, newsgroup, Stack Exchange, AMJ and the web have nothing on combined conditions.
- **Reason.** The rule's example, plus the user's decision. This is the thinnest evidence of the settled rows: nothing speaks against it, and nobody has asked.

### 85. `battle-attackers-blockable-by-the-protectors-team` (the brief: close call)
**Question.** Two-Headed Giant: may your teammate block a creature attacking a battle that you protect? **Engine.** Yes.
- CR 805.10d says so: "or a battle protected by one of those players". Exact answer, Long in CI, May 1, 2023, https://www.cranial-insertion.com/article/3996 : "Both Balthier and Fran can block. Since Balthier and Fran are on a team, they block as a team." The Name of the Rule, Nov 11, 2026 (link in row 72): "Nona and Nick could still block for it, since one of them protected it."
- Against: the March of the Machine release notes, https://magic.wizards.com/en/news/feature/march-of-the-machine-release-notes , like the Siege ruling: "no other players can block for it, including its controller." That is a general statement which doesn't mention teams.
- **Reason.** The team rule and two judges name this case. Still the user's call, because an official text says otherwise; log it as a ruling discrepancy.

### 86. `losing-zero-life-is-no-event`
**Question.** Exsanguinate with X = 0: does "whenever an opponent loses life" (Exquisite Blood) trigger? **Engine.** No.
- Essence Harvest's ruling (2012-05-01) on its "loses X life" with X = 0: "no life will be lost or gained." The rules say the same of gaining 0 life (119.9) and dealing 0 damage (120.8). No rule says it of losing 0 life, and no source discusses a trigger for it.
- **Reason.** A ruling says no life was lost, so nothing can trigger on it.

### 89. `zone-change-to-battlefield-as-it-would-exist`
**Question.** Land Equilibrium ("would put a land onto the battlefield"): does it see Valakut Awakening played as its land side? **Engine.** Yes, it looks at the card as it would be on the battlefield.
- The same approach on other cards: Milne, Oct 3, 2017, https://apps.magicjudges.org/forum/topic/38627/ : "Containment Priest plus Nature's Revolt will cause every land players attempt to play to be exiled". Long, Sept 17, 2019, https://apps.magicjudges.org/forum/topic/52082/ : "We look ahead to see what Heliod would look like when it's on the battlefield to determine what it's entering as (thanks to 614.12)."
- **Reason.** The NetReps read 614.12 this way since its 2017 change. (Long's opposite answer of 2014, topic 14594, is older than the change.) Nothing names Land Equilibrium.

### 92. `life-floor-counts-life-gained-in-the-same-damage-event`
**Question.** Worship, and in one combat you lose 6 life while your lifelink creature gains you 2. Does Worship count the 2? **Engine.** Yes, it looks at the whole damage event.
- CR 120.4d has a Worship example built this way: the event becomes "[the defending player loses 5 life, the defending player gains 5 life]" and Worship looks at that. Long, Nov 16, 2017, https://apps.magicjudges.org/forum/topic/39727/ : "You're gaining 6 life and losing 6 life at the exact same time".
- **Reason.** The rule's own example, with the same card.

### 100. `lookback-intervening-if-sees-the-board-before`
**Question.** All creatures die at once with Lifeline out. Is its "if another creature is on the battlefield" checked just before the deaths? **Engine.** Yes, and again when it resolves.
- Exact answer, Kitachewsky (NetRep), Dec 12, 2013, https://apps.magicjudges.org/forum/topic/7380/ : "the first check is satisfied since you look just before the simultaneous zone change (since we're dealing with a leaves-the-battlefield trigger)". CI, Aug 3, 2020, https://www.cranial-insertion.com/article/3348 , answers the same way (Lifeline and four Bear Cubs).
- **Reason.** Direct answers on this card.

### 101. `once-each-turn-caps-additional-triggers`
**Question.** Does Teysa Karlov double an ability that "triggers only once each turn"? **Engine.** No.
- CI, Apr 3, 2023, Carsten Haese, https://www.cranial-insertion.com/article/3977 (Elesh Norn and Welcoming Vampire): "Elesh Norn wants to make the ability trigger a second time, but the ability can only trigger once each turn, so it only triggers once." AMJ says so twice, once with Teysa Karlov (Apr 1, 2023, https://magicjudge.tumblr.com/post/713419929286787072). Stack Exchange 57082, accepted answer (Feb 7, 2022): same, and a reply's test on MTG Arena agrees.
- **Reason.** Four consistent answers.

### 102. `cost-exiled-cards-include-the-source`
**Question.** The Book of Vile Darkness exiles itself with the Eye and the Hand to make Vecna. Does Vecna also get the Book's own end-step Zombie ability? **Engine.** Yes.
- Oracle: "Exile The Book of Vile Darkness and artifacts ...: Create Vecna, ... with indestructible and all triggered abilities of the exiled cards." The Book is one of them. Wizards' design article, July 19, 2021, https://magic.wizards.com/en/news/making-magic/dungeon-tales-part-1-2021-07-19 : "Remember that Vecna has all the abilities of the three artifacts" (said of design versions).
- Against: the ruling of 2021-07-23 lists only the Hand's ability and the Eye's two "in the vast majority of cases". It leaves the Book's out without saying why; log it as a discrepancy.
- **Reason.** The card's text decides; the ruling's list is only silent. No judge answer found.

### 108. `replacing-instructions-run-as-the-effect-applies`
**Question.** Kalitas replaces a death with "exile that card and create a Zombie". Is the Zombie made as part of the same event as the other deaths? **Engine.** Yes: it's made as the effect applies, while the dying creatures are still on the battlefield.
- Long (NetRep), Jan 4, 2018, https://apps.magicjudges.org/forum/topic/40342/ (Thalia, Heretic Cathar dies under Kalitas): "since Thalia still has not left the battlefield yet ... the token that was created enters the battlefield tapped." AMJ, May 10, 2017, https://magicjudge.tumblr.com/post/160504484909 : "creating a token at the same time as it's changing where the dying creature goes".
- **Reason.** Direct answers on Kalitas.

### 110. `keyword-cost-instruction-casts-that-way`
**Question.** A future card says "cast it for its evoke cost". Is the creature evoked, and sacrificed? **Engine.** Yes.
- CR 118.9b: "An effect that allows you to cast a spell may require a certain alternative cost to be paid." Evoke asks only whether "its evoke cost was paid" (702.74a). No printed card does this (data of Dec 22), and nothing is online.
- **Reason.** The rules' words.

### 112. `one-of-each-quality-may-repeat-an-object`
**Question.** Noxious Vapors ("one card of each color"): may one white-blue card be both the white and the blue choice? **Engine.** Yes.
- Exact answer, DeLaney, Mar 14, 2001, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/gpPQvfI-2J0 : "If it's your -only- black card, you have to choose it for 'black', and can also choose it for 'blue' if you -want- to discard your other blue cards, for example."
- **Reason.** Direct NetRep answer on this card.

### 113. `put-onto-the-battlefield-flipped-any-card`
**Question.** Homura's ability returns a Clone "flipped". Is it flipped, though it has no flip side? **Engine.** Yes.
- Exact answer, Shiffrin in CI, May 30, 2005, https://www.cranial-insertion.com/article/19 (Sakashima copying Homura): "But what if there are no more flipping creatures? Sakashima still returns to play flipped." AMJ, Sept 3, 2013, https://magicjudge.tumblr.com/post/60177455989 : "any permanent will have one status or the other."
- **Reason.** Direct answer by a later rules manager.

### 114. `destruction-replacements-before-zone-change-replacements`
**Question.** A creature with a regeneration shield would be destroyed under Kalitas. May its controller pick Kalitas's effect first? **Engine.** No, regeneration applies first and no choice is offered.
- Exact answer, Long (NetRep), Dec 16, 2016, https://apps.magicjudges.org/forum/topic/32179/ : "No, that is not possible. ... Regeneration will always "win" in this case, since it replaces destruction". AMJ, Mar 6, 2014, https://magicjudge.tumblr.com/post/78699441767 , same for umbra armor.
- **Reason.** Direct answers; 616.1g gives the same order.

---

## Policy rows, no rules question (SETTLED-KEEP)

- **17. `replacement-chain-step-bound`** (one event's chain of replacement effects is cut after 4,097 steps). Keep. Each effect gets one chance per event (614.5), so no real chain comes near it.
- **57. Charismatic Conqueror's loop against "0 failures".** Keep: excuse its games. The draw the engine reaches is the right result: CI, Dec 4, 2023, Justin Hovdenes, https://www.cranial-insertion.com/article/4142 : "If there is no way to break the chain, then the game ends in draw."
- **78. `x-announced-beyond-a-million-is-unpayable`.** Keep. Paper play has no limit: judge Scott Marshall accepted Graham's number, Sept 25, 2015, https://apps.magicjudges.org/forum/topic/21503/ . One effect to know about: X stops at 1,000,000, but life totals go to about 2.1 billion. After a life-gain loop, no single X spell can kill that player, though the rules allow it. Raising the X limit to the life limit would remove this. Optional.
- **97. `x-of-colors-paid-with-the-first-color-first`** (Soul Burn pays black before red). Keep. The rules leave the mana to the player; this is only the automatic default, and it's the one the player wants, since the life gain counts only black.
- **111. `life-totals-and-life-stakes-bounded`.** Keep.

## Process rows, nothing to look up (I agree with the brief)

- **53. Rulings stopping signal.** Accept "exhausted". Judges' published answers are a further independent check: for these rows they turned up row 91 and the surveil bug below.
- **59. Mutation criterion.** Accept: count only mutants that aren't equivalent.
- **60. Discrepancy log.** Keep it for the end, as the user decided. Gatherer is updated between sets (the Name of the Rule lists updates in Sept and Oct 2026), so recheck each entry just before reporting. Where to report, per Long, Apr 19, 2019, https://apps.magicjudges.org/forum/topic/49709/ : to the rules manager or a NetRep; "if a ruling appears to be factually inaccurate, inform us and we'll fix it". The names given there are out of date.
- **61. "Revisit later" list.** No action now; go through it before calling the project done.

---

## Suspected engine bugs (from reading the code; none was run)

1. **Surveil shuffles away the cards you keep.** Surveil 3 (Grim Flayer), put Nexus of Fate into the graveyard and keep two cards on top. Nexus shuffles itself into the library instead, and the kept cards are shuffled with it. They should stay on top.
   - Rule: 701.24g. NetRep answers on exactly this: Long, Oct 15, 2018 (topic 46286, citing the rules manager), and Milne, Jan 6, 2017 (topic 32312, Grim Flayer and Progenitus). Also AMJ, Oct 23, 2018, https://magicjudge.tumblr.com/post/179350279965 .
   - Code: `crates/mtg-engine/src/scry_rules.rs`, `perform`: `put_on_top` runs before `move_objects(to_graveyard)`, and that move shuffles the whole library (`actions.rs`, `LibraryPosition::Shuffled`).
   - Cards: 253 legal cards surveil; five shuffle themselves in (Nexus of Fate, Progenitus, Darksteel Colossus, Blightsteel Colossus, Legacy Weapon). The tests of 701.24g only cover permanents dying together. I found it on none of the current fix lists.
2. **The same through `dig_steps.rs`** (Rowan's Grim Search: "put up to two of them back on top ... and the rest into your graveyard"). This follows from row 91's two moves and goes away with the switch.
3. **Oath of Druids and Dragon Breath** (row 91): the trigger is most likely missed. Write the test first.
4. **The Aetherspark** can't be chosen by a creature that enters attacking (`combat.rs`, `valid_attack_target`), against 508.4c. Already queued: `docs/agents/items/engine-fixes-dec23.md`, item 5.

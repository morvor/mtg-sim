# Research round 2, agent d2: the 40 entries of decided_2.md (Dec 23, 2026)

How to read this. "Read" = the page (or the repo's data) was opened and the words copied from it; "(search)" = seen only in a web search's result. CR = `data/comprehensive-rules.txt` (Nov 6, 2026).
Rulings with a date are Wizards' (Gatherer), from Scryfall's data. CI = Cranial Insertion (weekly column by judges; https://www.cranial-insertion.com/article/NUMBER, all read). RG = RulesGuru (a question database reviewed
by judges; read in a copy of its public API another agent saved today). "Judge forum" = apps.magicjudges.org, Rules Q&A. Forge and XMage are other hobby engines, read from their public source.

Standing. The judge forum's protocol page (https://blogs.magicjudges.org/o/?p=403, read) names Scott Marshall, Nathan Long and Callum Milne: "By default, rulings made by these judges are considered to be Official, unless
those judges specifically state that the ruling they are giving is not Official." Milne has been the forum's NetRep since Sept 2014 (https://blogs.magicjudges.org/jotw/?p=4710, read), after Daniel Kitachewsky. On the rules
newsgroup the NetRep was David DeLaney (until Jan 2006), then Zoe Stephenson (signs "NetRep rec.games.trading-cards.magic.rules").

Verdicts: **36 SETTLED-KEEP, 2 LEAN-KEEP (23, 39), 1 LEAN-SWITCH (27, its extension only), 1 SETTLED-SWITCH (28, one clause only), 0 OPEN.** Besides those, the Nov 4 decision that entry 38 builds on is contradicted
(SETTLED-SWITCH). Three things the user accepted have real weight against them: 38's companion, 27's extension, 28's clause. In each, the recommendation the user accepted had missed the evidence.

---

## A. Where the evidence goes against the engine, or is thin

### 38. `linked-this-way-includes-copies` — SETTLED-KEEP for its own question; its premise: SETTLED-SWITCH, CONTRADICTS-USER (strong)
**Question.** Priority Boarding: "Whenever you roll a die, you may reveal the top card of your library. Do this only once each turn. Whenever you reveal a card with mana value less than the result this way, you may exile it. If you
do, you may play it this turn." Does a reveal made by a *copy* of the ability count as "this way"? **Engine.** Yes. Right whichever way the second sentence is modeled (Strionic Resonator's ruling; or the copy makes its own trigger).
**The premise.** On Nov 4 the user accepted the recommendation (docs/agents/items/register-fixes-1.md, item 2) to turn the second sentence from a reflexive trigger into a triggered ability of the permanent itself, linked to the first, as one of
three places where "the engine knowingly departs from a ruling". No ruling says that, and everything official says the opposite:
- **The same set's rulings.** Trigger Happy (2022-10-07): "You can't choose reflexive or delayed triggered abilities; these are triggered abilities that occur in the middle of a paragraph, usually after some kind of action or choice."
- CR 603.12: a resolving ability may "create a triggered ability that triggers “when [a player] [does or doesn't]” take that action or “when [something happens] this way.” These reflexive triggered abilities ...". The register entry behind that recommendation quoted
  this rule but stopped before "or “when [something happens] this way.”", the words that settle it. CR 113.2c: "each paragraph break in a card's text marks a separate ability", and this is one paragraph; the only one-paragraph pair the CR has is a *static* ability followed by triggered ones (603.11, 607.2h: Keranos).
- Same wording, another card: Explosion of Riches, "Whenever a card is drawn this way, ..." (2020-11-10): "Explosion of Riches's reflexive triggered ability triggers for each card drawn while it was resolving". The judge blog The Name of the Rule also calls it one (Sept 12, 2026, https://blogs.magicjudges.org/nametherule/uub-msh/, read).
- Unfinity Release Notes (https://magic.wizards.com/en/news/feature/unfinity-release-notes-2022-10-07, read) speak of one ability: "during the resolution of Priority Boarding's ability, that ability won't trigger again that turn". Forge has one ability too.
- What follows, by rulings: Savai Thundermane (2020-04-17): "You can pay {2} even if Savai Thundermane leaves the battlefield before its triggered ability resolves. The reflexive triggered ability will still trigger if you do."; the same for
  Narset of the Ancient Way's "When you discard a nonland card this way".
**So:** if Priority Boarding is destroyed, or loses its abilities, with the roll trigger on the stack, you still reveal, and you should still get to exile and play the card. The engine does nothing more (two tests pin that: `priority_boarding_does_nothing_more_if_it_left_the_battlefield_before_the_reveal`,
`priority_boarding_doesnt_trigger_if_it_lost_its_abilities_before_the_reveal`). Before Nov 4 it was a reflexive trigger but already stopped once the enchantment had left, so neither version is right. Nothing found on the other side. One card.

### 27. `counter-choice-excludes-what-cant-have-them` — the decision itself SETTLED-KEEP; its extension to "choose X, then put counters on it" LEAN-SWITCH, CONTRADICTS-USER (medium to strong, on the extension only)
**Question.** (a) "Put a +1/+1 counter on a creature you control": may you pick Melira's Keepers, which can't have counters? (b) Bolster: "Choose a creature you control with the least toughness .... Put N +1/+1 counters on that creature." May the chosen one be the Keepers?
**Engine (user, Nov 20: "Accept and fix").** No to both; (b) covers bolster, Eye of Doom ("chooses a nonland permanent and puts a doom counter on it") and Mikey & Mona.
- **(a) is right**: Agitator Ant's ruling; RG 682 (Phylactery Lich, "put a phylactery counter on an artifact you control", can't use Tatterkite); the general answers under 21. Promise of Loyalty ("puts a vow counter on a creature they control and sacrifices the rest") is of this kind.
- **(b): Wizards' rulings separate the two wordings.** Three months apart, both on random choices:
  - Two steps. Metzali, Tower of Triumph, "Choose a creature at random that attacked this turn. Destroy that creature." (2018-01-19): "**A creature with indestructible can be chosen at random. It won't be destroyed.**"
  - One step. Haphazard Bombardment, "destroy one of those permanents at random" (2018-04-27): "select the permanent destroyed at random from among the permanents with aim counters that don't have indestructible."
  - Chaos Defiler (2022-10-07) has both steps on one card: indestructible permanents may be chosen first ("If you choose one or more permanents with indestructible ..."), and only the "Destroy one of them" step leaves them out.
- Judges say the same. Zoe Stephenson, NetRep, Apr 8, 2007, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/SMuTzwvvWJQ (read), on Porphyry Nodes reworded to "choose the creature with the least power. ... Destroy the chosen creature": "it would be fine to
  choose the Stuffy Doll. With this altered version of the card, the only criteria for the choice is that the creature is one that has the least power." Eli Shiffrin (later Wizards' Rules Manager), CI 1226, Mar 10, 2014: "you're not just instructed to choose a creature and then
  destroy the chosen creature. You're instructed to choose a creature to destroy."
- **The CR writes the two families apart too.** Blight is one step ("put N -1/-1 counters on a creature you control", 701.68a) and can't be chosen when no creature can take the counters (701.68b). Amass has bolster's two steps ("Choose an Army creature you control. Put N +1/+1 counters on that creature.") and "the
  amassed Army" is "the creature you chose, whether or not it received counters" (701.47c).
- **For the engine's (b):** bolster's rulings are worded the one-step way ("you choose the creature to put the counters on", Optimus Prime, 2022-10-14), and Forge narrows Eye of Doom. But Forge exempts bolster on purpose (`SkipReceiveCounters`, CountersPutEffect.java), and XMage narrows
  neither. No source names bolster or Eye of Doom with something that can't have counters (judge forum, CI, judge blogs, RG, newsgroup, web searched).
- **The engine isn't consistent with itself:** amass, Metzali, Imperial Edict and Highcliff Felidar (all two-step) aren't narrowed; bolster and Eye of Doom are.
- **What changes:** Optimus Prime, Autobot Leader ("bolster 2. The chosen creature gains trample until end of turn. ...") with Melira's Keepers as the only creature with the least toughness: the Keepers should be chosen and gain trample; the engine chooses nothing. Eye of Doom under
  Solemnity (no counters on artifacts, creatures, enchantments or lands), your planeswalker the only one in play: you may choose an artifact, and no counter goes anywhere; the engine makes you choose the planeswalker. Eye of Doom and Mikey & Mona ("chooses ... and puts") are a little weaker than bolster, being one sentence.

### 28. `impossible-choice-options-not-offered` — main reading SETTLED-KEEP; "partly possible" SETTLED-SWITCH for a single action that can't be done in full, CONTRADICTS-USER (strong; no card is affected today)
**Question.** "Discard a card or sacrifice a permanent" (Eumidian Wastewaker) with an empty hand: may you choose to discard? And an option you could do only in part, "discard two cards" with one card in hand?
**Engine (user, Nov 20: "Sure, this works.").** An option that can't be done at all isn't offered; one that can be done in part is offered and does as much as it can (609.3).
- **Main reading: confirmed many times.** Tergrid's Lantern (2021-02-05): "They can't choose to sacrifice a nonland permanent if they don't control any, nor can they choose to discard a card if they have none in hand."; riot (2019-01-25): "If a
  creature entering the battlefield has riot but can't have a +1/+1 counter put onto it, it gains haste."; Plague Boiler (2005-10-01): "You can't choose to remove a counter if there isn't one there."; Milne, Oct 22, 2017, https://apps.magicjudges.org/forum/topic/39158/ (read): "you cannot choose an option that's illegal or impossible."
- **One action, only partly possible: the CR and the rulings say it can't be chosen.**
  - CR 701.17b (mill): "If given the choice to do so, they can't choose to take that action. If instructed to do so, they mill as many as possible." CR 121.2b (draws): "Instructions to draw multiple cards may still be partially carried out. However, if an
    effect offers the player a choice to draw multiple cards, the affected player can't choose to do so."
  - Remorseless Punishment (2016-01-22): "The player can't choose to discard two cards unless they have at least two cards in hand."; Phantasmagorian (2013-07-01): "A player can't choose to discard unless they actually have three cards in their hand."; Brain Gorgers (already in the entry).
  - Milne, May 4, 2019, https://apps.magicjudges.org/forum/topic/49953/ (read), on Mask of Memory under Narset (one draw a turn): "drawing two cards is impossible, so your opponent is forced to choose “Do nothing”."; RG 6742 (Isaac King) the same.
- **An option made of two different actions, one of them impossible: the judges disagree, so the user's reading can stand there.** Carsten Haese, CI 1392, Sept 8, 2014 (in the comments, on "you may untap that creature and remove it from combat" when it's already untapped): "For a cost, impossible+possible equals
  impossible. For an effect, impossible+possible equals possible." Another commenter cites an official mailing-list answer the other way (Knollspine Dragon when you can't draw), which Haese says "has been reversed at least once"; Shiffrin passed it "up the chain", and I found no published result.
- **So:** a discard or sacrifice of N should count as impossible with fewer than N to give. The engine already uses that standard for "you may" and "unless" choices (`draw_rules::can_choose`), Remorseless Punishment included; only `impossible_options.rs` differs. That card is the only one in the Oracle texts with such an option in a
  resolving choice, so the change affects no card now.

### 39. `mandatory-loop-detection` — LEAN-KEEP (what it does is right, one half is missing); not against the user (the loops work is postponed: D4, Nov 10)
**Question.** When is a repeating game a draw, and must a player break the loop? Example: three Faceless Devourers exile one another forever. **Engine.** A state that comes up three times while players only pass is a draw; no one is forced to use an instant; a choice of different targets or
orders stops the count, and such a loop then runs to the action limit and is scored a draw.
- **Right:** Long, Oct 16, 2014, https://apps.magicjudges.org/forum/topic/13307/ (read): "they are not forced to do so to end the loop. If they want to have the game end in a draw, that's fine."; rulings on Faceless Devourer (2021-03-19), Oblivion Ring (2007-10-01), Faceless Butcher
  (2022-12-08), Sanguine Bond (2021-03-19); tournament rules 4.4 (https://blogs.magicjudges.org/rules/mtr4-4/, read): "If all players choose to take no action, the game is a draw."
- **Missing: a player whose own choice keeps the loop going must in the end choose differently, and there's no draw.** Many answers, none against:
  - Kitachewsky, L3, Rules NetRep, Feb 16, 2013, https://apps.magicjudges.org/forum/topic/2903/ (read), on Helm of Obedience + Rest in Peace against a library of one Progenitus: "Player B is forced to make another choice and to ultimately exile Progenitus." CI 234 (Aaron Stevenson, June 22, 2009) the same with Leyline of the Void.
  - Rules Tips Blog, Daniel Clarke, Jan 24, 2017, https://blogs.magicjudges.org/rulestips/2017/01/going-infinite-week-when-and-why-you-need-to-make-a-different-choice/ (read): "Since there is another choice that will allow the game to advance ..., they must eventually make that choice". CI 4362 (Haese, Feb 24, 2025): "you'll have to stop the loop at some point because the loop is driven by a choice you make."
  - Isaac King (judge), https://outsidetheasylum.blog/strange-loops/ (read, undated): "You're never required to take an action that you don't want to take, but you are required to change your choice if doing so would end a loop." Wizards' ruling on Amalia + Wildgrowth Walker, Dec 2023, as reported
    (https://mtgrocks.com/mtg-ruling-may-cause-problematic-turn-three-combo-to-self-destruct/, read): "They cannot choose to keep a card on top via Explore over and over."
  - The entry's own Why says as much ("a player can be made to choose the target or the order that ends the loop"), but nothing in the engine makes them: only priority actions are ever forbidden (733.3).
- **Also unseen: loops inside one resolution**, where no one gets priority. Two Comeuppances: Milne, June 23–24, 2015, https://apps.magicjudges.org/forum/topic/19101/ (read): "There's no escape from the loop, so the game's a draw." See bug 5. (Painter's Servant + Grindstone against two Blightsteel Colossi was
  the classic one, "a draw" in CI 406, 2012, and the Rules Tips post above; the card's wording has changed since, see E.)
- **Reason.** Sound as far as it goes; hand the gaps to the loops item.

### 23. `number-guess-range` — LEAN-KEEP; CONTRADICTS-USER only very weakly (one hobby engine)
**Question.** The Toymaker's Trap: "secretly choose a number between 1 and 5 that hasn't been chosen. If you do, an opponent guesses which number you chose, ... If they guessed wrong, they lose life equal to the number they guessed". May the opponent guess 1 when 1 was used on an earlier turn, losing only 1 life?
**Engine (user, Nov 5).** Yes, any of 1 to 5. No official answer exists: the card has two rulings (both already in the register), the Doctor Who release notes have no more, and the judge forum, CI, RG and Stack Exchange have nothing.
- For: "that hasn't been chosen" limits only the chooser. A guess that can't be right is still a guess: Gollum, Scheming Guide (2023-06-16): "your opponent's guess will not be right no matter what they guess". When Wizards wants no repeated guesses it says so: Hangman, "Each letter can be guessed only once."
  MTG Salvation (https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/831094-the-toymakers-trap, search; one forum member) has the opponent knowingly guess wrong on the fifth try. XMage offers all of 1–5 (TheToymakersTrap.java).
- Against: Forge offers the guesser only the numbers still unused (ChooseNumberEffect.java; its comment wants "chooser and guesser get same choices").

---

## B. Rules entries: SETTLED-KEEP

### 21. `chosen-permanents-to-destroy-can-be-destroyed` (user, Nov 20) — SETTLED-KEEP; the entry's doubt can go
**Question.** "Destroy the creature with the least power ... you choose one of them" (Porphyry Nodes): may you choose the indestructible one of two tied creatures? **Engine.** No, on any card with such a choice.
- Official and general: Long, Sept 18, 2013, https://apps.magicjudges.org/forum/topic/5923/ (read): "you can't choose an illegal or impossible option ..., and destroying an indestructible creature is an impossible action."; Milne, Apr 24, 2018, https://apps.magicjudges.org/forum/topic/42765/ (read): "This interaction is
  indeed the result of applying 608.2d." and "Not being able to choose an impossible option happens even when that choice is being made randomly".
- Another card: Krenko's Buzzcrusher and Darksteel Citadel, Nathan Long, CI 4229, May 13, 2024: "you can't choose to destroy something that's indestructible". Porphyry Nodes and Drop of Honey in seven more CI columns (111, 114, 194, 702, 1144, 1226, 2598), 2007 to 2018, all the same.
- The limit is the two-step wording (Metzali's ruling, see 27): Imperial Edict's "chooses a creature they control. Destroy that creature." is rightly not narrowed. Worth writing into the entry. See bug 3 for the random case.

### 20. `player-destroys-chosen-permanents` — SETTLED-KEEP
Burning of Xinye: each player picks lands they control to destroy, never indestructible ones. Its ruling (2013-07-01): "Neither of you can choose to destroy a land with indestructible."; the same principle as 21.

### 18, 19. `opponents-choice-untargeted`, `controller-picks-the-choosing-opponent` (user, Nov 19) — SETTLED-KEEP
**Question.** "An opponent chooses ..." in multiplayer (Demonic Hordes, Burning-Rune Demon): who picks the opponent? **Engine.** The controller.
- The general rule in words, Haese, CI 1521, Feb 2, 2015: "When an ability ask that “an opponent” do something without specifying anything further, the controller of the ability chooses which opponent should do this thing." Charlotte Sable, CI 2953, Mar 11, 2019, on Fact or Fiction: "You get to choose an opponent when the spell resolves."
  Long, Mar 11, 2014, https://apps.magicjudges.org/forum/topic/8875/ (read), Mausoleum Turnkey: "The controller of the Turnkey's triggered ability will choose an opponent, and that opponent will choose a target".
- Rulings not yet in the entry: Null Chamber (2013-04-15) "You choose which opponent makes the choice."; Truth or Tale (2006-09-25) "An opponent of your choice chooses one of those piles."; Tasigur (2018-12-07) "You choose an opponent as the ability resolves and that player chooses a nonland card". I went through the 245 ruling
  texts about picking an opponent: none says otherwise. Turn order as the default is an engine policy.

### 22. `toymakers-trap-every-number-chosen` — SETTLED-KEEP
After all five numbers are used, nothing happens. CR 118.12 with its Standstill example; Demonic Pact (2015-06-22), all modes used: "the ability is simply removed from the stack with no effect"; MTG Salvation 831094 (search): "none of the rest of it happens"; Forge and XMage do the same.

### 24. `backdraft-controller-chooses-the-spell` — SETTLED-KEEP
"half the damage dealt by one of those sorcery spells": the controller picks the spell (608.2c–d); a spell that dealt no damage counts. No ruling exists. D'Angelo's Legends rulings summary, Dec 1994 (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/uYRJ7xOjkmc, read): "Can be used even if the spell does no damage."
Forge has the controller choose both.

### 25. `permission-choice-always-asked` (user, Nov 20) — SETTLED-KEEP
Muldrotha and Karador (2020-11-10): "you must announce which permission you're using"; 23 escape cards (2020-01-24): "If a card has multiple abilities giving you permission to cast it, such as two escape abilities or an escape ability and a flashback ability, you choose which one to apply. The others have no effect." The
escape ruling isn't in the entry and covers the card's own permissions too. Default answer: an engine policy.

### 26. `cast-if-able-mana-abilities-default` (user, Nov 19) — SETTLED-KEEP
Wild Evocation (2010-08-15) gives the player the choice, and CR 118.3c ("Activating mana abilities is not mandatory, even if paying a cost is.") is the rule behind it; RG 153 and 5743 cite it for this very card (mana already in the pool must be spent; "they would not be required to tap lands"). Add it to the entry. Which answer is the default is an engine policy.

### 32. `one-of-each-quality-may-repeat-an-object` (row 112) — SETTLED-KEEP, the exact card answered
Noxious Vapors, "chooses one card of each color": may one blue-black card be both? **Engine.** Yes.
- DeLaney, NetRep, Mar 14, 2001, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/gpPQvfI-2J0 (read), on this card and Cavern Harpy: "you may choose it as your blue card, and you may choose it as your black card. If it's your -only- black card, you have to choose it for 'black', and can also choose it for
  'blue' if you -want- to discard your other blue cards". Milne, Sept 28, 2016, https://apps.magicjudges.org/forum/topic/30255/ (read): "Distended Mindbender doesn't say that the cards you choose have to be different, so Aaron may choose Breaking // Entering twice". Forge and XMage agree.
- Rulings that sound contrary (Structural Collapse, 2013-01-24; Nature Demands an Offering, 2010-06-15; Linessa, 2007-05-01) are about sacrificing or moving an artifact *and* a land, where one object can't be moved twice; nothing is used up by choosing what to keep.

### 34. `dice-highest-result-ties` — SETTLED-KEEP
Chaos Dragon: an opponent tied with you for the highest roll "had the highest result". Its ruling (2021-07-23) frees the Dragon only "If you had a higher result than all of your opponents"; the text's "one or more opponents had the highest result" already supposes ties; Wheel of Misfortune (2020-11-10) treats three 7s as all
the highest number. Forge does the same.

### 35. `next-roll-extra-die-same-roll` (user, Nov 4) — SETTLED-KEEP that both effects use up one roll; the fixed order CONTRADICTS-USER very weakly (no difference in outcome found)
Two Bamboozling Beebles waiting for one player's next roll: both apply to it. The best parallel, same "The next time ..." template: Mystic Reflection (2021-02-05): "If more than one Mystic Reflection applies to the same permanent entering the battlefield, the controller of that permanent chooses the order of those copy effects."
Barbarian Class (2021-07-23) adds up the same way; Forge applies all to one roll. That ruling and 616.1 also give the *order* to the affected player (the roller), where the engine uses a fixed one; the entry says so itself.

### 37. `die-result-exchange-after-modifiers` (user, Nov 4) — SETTLED-KEEP
Vedalken Squirrel-Whacker exchanges "one result" with its base power. Unfinity Release Notes (read, address under 38): "Anything that references the “result” of a die roll is looking for the result after these modifications." So the exchange comes after rerolls and +1s. Forge (RollDiceEffect.java) does the same, natural value unchanged, one
exchange per Squirrel-Whacker.

### 40. `growing-loops-run-to-the-limit` (user, Oct 21) — SETTLED-KEEP: a draw, and the exact loop is answered
- CI 4142, Justin Hovdenes, Dec 4, 2023, three players with a Charismatic Conqueror each: "This will go on ad infinitum, unless one player has a way to break the infinite chain .... If there is no way to break the chain, then the game ends in draw."
- Official, on loops that grow: Scalelord Reckoner (2017-08-25; the stack grows): "the game will immediately end in a draw"; Arcbond (2014-11-24). Also CI 4209 (Nathan Long, Apr 1, 2024, Amalia past 20 power), 3971 (Hovdenes, 2023, life totals grow) and 167 (2008); Isaac King on Charismatic Conqueror (address under 39): "He can let the game be a draw."
- Reaching the draw only at the action limit is a speed problem, not a rules one.

---

## C. Engine policies and limits with no rules question behind them: SETTLED-KEEP (nothing found against any)
- 1 `default-numbers`, 2 `default-order-as-listed`, 3 `simultaneous-entries-listed-by-owner-then-creation`, 4 `default-combat-declarations`, 5 `default-damage-assignment`, 6 `default-alternative-damage-assignment-declined`, 7 `default-scry-surveil`, 8 `default-division`: what happens when an agent gives no answer; every default is a legal choice.
- 9 `default-card-name` (deviation, fallback only): a real name is required ("you must choose an existing (unmodified) card name that appears on a printed card", Unfinity Release Notes); naming nothing happens only after an invalid answer.
- 10 `test-harness-defaults`, 11 `external-agent-invalid-answers`, 12 `hidden-information`, 13 `seeded-randomness`, 14 `ability-ids-depend-on-the-process`, 16 `deck-order-ids-before-shuffle`: tooling.
- 15 `unbounded-number-ceiling` (deviation): Isaac King, https://outsidetheasylum.blog/using-rule-1071c-to-steal-us-government-secrets/ (read): "Magic doesn't have any upper limit on the numbers it uses". It shows only when everyone wants the highest number (Wheel of Misfortune with Platinum Emperions): all would tie at 1,000,000.
- 17 `draft-three-colors-default`, 36 `canal-dredger-default-recipient`: a draft without agents; the rulings leave both choices to the players, and the program can set them.
- 29 `questions-only-for-a-choice`, 30 `replacement-question-names-the-card-as-it-is`: how the engine asks.
- 31 `power-value-capped` (row 52, deviation): Mathemagics has no ruling, no entry in the Secrets of Strixhaven release notes, no judge answer. 65,536 draws empty any library.
- 33 `life-totals-and-life-stakes-bounded` (row 111, deviation): an engine limit; nothing found.

---

## D. Suspected engine bugs (from reading code and tests; nothing was run)
1. **Priority Boarding** (`kw/revealed_this_way.rs`, `attractions_5.rs`): the exile-and-play trigger is lost if the enchantment has left or lost its abilities (38).
2. **Bolster and stored counter choices** (`kwa/bolster_adapt.rs`, `kw/counter_choice.rs`): narrowed, unlike amass, Metzali and Imperial Edict (27); visible with Optimus Prime, Autobot Leader and with Eye of Doom under Solemnity. This one is the user's decision, so it needs their word.
3. **Wild Swing and Capricious Efreet** ("Destroy one of them at random") can pick an indestructible permanent: `choice_grammar_random.rs`, `one_of_them_at_random`, leaves them out only for the words "one of them chosen at random" (Chaos Defiler). Against it: the Haphazard Bombardment and Chaos Defiler rulings and Milne
   (21, 27). For it: one old answer on this very card (Brian Paskoff, CI 243, Aug 31, 2009): "if the Darksteel Ingot's number comes up, it won't be destroyed." The official answers are later and general, so I'd change it.
4. **`impossible_options.rs`** offers "discard two cards" to a player with one (28); no card today.
5. **Two Comeuppances in effect, one on each side:** each sends the other's damage back at once, inside one resolution. `deal_damage_batch` → `run_post_replacement_effects` → `deal_damage_batch` recurses without a bound, so the likely result is a stack overflow (a crash of the whole process) instead of the draw Milne
   describes. The engine's own test `two_channel_harms_loop_until_a_player_declines` shows the same chain applying again each time; Channel Harm with two players who always say yes has the same problem. Neither `settle-loop-is-a-draw` nor `replacement-chain-step-bound` covers it.
6. **A loop kept going by one player's target, order or replacement choice** is never broken by making that player choose differently; it ends as a draw at the action limit (39).

## E. For entries outside this list
- `kept-for-counters-none-able-all-sacrificed` (row 9, Promise of Loyalty): the Metzali / Haphazard Bombardment pair gives official ground for the brief's argument. Its text is the one-step kind, so "keep" gets stronger.
- Any other entry on "choose X, then do Y to it": Metzali's ruling (2018-01-19) is the official statement that Y being impossible doesn't limit the choice of X.
- A question I met and didn't settle: Grindstone mills a Blightsteel Colossus, which is shuffled back into the library. Does the process go on? The engine says no (`Game::mill` counts only cards found in a public zone, after 701.17c), so the old draw against two Colossi can't happen. Judges said yes from 2008 to 2019 (CI 193, 406; CI 3067,
  July 22, 2019: "Since Nexus of Fate was revealed, the game can check whether it and the other card share a color"). Those answers are older than "mill" as a keyword (2020) and "were milled this way"; I found none since.
- `repeat_process.rs` stops any "repeat this process" after 1,000 passes (`MAX_PASSES`, "a stand-in for the shortcut the players would agree on"). I didn't find that limit in the register.

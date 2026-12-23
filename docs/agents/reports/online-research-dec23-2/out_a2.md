# Round 2 research, agent a2: rows 7, 9, 14, 15, 18, 19, 36, 38 (Grip of Chaos), 90, 96, 109

Dec 23, 2026. Every page cited was read directly unless it is marked (search). What the engine does comes from reading its
code; nothing was run or changed. CR = data/comprehensive-rules.txt (Nov 6, 2026).

Short names: **GG** = https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/ followed by the thread id (the old rules
newsgroup). **NetRep** = the person Wizards appointed to answer rules questions there, later on the judge forum. **AMJ** = Ask a
Magic Judge (Tumblr), run by judges but not official. **RulesGuru** = a judges' practice site (it fills in card names at random).

| Row | Verdict | Against something the user decided? |
|---|---|---|
| 7 Camouflage | SETTLED-SWITCH for menace; LEAN (low to medium) on "too many blockers" | no |
| 9 Promise of Loyalty | LEAN-KEEP | no |
| 14 permanents that leave during an entry | SETTLED-SWITCH | no for the user's answer; weakly for examples written into that entry |
| 15 Yedora and Grafdigger's Cage | SETTLED-SWITCH | no |
| 18 Sacred Boon, Scars of the Veteran | SETTLED-KEEP; LEAN-SWITCH for Scars' "if it's a creature" | no |
| 19 Ogre Enforcer | SETTLED-SWITCH | no |
| 36 Johan | SETTLED-KEEP | no |
| 38 Psychic Battle with Grip of Chaos | LEAN-SWITCH (the row's main reading: SETTLED-KEEP) | no |
| 90 "enters tapped" with Heart of Yavimaya | LEAN-SWITCH in part | no |
| 96 order of cost reductions | LEAN-SWITCH | no |
| 109 Volrath's Shapeshifter | LEAN-SWITCH | **yes, fairly strongly** |

---

## 7. `camouflage-piles-judged-creature-by-creature`

**Question.** Camouflage assigns the defender's piles at random. One lone creature lands in front of Boggart Brute (menace). Does it
block?

**Engine.** Yes: each creature is judged alone, so menace is ignored. Two creatures can also both block Charging Rhino ("can't be
blocked by more than one creature").

**Evidence that it doesn't block**
- Tom Wylie, NetRep, Dec 5, 1994, GG M01z7msFVI4. The exact case: Goblin War Drums (today "Creatures you control have menace") with
  Camouflage, only one able blocker left in a pile. "That block would be nullfied since it turns out to be illegal; the attacker
  would sail on through. I'll double check that, too." No later correction found.
- The printed card (quoted in GG siFz9VVJTSc): "If this results in impossible blocks, such as non-flying creatures blocking flying
  creatures, illegal blockers cannot block this turn."
- Paul Barclay, Rules Manager at Wizards. May 20, 2002, the Oracle text before the piles wording (GG -JMVXcOf5PU): "Creatures blocked
  only by illegal blockers become unblocked. Remove all illegal blockers from combat." October 2002, on introducing the piles wording (GG
  ENFWoPB3M1U): "Camouflage's new wording produces the same results as its old wording, without the need for turning creatures face
  down." So the piles weren't meant to let illegal blockers block.
- AMJ, Mar 14, 2016 (https://magicjudge.tumblr.com/post/141044338790/how-does-camouflage-interact-with-mechanics-like): "if a pile is
  assigned to a creature with Menace and that pile contains less than two creatures that can otherwise legally block it, it won't be
  blocked by any of them."
- Stack Exchange 32921, Nov 2016 (no accepted answer). The question itself uses Charging Rhino and Boggart Brute. No answer lets the
  lone creature block. ikegami (+9): "restrictions are still in effect". murgatroid99 (+5) quotes the same judge blog: "Neither creature
  is blocked because neither set of blockers is legal."
- Tapped Out, July 2019 (https://tappedout.net/mtg-questions/gorm-the-great-raving-dead-camouflage/). Accepted answer, Kogarashi:
  "Flying, Intimidate, Shadow, etc. all restrict whether a creature can block its randomly assigned attacker because they're evasion
  abilities. So is Menace." Rhadamanthus had argued the engine's view, then wrote "I'll retract what I said about menace earlier and
  leave it for more official sources to decide".
- CR 702.111a: "Menace is an evasion ability", as flying is, and the engine does apply flying to the piles. Forge also blocks with nobody.

**Evidence for the engine.** The words "each creature in a pile that can block"; XMage judges each creature alone. No ruling on
Gatherer (checked Dec 2026), nothing on the judge forum or Cranial Insertion.

**Too many blockers (Charging Rhino with a pile of two): LEAN, low to medium, to "the defending player picks one".** Three of the
Stack Exchange answers and Forge say so. The only judge answer (AMJ) says nobody blocks. Nobody but one downvoted answer lets both block.

**Verdict: SETTLED-SWITCH** for a pile too small for menace: it blocks nothing. The one official answer, the card's history and every
judge answer agree. Contradicts the user: no; it matches the Dec 23 answer on row 6 (menace counts for General Jarkeld).

---

## 9. `kept-for-counters-none-able-all-sacrificed`

**Question.** Under Solemnity nothing can get counters. Promise of Loyalty resolves: "Each player puts a vow counter on a creature
they control and sacrifices the rest." Does each player keep one creature, or lose them all?

**Engine.** They lose them all: no creature can get the counter, so none is chosen.

**Searched.** Promise of Loyalty with Solemnity and Melira's Keepers on Stack Exchange, the judge forum, AMJ and the web: no answer
anywhere. Gatherer still has only the three rulings of 2021-04-16.
- **For the engine.** Promise's own ruling (2021-04-16): each player "must put a vow counter on a creature they control if able. They
  can't choose to opt out and sacrifice all of their creatures." It treats not putting the counter and losing every creature as the
  same thing. Agitator Ant (2020-04-17): "If a creature can't have +1/+1 counters put on it, its controller can't choose it".
- **Against.** CR 701.47c (amass) speaks of "the creature you chose, whether or not it received counters". Forge and XMage keep the
  chosen creature. A forum answer on Vorinclex, Monstrous Raider (search,
  https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/823698-vow-of-vorinclex) keeps it too, but there the counter is
  replaced, not impossible, and the engine agrees on that case.

**Verdict: LEAN-KEEP** (medium): the closest rulings say a creature that can't have the counter can't be chosen, and then "the rest" is
every creature. Contradicts the user: no; it follows the Nov 20 answer.

---

## 14. `entry-effects-of-a-leaving-source`

**Question.** You cast Thromok the Insatiable and devour Corpsejack Menace (doubles +1/+1 counters). Does Thromok get one counter or
two? In general: while a permanent's entry is being worked out, is something that one effect sacrifices or returns already gone?

**Engine.** Partly gone. An effect that already applied still applies after its source has left (so Rescuer Sphinx returning Grumgully
still gets Grumgully's counter, which is right). But devour's sacrifices happen before the counters are worked out, and "as this
enters, sacrifice or return ..." cards (Rescuer Sphinx, Shimatsu) act at once. So the engine gives Thromok one counter.

**Evidence that everything is still there until the permanent enters**
- Callum Milne, NetRep, Jan 6, 2017 (https://apps.magicjudges.org/forum/topic/31843/): "to "apply" a replacement effect is not to
  perform the actions it describes, but instead to modify the set of instructions you're about to carry out."
- Daniel Kitachewsky (NetRep) and James Do Hung Lee, Dec 31, 2013 (https://blogs.magicjudges.org/articles/2013/12/31/enter-the-arena/),
  the article Milne calls correct. Erebos devours two of your three Agents of the Fates: "at this point we only choose what's going to
  happen, so the three Agents are still on the battlefield".
- The exact example: Andrew Villarrubia (judge), Jan 27, 2022
  (https://www.quietspeculation.com/2022/01/replacement-effects-and-how-to-apply-them/): "Two. First, we choose to apply Thromok's
  replacement effect -- but it doesn't sacrifice the creature yet because it hasn't entered the battlefield."
- Isaac King (judge), https://outsidetheasylum.blog/replacement-effect-lookahead/, Gorger Wurm devouring Conclave Mentor: "Two. ... That
  hasn't actually happened yet though". RulesGuru 607 and 227 say the same.
- Official rulings. Devour cards (2008-10-01): "All creatures devoured this way are sacrificed at the same time." Rhythm of the Wild
  (2019-05-03): its source leaves "at the same time that a nontoken creature enters". Diregraf Colossus (2016-04-08): it counts itself
  and another Zombie entering from your graveyard with it, so counts look at the game before anything moves.
- CR 400.6: replacement effects "are applied to that event ... Then the event moves the object."

**Evidence for the engine.** Tapped Out, Mar 25, 2020, accepted (https://tappedout.net/mtg-questions/corpsejack-menace-and-devour/): no
doubling, because "it's no longer on the battlefield for its ability to function at the appropriate time". It cites 604.7 and doesn't deal
with the point above. Two 2004 rulings say "before" (Shimatsu: "You sacrifice the permanents before Shimatsu enters"; Wood Elemental:
"right before it enters").

**Limit.** Something can still be used only once. Two Thieves of Blood: one gets the counters (ruling 2015-11-04).

**Verdict: SETTLED-SWITCH**: work out the whole entry with every permanent still there; sacrifices and returns happen as it enters.

**Contradicts the user:** not the answer given on Nov 20 (effects apply whatever happens to their source); this supports it and explains
it. It goes weakly against examples the project wrote into that entry (`simultaneous-entries-ordered-by-controller`): a Thief of Blood
shrinking Master Biomancer before Biomancer's effect counts its power, and orders that matter only because one entering permanent sees
what another already changed (Ixidron with Clone, Sutured Ghoul with Golgari Grave-Troll). No source names those pairs.

---

## 15. `face-down-entry-checked-as-the-face-down-card`

**Question.** Grafdigger's Cage says creature cards in graveyards can't enter the battlefield. Your Grizzly Bears dies. Can Yedora
return it face down as a Forest land?

**Engine.** Yes: it checks the face-down Forest, not the creature card in the graveyard.

**Evidence that it can't**
- Wizards, Rivals of Ixalan Oracle changes, Jan 11, 2018. Wizards' page is gone (404); I read the passage as Isaac King (judge) quotes it
  at https://outsidetheasylum.blog/grafdiggers-cage-and-grist/ : "Grafdigger's Cage has had some confusion throughout the past as to
  exactly how it interacts with manifest or the sundry other effects that make things creatures but only after they've changed zones.
  ... if the card in the old zone is a creature card, it can't move. It doesn't matter what it would look like on the battlefield—this
  effect applies to creature cards in the old zone."
- Rulings on the Cage (2019-07-12) and Kunoros: "Look at the card as it exists in your graveyard to determine whether it can enter the
  battlefield."
- King answers the best rules argument for the engine (614.17d): "creature card" in a named zone (109.2a) is "not subject to the
  lookahead in 614.17d".
- The exact question with Yedora (search, https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/830985-question-about-yedora-grave-gardener-and-graveyard):
  no, for the Cage and Weathered Runestone. No official answer names Yedora.

**Evidence for the engine.** CR 708.3 (turned face down "before they enter"), and the ruling that manifesting is impossible under the
Cage. The manifest ruling has its own reason: 701.40a makes the card a creature card first, then puts it onto the battlefield.

**Verdict: SETTLED-SWITCH**: Wizards said what this sentence of the Cage checks, and it's the card in the graveyard. Contradicts the
user: no.

**It also works the other way, less surely** (the manifest ruling pulls against it): Magar's instant or sorcery card, or Yarus returning
a card that isn't a creature card, should get past the Cage. The engine stops both.

---

## 18. `delayed-counters-for-damage-prevented-this-way`

**Question.** Sacred Boon prevents 3 damage to a creature in two separate bits. At the end step, how many triggers put the +0/+1
counters, and when are they counted?

**Engine.** One trigger, set up as the spell resolves, that counts everything prevented by the time it resolves.

**Evidence.** David DeLaney, NetRep, Apr 12, 2003, on Scars of the Veteran (GG f1L368X_QIg): the trigger is "set up when the spell
resolves, not later when the damage is prevented", and "it only gets counters for the damage prevented up through the time the delayed
triggered ability _resolves_." In a summary for January 2001 (GG eQNY79jtXp4) DeLaney also read Sacred Boon's wording as "-one- delayed
triggered ability".

**Verdict: SETTLED-KEEP** for that. Contradicts the user: no.

**Scars' "If it's a creature": LEAN-SWITCH, strong.** The engine checks it at the end step; it should be checked as the spell resolves.
Dragon Whelp has the same sentence pattern ("If [condition], [do something] at the beginning of the next end step"), and its ruling
(2022-09-09) checks the "if" as each ability resolves: the first three activations "will do nothing other than give it +1/+0", and five
activations make "two different delayed triggered abilities". CR 608.2c agrees. It matters only for something that is a creature at
one time and not the other, such as Jade Statue. Forge checks at the end step. Neither card has rulings.

---

## 19. `single-source-lethal-damage-from-this-turns-damage`

**Question.** Ogre Enforcer (4/4) dies to damage only if "lethal damage dealt by a single source is marked on it". A creature with wither
deals it 2 (it's now 2/2), then two others deal 1 each. Is it destroyed?

**Engine.** Yes, wrongly: it adds up all damage each source dealt this turn, including wither damage, which is never marked. It also
still counts damage from before a regeneration.

**Evidence**
- The card says "marked". CR 702.80a: wither damage "isn't marked on that creature" (702.90c says the same of infect). CR 120.6: marked
  damage "is removed when it regenerates".
- One source's damage over a turn does add up. Stack Exchange 45032, Feb 7, 2019, accepted: "it's a single source dealing 4 damage and
  the Ogre dies". AMJ, May 15, 2013 (https://magicjudge.tumblr.com/post/50448933962): "The creature with double strike is the same source
  of damage, even if the damage wasn't all dealt at once."
- Nothing found on wither or regeneration with this card. The earlier report's rarityguide.com quote couldn't be checked, because the
  site no longer answers, so it stays marked (search).

**Verdict: SETTLED-SWITCH** to an exact count of marked damage per source: the card and the rules both say what counts. Contradicts the
user: no.

---

## 36. `rule-condition-source-left-battlefield`

**Question.** Johan makes attacking not tap your creatures "if Johan is untapped". Johan is destroyed before attackers are declared. Do
attackers tap?

**Engine.** Yes.

**Evidence.** CR 110.5d: "cards not on the battlefield are neither tapped nor untapped". Official rulings treat a source that left as no
longer tapped for a continuing effect: Old Man of the Sea (2004-10-04: "This is because it is no longer tapped"), Vedalken Shackles
(2004-12-01: "it's no longer tapped, so the control-changing effect ends"), Entrancing Lyre (2020-01-24). DeLaney, Oct 2002 (GG
ENFWoPB3M1U), confirms that Johan's condition keeps being checked. Forge needs Johan present and untapped.

**Verdict: SETTLED-KEEP**: a card that isn't on the battlefield isn't untapped, so the condition fails. Contradicts the user: no.

---

## 38. `choosing-targets-includes-changing-them` (Grip of Chaos)

**Question.** Psychic Battle triggers "whenever a player chooses one or more targets". Grip of Chaos reselects a spell's target at random.
Does that trigger Psychic Battle?

**Engine.** No: it doesn't count a random reselection as a player's choice.

**Evidence that it does**
- Tapped Out, Dec 14, 2021, accepted, by Polaris
  (https://tappedout.net/mtg-questions/interaction-regarding-psychic-battle-grip-of-chaos/): "Grip of Chaos results in a player choosing a
  target, so it will always trigger Psychic Battle". Same answer (search) at
  https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/275529-grip-of-chaos-psychic-battle :
  "(at random, yes, but they're still choosing it)".
- Official wording puts the act on the player. Scourge FAQ (quoted Oct 29, 2003, GG UI6yEIm_YA0): "You reselect the target randomly".
  Grip's ruling (2004-10-04): "You determine the new target when this ability resolves". Random modes are the same: "you choose a mode at
  random" (Outlaws' Merriment 2019-10-04, Umaro 2025-06-06).

**Evidence for the engine.** Another Grip ruling: "it may still choose the original one" (the ability chooses). No official answer.

**Verdict: LEAN-SWITCH** (low to medium): the only two answers say yes, and official texts call a random choice the player's. Contradicts
the user: no; it matches the Dec 23 answer on row 98, where random modes are the controller's choice.

**The row's main reading (changing targets counts as choosing them): SETTLED-KEEP.** DeLaney, NetRep, July 4, 2001 (GG tu1bcOUiYQ4): "Targets
are chosen only on announcement, _or_ when a spell or ability's effect -says- to change a target".

---

## 90. `land-played-this-way-enters-tapped-is-ordered`

**Question.** Lightstall Inquisitor lets you play the exiled Heart of Yavimaya, but it "enters tapped". The Heart's own text says "sacrifice a
Forest instead. If you do, put this land onto the battlefield." Can you order the two effects so that it enters untapped?

**Engine.** Yes. If "tapped" is applied first, the Heart's effect replaces the entry with a new one that forgets it.

**Evidence that an earlier change to the entry survives**
- A copy effect survives the same "instead". Cranial Insertion, Aug 9, 2021 (https://www.cranial-insertion.com/article/3606): "After you
  apply Vesuva's replacement effect, it acquires Lotus Vale's replacement effect ... so you have to sacrifice two lands". AMJ, Mar 7, 2018
  (https://magicjudge.tumblr.com/post/171603847055): "you'll have to sacrifice two untapped lands for your Vesuva/Lotus Vale to enter the
  battlefield." AMJ, Jan 7, 2014 (https://magicjudge.tumblr.com/post/72507816486), on Phyrexian Metamorph copying Mox Diamond: "if you
  don't, the Metamorph goes to your graveyard just like Mox Diamond would."
- "Tapped" itself survives (search): Vesuva as Lotus Vale enters tapped
  (https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/826462-vesuva-and-lotus-vale), and so does Lotus Vale fetched tapped
  with Scapeshift (https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/264119-lotus-vale-tapped-into-play,
  2008, a DCI judge).
- The project's own independent replacement reference (crates/mtg-replace-ref) also keeps the land tapped.

**Evidence for the engine.** CR 614.5 and 614.6 (a replaced event never happens), and Land Equilibrium's ruling that the player orders such
effects. No answer on the Inquisitor, or on Kismet-type effects with these cards.

**Verdict: LEAN-SWITCH in part** (medium): keep the choice of order, which matters against Spelunking and Archelos, but "tapped" should
stick whichever is first. Contradicts the user: no.

**It reaches further than this row.** Mox Diamond has the same wording, so in the engine its player can dodge Manglehorn, Root Maze or Blind
Obedience. Vesuva copying Lotus Vale loses the copy.

---

## 96. `cost-reductions-in-the-cheapest-order`

**Question.** Two cost reductions give different totals depending on their order. Must the engine ask the player, or may it always take the
cheapest? Example: Hydroid Krasis with X = 5 under Morophon (Hydra) and Aang costs {0} or {2}. If an opponent has Vexing Bauble ("if no mana was
spent to cast it, counter that spell"), you want to pay {2}.

**Engine.** Always the cheapest, without asking.

**Evidence**
- CR 601.2f: "the player may apply them in any order."
- Nathan Long, NetRep, Jan 22, 2015 (https://apps.magicjudges.org/forum/topic/15603/): "The player gets to choose the order to apply the
  effects ... If, for some reason, you want to apply the Blade first, then the cost is reduced to 1".
- Stack Exchange 59199, Aug 26, 2023: "Whatever order you choose." RulesGuru 1953: the player "can either pay {1} or {0}".
- For the engine: it is a convenience policy, and the cheapest is nearly always wanted. The converge ruling (Glinting Creeper) forbids
  ignoring a reduction, but choosing an order isn't ignoring one.

**Verdict: LEAN-SWITCH** (medium): the choice is plainly the player's and can matter. Ask only when the orders give different totals, with the
cheapest as the default. Contradicts the user: no; the project's own policy `questions-only-for-a-choice` points the same way.

---

## 109. `full-text-undefined-mana-cost` — CONTRADICTS-USER

**Question.** Volrath's Shapeshifter ({1}{U}{U}) has the "full text" of the creature card on top of your graveyard. That card is Dryad Arbor: no
mana cost, green. What are the Shapeshifter's mana cost and color?

**Decided by the user, Nov 5 (engine).** It keeps {1}{U}{U} and is blue and green. **The other reading, not offered then:** no mana cost, mana
value 0, only green.

**Evidence for the other reading**
- CR 612.6: the full text "changes the text that represents its name, mana cost, color indicator, power, and toughness." CR 202.1b treats having
  no mana cost as a normal state of a card.
- DeLaney, NetRep, Aug 20, 2005 (GG vj5D4HoWbjY): it "gets all the SS's text, NONE of its own (right down to its name)". Simon Matthee, judge blog,
  Aug 20, 2026 (https://blogs.magicjudges.org/nametherule/intrinsic-abilities/): "it overwrites almost all the object's characteristic values".
- **Where the ruling behind the decision comes from (new).** It is Paul Barclay's, Feb 27, 1998, quoted that April (GG KdJ3Xb3NA1Q): "If the top
  card in the graveyard has any undefined characteristics, then those characteristics are not copied. For example, Primal Clay does not have a
  power/toughness." Another 1998 answer (GG PMQVz0UJbII) explains it with Clone's power and toughness. So it was about values like */*, when the
  card was still a copy effect, whose errata said so too: "Any undefined characteristics are not copied." (03/31/98, GG Muiv_CqoZYI). That sentence
  is gone from the card, which became a text-changing effect in December 2003 (GG rudl_cxlhoA).
- XMage gives it no mana cost and the card's own color.

**Evidence for the user's decision.** The ruling is still on Gatherer, reworded to "acquired", and read literally it covers a missing mana cost.

**Verdict: LEAN-SWITCH** (medium to strong): the current rule replaces the mana cost, and the ruling was written for another problem under another
version of the card. **CONTRADICTS-USER: fairly strong** on the rules text and history, but no source answers this exact case. Only Dryad Arbor
and Asmoranomardicadaistinaculdacar are affected.

---

## Corrections to the earlier report (docs/agents/reports/online-research-dec23.md)

- Row 7: the argument that Camouflage replaces 509.1a but not 509.1b–i is Caerwyn's (post 20, July 12, 2019), not Kogarashi's accepted answer.
- Row 14: it says Erebos would enter untapped in our engine. By the code it enters tapped, because devour's sacrifices wait until the other effects
  have been applied. The real differences are counter effects of the devoured creature and the cards that sacrifice or return at once.
- Row 36: it calls the brief's reason (110.5) wrong. It is right for a continuing effect, as the Old Man of the Sea and Vedalken Shackles rulings show.
- Row 38: the Tapped Out quote on Grip of Chaos is on the page linked above, not on the "Hivemind + Radiate" page.

## Engine bugs suspected (from reading the code; nothing was run)

1. Devouring Corpsejack Menace, Conclave Mentor or Winding Constrictor loses its counter effect: `move_objects` (actions.rs) sacrifices the devoured
   permanents before `perform_move` runs the entering counters through `replace`. Row 14.
2. Rescuer Sphinx, Shimatsu, Devouring Hellion, Dracoplasm and Wood Elemental sacrifice or return at once (`ReplacementAction::AsEnters`), so later
   steps see a changed board. Row 14.
3. Vesuva copying Lotus Vale, or Phyrexian Metamorph copying Mox Diamond, loses the copy: `ReplacementAction::Instead` starts a new move with none of
   the earlier changes. No test covers it. Row 90.
4. For the same reason Mox Diamond, Lotus Vale and the like can enter untapped under Manglehorn, Root Maze, Kismet or Blind Obedience. Row 90.
5. Ogre Enforcer counts wither and infect damage, and damage from before a regeneration (`survives_lethal_damage`, game_rules.rs). Row 19.
6. Grafdigger's Cage lets Yedora's Forest in, and stops Magar's instants and Yarus's cards that aren't creature cards (`cant_enter`, replacement.rs).
   Row 15.
7. Camouflage: a lone creature blocks an attacker with menace, and several block one that "can't be blocked by more than one creature"
   (`blocks_by_random_piles`, combat.rs). Row 7.
8. Scars of the Veteran checks "if it's a creature" at the end step instead of as it resolves. Row 18.

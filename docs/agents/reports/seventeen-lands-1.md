# seventeen-lands-1: Arena's costs, triggers and combats, from 17lands' public data

Work item `seventeen-lands-1` (`docs/agents/items/outside-sources.md`), 2027-01-01. Two comparisons with MTG Arena:

1. `mtg-tools arena-replay` reads 17lands' lists of card and ability ids as further maps, and compares more with them;
2. `mtg-tools lands17`, new, reads 17lands' public replay data: what was paid, what triggered, what attacked and blocked, per card over many games.

The data are the public datasets of [17lands.com](https://www.17lands.com/public_datasets), licensed CC BY 4.0; attribution, what was changed and what may be used: `docs/17lands/README.md`. Only totals
and our own descriptions are in the repository. The data checks the engine; nothing was learned or tuned from it. How each disagreement was settled: `docs/17lands/index.tsv`.

**Bottom line.** No engine bug was found, and no reading the user decided is touched. The 195 logs agree everywhere (2,160 turn-start boards, 55,568 later states, 741 combat damage steps), now with the
944,844 abilities of their permanents compared by text. Over 164,316 games, 98.55% of 1,439,755 spells were paid with an amount our engine charges on the tool's standard boards, and what is left over is
explained by the boards, by what the data leaves out, and in one case by a mistake of Arena's (Cayth, Famed Mechanist). Deliberate faults in the engine show in every check (section 5).

## 1. The id maps

`--grp-map` takes the files as they come and tells them apart by their headers. The map from Scryfall (`scripts/arena_grp_map.py`) comes first.

| Map | Ids |
|---|---|
| Scryfall | 20,572 cards |
| `cards.csv` | 27,423, of which 1,318 tokens; 6,906 ids are only here |
| `abilities.csv` | 22,120 texts |

- **When they disagree about an id, the first map wins and the id is counted**, except for a card Arena changed (`A-`), which Scryfall gives by the printed card: those 23 are taken as 17lands has them. Three
  others disagree (68802, 69118, 75567); they are kept as Scryfall has them and none is in the logs. A face or half of the same card isn't a disagreement.
- **Tokens** have a name and types only. A token is used where exactly one token of Scryfall's has that name and those types and no other power, toughness or text; otherwise it stays unknown. A token whose
  name and types are also a card's (Leviathan, Shapeshifter) is the token, and a token that is a copy of a card (no token of ours has the name) is that card. Nothing is guessed.
- **Abilities** have a text, so the abilities of each permanent in a log are compared by text with ours (until now 18 keyword numbers were known), and in a combat also which ability triggered. An id without a text
  is counted and not compared.

## 2. The logs again

| | Turn-start boards | Later states | Combat damage steps |
|---|---|---|---|
| before (Scryfall's map) | 2,160 of 2,160 (21,703 values) | 55,568 of 55,568 (624,058) | 709 of 709 (14,093) |
| after (with 17lands' lists) | 2,160 of 2,160 (21,829) | 55,568 of 55,568 (628,683) | **741 of 741** (15,386) |

| After, by log | Games | Boards | States | Combats | Card ids mapped, unmapped: before | after | Abilities compared by text | without a text |
|---|---|---|---|---|---|---|---|---|
| manasight-corpus (`92f1c57`) | 95 | 913 | 24,596 | 221 | 646, 67 | 674, 39 | 448,336 | 0 |
| gathering-gg/parser (`64424bc`) | 65 | 904 | 21,330 | 420 | 309, 15 | 311, 13 | 295,400 | 24,342 |
| mtga-play-by-play (`9de9cf1`) | 3 | 38 | 1,087 | 10 | 39, 4 | 39, 4 | 18,406 | 0 |
| mtg-arena-debug-parser (`118dce4`) | 17 | 283 | 7,993 | 85 | 156, 23 | 169, 10 | 174,614 | 4,078 |
| depr-quint/mtga (`b7eb296`) | 1 | 14 | 378 | 3 | 16, 2 | 16, 2 | 6,929 | 213 |
| sensei-top (`f6fc1e8`) | 12 | 7 | 168 | 2 | 59, 1 | 60, 0 | 1,142 | 0 |
| mtga-tracker (`7327e23`) | 2 | 1 | 16 | 0 | 14, 1 | 15, 0 | 17 | 0 |

The "before" run gives arena-logs-2's numbers for the same logs, but for one combat of debug-parser that arena-logs-2 skipped: the replay had set up Rabbit Battery as if it had been attached in the turn
(702.151b), and its trigger differed. Fixed in the tool. Which ability triggered is compared in 118 combats. All abilities agree but for two rewordings: a chapter of Summon: Bahamut without its flavor word, and the
ability Deconstruction Hammer grants, which names the Hammer in Arena.

**Not rerun**, 35 of arena-logs-2's 230 games: the SilverquiLLM-bench games and manabot's cube game are 17lands' histories of single games (only its public datasets may be used), MTGArenaLogReader has no licence, and the rest
of arena-logs-1's sources weren't among those given for this item.

## 3. lands17: what it does

A row is a game; for each half-turn there are lists of ids: lands played, spells cast, attackers, blockers, what died, the abilities on the stack, the mana each player spent, and both boards at its end. Not told: the order,
targets, counters, attachments, tapped permanents, graveyards, choices. So nothing is judged on one game.

- **Costs.** A half-turn counts when the player cast one spell and nothing else they did or had could take mana. Our amounts are the engine's: the card is put in the hand or graveyard of a standard board, every way of
  casting it that the engine offers is announced with every combination of choices (up to 150 a way), and the mana spent is read. 8 standard boards (bare, full, combat on either turn, spells to answer, a turn in which
  much happened, in the graveyard after a discard), and up to 12 more with 1 to 12 of what reductions count. An amount not reached there is looked for again on the boards it was seen on.
- **Triggers.** A half-turn is played in our engine, event by event, once on the board before and once on the one after: what triggers on both is *due*. What is listed though only one card has it and no event played could have
  triggered it is *not triggered here*. 10 half-turns per card and file.
- **Attacks and blocks.** The board is built and the engine asked whether the declaration is legal. Where another card there could have made the difference it counts apart ("perhaps by another card").

24 files (the smallest, all `TradSealed`): BLB DFT DMU DSK EOE FDN FIN FRA HOB KTK LCI LTR MH3 MKM MOM MSH OM1 OTJ PIO SIR TDM TLA TMT TRK. Every game was read; **7 min 33 s with 3 threads** (21 min of CPU).

## 4. Results

164,316 games, 2,995,278 half-turns. 254 card ids aren't known here (242 tokens of which several fit, 9 tokens not in our data, 3 without a name).

### Costs: 1,439,755 spells of 6,229 cards

| | Amounts | Spells |
|---|---|---|
| charged on the standard boards | | 1,418,886 (98.55%) |
| charged on the boards they were seen on, or with the ward of a target | 449 | 9,828 |
| too rare to look for (fewer than 3 times, or under 2% of the card's) | | 10,305 |
| no mana told, and our engine can't cast it for nothing | 42 | 383 |
| not reached | 38 | 353 |

The 38, each in the index:

- **Arena wrong: Cayth, Famed Mechanist** ({1}{U}{R}{W}), 3 mana in 18 of the 27 half-turns in which nothing else was cast, often from exactly three lands on turn 3. All 18 are of June 11 to 18, 2024, and all 9 for 4 mana of June 19 and later:
  Arena charged the wrong cost for the first week and mended it. (The dates were looked at once, by hand; the tool doesn't read them.)
- *The boards* (23 amounts, 281 spells): waterbend paid as the spell resolves (Waterbending Lesson, 94), a chosen card type (Arachne, Psionic Weaver; Stenn), levels (Artist's Talent), a companion's {3}, tokens that attack (Static
  Snare), and mana put into mana abilities that cost mana, which aren't listed (Terrarion: seven cards of SIR at exactly {2} more).
- *The dataset* (14 amounts, 59 spells): spells with an additional cost at exactly twice their cost, and 3 to 6 spells of a card with {1} to {3} more that nothing in the columns explains (the cards have no such cost, and no permanent there changes it, so the sum has another payment in it: inferred, not shown).

Zeros: 2 to 5% of the spells of many cards have no mana, and about 40% of the *user's own* spells of mana value 7 or more in some files, with the lands for it there; almost never the opponent's.

Amounts we offer and Arena's players never paid say nothing by themselves (a kicker nobody paid, the twelfth reduction), and weren't looked into.

### Triggers: 29,228 half-turns played

2,598 abilities of ours were due 18,883 times: 17,632 listed, 324 perhaps (an ability without a text was listed), 927 not. 9 abilities have no id in Arena's list.

**The older files leave out triggers that go on the stack together.** Due with another trigger of the same player, 9.8 to 29.3% are missing in DMU, KTK, LCI, LTR, MH3, MKM, MOM, OTJ and SIR (games up to about the middle of 2024) and at most
1.5% in the other fifteen; due alone, 0 to 5% in the first and at most 2% in the others. The boards show that they resolved: two Clues or two Spawn from triggers of which neither is listed. 93 abilities are missing at least three times
and more often than enters triggers of their files; the most frequent ones and those missing when due alone were looked at one by one, and are this, or the board (a transformed permanent, a creature that died before the permanent came).

The other way, 18,310 abilities were listed with one card there that has them, and 635 of those (77 abilities) weren't triggered by what was played here: conditions the columns don't tell (36), the word a Siege
was given, blinks and reanimations, flash in the other turn, equipment and counters.

### Attacks and blocks

| | Creatures | Of cards | Refused here |
|---|---|---|---|
| attacks | 1,838,097 | 4,706 | no haste 325, defender 837, can't attack 196, no creature 1,092, not there before combat 2,978 |
| requirements and restrictions | 178,540 | 198 | 67 |
| blocks | 594,232 | 4,344 | 137 blocked what they can't, 120 blocked by what can't, 336 no legal way for so many |

56,347 more are counted apart, since another card there may explain them. The cards with the largest shares were looked at, and are explained: defenders and others that attack under a condition (Surveillance Phantasm, Mechan Shieldmate, Patchwork Beastie), haste with a condition, backs
of double-faced cards that transformed in the turn, face-down cards listed as the card they are, artifacts made creatures. Each creature that *must* attack did in 97 to 99.9% of the half-turns in which the engine says so.

## 5. Do the checks bite?

Faults put into the engine for a run and taken out again. `lands17` on DMU, FIN and BLB (27,572 games):

| Fault | What the check showed: without, with |
|---|---|
| no kicker offered | spells at standard amounts 98.0%, 92.8%; amounts not reached 26 (359 spells), 80 (15,058) |
| generic reductions ignored | 98.0%, 96.6%; 26 (359), 78 (5,358) |
| enters triggers missing | not triggered here 53 times (8 abilities), 1,464 (174) |
| attack triggers missing | 53 (8), 385 (52) |
| dies triggers missing | 53 (8), 126 (19) |
| upkeep triggers missing | 53 (8), 87 (15) |
| cast triggers missing | 56 (8), 226 (33); nothing before the tool looked at "whenever you cast a ..." |
| "another" ignored in enters triggers | due and not listed 71, 125, first in the list Knightfisher, 4 of 4 when alone |
| haste ignored | attackers refused for it 0, 2,028 (18 cards, 20 to 28% of each one's attacks) |
| menace asks for three blockers | no legal way to block so 41 (34 cards), 3,621 (440) |
| reach ignored | blocked what it can't 3, 201; blocked by what can't 13, 215 |

`arena-replay` on the 195 logs, states and combats that differ:

| Fault | Scryfall's map only | with 17lands' lists |
|---|---|---|
| granted abilities ignored | 2,198 states, 105 combats | **5,942** states, 135 combats |
| granted keywords ignored | 5,369, 79 | 5,764, 98 |
| dies triggers missing | not run | 23 combats |
| enters or attack triggers missing | not run | none: a log is compared from the damage step on |

The cost and trigger rows were measured before the tool's last changes (the last row of that kind, cast triggers, after them).

## 6. What such a comparison can't show

- **An engine that allows too much.** Attacks, blocks and casts that players made are checked, not those they couldn't make: a creature with defender that our engine lets attack, a cost too low among those offered, menace ignored. Nobody in the data
  does the thing, and nothing says so.
- **A cost charged in the wrong situation.** An amount counts as reached when some board gives it.
- **What "perhaps by another card" hides**: a mistake about a card that is nearly always next to one that could explain it.
- **Resolutions**: whether a trigger did the right thing, its targets, its order, or its number (an id listed once may have triggered twice).
- **Triggers with a condition or about what the columns don't tell**: not judged when due; only shown when listed.
- **Cards seldom played in sealed games of these 24 sets**, and the last half-turn of a game, which is cut off.
- Arena can be wrong. Nothing was changed in the engine to agree with it.

## 7. Left

- The other formats and files of 17lands: the larger ones have the same sets' cards in more games. `PremierDraft` of the same sets would mostly raise the counts; a set that isn't here (WOE, ONE, BRO, SNC, NEO) would add cards.
- `lands17` doesn't play the spell of a prepared creature, or choose the word of a Siege.

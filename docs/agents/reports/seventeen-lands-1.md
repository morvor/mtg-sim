# seventeen-lands-1: Arena's costs, triggers, combats and outcomes, from 17lands' public data

Work item `seventeen-lands-1` (`docs/agents/items/outside-sources.md`), 2027-01-01, reviewed 2027-01-02. Two comparisons with MTG Arena:

1. `mtg-tools arena-replay` reads 17lands' lists of card and ability ids as further maps, and compares more with them;
2. `mtg-tools lands17`, new, reads 17lands' public replay data: what was paid, what triggered, what attacked and blocked, per card over many games, and what came of the turns in which only one thing was done.

The data are the public datasets of [17lands.com](https://www.17lands.com/public_datasets), licensed CC BY 4.0; attribution, what was changed and what may be used: `docs/17lands/README.md`. Only totals
and our own descriptions are in the repository. The data checks the engine; nothing was learned or tuned from it. How each disagreement was settled: `docs/17lands/index.tsv`. The numbers are those of the review's
version of the tools, which judges more and drops what the data repeats (section 8).

**Bottom line.** One misreading of ours was found, by playing quiet turns whole: **Loot, Exuberant Explorer** put all six cards it looks at onto the battlefield, not the one revealed. It is mended; no other card was read so. It was a card of the verified tier (section 4, "Outcomes").
Nothing else is the engine's, and no reading the user decided is touched. The 195 logs agree everywhere (2,160 turn-start boards, 55,568 later states, 741 combat damage steps), now with the
944,844 abilities of their permanents compared by text. The replay data has 164,316 rows, of 160,588 different games, and lists 2,627,397 spells. For 1,439,755 of them the half-turn tells what was paid, and
98.55% of those were paid with an amount our engine charges on the tool's standard boards. What is left over is explained by the boards, by what the data leaves out, and for one card by Arena, which charged {1}
too little for a week (Cayth, Famed Mechanist). 74,314 quiet half-turns were played whole in our engine, and 97.63% of them came to the life totals, boards and hands that Arena's did; the kinds that often didn't were each read, and so was every half-turn that differs
among 141,242. Deliberate faults in the engine show in every check (section 5). Section 6 says what this can't show, which is much: above all an engine that allows too much.

## 1. The id maps

`--grp-map` takes the files as they come and tells them apart by their headers. The map from Scryfall (`scripts/arena_grp_map.py`) comes first.

| Map | Ids |
|---|---|
| Scryfall | 20,572 cards |
| `cards.csv` | 27,423, of which 1,318 tokens; 6,906 ids are only here |
| `abilities.csv` | 22,120 texts |

- **Where `cards.csv` names another card than Scryfall's map, it is the one taken, and the id is counted**: 26 ids. 23 are cards Arena changed (`A-`), whose ids Scryfall gives to the printed cards. The three others are
  Scryfall's mistakes: 68802, 69118 and 75567 are Goblin Grenade, Ogre Painbringer and Infuriate, and 17lands has the cards Scryfall gives them to (Dismember, Winds of Abandon, Mind Twist) under other ids, next to each
  other. None of the 26 is in the logs. A face or half of the same card isn't a disagreement.
- **Tokens** have a name and types only. A token is used where exactly one token of Scryfall's has that name and those types and no other power, toughness or text; otherwise it stays unknown. A token whose
  name and types are also a card's (Leviathan, Shapeshifter) is the token, and a token that is a copy of a card (no token of ours has the name) is that card. Nothing is guessed. A log says more of a token: there one is also built from the characteristics
  and the abilities' texts that Arena gives it, and only what changes it is compared.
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

The "before" run gives arena-logs-2's numbers for the same logs, once the replay sets up Rabbit Battery rightly. Since Dec 31, after that item, the engine has reconfigure (702.151b) act as the Equipment becomes attached,
and the replay attached it without that, so it stayed a creature: 23 boards, 855 later states and 9 combats of debug-parser's logs differed, all for this card. The replay now does both, and nothing else is changed or
passed over by it. Which ability triggered is compared in 118 combats. All abilities agree but for two rewordings: a chapter of Summon: Bahamut without its flavor word, and the ability Deconstruction Hammer grants, which
names the Hammer in Arena.

**Not rerun**, 35 of arena-logs-2's 230 games: 32 of arena-logs-1's (the SilverquiLLM-bench games are 17lands' histories of single games, of which only its public datasets may be used, MTGArenaLogReader has no licence, and the
others weren't among the sources given for this item), manabot's cube game, also such a history, and progress-engine's two sanitized fixtures.

## 3. lands17: what it does

A row is a game; for each half-turn there are lists of ids: lands played, spells cast, attackers, blockers, what died, the abilities on the stack, the mana each player spent, and both boards at its end. Not told: the order,
targets, counters, attachments, tapped permanents, graveyards, choices, and the permanents a player cast in the other player's turn (only their mana is). So nothing is judged on one game.

- **Costs.** A half-turn counts when the player cast one spell and nothing else they did or had could take mana. Our amounts are the engine's: the card is put in the hand or graveyard of a standard board, every way of
  casting it that the engine offers is announced with every combination of choices (up to 150 a way), and the mana spent is read. 8 standard boards (bare, full, combat on either turn, spells to answer, a turn in which
  much happened, in the graveyard after a discard), and up to 12 more with 1 to 12 of what reductions count. An amount not reached there is looked for again on the boards it was seen on. Amounts paid fewer than three
  times, or for under 2% of the card's spells, are left out, unless `--min 1` asks for all.
- **Triggers.** A half-turn is played in our engine, event by event, once on the board before and once on the one after: what triggers on both is *due*. What is listed though only the cards there that have it could have put
  it on the stack, and no event played could have triggered it, is *not triggered here*. 10 half-turns per card and file. What is listed or due and can't be judged is counted by why.
- **Attacks and blocks.** The board is built and the engine asked whether the declaration is legal. Where another card there could have made the difference it counts apart ("perhaps by another card").
- **Outcomes** (the review's). *Quiet* is a half-turn without an attack in which the other player did nothing and the active player at most played a land and did one thing: cast a card, or activated an ability, or only had abilities trigger. Our engine plays it from its untap step
  to the next turn, every way it can go within a budget (targets, modes, choices), until one comes to the same: both life totals, both boards by name, the user's hand by name and the number of cards in the opponent's, for exactly the mana told. What isn't told is guessed, thirteen ways one after
  another: whether the land came first, the main phase, what the libraries, the opponent's hand and the graveyards hold, planeswalkers' loyalty, mana from what was sacrificed for it, the doors that are unlocked, and how far Classes, speed, Cases and the harnessed Stones are. What came from a library is taken to
  have been there, and Auras and Equipment are on a creature put there for them. 10 half-turns per file of each card cast, ability activated or ability that triggered, and 500 in which nothing was done.
- **What the data repeats.** The lists of attackers and blockers are of all combats of a turn, and sometimes hold one declaration several times (in one game of DMU 2,215 times). What is listed more often than it can have been there
  is dropped (27,319 creatures), and the blocks of such a half-turn aren't judged.

24 files (the smallest, all `TradSealed`): BLB DFT DMU DSK EOE FDN FIN FRA HOB KTK LCI LTR MH3 MKM MOM MSH OM1 OTJ PIO SIR TDM TLA TMT TRK. Every game was read. The first three checks take **6 min 50 s with 3 threads** (18 min of CPU), all four **33 min with 4 threads** (1 h 55 min of CPU).

## 4. Results

164,316 rows, 2,911,912 half-turns. 254 card ids aren't known here (242 tokens of which several fit, 9 tokens not in our data, 3 without a name).

**3,728 games are there twice**, once as each player's client recorded them (in 14 of the files; none in EOE FIN FRA HOB OM1 MSH TDM TLA TMT TRK), so "seen three times" can be two games. They also show how good the data is: the two
rows have the same mana for 99.8% of 54,203 half-turns of a player, the same abilities in 98.7% and the same board in 99.7%.

### Costs: 1,439,755 spells of 6,229 cards

| | Amounts | Spells |
|---|---|---|
| charged on the standard boards | | 1,418,886 (98.55%) |
| charged on the boards they were seen on, or with the ward of a target | 451 | 9,892 |
| too rare to look for (fewer than 3 times, or under 2% of the card's) | | 10,305 |
| no mana told, and our engine can't cast it for nothing | 42 | 383 |
| not reached | 36 | 289 |

The 36, each in the index:

- **Arena: Cayth, Famed Mechanist** ({1}{U}{R}{W}, mana value 4 in Arena's own list too), 3 mana 13 times of 21 in which nothing else could take mana, and 18 of the 27 times it was the only spell cast. All 18 are of June 11 to 18, 2024,
  nine of them on turn 3 from exactly three lands, and all 9 for 4 mana of June 19 and later. Nothing there makes it cheaper, and both its ids name the right card. So Arena charged 3 until June 18 and 4 from June 19; that this was a mistake, mended with an
  update, is the likely reason, but nothing in the data says so. (The dates were looked at once, by hand; the tool doesn't read them.)
- *The boards* (32 amounts, 264 spells): waterbend paid as the spell resolves (Waterbending Lesson, 94), a chosen card type (Arachne, Psionic Weaver; Stenn), levels (Artist's Talent), a ward, a companion's {3}, a card plotted or a door unlocked in the same
  half-turn, and mana put into mana abilities that cost mana, none of which are listed (Terrarion: seven cards of SIR at exactly {2} more).
- *The dataset* (3 amounts, 12 spells): **exactly twice the cost**. It is seen with spells that have a payment besides mana (1.3% of those of mana value 5 to 7, 0.03% of the others). Of the 56 half-turns with one spell in which the two rows of a game differ about the
  mana, 30 have exactly twice as much in one of them as in the other, so the sum counts some payments twice.

**No mana told.** Of the spells of mana value 7 or more, 1.0% of the user's own and 0.05% of the opponents' have no mana, with the lands for it there (TDM 80 of the user's 152, MH3 54 of 1,382); of the cheaper ones 0.25% and 0.11%. A game can't tell these two players apart, so this
is the recording client's. Where both players have it equally, the spells were cast for nothing: plotted cards, discover, the Flares of MH3.

**The amounts left out as too rare** were looked for once (`--min 1`, six boards each, 18 min of CPU): 334 of the 10,305 spells are at amounts of the standard boards, 5,381 at amounts of their own boards, 1,085 have no mana told and 3,505 weren't reached. All that stand out (a card at an
amount several times, or below what we charge) have a reason of the kinds above; about ten single spells weren't looked at.

**The cheapest we offer.** For 167 amounts our engine offers a spell for less than anybody ever paid. Each was read: X = 0, delve, convoke, improvise, affinity and other reductions at their most, impending, warp, harmonize, sneak. None is too low.

### Triggers: 29,212 half-turns played

2,713 abilities of ours were due 19,828 times: 18,498 listed, 403 perhaps (an ability without a text was listed), 927 not. 13 abilities (100 times) have no id in Arena's list.

**The older files leave out triggers that go on the stack together.** Due with another trigger of the same player, 9.6 to 28.4% are missing in DMU, KTK, LCI, LTR, MH3, MKM, MOM, OTJ and SIR (games up to about the middle of 2024) and at most
1.9% in the other fifteen; due alone, 0.8 to 4.6% in the first and at most 2.0% in the others. The boards show that they resolved: two Clues or two Spawn from triggers of which neither is listed. Both rows of a game that is there twice leave out the same ones. Cards whose two
triggers always come together are nearly never listed (Lassoed by the Law 4 and 0 of 982, Phlage 4 and 5 of 150, Inventor's Axe 5 of 194). 94 abilities are missing at least three times; each was read, and is this, or the board (a transformed
permanent, a creature that died before the permanent came).

The other way, 18,860 abilities were listed with a card there that has them, and 646 of those (78 abilities) weren't triggered by what was played here. Each was read: conditions the columns don't tell (36), the word a Siege
was given, blinks and reanimations, flash in the other turn, equipment and counters.

Not judged, by why: listed about events that aren't played 7,389 (3,978 of them triggered here too), listed that no card there has printed 1,662, listed with a condition in a half-turn played for other cards 1,383 (1,003), listed about what can't be played 122 (21); due for the
attack of others, by a permanent not there all the turn, 451 (380 of them listed), due for what happened in the turn 346 (253), due for what is enchanted, prepared or an artifact 123 (89).

### Attacks and blocks

| | Creatures | Of cards | Refused here | Perhaps by another card |
|---|---|---|---|---|
| attacks | 1,821,313 | 4,706 | no haste 325 (70 cards), defender 837 (12), can't attack 196 (8), made a creature in the turn 70 (18), no creature 1,092 (131), not there before combat 1,375 (284), maybe face down 3,652 | 39,152 |
| requirements and restrictions | 179,349 | 198 | 67 (15) | 418 |
| blocks | 655,072 | 4,359 | blocked what it can't 142 (90), blocked by what can't 126 (60), no legal way for all the blocks 260 in 76 half-turns | 4,116 |

Not judged: 179,114 attackers that aren't known here (tokens of which several fit), and in blocks 186,182 creatures beside such a token, 53,302 where a player had a face-down permanent, 18,216 of several combats, 7,462 in more ways than are tried.

- **Defenders that attacked** do so under a condition of their own, and what is listed shows that it held for Mechan Shieldmate (323 of 323), Shipwreck Sentry (492 of 492), Starfleet Spanner Jockey (167 of 167) and Surveillance Phantasm (983 of 991); for Bristlepack Sentry, Platypus-Bear and Expedition Lookout it
  needs counters or a graveyard that aren't told.
- **The 76 half-turns with no legal way to block were each read.** In 32 something there takes abilities or copies, 14 times an Aura cast with flash in the other player's turn, which isn't listed; the others are face-down attackers, counters, reach or flying from a spell, menace whose source
  was gone before the blocks. One was the tool's (Brave the Sands: a creature blocks two). Two are listed wrongly.
- Flyers blocked by creatures without flying or reach are cards with morph or disguise above all: they attacked face down, and a player's own face-down cards are listed as the card they are (365 half-turns in which the user attacks, 33 in which the opponent does).
- The others: haste under a condition, backs of double-faced cards that transformed in the turn, artifacts made creatures. Each creature that *must* attack did in 97 to 99.9% of the half-turns in which the engine says so.

### Outcomes: 74,314 quiet half-turns played

| What was done | Quiet half-turns | Played | The same | Not possible here for the mana told | Something there not known |
|---|---|---|---|---|---|
| a card cast (5,876 kinds) | 603,887 | 52,693 | 51,462 (97.66%) | 519 | 1,114 |
| an ability activated (1,038 kinds) | 23,622 | 6,859 | 6,634 (96.72%) | 384 | 391 |
| abilities only triggered (421 kinds) | 21,828 | 2,811 | 2,626 (93.42%) | 4 | 136 |
| nothing | 212,014 | 11,951 | 11,829 (98.98%) | 0 | 49 |
| all | 861,351 | 74,314 | 72,551 (97.63%) | 907 | 1,690 |

A half-turn that differs does so, in every way we tried, in: a hand 617, the active player's board 309, the other board 330, a life total 181, both boards 92, several of these 170; in 64 each of them came right in some way, but never all at once.

**One was our mistake.** *Loot, Exuberant Explorer* ("Look at the top six cards of your library. You may reveal a creature card with mana value less than or equal to the number of lands you control from among them and put it onto the battlefield. Put the rest on the bottom in a random order.")
was read as if all six went onto the battlefield: the 3 of the 3 half-turns in which it was activated differ. Of the cards that take one "from among them" and then move it, only this one was read so: the compiled forms of 42,293 faces before and after the fix differ for it alone
(`oracle/patterns/dig_grammar.rs`; tests `r_p143_look_at_top.rs`, `roundtrip_mutate.rs`). It was of the **verified** tier: the round trip prints both forms alike and the every-card sweep asks for no result, so neither noticed; the round trip's own check of the compiled form (`oracle/render/unsaid.rs`) does now.

**All the others have another reason.** Read were: each of the 115 kinds (a card cast, an ability) that differ in a quarter of their half-turns or more, and each of the 74 that were often not possible for the mana told; in a run that also lists what was seen only once or twice (`--min 1`), each of the further 165 kinds that differ and 152 that were not possible as often; and, in a run without the limit of ten, every half-turn that differs among the
first 141,242 quiet ones of 14 files (98.2% the same): 1,244 (478 with nothing done or only a trigger, 766 with a card cast or an ability activated), 903 of them one by one, with the cards' texts and where needed the row itself, and 341 that have one of ten reasons found before (pain lands, the Leylines, Witness Protection, ...). Of the 440 there that weren't possible for the mana told, 184 are of the kinds above; of the others, the 73 activations and the 55 casts for the card's cost or less were read one by one (the rest paid more, for wards, doors and mana abilities, or have no mana told: see Costs). The reasons:

- *The columns don't tell it* (`board`), by far the most: +1/+1 counters, above all on Armies; what Auras and Equipment are on (Morgul-Knife Wound exiles its creature); face-down creatures; what is in libraries and graveyards; which permanent made the mana (Bat Colony, Barracks of the Thousand, pain lands); a card played from exile
  or from the top of the library; permanents from the opening hand (the Leylines, Gemstone Caverns); what was chosen as something entered (the name for Anointed Peacekeeper or Skyseer's Chariot); what the turn before left (Command the Stage, Faramir, Prince of Ithilien, a creature controlled until end of turn).
- *The dataset*: an ability taken back is listed, with nothing paid (18 of those 73), and so is a spell, in place of the one cast instead; the board and the hand at a turn's end are from before what happens as it ends (a creature destroyed by Ultima, a card discarded to the maximum hand size), the opponent's hand now and then has their next card already, a token copy of a card is listed as the card.
- *The tool*: what it puts in place of what it doesn't know (`docs/agents/engine-gaps.md` lists it).

## 5. Do the checks bite?

Faults put into the engine for a run and taken out again. `lands17` on DMU, FIN and BLB (27,572 games):

| Fault | What the check showed: without, with |
|---|---|
| no kicker offered | spells at standard amounts 98.2%, 92.9%; amounts not reached 5 (25 spells), 60 (14,587) |
| generic reductions ignored | 98.2%, 96.7%; 5 (25), 59 (5,096) |
| enters triggers missing | not triggered here 62 times (8 abilities), 1,521 (176) |
| attack triggers missing | 62 (8), 396 (52) |
| dies triggers missing | 62 (8), 146 (19) |
| upkeep triggers missing | 62 (8), 99 (15) |
| cast triggers missing | 62 (8), 233 (33) |
| "another" ignored in enters triggers | due and not listed 72, 127, first in the list Knightfisher, 4 of 4 when alone |
| haste ignored | attackers refused for it 0, 2,028 (18 cards, up to 28% of each one's attacks) |
| menace asks for three blockers | no legal way to block so 31 (26 cards), 3,743 (446) |
| reach ignored | blocked what it can't 3, 204; blocked by what can't 13, 220 |

The outcomes check on the same three files:

| Fault | Played | The same |
|---|---|---|
| none | 10,014 | 9,808 (97.94%) |
| each effect that draws draws one card more | 9,825 | 9,211 (93.75%) |
| each effect that gains life gains 1 less | 9,899 | 9,438 (95.34%) |
| each effect that deals damage deals 1 less | 9,949 | 9,580 (96.29%) |
| each effect that creates tokens creates one fewer | 9,747 | 9,058 (92.93%) |
| "destroy" does nothing | 9,931 | 9,560 (96.26%) |
| "return to its owner's hand" from the battlefield does nothing | 9,972 | 9,714 (97.41%) |

(Made before Classes, speed, Cases and Stones were guessed. A fault in one card shows as that card's own: Loot was 3 of 3.)

`arena-replay` on the 195 logs, states and combats that differ:

| Fault | Scryfall's map only | with 17lands' lists |
|---|---|---|
| granted abilities ignored | 2,198 states, 105 combats | **5,942** states, 135 combats |
| granted keywords ignored | 5,369, 79 | 5,764, 98 |
| dies triggers missing | not run | 23 combats |
| enters or attack triggers missing | not run | none: a log is compared from the damage step on |

The runs of `lands17` are those of the review's version; those of `arena-replay` were made before the review's change to the disputed ids, which none of the logs has.

Faults put into `lands17` itself, one at a time: 41 into the first three checks, of which its unit tests noticed 28; with the review's tests they notice them all, and three more. Of 51 put into the outcomes check they notice 50; the last changes only how long it takes.

## 6. What such a comparison can't show

- **An engine that allows too much.** Attacks, blocks and casts that players made are checked, not those they couldn't make: a creature with defender that our engine lets attack, a cost too low among those offered, menace ignored. Nobody in the data
  does the thing, and nothing says so. Two counts of the review say a little: the cheapest we offer (section 4), and which creatures never do something. Of the cards there 80 times or more as their player attacked, the 30 that attacked in under 2% all have defender; of those there 250 times or more as
  they were attacked, those that never blocked are a Vehicle and 11 that can't by their text; of those that attacked 80 times or more, the 29 that were blocked in under 3% have evasion in their text, but for Vincent Valentine, who is listed by his back once he attacks. So
  Arena has no restriction on a card often seen that its text doesn't have.
- **A cost charged in the wrong situation.** An amount counts as reached when some board gives it.
- **What "perhaps by another card" hides**: a mistake about a card that is nearly always next to one that could explain it.
- **Most of what resolves.** Only quiet half-turns are played whole, so nothing in a turn with an attack or with two spells; and only what shows in life, boards and hands. What changes power, taps, puts counters, scries, restricts, or lasts until end of turn, shows only when something
  dies of it. One of our ways must come to the same, not every one: a choice our engine offers and the card doesn't isn't noticed, nor that a card does what it should for a wrong reason.
- **A quarter of the triggers.** 444,000 of the 1.69 million triggered abilities listed are of kinds whose event the tool never plays: another creature that enters, combat damage to a player, becoming tapped, a door unlocked, turned face up, a crime, life gained, a second spell or card.
  For those only the check in section 8 was made, which asks less.
- **Triggers with a condition or about what the columns don't tell**: not judged when due; only shown when listed.
- **Cards seldom played in sealed games of these 24 sets**, and the last half-turn of a game, which is cut off.
- Arena can be wrong. Nothing was changed in the engine to agree with it.

## 7. Left

- The other formats and files of 17lands: the larger ones have the same sets' cards in more games. `PremierDraft` of the same sets would mostly raise the counts; a set that isn't here (WOE, ONE, BRO, SNC, NEO) would add cards.
- `lands17`'s trigger check doesn't play the spell of a prepared creature, or choose the word of a Siege; it counts a game that is there from both sides as two; and it plays no event of the kinds listed in section 6.
- What combats came to (section 8) was compared once by a program that wasn't kept. As a fifth check of the tool it would need counters to be guessed.

## 8. Review

A fresh reviewer (2027-01-02) checked the item against the Comprehensive Rules, the Oracle texts, the datasets themselves and the logs.

**Verdict.** "No engine bug" didn't hold. What an ability or a spell *did* hadn't been compared at all; the check added for it found one card misread by the compiler, a verified one (Loot, Exuberant Explorer, section 4). In costs, triggers and combats nothing is ours: every disagreement left was traced to the
boards or to the data, one to Arena. There the report claimed more than it had looked at in places, and the tool passed over more than it said; both are mended.

**Checked again**
- *The logs*: run again, every line of the output as before. The development branch's tool on the same logs showed what the Rabbit Battery difference was (section 2).
- *The ids*: the 26 that two maps dispute, by the cards with the ids beside them.
- *Costs*: each of the amounts not reached, in the half-turns themselves: who had what, what it costs by its text, what could take the rest. So 11 of the 14 first classed `dataset` have a reason on the board (Zero, Incorporeal Sensate; Wizard's Rockets; a card plotted or a door unlocked in the
  same half-turn; for Disa the Restless only in one of its two games), and the class is now only "exactly twice". All amounts once, the rare ones too, and the 167 cards that our engine offers for less than anybody paid (section 4).
- *Triggers*: every ability of both lists of section 4, with its cards' texts.
- *Every triggered ability, staged.* The cards named in the data are 7,102 and 187 tokens. A program written for this, not kept, had each on a board with helpers, played a turn in which as much as can happen does, and after that up to 400 turns at random, and looked whether each triggered
  ability of the card is put on the stack at all. Of 4,248 abilities of 3,640 cards, 3,887 were in the first turn and 309 in the random ones. The other 52 need what these turns don't have (a dilemma faced, a battle attacked, both halves of a meld pair, a spell with the chosen name) or are mana
  abilities, which don't use the stack (8). Tests here make each of them trigger, or the same words on another card, but for three, which have tests now (`tests/cards/triggers_arena_lists.rs`). So no such ability is dead. That each triggers *only* when it should isn't shown by this.
- *Combat*: the attackers refused, by card, with their texts and, for defenders, what is listed beside them; all 76 half-turns with no legal way to block.
- *What combats came to.* A program written for this, not kept, had our engine fight the half-turns with one combat, no instant or sorcery, nobody face down and at most one attacker blocked by one creature. In 142,001 of them no Equipment, Aura, Role, planeswalker or battle was there: the damage is
  the same in 127,359 (89.7%), and where it is, both life totals are in 126,577 (99.4%). Ours is less in 13,746, above all for +1/+1 counters, which aren't told, and more in 896. Of 13,201 fights of one attacker and one blocker the same creatures died in 11,989 (90.8%). Of the others, the creatures that
  differ most often were read, each with its text: counters, bestow, face-down creatures, graveyards and hands that are counted, choices made as a permanent enters, triggers the older files don't list, and Vehicles and the backs of cards, which aren't among the killed. Nothing of it is the engine's; a few
  single half-turns have no reason that the columns show.
- *What everything else came to*: the outcomes check (sections 3 and 4). Its differences were read until each had a reason, which mended the check itself seven times: abilities without a text were taken for activated ones; an Equip ability that costs less for its target was never found by its text, nor was a solved Case's; a library had only
  lands on top; Classes, speed, Cases and Stones were as they begin; a creature renamed by an Aura was looked for by its old name; and the search ended as soon as one choice took the card away before it was cast.
- *Crimes*: two conditions of the compiler read the same words from two records. No case was found in which they differ (a spell countered, a copy aimed anew, a casting reversed, a card in an opponent's graveyard, an activated ability, each player's turn), so nothing was wrong; one of them is gone now,
  and the cases are tests (`tests/cr/r700_013_crimes.rs`).
- *The tool's own tests*: 41 faults put into the first three checks one at a time; the tests noticed 28. With those added they notice all 41, and three more. Of 51 put into the outcomes check they notice 50; the last changes only how long it takes.
- *After the last merge* of the development branch (deep-review-dec30): both tools again, over all the logs and files; every table came out the same.

**Found and mended in the tool**
- Declarations listed several times counted several times (27,319 creatures); a last half-turn of which nothing is told counted as one (83,366).
- Abilities that several cards there have, "when you cast this spell", the first main phase, and abilities that only do something "this turn" or to an enchanted creature were passed over. What still is, is counted and printed by why.
- A spell's cost that falls with each attacker, with attackers that came in the turn (Static Snare 2, which was among the amounts not reached); blocks with a creature that can block two.
- Three ids that Scryfall has wrong were kept so.
- The report depended on which file was read first.
- On the boards that all checks use, planeswalkers made as tokens and the backs that are planeswalkers had no loyalty, and died at once; copies of prepare spells, adventures and tokens went to the graveyard.

**Mended in this report**: the paragraphs about Rabbit Battery and about the games not run again; that Arena's cost for Cayth was "wrong" (what is known is what was charged, and when); that "about 40%" of the expensive spells have no mana in some files (53% of the user's in TDM, 3.9% in MH3, 1.0% over all files); that some games are there twice; that a quarter of the triggers listed
were never looked at.

**Tests added**: 50: 43 of the tool and 7 of the engine (three of crimes, one of a defender that may attack, one of the three triggers above, two of Loot).

**Not checked**: about ten single spells at rare amounts; the fault runs of `arena-replay`, which weren't made again with the changed tool; "perhaps by another card", of which only the cards with large shares were looked at; of the outcomes, what differs in fewer than a quarter of a card's half-turns, beyond the 141,242 half-turns of section 4. In two of those (one each of FIN and FRA) something that isn't listed searched for a card and created a token, and nothing shows what.

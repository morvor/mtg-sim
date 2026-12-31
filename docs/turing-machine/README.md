# The Magic Turing machine

Alex Churchill, Stella Biderman and Austin Herrick, *Magic: The Gathering Is Turing Complete* (FUN 2021, LIPIcs 157, article 9,
https://doi.org/10.4230/LIPIcs.FUN.2021.9; an earlier version is https://arxiv.org/abs/1904.09828), give a two-player position in which
Rogozhin's universal Turing machine with 2 states and 18 symbols runs with neither player ever having a choice. That makes it a strong test of an engine:
there is nothing to script, and a small simulator of the machine says what every object on the table must look like after every turn.

`crates/mtg-engine/tests/properties/`:

| File | What |
|---|---|
| `turing_machine_sim.rs` | The machine alone: Rogozhin's program, the text of the 36 creatures, a tape, a step. Its tests check that the two halves of the paper's Table 2 encode the same machine, and hand-worked steps |
| `turing_machine_expected.rs` | The table the paper's section 4 predicts at the end of each turn, from the simulated machine. It uses nothing of the engine |
| `turing_machine.rs` | Builds the position (the paper's Table 1), lets the engine play it, compares |

## How a step goes

Creature tokens are the tape: a token's type is the symbol in its cell, its size the distance from the head plus 2; green is left of the head, white is right of it.
Bob's Wild Evocation makes Alice cast the one card in her hand in each of her upkeeps, and Wheel of Sun and Moon puts it on the bottom of her library, so four cards go round:

| Alice's turn | Card | What happens |
|---|---|---|
| 1 | Infest | The 2/2 under the head dies. Of Bob's 36 creatures with changed text, the one for that symbol and state triggers and makes the token for the symbol written, white to move left, green to move right. Alice's Illusory Gains moves to it |
| 2 | Cleansing Beam | The only creature it can target is the new token (hexproof and shroud on everything else). The damage to each creature of its color becomes two +1/+1 counters (Vigor) |
| 3 | Coalition Victory | Does nothing: Alice has no blue creature |
| 4 | Soul Snuffers | A -1/-1 counter on each creature, itself included |

The creatures for the two states phase in and out in turn (Cloak of Invisibility), so after four turns the same half is there. For a change of state a Xathrid Necromancer makes the token *tapped*.
It untaps on turn 2, Mesmeric Orb mills Coalition Victory away (to the bottom of the library), the step takes three turns, and the other half is there for the next one.
The halting transition makes a blue Assassin instead, and two turns later Coalition Victory wins Alice the game.
A green Lhurgoyf and a white Rat mark the ends of the tape; reading one makes it anew a cell further out and a blank to be read in its place.

The two versions of the paper have the same position, program and turns. The FUN text was used throughout: it counts the distance of a 10/10 token correctly (8 cells, not 9), and says that halting doesn't discard Coalition Victory.

## What is compared

At the end step of every turn, Alice's and Bob's:

- every token: creature type and name, power and toughness, counters, damage, color, controller, tapped or not (Infest's -2/-2 still counts at the end of Alice's first turn); so the head's position is compared too;
- the 45 other creatures: types after the text change, colors, controller, counters, power and toughness, damage, tapped or not, phased in or out (which half is there is the machine's state).
  A creature with both +1/+1 and -1/-1 counters, or with another kind, fails the comparison;
- the 36 Cloaks (attached to the same creature, phased with it), the other permanents (there, under the same player's control, untapped but for the Ancient Tomb), and where Illusory Gains is;
- both players' life, hands, libraries in order, and empty graveyards; the exile zone, where nothing new may be, and an empty stack;
- the turn number, so that a step takes 3 or 4 turns of Alice's exactly when it should.

At the halt: Alice has won, in the upkeep of her third turn of that step, with Coalition Victory the last thing that resolved and both players at 20 life.

### What players are asked

Any question with more than one legal answer fails the test, and so does any that the engine answers itself because only one answer is possible. Two are asked at all, and each has a single answer:

- priority, with nothing to do but pass;
- the target of Cleansing Beam, with one creature it can target (once a step).

No order of simultaneous triggers is ever asked for, because no player ever has two waiting: in Alice's upkeep Mesmeric Orb's trigger is hers and Wild Evocation's is Bob's; when an end marker
dies, one creature of each player's triggers; and each player has one Vigor. Their order is the rules' (CR 603.3b), so there is nothing to vary by a seed. Nor do two replacement effects ever apply to the same event.

A turn of more than 500 actions fails too (the longest takes 51). With a rule broken the game can go on for ever within a turn, triggers piling up on the stack, and such a loop isn't recognized
(register `growing-loops-run-to-the-limit`).

## The runs

| Test | What | Length |
|---|---|---|
| `the_machine_runs_on_a_first_tape`, `..._second_tape`, `..._third_tape`, `the_machine_halts_and_alice_wins` | Four short tapes, found by a search | 11 steps each, in 82, 88, 86 and 77 turns, both players' counted; the last halts |
| `the_tapes_use_the_whole_program` | By the simulator: together the tapes use all 36 lines of the program (changes of state and the halting one included) and read both end markers in both states. Each run checks that the game used the lines the simulator did | |
| `a_wrong_word_is_noticed` | One color word changed in the text of one creature: the comparison fails at the end of the first turn | 1 turn |
| `the_machine_runs_for_hundreds_of_steps` | A tape that uses all 36 lines and halts after 301 steps. Only when asked for | 301 steps, 2,345 turns; about 2 minutes in a release build |

So **a normal `cargo test` plays 44 steps in 333 turns, on four tapes of 11 steps**. The 301 steps in a row are only played when asked for (a number of steps, up to 301):

```sh
MTG_TURING_STEPS=301 cargo test --release -p mtg-engine --test properties the_machine_runs_for_hundreds -- --nocapture
```

In a debug build a step takes about 2.2 seconds (the table, some 70 permanents phased in with over 100 changes of text and color, is computed 370 times a step), so the tests of a normal
`cargo test` take 35 seconds by themselves on 4 cores (110 seconds of processor time, 360 MB), make the `properties` tests 25 seconds longer (96 instead of 71), and can't hold hundreds of steps.

In a release build the 301 steps take about 2 minutes and 350 MB: 0.34 seconds a step over the first 50, 0.49 over the last. Over half of what is added is the copy of the whole game that each casting keeps in order to be undone
(`cast_with_option`, CR 734.1): it holds every object that ever existed, 29 more a step, as each zone change makes a new one (`docs/agents/engine-gaps.md`, "Left by turing-machine-1").

When the suite's games are recorded for the clean-room comparisons (`MTG_SETTLE_SNAPSHOT` and the like), each tape plays one step. The settle, stack and costs references agree with all of those records
(57 settle loops, 380 announcements and resolutions, 190 costs, those of the setup included), and the layers reference with the finished position. The replacement reference, given the log of a whole tape, agrees with the 14 events
it can compare; it has no translation of Wheel of Sun and Moon.

## Mismatches

| Found | Class |
|---|---|
| The Fungus Sliver and Alice's Vigor had a +1/+1 counter too many | A slip in setting up, the engine was right: Olivia Voldaren deals 1 damage to each creature she makes an Assembly-Worker. The Fungus Sliver, still a Sliver and with no Vigor beside it yet, gave itself a counter; and Alice's Vigor, which prevents damage to *another* creature only, got one from it once its text said Incarnation. The first is now one of the counters it needs, and its text is changed after Olivia is done |
| Symbol 3 can't be a Cephalid | A change since the paper (below) |
| Whenever Alice could have cast the card in her hand by its timing, the engine copied the whole game, with every object that ever existed, so a step took longer the longer the game went on (in a debug build 2.0 to 3.1 seconds each over the first 35 steps; now 2.1 to 2.3 over the first 15) | The engine's speed, not its rules. A card about to be cast is also judged with the card gone from its zone if something in play reads that zone (CR 601.2a); Wheel of Sun and Moon and Recycle counted as reading one because they *name* a graveyard and a hand. Neither the zones a replaced move names nor a maximum hand size count any more; what a replacement's condition or filter reads still does (`zones_read_in_play` in `spell_preview.rs`, with tests there and in `tests/cr/r601_002a_what_the_card_leaving_its_zone_changes.rs`) |

The game itself found no rules bug. Checking what else reads a zone the card leaves turned up two, both older: a spell wasn't offered though it could be cast. Strangling Soot in its controller's graveyard
can destroy an Umbra Stalker that is small enough only once the card has left it; and Wilt in the Heat, cast from there, is itself a card that left the graveyard this turn, so it costs {2} less.

**What the tests notice**: with one rule broken in the engine at a time, 24 of 26 breaks failed them, most of them on all four tapes. Among these: Auras that don't phase with their creature,
phasing in every untap step, phased-out creatures that still trigger, changed words that don't reach the ability or the token, Vigor without its counters, Mesmeric Orb, Wheel of Sun and Moon or Choke
doing nothing, simultaneous triggers in the wrong order, counters that don't cancel, and tokens that enter untapped. The two others don't matter in this game: looking back for what triggers as a
creature leaves the battlefield (CR 603.10a; what triggers here stays), and changing the words of a token's name apart from its types.

## The four cards not yet verified

Wheel of Sun and Moon, Wild Evocation, Vigor and Coalition Victory are "compiled", not "verified", in `docs/verified-cards.tsv`. What they lack is the Oracle round trip alone: the renderer words
them differently (`mtg-tools roundtrip --card`). This test plays their abilities hundreds of times and finds them right, but doesn't supply that.

## Then and now

Card texts of 2018 as the paper quotes them, against `data/oracle_cards.jsonl.gz` and `data/comprehensive-rules.txt`.

| Card or rule | Paper | Now | Effect |
|---|---|---|---|
| **Creature type Cephalid** (CR 205.3m) | Stands for symbol 3, the blank | **No longer a creature type**: Cephalids became Octopuses in Oracle with Modern Horizons 3, on June 14, 2024 ([Scryfall's notice](https://scryfall.com/blog/errata-notice-modern-horizons-3-type-changes-227)); 205.3m had the type until then | **The construction as written can't be built**: Artificial Evolution has to name an existing creature type. Any type the construction doesn't use will do; the test uses Octopus. The other 22 types it uses are all still there |
| Rotlung Reanimator, Xathrid Necromancer | "Whenever [card name] or another ... dies" | "Whenever this creature or another ... dies" | None |
| Soul Snuffers, Steely Resolve | "When Soul Snuffers enters the battlefield", "As Steely Resolve enters the battlefield" | "When this creature enters", "As this enchantment enters" | None |
| Illusory Gains | "Whenever a creature enters the battlefield under an opponent's control" | "Whenever a creature an opponent controls enters" | None: the token is Bob's as it enters |
| Mesmeric Orb | "puts the top card of his or her library into his or her graveyard" | "mills a card" (CR 701.17a) | None: milling is still that move, which Wheel of Sun and Moon replaces |
| Wild Evocation, Wheel of Sun and Moon, Vigor, Fungus Sliver, Shared Triumph, Privileged Position, Dread of Night, Choke, Recycle, Prismatic Omen, Cleansing Beam, Infest, Coalition Victory, Blazing Archon, Cloak of Invisibility | as now | the same but for reminder text | None |
| The setup: Artificial Evolution, Glamerdye, Prismatic Lace, Olivia Voldaren, Reality Ripple | as now (as far as quoted) | the same but for reminder text | None |
| Ancient Tomb | "Add two colorless mana to your mana pool" | "Add {C}{C}" | None: it's tapped, and stays so |
| Untap step (CR 502.1, 502.3, 702.26a) | Phasing first, then untapping | The same. A day/night check stands between them now (502.2); it isn't day or night | None |
| Triggers of the untap step (CR 502.4, 503.1a, 603.3b) | Go on the stack in the upkeep with its own, the active player's first | The same. 603.3b now has a second round for abilities that trigger on another ability triggering: there are none | None: Alice's Mesmeric Orb trigger is still under Bob's Wild Evocation trigger |
| Tokens and Auras that phase (CR 702.26d, 702.26g) | Tokens stay, Auras go along | The same | None |
| State-based actions (CR 704.5f, 704.5m, 704.5q) | Toughness 0, +1/+1 and -1/-1 counters cancel | The same | None |

Worked through by hand for one step of each kind (four turns, three turns, an end marker read, the halt): with the blank's type changed, everything goes as the paper says.
The review also played all five tapes with a small model of these cards written from their texts and the CR alone (every trigger, counter and turn); its 2,683 tables are the ones expected here.

**What the paper leaves out**: the creatures of the program are black, so the two Dreads of Night make each 2/2 a 0/0, and Infest takes another 2 on every first turn.
They need +1/+1 counters to begin with, which Table 1 doesn't mention. The test gives each the fewest it can live with (`position` in `turing_machine.rs` says how they follow from the turns).
The paper makes the permanents as token copies (Stolen Identity) and the tape's first tokens as X/Xs (Riptide Replicator); here they are the cards themselves, and 2/2s with counters. Nothing in this game tells them apart.
Table 1 also doesn't say which token Illusory Gains is on at the start: it has to be one that isn't under the head (it would go to the graveyard with it), and the test puts it on the cell next to the head, as if the machine had just come from there.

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

- every token: creature type, power and toughness, color, controller, tapped or not (Infest's -2/-2 still counts at the end of Alice's first turn); so the head's position is compared too;
- the 45 other creatures: types after the text change, colors, controller, counters, power and toughness, damage, phased in or out (which half is there is the machine's state);
- the 36 Cloaks (attached to the same creature, phased with it), the other permanents (there, untapped but for the Ancient Tomb), and where Illusory Gains is;
- both players' life, hands, libraries in order, and empty graveyards;
- the turn number, so that a step takes 3 or 4 turns of Alice's exactly when it should.

At the halt: Alice has won, in the upkeep of her third turn of that step, with Coalition Victory the last thing that resolved and both players at 20 life.

A player asked anything fails the test, unless it's priority with nothing to do but pass.

## Then and now

Card texts of 2018 as the paper quotes them, against `data/oracle_cards.jsonl.gz` and `data/comprehensive-rules.txt`.

| Card or rule | Paper | Now | Effect |
|---|---|---|---|
| **Creature type Cephalid** (CR 205.3m) | Stands for symbol 3, the blank | **No longer a creature type**: Cephalids became Octopuses in Oracle with Modern Horizons 3, June 2024 ([Scryfall's notice](https://scryfall.com/blog/errata-notice-modern-horizons-3-type-changes-227)) | **The construction as written can't be built**: Artificial Evolution has to name an existing creature type. Any type the construction doesn't use will do; the test uses Octopus. The other 22 types it uses are all still there |
| Rotlung Reanimator, Xathrid Necromancer | "Whenever [card name] or another ... dies" | "Whenever this creature or another ... dies" | None |
| Fungus Sliver, Soul Snuffers, Shared Triumph, Steely Resolve | Card name or "enters the battlefield" | "this creature", "this enchantment", "enters" | None |
| Illusory Gains | "Whenever a creature enters the battlefield under an opponent's control" | "Whenever a creature an opponent controls enters" | None: the token is Bob's as it enters |
| Mesmeric Orb | "puts the top card of his or her library into his or her graveyard" | "mills a card" (CR 701.17a) | None: milling is still that move, which Wheel of Sun and Moon replaces |
| Wild Evocation, Wheel of Sun and Moon, Vigor, Privileged Position, Dread of Night, Choke, Recycle, Prismatic Omen, Cleansing Beam, Infest, Coalition Victory, Blazing Archon, Cloak of Invisibility | as now | the same but for reminder text | None |
| Untap step (CR 502.1, 502.3, 702.26a) | Phasing first, then untapping | The same. A day/night check stands between them now (502.2); it isn't day or night | None |
| Triggers of the untap step (CR 502.4, 503.1a, 603.3b) | Go on the stack in the upkeep with its own, the active player's first | The same. 603.3b now has a second round for abilities that trigger on another ability triggering: there are none | None: Alice's Mesmeric Orb trigger is still under Bob's Wild Evocation trigger |
| Tokens and Auras that phase (CR 702.26d, 702.26g) | Tokens stay, Auras go along | The same | None |
| State-based actions (CR 704.5f, 704.5m, 704.5q) | Toughness 0, +1/+1 and -1/-1 counters cancel | The same | None |

Worked through by hand for one step of each kind (four turns, three turns, an end marker read, the halt): with the blank's type changed, everything goes as the paper says.

**What the paper leaves out**: the creatures of the program are black, so the two Dreads of Night make each 2/2 a 0/0, and Infest takes another 2 on every first turn.
They need +1/+1 counters to begin with, which Table 1 doesn't mention. The test gives each the fewest it can live with (`position` in `turing_machine.rs` says how they follow from the turns).
Table 1 also doesn't say which token Illusory Gains is on at the start: it has to be one that isn't under the head (it would go to the graveyard with it), and the test puts it on the cell next to the head, as if the machine had just come from there.

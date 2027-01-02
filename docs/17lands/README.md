# 17lands' public data, compared with this engine

**Attribution.** The figures here and in `docs/agents/reports/seventeen-lands-1.md` are made from the public datasets of
[17lands.com](https://www.17lands.com/public_datasets), licensed under the
[Creative Commons Attribution 4.0 International License](https://creativecommons.org/licenses/by/4.0/). **Changes:** we counted
over many games, per card, and compared the counts with our engine; only such totals and short descriptions of our own are in this
repository. Not one row of the datasets, nor 17lands' lists of cards and abilities, is committed. 17lands doesn't endorse this
project, and the conclusions are ours.

**What may be used.** Only the public datasets, downloaded once into `data/cache/17lands/` (ignored by git). Not the games, drafts
or histories on 17lands' own pages for one player or one game, nor copies of them elsewhere. Nothing is learned or tuned from the
data: it only checks the engine. The tool doesn't look at the columns about the player (rank, win rate, number of games) or the
draft (its id and time).

**Files**, all from that page:

| File | In | For |
|---|---|---|
| `cards.csv`, `abilities.csv` | `data/cache/17lands/` | Arena's card and ability ids, with names and texts |
| `replay_data_public.<SET>.<FORMAT>.csv.gz` | `data/cache/17lands/replay/` | one row per game, what happened in each half-turn |

Scryfall's own map of Arena's ids comes first: `python3 -I scripts/arena_grp_map.py`.

```sh
L=data/cache/17lands; M=data/cache/arena-grp-map.tsv
# Arena's logs, with 17lands' lists as further maps (told from other maps by their headers):
cargo run --release -p mtg-tools -- arena-replay <logs> --grp-map $M --grp-map $L/cards.csv --grp-map $L/abilities.csv --every-state
# The replay data: all four checks, the whole report in a directory:
cargo run --release -p mtg-tools -- lands17 $L/replay/*.csv.gz --report target/lands17
# One check; one card with the half-turns kept (boards by name, no player):
cargo run --release -p mtg-tools -- lands17 $L/replay/<file> --check triggers --card "Fear of Surveillance"
```

`crates/mtg-tools/src/lands17/mod.rs` says what each check does, `--every N` reads one game of N, `--enough N` is for how many
half-turns per file each card is played in for its triggers and outcomes (10), `--min N` the fewest times something is seen before it
is reported (3; with `--min 1` every amount paid is looked for, however rare).

**What to know about the replay data.** A half-turn is a summary: no order, targets, choices, counters, attachments or graveyards,
and nothing of the permanents a player cast in the other player's turn but their mana. The report's sections 3 and 4 have the figures.

- *Mana* is one sum, for whatever it was spent on (wards, doors, mana abilities that cost mana), and now and then it is missing or
  doubled. What plotting a card cost is in it only about one time in five.
- *Cards.* Halves and faces have ids of their own: a door of a Room is cast by the half's id and lies there by the whole card's. The
  cards a player drew and searched for are named in the user's own turns only, and the opponent's hand is a number. A player's own
  face-down permanents are listed as the cards they are. A land that an ability put onto the battlefield from the graveyard is among
  the lands played.
- *Abilities.* A loyalty ability is listed without its cost, and a trigger may be listed by its keyword ("Impending 5—{1}{B}"). An id
  that `abilities.csv` has without a text may be of a triggered or an activated ability.
  Files of games up to about the middle of 2024 have no mana abilities and leave out triggers that went on the stack together; in
  the later ones a mana ability is listed now and then.
- *Taken back.* An ability announced and taken back is listed, mostly with no mana spent; so is a spell, and the card cast in its
  place then isn't.
- *Combat.* The lists of attackers and blockers sometimes hold one declaration several times. The combat damage a player has taken is
  the life they lost in combat, net.
- *What died*: tokens and Vehicles aren't listed, and what is destroyed as a spell ends the turn (Ultima) is still on the board at its
  end.
- *The boards and hands at a turn's end* are from before what happens as it ends: a creature controlled until end of turn is still with
  that player, and what is discarded to the maximum hand size still in hand. The opponent's hand has their next card already now and
  then (above all in LTR). A token that is a copy of a card has the card's id.
- About 2% of the games are there twice, once from each player's side.

## index.tsv

Each disagreement that was looked into, so that nobody does it twice: `check` (costs, triggers, attacks, blocks, outcomes, ids), `card`
(as in Oracle), `what` was seen, `seen` (how often, of how many), `class` and `why`. A new run's report is compared with it by check
and card. The 317 kinds of outcomes that `--min 1` lists besides, seen once or twice, were read as well (Jan 2, 2027) and have no rows.

| Class | Means |
|---|---|
| `engine` | our engine or compiler was wrong; `why` names the fix and its test |
| `arena` | Arena differs from the rules, or from the printed card |
| `dataset` | the game went as we say, and the summary of the half-turn doesn't show it |
| `board` | what decides it isn't in the columns (counters, attachments, graveyards, tricks, unlocked doors), and our reading agrees with it once it's assumed |
| `tool` | `lands17` or `arena-replay` was wrong |
| `open` | not settled |

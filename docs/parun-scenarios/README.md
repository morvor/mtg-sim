# Parun's scenarios, played with this engine

[Parun](https://github.com/tfausak/parun) is another rules engine for Magic, written in Haskell. Its `data/scenarios` holds some 45,000
short scenarios as JSON: a board in the middle of a game, what each player does and answers at each moment, and what is true then. Most
are about one card or one rule. Its own code and data are under the 0BSD licence; the card names, Oracle texts and rules in them are
Wizards of the Coast's. It isn't official: the Comprehensive Rules in `data/`, the cards' Oracle texts and Wizards' rulings win over it.

`mtg-tools parun-scenarios <checkout>` reads a checkout as it runs. Nothing of Parun is in this repository, no scenario, description or
note either: the index names each scenario by its path and says what became of it in our own words, and a test we write because of one
plays a situation of ours and cites the rules.

```sh
git clone --depth 1 https://github.com/tfausak/parun <checkout>    # outside this repository
cargo run --release -p mtg-tools -- parun-scenarios <checkout> --jobs 4 --report target/parun.txt    # all of them; about 2 minutes
cargo run --release -p mtg-tools -- parun-scenarios <checkout> --shard 3/20 --jobs 4                 # every 20th, from the third
cargo run --release -p mtg-tools -- parun-scenarios <checkout> --only copy/cr-707-2 --trace          # questions, answers, log
cargo run --release -p mtg-tools -- parun-scenarios <checkout> --jobs 4 --index                      # and rewrite index.tsv
cargo run --release -p mtg-tools -- parun-scenarios <checkout> --shard 1/20 --jobs 4 --perturb 5     # does a pass mean something?
```

`--only TEXT` (as often as you like) plays those with the text in their path, `--first N` the first N, `--json` writes the scenarios in
our neutral format instead of playing them, `--game-timeout SECS` is the time limit for one (60). A panic or a hang fails that scenario only.

## How it works

1. `crates/mtg-tools/src/parun_scenarios/read.rs` reads a scenario as a `Timeline`. What it can't say it refuses with the construct
   that stops it, and never guesses.
2. `scenario/timeline.rs` is that format, neutral like the one of `xmage-tests`: a board (life, counters, mana, speed, teams, ranges of
   influence, the options of multiplayer games, planar and scheme decks, cards outside the game; permanents tapped, damaged, with
   counters, attached, face down, transformed, controlled by another player), and a list of entries. An entry belongs to a moment (turn,
   step, player) and says what that player does or answers, what is refused them, or what is true.
3. `scenario/exact.rs` sets up the board and plays it; `scenario/exact_ask.rs` answers our questions with the entries of the moment.
4. `scenario/batch.rs` has what it shares with `xmage-tests`: options, time limits, the report, the index.

The board is taken up as if the game had been like that: nothing enters, nothing triggers, the named step is played from its beginning
with its turn-based actions. It ends when nothing is left of the timeline and the step has ended.

### How strict it is

Unlike XMage's tests, these leave nothing to a player's taste: every question with more than one answer is answered in the timeline, but
for priority, which a player passes when nothing is said. So a scenario fails when

- a check doesn't hold, or names an object that isn't there. `$label` is the object the label was given to, and a card that has moved is
  another one (400.7); `Name#2` is the second object of that name that exists, in the order they came to be;
- an action can't be taken, an attack, block or target isn't legal, or what goes with an action (targets, modes, X, the sources tapped
  for mana) is never asked for, or isn't used;
- our game asks something the timeline has no answer to, or the answer isn't one the question allows;
- a moment never comes, or something of the timeline is left at the end, passes included;
- something refused can be done after all. A refusal is tried on the game itself: the action must not be offered, or be reversed as it's
  taken (734.1); an answer must be one the question doesn't allow.

The checks are of everything the format has: all the actions a player is offered, whole zones in their order, the stack, the mana pool,
what attacks and blocks what, characteristics, counters, designations, the result of the game.

### How its questions map to ours

The two games don't always ask the same. Each of these is general, never for one card or scenario:

- Parun doesn't ask what has one answer only (a sole target, an attack that is forced). We take that answer then, and an answer the
  timeline has for it all the same must be the same one.
- One answer of the timeline may be several questions of ours (five cards searched for, one for each colour; each "New target instead of
  ..."), and several of its answers one question of ours ("you may", then what). An answer stays until it's used up.
- An action's own choices are used first, then the answers of the moment, in their order; one that names its source only for that source.
- What pays for something is said as a list of sources: for lands and other mana abilities the engine may use no others
  (`SpecialState::mana_from`), and creatures that convoke, artifacts that improvise and cards that are delved are picked from the same list.
  Mana made beyond what the cost takes stays in the pool.
- What is left to chance (the order after a shuffle or of cards put on the bottom at random, dice, coins, picks at random) comes out as the timeline says, through
  `Agent::chance`; if it says nothing it's random, and noted.
- A question only ours has (the order of things it doesn't think matters, which of two replacement effects applies first where it says
  that by a number of its own, which payment is meant) is played each way, up to 64 ways in all, until one fits everything the scenario says.
  The pass is then *open*: it says that our game can come out like this.

### What a pass leaves open

`open` in the index's note, by kind (`--trace` says what), after `open: `:

- *an answer nobody asked for*: an answer that our game never asked for. Usually there was nothing to choose for us; everything done and checked was the same.
- *a question only this engine asks*: answered so that the scenario fits (above).
- *something left to chance* that the timeline says nothing about.

What isn't compared: the total cost an action's `cost` names (that it's paid from the sources said is), and which restrictions mana in
a pool carries (its colours are).

`--perturb N` tests the runner: each scenario that passes is played again up to N times with one thing it says changed (a number
off by one, tapped for untapped, a name left out of a list, a refusal said to be done, something done said to be refused), and must fail.
@PERTURB@

## The index

`index.tsv` has a row for each scenario: `scenario` (its path below `data/scenarios`, without `.json`), `status`, `ref` (our test as
`tests/<dir>/<file>.rs::<fn>` in `crates/mtg-engine`, a register entry as `interp:<id>`, or a gap's place) and `note`. `--index` rewrites the
statuses the tool finds itself and keeps the ones a person gave as long as the scenario still fails; with `--only` or `--shard` it rewrites
those rows only. The rows are sorted by path, one line each, so two people's changes to different rows merge.

| Status | Meaning | Given by |
|---|---|---|
| `pass` | everything the scenario says holds in our engine. Its `ref`, if any, names the test of ours for a bug it found | tool |
| `fail` | something differs, not looked at yet | tool |
| `untranslated` | the note names the construct that stops it: `view X`, `answer X`, `card X` (one we don't have or don't support) | tool |
| `parun-wrong` | the rules say otherwise: the note names the rule | person |
| `outdated` | a dated rules or Oracle change overtook it | person |
| `differs` | both are allowed, or a decided reading of ours is another one | person |
| `harness` | the game wasn't played as meant | person |
| `engine-gap` | our engine is wrong or can't do it, and the fix waits: the note or `ref` says where | person |
| `covered` | an existing test of ours has the answer | person |

To triage a failure: derive the answer from the Comprehensive Rules, the Oracle texts and the rulings before deciding who is right, and
never change an expected value to fit the engine. Fix an engine bug generally, with a test in our own words that cites the rules.

## Where it stands

By directory, or for scenarios in none by the rule their name begins with (the tool prints this table):

@TABLE@

What stops the most untranslated ones:

@STOPS@

Written against commit cfbb1afe0 of Parun (Dec 2026).

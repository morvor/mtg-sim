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
cargo run --release -p mtg-tools -- parun-scenarios <checkout> --jobs 4 --report target/parun.txt    # all of them; a minute and a half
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
  The pass is then *open*: it says that our game can come out like this. A scenario that fails each way is told by the way that came nearest.
- A question we ask where the scenario says nothing, because it takes the choice to be impossible (608.2d), is a failure, not a choice made for it.
- Cards of a library that nobody can tell apart are any of those with that name; one that was looked at, or put back, is a new object once the
  library is shuffled or put in order (701.20d-e), and is counted anew by `Name#2`.
- What a question offers can be checked too (`view Prompt`): it's compared as our question is asked, before it's answered. If we never ask it,
  the scenario counts as untranslated.
- Special actions (playing a land, turning face up, suspending, ending an effect, ignoring one for a turn, discarding a card or paying life for mana where an
  effect allows it) are taken like others, and offered or refused by name.

### What a pass leaves open

`open` in the index's note, by kind (`--trace` says what), after `open: `:

- *an answer nobody asked for*: an answer that our game never asked for. Usually there was nothing to choose for us; everything done and checked was the same.
- *a question only this engine asks*: answered so that the scenario fits (above).
- *something left to chance* that the timeline says nothing about.

What isn't compared: the total cost an action's `cost` names (that it's paid from the sources said is), and which restrictions mana in
a pool carries (its colours are).

`--perturb N` tests the runner: each scenario that passes is played again up to N times with one thing it says changed (a number
off by one, tapped for untapped, a name left out of a list, a refusal said to be done, something done said to be refused), and must fail.
Over a tenth of the scenarios (4,000 that pass), 25 of 17,122 changes went unnoticed, 0.15%, all in passes that are open: a question that is tried each way
found one that fits the changed scenario too (whether to tap or untap, when an answer nobody asked for was meant), or the change is to
the order of things the scenario leaves to us.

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

| Area | Scenarios | Pass | of them open | Fail | Untranslated |
|---|---|---|---|---|---|
| casual variants (900-905) | 886 | 369 | 67 | 26 | 491 |
| combat (506-511) | 955 | 760 | 89 | 74 | 121 |
| copies (707) | 370 | 302 | 72 | 4 | 64 |
| layers (613) | 557 | 460 | 52 | 23 | 74 |
| others, by subject | 7399 | 5662 | 997 | 415 | 1322 |
| others, one card each for the most part | 33593 | 31771 | 5276 | 703 | 1119 |
| replacement and prevention (614-616) | 869 | 675 | 188 | 25 | 169 |
| teams and multiplayer (800-811) | 465 | 315 | 72 | 80 | 70 |
| all | 45094 | 40314 | 6813 | 1350 | 3430 |

The failures of layers, replacement and prevention, and copies have been judged: each has a status other than `fail` in the index.

What stops the most untranslated ones:

- a check of what a question to a player offers (`view Prompt X`) other than objects, players, a number, modes, attackers or blockers, or of a
  question we don't ask: 355. What was asked in the past (`view Asked`), what a player has seen (`view Witnessed`, `view Seers`) and
  what dealt damage (`view DamageDealt`) are Parun's own records, with no equal here: 797.
- cards we don't support (`docs/DEFERRED.md`: Contraptions, stickers and others) or that Parun made up (`Synthetic ...`).
- a game begun from decks, with its mulligans (128), and subgames (24).
- an answer said to be one the game didn't offer (99), an answer we've no question for that decides what follows: which costs are chosen (`answer ChooseCost`,
  57), which mana is spent (32), bands (28).

Written against commit cfbb1afe0 of Parun (Dec 2026).

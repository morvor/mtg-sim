# XMage's tests, played with this engine

[XMage](https://github.com/magefree/mage) (MIT licence) is another program that plays Magic, written by many people. Its own test suite
sets up games, plays them and says what should come out: an outside check of ours, by people who read the rules on their own. It isn't
official: the Comprehensive Rules in `data/`, the cards' Oracle texts and Wizards' rulings win over it, and a test may expect what XMage
does, or what the rules said once.

`mtg-tools xmage-tests <checkout>` reads a checkout as it runs. Nothing of XMage is in this repository: the index names each test and
says what became of it, in our own words, and a test we write because of one plays a situation of ours and cites the rules. If XMage's
code or a test's text is ever copied or closely translated into this repository, its MIT notice comes with it.

```sh
git clone --depth 1 https://github.com/magefree/mage <checkout>    # outside this repository
cargo run --release -p mtg-tools -- xmage-tests <checkout> --jobs 4 --report target/xmage.txt   # every test; about 2 minutes
cargo run --release -p mtg-tools -- xmage-tests <checkout> --only MorphTest#testCopy --trace    # one test: questions, answers, log
cargo run --release -p mtg-tools -- xmage-tests <checkout> --index       # and rewrite index.tsv
```

`--first N` plays only the first N tests (by class and method name) that can be translated, `--json` writes the scenarios instead of
playing them, `--game-timeout SECS` is the time limit for one test (60; an unoptimized build is slower). A panic or a hang fails that test only.

## How it works

1. `crates/mtg-tools/src/xmage_tests/java.rs` parses the Java of the tests and the base classes they extend.
2. `xmage_tests/translate.rs` runs a test method and writes down what it asks for as a `Scenario`: the cards in each zone, what each
   player does and when, their answers in order, and what is checked. It knows the methods of `CardTestPlayerBase`, and the classes that
   set up another game: three and four players (whom one may attack, how far one's influence reaches, 800-802), Commander with the
   commanders and decks of XMage's lists (903), and the classes "with AI helps", whose players also choose where a test says nothing. A
   test that uses anything else is refused, with the construct that stopped it. It never guesses.
3. `crates/mtg-tools/src/scenario/mod.rs` is that format: neutral (nothing in it is XMage's or ours) and written as JSON, so that
   another source can feed the same runner.
4. `scenario/run.rs` plays the scenario and checks it. `scenario/ask.rs` answers the engine's questions with the scenario's answers, and
   `scenario/text.rs` tells which of our abilities, options and objects a text of the scenario means.

The two engines don't ask the same questions in the same order. An answer that doesn't fit the question asked waits for one it fits, and
a question without an answer gets the likeliest one; the report notes each (`note`). So a failure is a lead, not a verdict: first see
in the trace whether both games did the same thing.

A pass, on the other hand, must mean something. Besides a check that doesn't hold, a test fails when

- an action, an attack or a block it asks for is never taken, or a target it gives is never asked for;
- an answer isn't one the question allows (the engine would quietly answer something else);
- nothing of it is checked, unless everything it does happened, every question asked has its answer and every answer its question.

How an answer meant for XMage's question is read as one to ours (`scenario/tests.rs` has a case of each):

- "None" for a target of a spell answers an earlier "target" of its text that had nothing to choose from, which we don't ask about.
- The number X, or how often a cost is paid, is how many cards the next answer names, if there's no number.
- Naming what "you may choose ... and pay {2} for each of" is choosing to, and paying; a cost a player says no to isn't offered to them
  again as what happens "if you don't".
- Paying life instead of mana (K'rrik) is a yes or a no only if the next answer is one.
- With nothing said, a copy is of the object with the greatest mana value there is, and "untap up to" takes as many of one's own as it can.
- What the scenario sets isn't asked: the permanents there from the start enter as it says and for nothing, and a coin flip whose result it
  gives has no use for a call.
- A creature that has to attack or block does so in a declaration that doesn't name it, and attacks whom the player's next targets say.
- A die roll whose result is given is that player's own next one.
- "None" for a target of one opponent's answers an opponent we don't ask about, there being nothing to choose from.
- "No mode" ends the modes chosen, and is the whole answer if none has to be chosen.
- How much mana of each color is one answer for each color, in the order white, blue, black, red, green.
- "Yes", "yes", a card: exile a card, from the hand, that one, where we ask to choose from the hand or graveyard at once.
- An answer an AI player isn't given gets the likeliest one, which isn't always the AI's: it doesn't tap creatures to convoke beyond what the
  spell needs.

An ability a test names by the beginning of its text is the one with that text, never another that only costs the same. "Can be played" means that it can be finished, targets, costs and all. A power and
toughness of 0/0 is also how a test says that something has none (208.3).

A card counts under the names it has where it is: in a graveyard not by its back face's or its Adventure's name, and a Room with both doors unlocked only by its whole name. A token may be called by
its subtypes alone ("Goblin" for a Goblin Token).

And a pass says what the test asked for that the game had no use for (`open`, below): an answer nobody asked for (the other engine asks
more: often a choice with one candidate, or whether to do something and then to what), an attack or block the rules don't allow (some
tests try one on purpose), a check that nothing has a name, or can be done, that nothing in the game has (a typing error in the test,
say), and anything before the game starts or after it ends. Such a check doesn't count as one.

## The index

`index.tsv` has a row for each test: `test` (path of the class below `org/mage/test`, `#`, method), `status`, `ref` (our test as
`tests/<dir>/<file>.rs::<fn>` in `crates/mtg-engine`, a register entry as `interp:<id>`, or a gap's place) and `note`. `--index` rewrites
the statuses the tool finds itself and keeps the ones a person gave as long as the test still fails. A note's part after `open: ` is the
tool's too: what a passing test leaves open, by kind (`--trace` says what).

| Status | Meaning | Given by |
|---|---|---|
| `pass` | every check of the test holds in our engine. Its `ref`, if any, names the test of ours for a bug it found | tool |
| `fail` | something differs, not looked at yet | tool |
| `untranslated` | the note names the construct that stops it | tool |
| `ignored` | XMage skips it (`@Ignore`) | tool |
| `xmage-wrong` | the rules say otherwise: the note names the rule | person |
| `outdated` | a dated rules or Oracle change overtook it | person |
| `differs` | both are allowed, or a decided reading of ours is another one | person |
| `harness` | the game wasn't played as meant (a question only XMage asks, a list only its screen shows) | person |
| `engine-gap` | our engine is wrong or can't do it, and the fix waits: the note or `ref` says where | person |
| `covered` | an existing test of ours has the answer | person |

To triage a failure: derive the answer from the Comprehensive Rules, the Oracle texts and the rulings before deciding who is right, and
never change an expected value to fit the engine. Fix an engine bug generally, with a test in our own words that cites the rules.

Written against commit 81dbdc23 of XMage (Dec 23, 2026).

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
playing them, `--altered` and `--altered-answers` play copies of the tests that pass, each with one thing changed (below; with `--trace`, the trace of each copy that passes too), `--game-timeout SECS` is the time limit for one test (60; an unoptimized build is slower). A panic or a hang fails that test only.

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
- it expects the game to refuse something and nothing of the kind is refused (or the game refuses something else first), or what it tries
  never came up: a card the player doesn't have, an ability of nothing in play, a target that is nothing, an answer to a question nobody asked;
- an answer isn't one the question allows: a mode that can't be chosen, a name no card has, amounts that don't add up (the engine would quietly answer something else);
- nothing of it is checked, unless everything it does happened, every question asked has its answer and every answer its question.

`--altered` tries whether that holds (`xmage_tests/altered.rs`): each copy of a passing test expects another number, name or answer in one check, takes the text
from a made-up card, or names other mana to pay with, and should fail, or leave more open. Of 30,655 copies (Jan 2), 97 don't: 14 change a check the index has as open already,
62 a check in a loop over nothing or in the branch of an "if" that isn't taken, as in XMage, 20 take the text of a made-up card the test doesn't use or of one that isn't to do
anything there, and one names another color of mana to add, which the test doesn't look at.

`--altered-answers` gives another answer to one question (the other of yes and no, a number one higher, the name of nothing), or expects something nobody tried to be refused. Every such refusal is
noticed (Jan 2); of 9,503 answers in all, 915 aren't: 588 are of tests that leave something open anyway, after 286 the game goes on differently in what the test doesn't look at (another mode, room
or target, one counter more), and 41 change nothing (another number rolled with the same result, what follows a refused action). So it shows where a test looks at less than it plays.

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
- What is asked kind by kind (counters to move or remove) is one answer for each kind, in the order XMage's table of counters has them.
- Damage divided with nothing said, where a test may leave choices open: lethal to each in turn as far as it goes, the rest to the first. Combat damage with nothing said: lethal to each blocker, the rest
  to the player with trample, else to the first blocker.
- X with no number, in a cost that names a card ("discard a card with mana value X"), is that card's.
- "Yes", "yes" (or "no") to "sacrifice a permanent? If you don't, ... unless you discard a card" is whether to do either, then whether the
  first, where every "yes" is followed by another such answer; otherwise each is the answer to one of the two.
- "No", "no", "yes" to new targets for a copy are about its targets one by one, and to "search your library, hand, and/or graveyard" about the zones.
- Whether to pay for each of several spells and abilities (Whirlwind Denial) is answered from the top of the stack down.
- "Yes" to one of several other costs is the first of them. "No" to a kicker that can't be paid, which we don't ask about, is skipped.
- An answer about one replacement effect that is named comes after those about another applied first.
- What lets a card be cast ("Court", "Without paying mana cost") is skipped where we don't ask which, and where we ask for which type a card of two is
  cast with nothing said, it's not the one a later card of the test needs.
- "Then sacrifices the rest" is answered by what to keep. One answer names all the materials to craft with, if it's enough of them.
- The order of triggers goes by their texts word for word first, and triggers of one text stay together; "enough" for an order of copies is skipped.
- A creature tapped for convoke after "enough" still is. "Cast up to two" and the like are answered card by card. "No" to a card in hand takes the top one.
- "Not on the stack" in a condition is about the spell, not about an ability of a permanent of that name.
- A turn an effect ends before the step the test stops at goes on to that step of the next one, as XMage's does.

What a test can ask for beyond playing cards (each with a case in `scenario/tests.rs` too):

- *A refusal.* A test that expects an error is played only if the error is one the rules define: an action that can't be taken, a target
  that can't be chosen. It passes if our game refuses that, and what was refused is taken back. Errors about the test's own words (a wrong
  mode number, an answer left over) aren't played. An action is refused if the card or ability is there when it's tried (a card not in a
  library, unless the player sees it on top), and so is the target it gives, if that's what's wrong with it. A choice is refused if the
  player had it (or there was a target with nothing to choose from) and what they say is there, but isn't among what they can choose; an
  answer that is merely left over isn't refused. Of the answers nobody asks for, those that go with a refused action are as expected and
  the others stay open. `--trace` says what was refused.
- *A turn taken back* (`rollbackTurns`): the game goes back to the snapshot of that turn's beginning, and what the test does after it is done there.
- *Planes* (901): the plane is put face up in the command zone. *Companions* and what is chosen before the game begins: from the sideboard, by the
  first answers; a color nobody chose is the one the deck needs.
- *How many abilities* a permanent has, of a keyword or by the text: all of it if it ends with a period, otherwise its beginning.
- A target "null" with a condition on the stack: for an ability the condition isn't checked, as XMage doesn't; for a spell it is.
- A player given as a target who can't be one (hexproof) is left open, as an attack the rules don't allow: the checks say what comes of it.
- A spell is cast face down or for bestow only if the test says so; "can be played" means in any way.

- *Values of the game.* Nothing is played while a test is read, so what it looks up (a permanent's power, whose turn it is, how many cards a library has)
  is written down as an expression (`scenario/code.rs`) that `scenario/eval.rs` works out when the game is there: at the end, or at the step and for the
  player of a `runCode`. It can name a permanent by name and controller, the objects of a zone, the players, the stack, the attackers, and ask for what the rules give them
  (name, types, colors, abilities, counters, attachments, ...), compare, count, filter and go through lists, keep values, and choose between two checks. What changes the game from
  inside isn't part of it. A name nothing in the game has makes the check one of nothing (`open`), and a value asked of something that isn't there fails. `--trace` shows what each check, condition and loop saw.
- *Cards made up for the test*: a custom card with its types, cost, size and Oracle-like text, compiled like any other card (`xmage_tests/translate/custom.rs` maps
  the constructors, each only with the arguments it knows; what an effect class does is read in XMage's source). If our compiler can't read all of the text, the test is `untranslated`. Of two cards made up with one name the second gets a suffix, and a test that then speaks of that name isn't played.
- *The mana a player could have* (`scenario/mana.rs`): every order and choice of the mana abilities they can activate is tried on copies of the game, up to 12,000 states of it; the
  amounts that no other way exceeds are compared with those the test lists. Mana of limited use is left out.
- *Paying by hand* (`disableManaAutoPayment`): only mana already in the pool pays, and the colors a test names one by one must be what was spent (if another type in the pool paid for generic mana, that stays open: we don't ask which). What it doesn't pay with mana is
  paid by the creatures, artifacts or cards it then names (convoke, improvise, delve).

More about the answers:

- "Yes" or "no" is never about which cards to scry or surveil. One answer names all the cards to put away; those put on top or on the bottom are then ordered one by one, the last without an answer.
- A kicker nobody says anything about isn't paid. Phyrexian mana nobody says anything about is paid with life only if the player may and can.
- A player who has left the game waits for nothing. A merged permanent's text is that of all its cards.
- A test that says every choice has to be given (strict) and does nothing else than let the game go by passes if the game asked nothing.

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
tool's too: what a passing test leaves open, by kind (`--trace` says what). The rows of tests that XMage removed or renamed are dropped, and
named as the index is written: if one has a `ref` or a note of ours, see where the test went.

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

Written against commit eedea43e of XMage (Dec 31, 2026).

# Other programs' structured cards beside ours

Four other projects describe every card's abilities as data. `mtg-tools card-votes` reduces their cards and our compiled ones to the
same small facts (facets) and reports only those on which two or more **unrelated** sources disagree with us. A lead is a reason to
read the card again, never a reason to change it: what is right comes from the Oracle text, the rulings and the Comprehensive Rules.

## Sources

Read at run time from checkouts outside this repository. Nothing of theirs is copied here: no code, no card data, no texts.

| Letter | Source | Licence | Read at |
|---|---|---|---|
| F | [Forge](https://github.com/Card-Forge/forge), card scripts | GPL-3.0 | `76c6d508aa37b6257b91bdb09289c8195bb6ce7a` |
| M | [mtgish](https://github.com/i5jb/mtgish), `data/mtgish.lines.json` | MIT | `862c17d026e6372e2f5f94920cb8b563dc3b3375` |
| U | [Parun](https://github.com/parun-mtg/parun), `data/cards/` | 0BSD | `1e90e8fe043d2e8983f2daeda686c7a3d661655a` |
| P | [phase.rs](https://github.com/phase-rs/phase), its published `card-data.json` of Jan 1, 2027 | MIT or Apache-2.0 | `1e789facb3fa486d720c8e3035a03d74bb073fc5` |

Three groups vote: **Forge**, **mtgish with Parun**, **phase.rs**. Parun's cards were first translated from mtgish's, so those two count
as one. The evidence, and how far phase.rs is independent, is in the [report](../agents/reports/card-votes-1.md#the-voting-groups).

A face is left out of a source that gives another Oracle text for it than `data/`, and so are the 389 cards phase.rs parsed with
warnings. The 1,988 it marks as misparsed are compared like the others: the mark names one thing that is wrong (a dropped qualifier, a
wrong player ...), and the rest of the card may still be right.

## How to run

```sh
cargo run --release -p mtg-tools -- card-votes --forge <checkout> --mtgish <checkout>/data/mtgish.lines.json --parun <checkout> \
    --phase <card-data.json> --summary --report target/card-votes.tsv
```

Each source is optional; with all four a run takes about 40 seconds. `--card "Name"` prints a card's leads, with `--dump` every side's
facets; `--examples flt:20` prints leads of one class; `--rank N` the leads up to that rank (1: two groups say the same thing that we
don't; 2, the default: two groups differ from us, each in its own way; 3: as 1 or 2, but mtgish and Parun, who have one vote, don't agree
on it, and without them there aren't two groups).

Two options say what the method can't see:

- `--known` puts 103 misreadings this project once had (the table of `docs/ROUNDTRIP.md`) back into the compiled cards and counts how
  many the vote reports: 19, of the 54 that change a facet at all.
- `--without RULE[,RULE]` turns mapping rules off, or the two abstentions `open` and `unaligned`, to read what they hide.

## What the mapping rules hide

A rule drops a difference that is nearly always one of writing. The abstentions `open` and `unaligned` leave out what can't be compared.
Each can also drop a misreading of ours: `may-words` hid one of those found in card-votes-1, `words` two and `open` seven. So a new run is
worth as much as the reading of what its rules hide. "Hidden" counts the leads that only appear without the rule; "read" says how many of
them were read for card-votes-1, with our compiled ability beside the text where a misreading was possible.

| Rule | A difference is dropped when | Hidden | Read |
|---|---|---|---|
| `absent` | one side says nothing about it (who does an instruction, its amount, the zone an ability works in ...), which isn't taken for "none"; qualifiers, instructions, keywords, costs, durations and modes are compared even so | 12,101 | about 1,100: all 464 on which the three groups agree on a card below the verified tier, 134 at random (seeds 20270102 to 20270105), 60 more of the compiled tier (20270115), all on whose turn, a trigger's subject, the number of targets, conditions and who pays, and all where only the sources name an actor, an amount or an object |
| `open` | a reader met something there that it doesn't know, so what it lacks isn't counted | 3,101 | 1,691: all on which the three groups agree, all of the smaller classes and of the compiled tier's qualifiers and instructions, of the others 95 at random (20270203, 20270204) |
| `unaligned` | two groups have nothing like an ability of ours, so there is no facet to compare | 2,453 | 145: all 58 triggered abilities of the lower tiers, and 87 at random (20270201, 20270202) |
| `words` | only we have a qualifier, an instruction, a cost or a keyword, and the text has words for it | 950 | all |
| `ctrl-own` | one side says who controls a card and the other who owns it, in an ability that names a zone other than the battlefield | 771 | 45 (20270113) |
| `open-yes-no` | it is whether something is optional, conditional or modal, or which event is replaced, and one side has something there that its reader doesn't know | 416 | all |
| `event-part` | it is one of a trigger's several events ("enters or dies"), which a source writes as two triggers | 197 | 30 (20270108) |
| `obj-same` | both sides name one same object, whatever else either lists | 111 | 45 (20270111) |
| `flt-told` | the text tells the qualifier in another way: only creatures attack, "enchanted land", a measure that is an amount or a test | 106 | 45 (20270114) |
| `loop-player` | ours takes the player from a loop ("for each opponent, ... that player controls") | 99 | 30 (20270112) |
| `paid-with` | only one side says what is paid or what a payment is made with | 94 | 89 |
| `soft` | it is one of ten instructions that each source splits or names in its own way ("look at", "attach" ...) | 79 | 30 (20270110) |
| `one-phrase` | it is one of six phrases, each with an exception of its own ("the same is true for ...") | 69 | all |
| `no-words` | only the source has a qualifier, an instruction, a cost or a keyword, and the text has no words for it | 60 | 36 (30 of them at random, 20270109) |
| `may-words` | we read something as optional, the text has a word for that ("may", "if" ...), and some source reads an option there too | 58 | all |
| `tgt-none` | the source has no target in the ability, and the text has: that of a part it has as an ability of its own ("when you do") | 38 | all |
| `who-each` | several players act, each in turn on one side and as one on the other | 36 | all |
| `dur-words` | only we have a duration, and the text has words for one | 22 | all |
| `if-words` | as `may-words`, for conditions | 18 | all |
| `two-names` | it is one instruction with two names (four pairs) | 17 | all |
| `tgt-other` | "another target ..." or a second target: which of the two is the other one | 10 | all |
| `may-both` | an instruction is there twice, optional once ("instead") | 7 | all |
| `subtype-creature` | one side adds "creature" to a creature type | 6 | all |

A rule can be narrowed where one source reads what the others don't. Three were: `may-words` and `if-words` only hide a lead if some
source reads an option or a condition there too, `paid-with` doesn't hide a payment that no instruction of ours could be, and `ctrl-own`
only works on abilities that name a zone. That brought 29 more leads, none of them a misreading.

The modules are in `crates/mtg-tools/src/card_votes/`: a reader for each source and one for our compiled cards, `facet.rs` (what is
compared, and how a reader says that it doesn't know) and `vote.rs` (alignment, voting, mapping rules).

## The index

`index.tsv` has a row for each lead of rank 1 or 2 of the last run, and for those that led to a fix, whichever rank they had or rule hid
them. `ability` is the number of the ability among ours (empty: the whole face), `facet` what differs, `difference` what the sources have
(`+`) and only we have (`-`), `sources` who disagrees with us.

| Status | Meaning |
|---|---|
| `our-bug` | we misread the card; fixed, with the test in `ref` |
| `sources-wrong` | at least one of the disagreeing sources misreads the card, checked in its data |
| `representation` | both sides mean the same and write it differently, or our reader sees only a part of it |
| `judgment` | the rules leave it open; `ref` names the register entry |
| `out-of-scope` | not a card we compile |

Every lead was read against its Oracle text. The notes say what kind of difference it is; most are written once for the kind, not for
the card. A `representation` row doesn't promise that each source is right about the card.

`cargo test -p mtg-data` checks that the rows are well formed and that the tests they name exist (`crates/mtg-data/src/card_votes.rs`).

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

A face is left out of a source that gives another Oracle text for it than `data/`, and so are the cards phase.rs itself marks as
misparsed or parsed with warnings.

## How to run

```sh
cargo run --release -p mtg-tools -- card-votes --forge <checkout> --mtgish <checkout>/data/mtgish.lines.json --parun <checkout> \
    --phase <card-data.json> --summary --report target/card-votes.tsv
```

Each source is optional; with all four a run takes about 40 seconds. `--card "Name"` prints a card's leads, with `--dump` every side's
facets; `--examples flt:20` prints leads of one class; `--rank N` the leads up to that rank (1: two groups say the same thing that we
don't; 2, the default: two groups differ from us, each in its own way; 3: one group only).

Two options say what the method can't see:

- `--known` puts 103 misreadings this project once had (the table of `docs/ROUNDTRIP.md`) back into the compiled cards and counts how
  many the vote reports.
- `--all-tokens` also reports what only we read although the ability has words for it. Without it such a difference is dropped, since
  nearly always a source keeps the same words in another part of the ability. The price: a qualifier we attach to the wrong noun of
  its sentence isn't reported, except in a target.

The modules are in `crates/mtg-tools/src/card_votes/`: a reader for each source and one for our compiled cards, `facet.rs` (what is
compared, and how a reader says that it doesn't know) and `vote.rs` (alignment, voting, mapping rules).

## The index

`index.tsv` has a row for each lead of the last run, and for those that led to a fix. `ability` is the number of the ability among
ours (empty: the whole face), `facet` what differs, `difference` what the sources have (`+`) and only we have (`-`), `sources` who
disagrees with us.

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

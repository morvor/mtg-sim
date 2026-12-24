# Release notes that Scryfall's rulings lack

Wizards publishes each set's rulings as release notes. Scryfall has most of them (`data/rulings.jsonl.gz`), but not all: on Dec 24, 2026, 619
card notes on 333 cards of four sets were missing. This folder lists which cards they are about, so that they can be tested like rulings.

**The notes' text is Wizards': it is never committed.** The index has a hash of each text; a test describes the situation in our own words.

## Files

- `notes.tsv`: `key<TAB>date<TAB>url`, one line per document. The date is the day it was published.
- `index.tsv`: `id<TAB>notes<TAB>batch<TAB>status<TAB>reason<TAB>cards`, one line per missing note. `id` is the first 8 hex digits of the SHA-256 of the
  text as `scripts/release_notes.py` normalizes it. `status` is `open`, or `exempt` with a reason (the standard of
  `docs/rulings-exemptions/`). A cited note stays `open` here: the citation is in the test.

| Key | Release notes | Missing |
|---|---|---:|
| `msh` | Marvel Super Heroes, Jun 12, 2026 | 468 |
| `mbc` | Mystery Booster Commander Edition, Aug 3, 2026 | 135 |
| `fra` | Reality Fracture, Sep 18, 2026 | 5 |
| `trk` | Star Trek, Oct 30, 2026 | 11 |

A note counts as missing when no ruling in `data/` has the same text, whatever the card. Differences in punctuation, symbols, and
the card's own name aren't counted. Some of the rest are an existing ruling in new words: the test that covers the ruling can cite the note too.

## Working a batch

```sh
python3 -I scripts/release_notes.py fetch DIR       # the four pages, into a folder outside the repository
python3 -I scripts/release_notes.py show DIR N01    # the batch's open notes that no test cites, with their text
python3 -I scripts/release_notes.py show DIR "Captain America, Wings of Freedom"
python3 -I scripts/release_notes.py summary         # open, cited and exempt, by batch
```

A batch is worked by the rulings brief of `docs/agents/worker.md`. Where that says `ruling!("Card", "substring")`, the citation is the card and the
note's id, which name the document (with its link and date) through the index:

```rust
release_note!("Captain America, Wings of Freedom", "1a2b3c4d");
```

## After a data refresh

`fetch`, then `index` rewrites the index: notes Scryfall has gained disappear from it, and a test that cites one fails until the citation is a
`ruling!`. New sets with missing notes get a line in `notes.tsv` first.

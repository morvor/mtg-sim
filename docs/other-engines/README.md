# What other implementations got wrong, checked on this engine

Bug lists of other Magic programs name situations that experienced implementers got wrong. Each entry is played out here, so that
nothing is done twice. Such a list can be wrong itself: the right behaviour comes from the Comprehensive Rules in `data/`, the cards'
Oracle texts and the rulings first, then a test asserts it, then the engine runs.

## Sources

| `source` | What | `link` is relative to |
|---|---|---|
| `gorge-bugs` | the bugs of XMage, Forge and phase.rs that [gorge-compliance](https://github.com/adams-shaun/gorge-compliance) (Apache-2.0) confirmed or suspects, `docs/upstream-bugs.md` | <https://github.com/adams-shaun/gorge-compliance/blob/7eb242e6a810128dfc9952aea87b5e5158de401e/> |
| `gorge-verdicts` | its verdicts marked `xmage_wrong` or `gorge_wrong` (`oracle/compliance/verdicts/*.jsonl`), by the verdict's id | the same |
| `gorge-drafts` | its drafts of bug reports with no row in `upstream-bugs.md` | the same |
| `gorge-diagnosed` | its register of differences with the reading that decided each (`oracle/xengine/diagnosed.tsv`, archive `diagnosed/shard-*.tsv`): what the rows above didn't have | the same |
| `mtgo` | [Magic Online's patch notes](https://www.mtgo.com/news/), June 2022 to December 2026: the fixes that say how a card or rule should behave | <https://www.mtgo.com/news/> |

Read Dec 24, 2026 (gorge-compliance at that commit), the register of differences Dec 25. The register has 966 rows for about a hundred causes: 707 rows are
faults of its own test program, 144 (about 50 causes) of XMage or Forge, 115 (47 causes) of gorge. Every cause of XMage's and Forge's is indexed by a row that
explains it (some have more than one, when another card or situation shows it); of gorge's own only those whose cards no test here played, and a few others
([report](../agents/reports/other-engines-spot-check.md), "Gorge's register").

The lines of the patch notes about the interface, the store, events, display, sounds, undo or crashes with no situation given
aren't indexed, and a fix announced twice has one row. A note that doesn't say what the program did is described by the situation.

Never copy the code or scripts of XMage or Forge (Forge is GPL-3.0), nor the text of an entry: describe the situation in our own words
and link to it.

## The index

`index.tsv` has a row for each entry: `source`, `link`, `cards` (those the source names; if it names none, those the tests play),
`status`, `ref` (tests as `tests/<dir>/<file>.rs::<fn>` in `crates/mtg-engine` and register entries as `interp:<id>`, separated by `; `)
and `note`, in our own words: what the other program does, unless it says otherwise.

| Status | Meaning |
|---|---|
| `agrees` | the rules and the engine agree with the source, and a test written for the entry says so (an older test may be named with it) |
| `covered` | an older test, named, already asserts the same thing |
| `differs` | the source is wrong: the note says why |
| `outdated` | a dated rules or Oracle change overtook the entry |
| `out-of-scope` | nothing an engine can test: no situation given, dropped by the source, the other program's interface, cards of `docs/DEFERRED.md` or not supported yet, conceding without priority (`interp:concede-with-priority`) |

`cargo test -p mtg-data` checks that the rows are well formed and that the tests and entries they name exist
(`crates/mtg-data/src/other_engines.rs`).

# Card support, round 7: the cards of the data refresh of Dec 24

Planned in `data-refresh` (docs/agents/items/data-refresh.md, Part 2). Earlier rounds: `card-support-plan-6.md` and before. Inputs and the
check script: `round7/`.

## Baseline

- `mtg-tools card-coverage` with the data of 2026-12-24: 32,674 paper cards counted (32,111 before), **32,543** fully supported (99.6%).
- Unsupported: **131 cards, 139 texts** (`round7/baseline.tsv`). 35 cards with 38 texts are the deferred ones of round 6
  (`round7/deferred.tsv`, unchanged). The other **96 cards with 101 texts** are new, and this plan places them.
- Of the 563 new counted cards (new, or legal for the first time), 467 (83%) compile without a change. **Ten of these do the wrong thing**
  (`cards7-review`), found by the refresh's review, which read all 467 compiled forms; 62 don't pass the round trip.

## Method

Each text's first failing piece was found with `round3/autoprobe.py`, and the doubtful ones drilled with some 85 hand-written probes
(`round3/probe.py`); what compiles and what fails is in each list's `note`. The items group texts by the engine or grammar area they need. Factor:
1.0 is grammar over what the engine has; higher where engine work is expected. No card was searched for one-offs: every ability compiles
(CLAUDE.md), one card or many.

## Work items, in the order to run them

| # | Item | Texts | Cards | Unlocked alone | Factor | Unlocked / effort | What |
|---:|---|---:|---:|---:|---:|---:|---|
| 0 | `cards7-review` | - | 67 | - | - | - | Ten new cards (and Kenessos) that compile but do the wrong thing, then the new cards that don't pass the round trip |
| 1 | `cards7-names` | 11 | 11 | 10 | 1.0 | 0.91 | Card names shortened to a title and a surname, and mode titles with commas |
| 2 | `cards7-statics` | 19 | 19 | 18 | 1.4 | 0.68 | Static abilities, "enters with" and replacement effects |
| 3 | `cards7-trek` | 18 | 17 | 17 | 1.4 | 0.67 | Star Trek mechanics in the forms that fail: assimilate from exile and libraries, differently named lands, creature types among non-Borg creatures, dilemmas counted, beam me up granted |
| 4 | `cards7-libraries` | 19 | 19 | 19 | 1.6 | 0.62 | Cards of other players' libraries and hands, casting them, and one-off card moves |
| 5 | `cards7-combat` | 12 | 12 | 11 | 1.5 | 0.61 | Goading for a duration, combat choices, and players or Auras as the object of an effect |
| 6 | `cards7-deck` | 6 | 5 | 4 | 1.3 | 0.51 | Commander deck construction (rulebreaker), the starting deck, eminence |
| 7 | `cards7-history` | 16 | 16 | 14 | 1.7 | 0.51 | Turn and game history, triggers on unusual events, and spells picked out by order |

Totals: 101 texts on 96 cards. Three cards need two items: Dr. Beverly Crusher (names, statics), Sahir, Visitor in Darkness (deck, history) and
The Unluckiest Planeswalker (history, combat). Ensign Pavel Chekov (trek) also needs the short names of `cards7-names`.

Two at a time fit these machines. `cards7-review` first, alone or beside `cards7-names`; then `cards7-names`, alone or beside `cards7-statics`; then trek with libraries, combat with deck, history last.
`cards7-libraries` and `cards7-history` both touch casting.rs: not together.

After the cards: the rulings (`items/rulings-oct26.md`), then a sweep of the newly supported cards (CLAUDE.md, "Incremental refresh").

## Decisions needed

Nothing here blocks an item. For the user:

1. **Conjure on paper cards** (answered Dec 24: "defer this for now"; what works stays, Perforator Crocodile and the rest wait, docs/DEFERRED.md). Fourteen counted paper cards conjure. Eleven were counted before (as cards of Mystery Booster 2 and of Mystery Booster
   Commander Edition, legal in Commander); Case of the Lost Witness, Oracle of the Alpha and Perforator Crocodile are new. The Comprehensive Rules
   (2026-11-06) don't mention conjure, but the release notes of Mystery Booster Commander Edition (2026-08-03) say how to do it at a table. The
   engine has it (`kw/conjure.rs`) and most of these cards compile, while DEFERRED.md still lists the mechanic as digital only and defers Sigardian
   Evangel and Pearl Collector under that heading. **Recommendation:** treat conjure as supported on paper cards, with the release notes as the
   source, and keep "perpetually" (Pearl Collector), boons (Tenacious Pup) and the rest deferred. The same notes also say how "perpetually" works at a table
   (note 6d0b4fcc, Pearl Collector), so the user may take both; keeping it deferred is for its cost: effects that follow a card through every zone. If conjure is accepted, Sigardian
   Evangel's text moves from `round7/deferred.tsv` and DEFERRED.md to `cards7-libraries`. `cards7-libraries` has Perforator Crocodile on
   that footing; if the user prefers to defer conjure, that text moves to `round7/deferred.tsv`.

No other new mechanic needs a decision: assimilate, dilemmas and beam me up are in the CR (701.72, 700.17, 702.196), rulebreaker is an
ability word whose deck rules are in 903.5, and the engine has all four.

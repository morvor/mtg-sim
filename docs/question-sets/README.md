# Published question sets, checked against the engine

Rules questions that judges published with their answers, and what became of each here. They are oracles nobody on this project
wrote, but none is official: the Comprehensive Rules in `data/`, the cards' Oracle texts and Wizards' rulings win over them, and an
answer may predate a rules change. RulesGuru's questions, the first such set, keep their own folder, `docs/rulesguru/`, under the same rules.

**Never commit the text of a question or an answer.** This repository is public, and neither blog below grants reuse. A test describes
its situation in our own words, without the players' names, and cites the question: `question!("name-the-rule", "sos-22");`.
Nothing here may feed the training of a model.

## The sets

The sources are listed in one place, `SOURCES` in `crates/mtg-data/src/question_sets.rs`: name, title, author, folder and how a link follows from an id.

### `name-the-rule`: the set quizzes of The Name of the Rule (110)

By Simon Matthee, on the blog [The Name of the Rule](https://blogs.magicjudges.org/nametherule/). The blog states only that it is
"unofficial Fan Content permitted under the Fan Content Policy". Ids are `<set>-<the question's number on the page>`, and the link is
`https://blogs.magicjudges.org/nametherule/rules-quiz-<set>/#question-<number>`. Fetched Dec 31, 2026.

| Ids | Set | Published |
|---|---|---|
| `spm-1` to `spm-25` | Marvel's Spider-Man | 2025-10-01 |
| `tla-1` to `tla-19` | Avatar: The Last Airbender | 2025-11-20 |
| `ecl-1` to `ecl-24` | Lorwyn Eclipsed | 2026-01-23 |
| `tmt-1` to `tmt-20` | Teenage Mutant Ninja Turtles | 2026-03-04 |
| `sos-1` to `sos-22` | Secrets of Strixhaven | 2026-04-29 |

### `no-mercy`: No Mercy 1-4 (64)

On the blog [Judging FtW](https://blogs.magicjudges.org/ftw/), which states no terms. The questions have no numbers on the page, so ids are `<article>-<place on the page>`. Fetched Dec 31, 2026.

| Ids | Article | Published |
|---|---|---|
| `1-1` to `1-20` | <https://blogs.magicjudges.org/ftw/2014/12/09/107/> | 2014-12-09 |
| `2-1` to `2-20` | <https://blogs.magicjudges.org/ftw/2015/12/15/no-mercy-2-2015-12-15/> | 2015-12-15 |
| `3-1` to `3-15` | <https://blogs.magicjudges.org/ftw/2016/12/17/no-mercy-3/> | 2016-12-17 |
| `4-1` to `4-9` | <https://blogs.magicjudges.org/ftw/2017/12/31/no-mercy-4/> | 2017-12-31 |

## The indexes

`<source>/index.tsv` has a row for each question, in the natural order of the ids: `id`, `status`, `ref` (tests as `tests/<dir>/<file>.rs::<fn>` in
`crates/mtg-engine` and register entries as `interp:<id>`, separated by `; `) and `note`, in our own words.

| Status | Meaning |
|---|---|
| `open` | not looked at yet, or waiting for something the engine lacks (named in the note) |
| `agrees` | the rules, the set's answer and the engine agree, and a test cites the question |
| `covered` | an existing test, named, already asserts the same thing |
| `differs` | the set's answer isn't the engine's: the note says why, with a dated source or the register entry |
| `outdated` | a dated rules or Oracle change overtook the answer |
| `out-of-scope` | cards of `docs/DEFERRED.md`, tournament policy, nothing an engine can test |

`cargo test -p mtg-data` checks that the indexes, the citations and the register agree. `cargo run --release -p mtg-tools -- question-coverage`
counts the questions by source and status; `--source <name>`, `--list <status>` and `--batch <name>` narrow it down.

The order of work on a question: our own answer from the rules first, then the test, then the set's answer, and only then the engine (`docs/agents/items/rulesguru.md`).

## Adding a source

1. Read its terms and its robots.txt; write them down here, with the attribution, dates and links.
2. Add a row to `SOURCES`. Its `link` turns an id into an address and returns `None` for anything that isn't an id of the source, which is how malformed ids are found.
3. Add its folder with an `index.tsv` that has every id as `open`. With `batches: true` it also needs a `batches.tsv` (`<batch><TAB><ids>`) that has every open question in exactly one batch.

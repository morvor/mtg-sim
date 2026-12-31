# RulesGuru's questions, checked against the engine

[RulesGuru](https://rulesguru.org), created by Isaac King, is a public database of Magic rules questions written by many people and
reviewed by its admins. It is an oracle nobody on this project wrote, mostly for interactions of several cards. It isn't official: the
Comprehensive Rules in `data/`, the cards' Oracle texts and Wizards' rulings win over it, and an answer may predate a rules change.

This folder records what became of each question here (other sets of questions: `docs/question-sets/`, with the same files, check and command). It doesn't contain any question or answer. To read question 1234, open
<https://rulesguru.org/?1234>, or fetch it with `scripts/rulesguru_fetch.py`.

## Attribution and terms

The questions are RulesGuru's (<https://rulesguru.org>) and, in its words, "the intellectual property of Isaac King". Its About page
(read Dec 24, 2026) says: "Any individual or organization may freely utilize questions from RulesGuru for any non-commercial purpose
so long as proper attribution is provided", and "RulesGuru data may not be used for the development of machine learning models without
first obtaining explicit permission." This project is neither commercial nor used for that (the user, Dec 24, 2026). So:

- **Never commit the text of a question or an answer.** This repository is public. A test describes its situation in our own words
  and cites the question by its id: `rulesguru!(1234);`, short for `question!("rulesguru", "1234");`.
- Nothing here may feed the training of a model. If that or the engine's non-commercial use changes, ask the site's owner first.
- The API (<https://rulesguru.org/api/documentation/>) allows one request every 2 seconds. We ask for up to 20 questions a
  request, wait five minutes between requests (one a minute was refused on Dec 30), and send none more that day once the site has
  refused one (HTTP 429). A session fetches only the questions it works on, into a folder outside the repository.

## Files

- `index.tsv`: a row for each question: `id`, `status`, `ref` (tests as `tests/<dir>/<file>.rs::<fn>` in `crates/mtg-engine` and register
  entries as `interp:<id>`, separated by `; `) and `note`, in our own words.
- `batches.tsv`: the questions in batches by the rules they cite (`<batch><TAB><ids>`), one batch a session.

| Status | Meaning |
|---|---|
| `open` | not looked at yet |
| `agrees` | the rules, RulesGuru and the engine agree, and a test cites the question. Also where RulesGuru calls the answer unclear and the engine's is one it leaves open: the note then starts with "RulesGuru: unclear" and the ref names the register entry, if the reading needs one |
| `covered` | an existing test, named, already asserts the same thing |
| `differs` | RulesGuru's answer isn't the engine's: the note says why, with a dated source or the register entry |
| `outdated` | a dated rules or Oracle change overtook the answer |
| `out-of-scope` | cards of `docs/DEFERRED.md`, tournament policy, nothing an engine can test |

## The batches

Fetched Dec 24, 2026: 1,485 questions, ids 2 to 7790. The API answers "Incorrectly formatted json" when a request's range has a broken
question: none of the ids 2270–2329 and 4160–4163 could be fetched, so they have no row. A question is in the batch of the section it cites most
rules of (the less cited section on a tie).

| Batch | Questions | CR sections |
|---|---|---|
| `rg-00` | 58 | those tagged "Unsupported answers" (their authors say the rules don't settle them), up to id 4159. Done (rulesguru-1), so no longer in `batches.tsv` |
| `rg-01` | 18 | those with the same tag after id 4159. Done (rulesguru-2) |
| `rg-02` | 102 | 100–110 |
| `rg-03` | 111 | 111–118 |
| `rg-04` | 99 | 119–302 |
| `rg-05` | 103 | 303–500 |
| `rg-06` | 100 | 502–601 |
| `rg-07` | 100 | 601–603. Done (rulesguru-rg07) |
| `rg-08` | 100 | 603–608. Done (rulesguru-rg08, and the last 20 in rulesguru-6) |
| `rg-09` | 100 | 608–613. Done (rulesguru-2) |
| `rg-10` | 90 | 613–615. Done (rulesguru-10) |
| `rg-11` | 86 | 616–701. Done (rulesguru-6) but for eight that aren't fetched yet (6477, 6514, 6670, 6886, 7167, 7233, 7419, 7758): the site answered HTTP 429 on Dec 30, at the sixth download of 20 questions, one a minute |
| `rg-12` | 100 | 702 |
| `rg-13` | 105 | 703–712 |
| `rg-14` | 59 | 714–903 |
| `rg-15`, `rg-16` | 77 each | they cite no rule; by tag |

## Checks

The site fills its questions' card names into templates, so the cards change from one request to the next. A test plays the situation
out with one set of fitting cards.

`cargo test -p mtg-data` checks that the index, the citations and the batches agree (`crates/mtg-data/src/question_sets.rs`).
`cargo run --release -p mtg-tools -- rulesguru-coverage` (or `question-coverage --source rulesguru`) counts the questions by status and says what each batch has left; `--batch <name>`
and `--list <status>` print rows. The order of work on a question is in `docs/agents/items/rulesguru.md`: our own answer from the rules
first, then the test, then RulesGuru's answer, and only then the engine.

# final-decision-review: research every decision again, at the end of the project

WHY: the user, Dec 24: "at the end of the project, we should have an agent go back to do deep research on all descisions we made to
confirm them." The decisions were made over three months, some before online research was part of the routine (Dec 23), and the CR and
the rulings have changed since. Run it **last**: after every other item, rulesguru.md and the data refresh included, on the final data/.

## What is reviewed

Every entry of the interpretation register (365 on Dec 24): those the user decided, those a worker decided, and any still provisional; every reading
marked "unresolvable by the current rules"; docs/RULING_DISCREPANCIES.md; and the answers in docs/agents/items/user-decisions-*.md that led to no entry.
Order: the user's decisions first, those against the recommendation or with a confidence below 75% at the front; then the workers'
interpretations and deviations; policies last (most are the program's own choices, which no outside source can confirm: check only that no rule
contradicts them).

## How (sessions of about 25 entries, grouped by rule area; effort max)

1. **Blind researcher.** Gets the entry's Question and the cards only, not our Decision, Why or Alternatives. Works out the answer from
   data/ and outside sources: the CR and its dated changes, every ruling on every card of that wording, release notes and update bulletins, answers by
   rules managers and NetReps, the judges' forum and blogs, Cranial Insertion, Ask a Magic Judge, RulesGuru, Stack Exchange, the newsgroup archives (tools and
   sites: docs/agents/worker.md). Gives an answer, a confidence, and quotations with dates and links.
2. **Comparison** with our Decision and Why. Where they differ, a skeptic argues for each side.
3. **Check of our own evidence:** each quotation in the entry is still in its source, and its date and link are right.
4. **Outcome**, one per entry: `confirmed-official`, `confirmed-unofficial`, `nothing-found` (say what was searched), `weakened`, `contradicted`.

## What happens with the outcomes

- Nothing the user decided is changed without the user's answer. `contradicted` and `weakened` go to the user, five at a time, with
  Now / For / Against / Recommend and a confidence.
- A worker's own decision that is contradicted by an official source is fixed, with its test, and reported.
- Each entry gets a line "Final review (date): outcome, the best source".
- Report: docs/agents/reports/final-decision-review.md: counts by outcome, every contradiction, and the questions worth sending to
  Wizards (with D2, the discrepancy log).

DONE when every entry has an outcome and the user has answered every contradiction.

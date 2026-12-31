# rulesguru: check the engine against every RulesGuru question

WHY: the user, Dec 24: "We should also leverage rulesguru as much as possible." RulesGuru (https://rulesguru.org) is a public
database of rules questions (1,487 on Dec 24, 2026) written by many people and reviewed by its admins, many of them judges. It's
an oracle nobody on this project wrote, for interactions of several cards, where our own tests are likeliest to share a
misreading. It isn't official: the CR, Oracle texts and rulings win over it, and an answer may predate a rules change.

## The site's terms (its About and API pages, read Dec 24, 2026): keep to them

- "Any individual or organization may freely utilize questions from RulesGuru for any non-commercial purpose so long as proper
  attribution is provided." The questions are "the intellectual property of Isaac King". So **never commit a question's or an answer's
  text** (this repository is public and MIT): describe the situation in your own words, and cite the question's id and link.
- "RulesGuru data may not be used for the development of machine learning models without first obtaining explicit permission."
  Nothing here may feed a model's training. The user says the engine is meant neither for that nor for commercial use
  ("Neither", Dec 24); if that changes, ask the site's owner first.
- The API (https://rulesguru.org/api/documentation/) allows one request every 2 seconds: send one every 6, 20 questions a request
  (`count`, `previousId`), and stop if the site refuses. Fetch once, in rulesguru-1; the later sessions fetch only their own ids.
  Leave `from` out or generic: never the project's or the user's name.

## rulesguru-1: the tool, the triage and the first 58
DONE Dec 24. The 58 (rg-00): 42 agree, 9 covered, 7 differ, 0 outdated. The site has the tag "Unsupported answers" on 76 questions, not 58: the other
18, after id 4159, are batch rg-01. The API gave nothing for ids 2270-2329 and 4160-4163 (docs/rulesguru/README.md).


1. Fetch every question (all levels, complexities and legalities, `"tags":[]`) into the session's scratchpad, outside the
   repository. The API fails on some ids: step past them and list them.
2. `docs/rulesguru/index.tsv`: `id<TAB>status<TAB>test or register entry<TAB>note in our own words`, statuses `open`,
   `agrees` (a test pins it), `covered` (an existing test already asserts the same thing: name it), `differs` (see below), `outdated` (the
   rule or Oracle change that overtook it, dated), `out-of-scope` (docs/DEFERRED.md, tournament policy, untestable).
   `docs/rulesguru/README.md`: what it is, the attribution (RulesGuru, created by Isaac King, https://rulesguru.org), the terms above.
3. `rulesguru!(1234);` beside `cr!` and `ruling!` in crates/mtg-data (fails if the id isn't in the index), a check in
   `cargo test -p mtg-data` that the index and the citations agree, and `mtg-tools rulesguru-coverage` (counts by status).
4. The 58 questions tagged "Unsupported answers" (their authors say the rules don't settle them), about 20 of which touch no
   entry of our register. For each: what the engine does, whether an entry covers it, and what RulesGuru says.
5. Split the rest into batches of about 100 by the rules they cite, `docs/rulesguru/batches.tsv` (ids only).

## rulesguru-2 and on: one batch a session
Done: rg-10 (rulesguru-10, Dec 24): 77 agree, 10 covered, 3 differ (447, 4825, 6132, errors of theirs), 0 outdated; two engine bugs. Left to look at:
a permanent entering together with one whose "as this enters" pays life or discards (Vilis with Phyrexian Processor, Bone Miser with Heightened
Awareness) triggers on that: done by engine-fixes-dec24-2 (Dec 25; register `done-as-a-permanent-enters-is-part-of-its-entering`).

rg-08 (rulesguru-rg08, Dec 25): 80 of 100: 78 agree, 1 outdated (2106: the mana ability rule of August 2026), 1 differs (164: that rule, and an error of
the site's); five engine bugs and one of the compiler, three of them found by the review. The site answered HTTP 429 (too many requests) on the 81st, at
one every 6 seconds, one id a request, so nothing more was sent. The other 20 (batches.tsv) are open.
The coordinator, Dec 25: try them again on Dec 26 at the earliest, with the next batch: 20 questions a request, at most one request a minute; at another
429, stop for that day and report it. The same pace holds for every later batch. (The merge left four engine bugs to this item, not five: xmage-tests-1 had one first.)

rg-08's other 20 and the first 33 of rg-11, up to id 525 (rulesguru-6, first half, Dec 30): 49 agree, 1 covered, 3 differ (521, 524, 525: errors of
theirs about tokens that Crafty Cutpurse or Gather Specimens gives to another player, register
`who-creates-a-token-that-enters-under-another-players-control`), 0 outdated. Four engine bugs. Met while testing 338: Panglacial Wurm could be cast from
below the top four cards an Aven Mindcensor leaves the search. Found by the review: it was offered again once the same search had found cards, and to the
searching player when Opposition Agent's controller decides; and Crafty Cutpurse's player created and owned the tokens it gives them ("if you would
create", "whenever you create" and "each player gains control of all creatures they own" went by that). One provisional entry:
`crafty-cutpurse-doesnt-return-a-token-gather-specimens-takes`. The test of 524 expected the wrong owner.
Left as it is: 173's ten draws within a draw overflow the 2 MB stack of a test thread in a debug build, so its test takes a larger one. `mtg-sim`, `Session`,
the fuzzers and the settle and stack comparisons give their games 256 MB, and each draw within a draw uses up a replacement effect (614.5), so a game can't
nest without end. (The layers, combat and costs comparisons leave their games the default 2 MB, in release builds.)

For each question, in this order:
1. Read the question and work out the answer from the CR in data/, the Oracle texts and the rulings **before** reading RulesGuru's.
2. Write the test, asserting the answer the rules give (`cr!`, `ruling!`, `rulesguru!`), **before** running the engine on it. Never fit
   an expected value to what the engine did. The site fills card names into templates: a test with one fitting card is enough.
3. Compare the three: the rules reading, RulesGuru, the engine.
   - All agree: `agrees`. An existing test already asserts exactly that: `covered`, no new test.
   - The engine alone differs: an engine bug. Fix it generally, with the test.
   - RulesGuru differs from the rules reading: an investigator and a skeptic (effort max) on the current CR text; then `outdated`,
     or an error of theirs, or a provisional entry when the rules leave it open.
   - RulesGuru contradicts an entry **the user decided**: change nothing; record it in the entry's Why as evidence against, and
     put it first in your report.
Reviewer at effort max before landing; the reviewer re-derives every `outdated` and `covered` and 20 of the `agrees`.

DONE when no question is `open`, and each `differs` has a fix, a dated reason or a register entry the user has seen.

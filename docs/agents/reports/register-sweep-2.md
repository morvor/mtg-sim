# register-sweep-2: every behavioral difference written since Nov 10 registered or fixed

Work item `register-sweep-2` (docs/agents/items/register-sweep-2.md), Dec 2026. Written
incrementally; the sections below are filled as the work lands.

## Scope and method

"Written since Nov 10" is measured against `1f65b7e` (the last first-parent commit before
2026-11-10 00:00 UTC; the session's clone was shallow from Nov 12 and was deepened first).
The brief's "~263 files" was the shallow clone's root commit counting every item file as new:
`git log --since=2026-11-10 --name-only -- docs/agents/items` on the full history lists 39
item files, and `git diff 1f65b7e HEAD -- docs/agents/items` 47 (46 `.md`, one deleted
`.tsv`), about 3,400 added lines; register-sweep-1.md and register-sweep-2.md themselves were
left out. The other sources, the same way: docs/MUTATION.md (+1,859 lines: the "Second round,
Nov 2026" and the Nov 10–12 second runs of layers.rs, casting.rs, triggers.rs and zones.rs),
docs/ROUNDTRIP.md (regenerated tables; 2 new prose blocks), docs/PROPERTIES.md (3 rows, 1
note), docs/EVERY_CARD.md (the Nov 20 sweep), docs/agents/reports/*.md changed since Nov 10
(8 files) and the 98 docs/agents/yield.tsv rows dated Nov 10 to Nov 22.

Each passage containing "Remaining", "Not done", "unless noted", "deviation",
"approximation", "we chose", "reading", "equivalent", "today's cards", "in practice", "no
card", "latent", "left", "not fixed", "provisional", "judgment call" (and every block of a
"Remaining", "Left", "Not done", "Gaps", "Noticed, not investigated" section) was extracted
with its heading path and read; for each behavior it names, the register, the tests and the
code were checked. Outcomes, in register-sweep-1's terms:

- **registered as X**: a new register entry (provisional unless a source decides it);
- **cited X**: an existing entry already registers the behavior and a test pins it;
- **fixed in commit Y**: a plain bug, small, fixed here with a regression test;
- **handed to gaps-inventory**: a plain bug (the CR, Oracle text or a ruling settles it) not
  small enough to fix here, recorded in docs/agents/engine-gaps.md (or already in
  gaps-inventory's own sweep, which reads the same "Remaining"/"Latent" passages);
- **not a difference**: wording, a plan or brief, tooling, or a behavior the CR settles and
  the engine follows; the reason is given.

## Part 2: deciders of the entries that named none

docs/DECISIONS.md listed 73 entries (the brief said 68; five more landed since) under
"Naming no decider". Each now opens its Decision line with who decided it, from the commit
that added the entry (`git log -S"## <id>:"` on the full history) and every later commit that
changed its Decision line (each register file parsed before and after each of the 340
commits that touched docs/interpretations/):

- **Decided by the worker of item X, accepted by its review** where the entry came in an
  implementer's commit and the item has commits labelled review: 43 entries (22 of them the
  policies and defaults item interpretation-register registered on Oct 21 from the engine's
  existing behavior).
- **Decided by the worker of item X, revised (or narrowed) by its review**: 12 entries, where
  the review's commit changed the Decision line.
- **Decided in the review of item X**: 10 entries the review itself wrote (property-gaps-1,
  rulings-P003, rulings-P069, rulings-P088, rulings-P110, small-fixes-4 ×2, mutation-2's
  replacement.rs review ×3).
- **Decided by the worker of item X (unreviewed: no review of the item is on record)**: 8
  entries, from items whose history has no commit labelled review: cards2-open-issues
  (`unbounded-number-ceiling`, `rider-order`), property-tests-2
  (`deck-order-ids-before-shuffle`), cards4-costs-mana-replacements
  (`shared-color-source-locked`, `per-source-prevention-division`), rulings-P031
  (`cost-paid-reflexive-trigger`), rulings-P066 (`cast-order-as-chosen`), register-fixes-1
  (`choose-for-each-player-distinct-objects`).
- Later extensions are named after the decider ("extended by item p005-flagged-bugs (Nov 5)
  and in the review of rulings-P167 (Nov 19)"), and the 61 entries that existed before
  decision-audit-1 (Nov 20) say they were checked (or, for `cost-paid-reflexive-trigger` and
  `choose-for-each-player-distinct-objects`, reworded or corrected) by it.
- None was decided by the user: the five of the 73 that the user-decision items mention
  (`default-first-listed-choice`, `default-order-as-listed`, `hidden-information`,
  `mill-until-stops-when-nothing-moves`, `mandatory-loop-detection`) are mentioned only as
  the default an answer falls back to or as related work, never as a decision of the entry.
  Entries resting on a ruling (decisions-log-1's "Left": `player-destroys-chosen-permanents`,
  `dice-highest-result-ties`, `shield-divided-among-recipients`, ...) keep the worker as the
  decider, as the brief asks; their Why lines name the ruling.

docs/DECISIONS.md now has "0 of them naming no decider"; `interpretations --check` passes.

## Part 1: the sweep

(Filled below as each source is done.)

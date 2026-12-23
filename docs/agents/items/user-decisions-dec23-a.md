# user-decisions-dec23-a: implement the user's answers, events and range

The answers are in `docs/agents/items/user-decisions-dec23.md` (read its Notes and Online research too; the coordinator keeps
editing that file: don't edit it). The full case for each row is in `docs/agents/reports/decisions-brief-2.md`. This item does
rows **93, 46, 104, 16, 83, 82, 12, 98**; user-decisions-dec23-b does the others at the same time.

## Work
1. **93** `damage-life-loss-per-source`: all damage dealt to a player at the same time is one loss of life, the total ("whenever a
   player loses life" triggers once for it; Ob Nixilis, Captive Kingpin's special case folds into it). Life gained stays per source
   (119.9, 702.15e). Loss replacements (Worship and the like) keep working on the whole event. The label in the replacement comparison goes.
2. **46**: follow CR 118.12 for "if you do / doesn't / can't" after a replaced action, tokens and moves alike. This is
   `docs/agents/items/if-you-do-replaced-action.md`, option (A), now unblocked: do that item (case cr-09 included). "When you do" stays event-based.
3. **104** `land-play-replaced-into-another-zone`: the land was played wherever it ended up; triggers and "if you played a land this turn"
   (River of Tears) agree. Row 103's Decision text follows.
4. **16** `entry-order-chosen-before-control-changes`: the player the permanents now enter under orders their entry effects.
5. **83, 12** (switch) and **82** (keep, decided): with a limited range of influence only what the trigger condition names must be in range.
6. **98** `who-faces-a-dilemma`: a triggered ability removed after its modes were chosen still counts; quote the 2026-10-07 rulings as text
   (they aren't in data/ yet, so no `ruling!`); test the untested paths named in engine-gaps.md "CR 2026-11-06 follow-ups".
7. For each row: mark the entry decided by the user (their words and date from the answers file), fix what the brief's "Corrections to make in the
   register" lists for these entries, update tests, re-sweep the cards a fix touches (`--names`, --threads 2).
Reviewer at effort max. Yield row; notify.

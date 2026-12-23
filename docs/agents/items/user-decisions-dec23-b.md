# user-decisions-dec23-b: implement the user's answers, costs, combat, copies and triggers

The answers are in `docs/agents/items/user-decisions-dec23.md` (read its Notes and Online research too; the coordinator keeps
editing that file: don't edit it). The full case for each row is in `docs/agents/reports/decisions-brief-2.md`. This item does
rows **29, 42, 45, 95, 5, 6, 2, 39, 31, 41** (switches) and **40, 74** (keep, decided); user-decisions-dec23-a does the others at the same time.

## Work
1. **29** Trinisphere: only mana counts toward the minimum (a Phyrexian symbol announced as 2 life doesn't; {2/G} paid with {G} is one). The
   automatic payment must settle such symbols before the minimum applies. The costs-diff label goes: the comparison must then agree.
2. **42** legend rule by name; **45** the replacement's "you" (the permanent's controller, 109.5) reveals and shuffles the card into its owner's library,
   recorded as shuffling another's library when it is; **95** keep the targets that fit and ask for the rest (as `together-choice-completed-by-the-player`).
3. **5** Season of the Witch: a creature that could attack only by paying is spared; one that could have attacked some player, planeswalker or battle
   without paying isn't. **6** General Jarkeld and Sorrow's Path: judge the blockers an attacker would end up with as a block (menace and similar
   limits count); tapped blockers as now. Camouflage's own entry isn't part of this.
4. **2** Titania's Song's lingering effect applies to every noncreature artifact until end of turn, newcomers included.
5. **39** "when ... this turn" delayed triggered abilities outlast 514.2 (they trigger in the cleanup step, then 514.3a); "this turn" continuous effects
   don't. Decide "until end of turn, whenever ..." abilities from the rules, or register it provisional: no source covers that wording.
6. **31** Celestial Dawn's "only" beats other spend permissions. **41** a condition on the top card doesn't see a card that isn't revealed yet.
7. For each row: mark the entry decided by the user (their words and date from the answers file), cite the online sources in its Why, fix what the
   brief's "Corrections to make in the register" lists for these entries, update tests, re-sweep the cards a fix touches (`--names`, --threads 2).
Reviewer at effort max. Yield row; notify.

**Added Dec 23, 07:45 UTC (after more research):** row 40 is kept only for what asks who or what caused a modified event (Psychogenic Probe, Widespread Panic, Sacred Ground). The half about "one or more
cards are put into exile" by your own Rest in Peace or Kalitas (Hero of Bretagard, Ranar) stays PROVISIONAL: outside evidence leans the other way and the user will be asked again. Don't cite Nathan
Long's May 2017 answer on Kalitas and Anointed Procession: CR 614.16 overtook it. Row 39: a trigger worded "until end of turn, whenever ..." has no source either way: register it provisional.

# replace-ref-update: the replacement reference brought up to the CR of 2026-11-06

Item: docs/agents/items/replace-ref-update.md. Branch `wip/replace-ref-update` (worker, Dec
23). Background: nversion-replacement-4's report. Every change in `crates/mtg-replace-ref`
was written by a clean-room agent (it read only that crate, `data/`, `crates/mtg-data`'s
macros and the judges' answers named in its briefs) from briefs in rules terms; the worker,
who read the engine, wrote none.

One slip: after its code and tests of Dec 23's second round were final, the agent ran an
unlimited `git log -3` and saw the messages of three commits about the engine, the comparison
and the register (7dec2e942, e3fe41e85, d8c57fa6c). It opened none of them and changed no
behaviour after it in that round; its later briefs came with git limited to its crate.

## Reference (clean-room agent)

| Part | Commit | Change | Rules and sources |
|---|---|---|---|
| 1 | 0afc2e9 | Reading 22 (new): 614.13a as now worded: an object entering or leaving any zone in the same step can't be chosen to move for an "as enters" effect or an entering cost; choices that move nothing (copying, revealing) are free | 614.13a, 113.6h |
| 2 | 8164cb9 | The two missing tests of nversion-replacement-ref-tests-1 (that item is done): counters on a card moving between two zones other than the battlefield; only the ability of Vorinclex that applies is chosen among | 122.2, 616.1, 616.1e |
| 3 | f5d2be8, c67aa5e | Reading 3 rewritten: one simultaneous step is one group. What replaces one of its events is part of it, the effects that apply are those that existed as the step was proposed, and draws, "then" and 615.5's effects come after. Also fixed: a stack overflow when damage replaces the life loss that damage causes | 614.4, 614.6, 121.7, 615.5; Nathan Long, Jan 4, 2018, topic 40342 |
| 4a | 2fff6c4 | Reading 13: "the first one they draw" counts cards drawn, not an attempt from an empty library | 121.1, 121.4, 104.3c, 704.5b |
| 4b | 803dc2d | Reading 23 (new): a floor on a life total looks at the whole damage event | 120.4d (its Worship example), 120.3f, 510.2 |
| found | 06b7447 | Two "sacrifice a permanent" in one step take two permanents | 400.6, 701.21a |
| found | ae65f5a | Reading 24 (new): a player who loses leaves at once with their objects; the last one left has won; all losing is a draw | 104.2a, 104.3f, 104.4a, 104.5, 800.4a |
| found | dea47ca | Reading 25 (new): an instruction is worked out when it's carried out: Lich's Mirror's "your life total becomes 20" after a draw Words of Worship replaced | 119.5, 608.2c |
| found | e4d8fde | Reading 12 rewritten: how every permanent of the step enters is worked out, with everything else where it is, before anything its effects have players do is done (Thromok the Insatiable devouring Corpsejack Menace); Thief of Blood's effect added | Callum Milne, Jan 6, 2017, topic 31843, and Dec 8, 2014, Cranial Insertion 1470; `entries-worked-out-before-anything-moves` |
| found | dd312f2 | A static ability's "you" is its object's current controller, its owner once the player who had borrowed it left | 109.5, 800.4a |
| found | 28b936a | Reading 26 (new): how often a prevention effect's additional effect happens: once for all the damage a one-use effect or a static ability prevents at the same time; for damage that can't be prevented, once per source | 615.5, 615.8, 615.12, 615.13; the rulings under `unpreventable-damage-once-per-source` |

What was tested and already right: two Lotus Vales entering with two other lands (one enters,
the other goes to the graveyard), two Sheltered Valleys, Thunder-Thrash Elder and Clone.

257 tests, no warnings. One old expectation was wrong in part 4b
(`cr615::r615_5_additional_effect_happens_right_after`: 120.4d's example has the life Awe
Strike's kind of effect gives in the damage event), and one pinned the old reading 12
(`cards_enter::land_equilibrium_and_the_lands_own_replacement`).

Every diff of the crate was read by the worker and by a reviewer.

## Harness (`crates/mtg-replace-compare`)

- Labels of the reference's old readings are gone, so a difference there is a finding now: the
  life floor; a one-use prevention's life gain; Kalitas's Zombie with a dying Grumgully's
  counter; The Darkness Crystal's life for a dying Plague Drone or Rampaging Ferocidon;
  permanents entering with one that paid a cost; two Lotus Vales; a Lotus Vale paid for with
  what moves with it. Since research-settled-1 was merged, also what another effect had
  settled about an entry its own "instead" replaces.
- `replacing-instructions-run-as-the-effect-applies` is left for Lich's Mirror only, whose
  shuffle ours performs as the effect applies: the same events and the same game afterwards.
  The old label accepted any order of the groups when a sequence had moved, and hid an engine
  bug (the first below).
- New label, `entries-worked-out-before-anything-moves`: Land Equilibrium after Heart of
  Yavimaya's own effect (see Left).
- The summary counts and names the effects that exist, aren't translated and weren't offered;
  damage dealt as though by a source with infect, and an effect of what entered during the
  event, are skipped with the reason.
- About 60 more scenarios (171 now, 72 before; about 40 came with the merges).

## Counts

Compared / agree / disagree / trivial / skipped; nothing to triage in either run.

| Source | Before (engine 9a168b2, reference before the item) | After (merged with b36aa0cb0) |
|---|---|---|
| Scenarios | 82 / 78 / 4 / 67 / 2 | 193 / 180 / 13 / 131 / 4 |
| The engine's tests | 9,077 / 9,024 / 53 / 55,456 / 3,293 | 12,901 / 12,834 / 67 / 64,554 / 7,411 |
| Random decks, 300 games | 26 / 23 / 3 / 0 / 14 | 22 / 22 / 0 / 0 / 15 |
| Random decks from the replacement pool, 300 games | 3,870 / 3,814 / 56 / 24,452 / 1,350 | 3,819 / 3,819 / 0 / 25,510 / 1,300 |
| Corpus decks, 300 games | 7,067 / 6,765 / 302 / 19,439 / 43 | 7,047 / 6,879 / 168 / 19,501 / 20 |
| All | 20,122 / 19,704 / 418 | 23,982 / 23,734 / 248 |

The engine tests skip 4,118 more groups than before. About 3,200 of them have Wheel of Sun and
Moon, which isn't translated, nearly all from three tests that repeat a process about a thousand
times; the rest are more tests and the new reasons to skip.

Disagreements by cause, before (418): `damage-life-loss-per-source` 235,
`dig-chosen-then-rest-separate-moves` 134, `replacing-instructions-run-as-the-effect-applies`
39 (one of them hid the first bug below), the life floor 5,
`prevented-this-way-once-per-instance` 2, and one each of
`entering-counter-modifiers-after-enters-with`, `face-down-entry-checked-as-the-face-down-card`
and `land-played-this-way-enters-tapped-is-ordered`.

After, all registered readings:

| Reading | Scenarios | Tests | Corpus | All |
|---|---|---|---|---|
| `dig-chosen-then-rest-separate-moves` | 3 | 29 | 141 | 173 |
| `enter-sacrifice-instead-partial` (Lotus Vale with one land) | 3 | 11 | 27 | 41 |
| `replacing-instructions-run-as-the-effect-applies` (Lich's Mirror) | 2 | 11 | | 13 |
| `repeated-process-exiles-what-could-return-forever` | 1 | 7 | | 8 |
| `mill-until-exiles-what-could-return-forever` | 2 | 6 | | 8 |
| `taken-spell-stays-with-its-taker` | 1 | 2 | | 3 |
| `entries-worked-out-before-anything-moves` (Land Equilibrium) | 1 | 1 | | 2 |

The dig is provisional and unchanged. Lotus Vale's came with the last merge: the user decided on
Dec 23 that ours sacrifices nothing when the whole number can't be (118.3, 118.12), and the
reference's reading 4 still sacrifices the one land (without this reading the total is 207).
Lich's Mirror's differs only in when its shuffle is performed: the events and the game afterwards are the same. The loops are ones the
reference, which sees one event, can't know of.

The first of the final runs left 4 to triage, all in tests that arrived with the merge and all
limits of the harness, fixed: a token that never enters is numbered by each
side for itself (3), and a condition ("if you cast it") that the log had judged before Gather
Specimens changed who controls the permanent (1, skipped now; user-decisions-dec23-c had found the
same, and its version is the one kept). The last run left 1: a token copy of Lotus Vale with one
land, which the label didn't know by its number (a scenario now).

## Engine bugs found and fixed

Each has a test on real cards that fails without the fix. Counted: 11, all older than
this item but for Ravenloft Adventurer's part of the last.

1. **A replaced loss of the game drew its cards before the rest of the state-based check** (the
   item's own; 121.7, 704.3, 614.6). Stunning Reversal and Lich's Mirror drew first, so an
   opponent's Razorkin Needlehead dying in the same check saw all seven draws and killed the
   player just saved. `tests/cr/r121_007_draws_after_the_rest_of_the_check.rs`.
2. **Draws after a check came before its losses** (121.7, 704.3, 800.4a): a losing player's
   Notion Thief took them. The same file.
3. **Lich's Mirror shuffled effects away before the rest of the check** (614.4, 614.17a, 704.3).
   `tests/cr/r614_004_losses_at_the_same_time.rs`.
4. **What's done instead of one of several simultaneous events was done before the others**
   (614.6, 603.10a, 510.2, 704.3). `tests/cr/r614_006_what_replaces_part_of_an_event_happens_with_the_rest.rs`.
5. **A counter put on an exiled card recomputed the game in the middle of an event** (Mortis
   Dogs; 603.10a, 608.2h). The same file.
6. **The effects of the only object an event moves were gone for what's done before a draw**
   (614.4). `tests/cr/r614_004_batch_keeps_effects_of_moved_sources.rs`.
7. **A "can't" effect arriving in an event applied to it** (614.17a). The same file.
8. **An effect changed controllers in the middle of an event**: Sower of Temptation, holding
   Grumgully or Kinjalli's Sunwing, dying with Kalitas (109.5, 614.4). The same file.
9. **Two players' Nefarious Liches and Flame Rift**: the first loss ended the game, though both
   lose at once and it's a draw (104.4a). `tests/cr/r614_004_losses_at_the_same_time.rs`.
10. **One part of an event used cards or tokens another part had just moved** (614.6): Szadek
    with an attacker against Nefarious Lich, Dralnu with Kalitas, Lich's Mirror.
    `tests/cr/r614_006_what_replaces_part_of_an_event_happens_with_the_rest.rs`.
11. **A merged or melded creature exiled "with a counter"** instead of dying put the counter on
    one card only (713.8c-d, 731.3c-d): Draugr Necromancer and Dauthi Voidwalker (older),
    Ravenloft Adventurer (this item's). `tests/cr/r730_merging.rs`, `tests/cr/r712_meld_cards.rs`.

Not counted: Phantom Tiger and shield counters lose a counter for each source of damage that
can't be prevented (52d6b8c4c), a provisional reading, not a sure bug.

## Register

New and changed entries (docs/interpretations/replacement-prevention.md has their rules,
rulings and sources):

- **`unpreventable-damage-once-per-source`, new, provisional**: a static ability (Phantom
  Tiger, Undergrowth Champion) or a shield counter whose prevention can't prevent the damage
  does its additional effect once per source of it. Against it: once in all.
- **`cant-effects-exist-as-the-replaced-event-is-proposed`, provisional, widened**: all the
  "can't" effects that exist as the event is proposed apply to what's done instead, not only
  those of the object it happens to when it happens alone.
- `replacing-instructions-run-as-the-effect-applies`, decided, rewritten: what a replacement
  effect has happen instead is part of the one event, and nothing in it sees it half done. The
  reference reads it so now.
- `life-floor-counts-life-gained-in-the-same-damage-event`: provisional before, decided by the
  rules (120.4d's Worship example). Engine unchanged.
- `first-draw-in-draw-step-is-a-card-drawn`,
  `as-enters-choices-that-move-nothing-may-take-leaving-objects`,
  `prevented-this-way-once-per-instance`, `replaced-entry-is-the-entry-as-modified`,
  `instead-of-entering-keeps-the-copy`: sources and what the reference reads now; status as on
  the branch.
- `entries-worked-out-before-anything-moves`: decided on the branch; notes where the reference
  differs (Land Equilibrium, below).

## Reviews

Three, all at max effort. The first read every reference change, label and engine change up to
the first merge, made about 60 mutations and found 14 engine bugs (8 of them fixed on the
development branch meanwhile, not counted) and the reference's readings 3, 12 and 25 still
incomplete. The second read what came after, made 35 mutations (29 caught, the other 6 explained), found four more engine bugs and the difference reading 26
settles, and ran the settle comparison, 1,200 games of random decks and the properties. The
merges after it (engine-fixes-dec23, -3, -5, research-settled-1) were resolved by the worker
and checked by the whole test suite and the full comparison; a third
review read their hand resolutions, the harness since the second and the register's merge. It
found no engine bug and nothing lost, and tightened two labels and the token numbering that
could have hidden a finding (e62cd59ad), with a scenario and a test that fails without it. The
last merge (user-decisions-dec23-c) came after it; only the comparison's files conflicted.

## Left

(Done by engine-fixes-dec24-1, Dec 24: everything below but reading 4, which is diff-triage-3's; see
docs/agents/reports/engine-fixes-dec24-1.md.)

- **A question for the coordinator**: Land Equilibrium's "who controls at least as many lands
  as you do", judged after Heart of Yavimaya's own effect with nothing else entering. The
  engine doesn't count the Forest being sacrificed (it does when others enter too); the
  reference counts it in both cases, as Milne's answer makes no difference between them. Both
  reviewers would drop the engine's exception (`at_once` in
  `entry_actions::instead_of_entering`), which changes one landed test
  (`land_equilibrium_applied_after_heart_of_yavimaya_counts_the_lands_after_the_sacrifice`).
  Left because it's part of an entry the coordinator decided and no source speaks of it.
- Engine, found and not fixed:
  - Ravenous Slime exiling a merged creature adds every component's power (Gemrazer on Grizzly
    Bears: 6, not 4; ruling of 2018-07-13).
  - Enduring Angel at 5 life, in one damage event that deals its controller 6 and gains them 2,
    transforms, though 120.4d has the event as a whole not reduce the life total to 0.
  - "Each player loses N life" performs the losses one at a time.
  - Hostility and The Mindskinner do their additional effect once over all recipients; the
    reference's reading 26 has it per recipient.
  - With three or more players, a losing player loses a stolen creature too early.
  - "Can't" effects that last while a creature stays (Suncleanser) and type or color effects
    leaving in the event (Conspiracy) aren't kept for it.
  - Dralnu dealt damage by two sources, with a creature controlled through Control Magic; a
    delayed trigger made inside an "instead" doesn't find what arrived meanwhile; the order of
    Nefarious Lich, Lich's Mirror and Szadek's mill isn't asked.
  - Two questions in `prompts.rs` are worded by seat (`mtg-sim --properties --property seat
    --seed 5000 --only 52 --players 2 --max-turns 40`). **Done (diff-triage-3, Dec 24).**
- Reference: reading 4 sacrifices Lotus Vale's one land; `diff-triage-3` item 3 has it changed. **Done (Dec 24)**: a cost is paid in full or not at all (118.3), the label is gone.
- Reference, outside its scope: two Channel Harms loop; "that many" counters on unpreventable
  damage (Polukranos); The Mimeoplasm, Ixidron, "sacrifice that many"; who controls what when a
  control effect ends as its player leaves (800.4g). The engine follows the Channel Harm and
  Polukranos rulings.
- For a clean-room agent: `payments_made_together_exile_different_cards` cites 614.13b though
  nothing enters from the library, and two tests are named for the old letters
  (`r614_13b_...`, `r614_13c_...`).
- `leftovers-dec23-1` item 3's reference to nversion-replacement-ref-tests-1 is done here.

## Checks

On the merged tree (b36aa0cb0): `cargo test -p mtg-engine` 36,825 passed, 0 failed, 4 ignored;
the harness's tests; no build warnings; `scripts/land.sh` ran the whole workspace's tests. Not
run: the every-card sweep, the layers, combat and costs comparisons at the final head (they had
no disagreement at the first merge), and a timing comparison.

# replace-ref-update: the replacement reference brought up to the CR of 2026-11-06

Item: docs/agents/items/replace-ref-update.md. Branch `wip/replace-ref-update` (worker, Dec
23). Background: nversion-replacement-4's report. Every change in `crates/mtg-replace-ref`
was written by a clean-room agent (it read only that crate, `data/` and `crates/mtg-data`'s
macros) from briefs in rules terms; the worker, who read the engine, wrote none.

## Reference (clean-room agent)

| Part | Commit | Change | Rules |
|---|---|---|---|
| 2 | 8164cb9 | The two missing tests of nversion-replacement-ref-tests-1 (that item is done): counters on a card moving between two zones other than the battlefield; only the ability of Vorinclex that applies is chosen among | 122.2, 616.1, 616.1e |
| 3 | f5d2be8 | Reading 3 rewritten: one simultaneous step is one group. What replaces one of its events is part of it, the effects that apply are those that existed as the step was proposed, entering costs are all paid together in a group before it, and draws, "then" and 615.5's effects come after. Readings 8, 12, 18 and 20 adjusted. Also fixed: a stack overflow when damage replaces the life loss that damage causes | 614.4, 614.6, 121.7, 615.5 |
| 1 | 0afc2e9 | Reading 22 (new): 614.13a as now worded: an object entering or leaving any zone in the same step can't be chosen to move for an "as enters" effect or an entering cost; choices that move nothing (copying, revealing) are free | 614.13a, 113.6h |
| 4a | 2fff6c4 | Reading 13: "the first one they draw" counts cards drawn, not an attempt from an empty library | 121.1, 121.4, 104.3c, 704.5b |
| 4b | 803dc2d | Reading 23 (new): a floor on a life total looks at the whole damage event | 120.4d (its Worship example), 120.3f, 510.2 |

One existing expectation changed:
`cr615::r615_5_additional_effect_happens_right_after` had the life Awe Strike's kind of
effect gives as a later event. 120.4d's example has it in the damage event, so the test uses
counters now, and `r615_5_life_gained_for_the_damage_prevented_is_in_the_damage_event` is new.

A later commit (c67aa5e4) pins two parts of reading 3 no test caught: draws that follow
from a cost are judged by the effects there once the cost is paid (121.7, 614.4:
`draws_that_follow_a_cost_see_the_effects_the_cost_left`), and the costs' own events by those
that existed as the step was proposed (`creatures_sacrificed_for_two_devour_abilities_leave_in_the_same_step`;
the clean-room agent calls this one an inference from 614.13 and Rhythm of the Wild's
ruling: no rule or ruling has the exact case). 206 tests, no warnings.

## Harness (`crates/mtg-replace-compare`)

- Labels of the reference's old readings removed: the life floor, Kalitas's Zombie with a
  dying Grumgully's counter, permanents entering with one that paid a cost. A difference
  there is a finding now.
- `replacing-instructions-run-as-the-effect-applies` has a new shape: consecutive groups of
  ours that together are exactly one group of the reference, each before the last the whole
  of what an instruction does instead of a loss of the game (Lich's Mirror's shuffle) or for
  a permanent to enter (Heart of Yavimaya's sacrifice), moves to one zone, which the log
  says. Same events, same game afterwards. What's done instead of any other event (Kalitas's
  Zombie, Dralnu's sacrifices) is one group with the rest of the step in both, since the
  review.
- The old label for that reading accepted any order of the groups when a sequence had moved,
  and so hid an engine bug (below). The new one can't, and since the review it doesn't take
  a step whose own events ours splits, either.
- Seven scenarios: Worship with a lifelink blocker; 120.4d's Worship and Awe Strike example;
  Kalitas and Grumgully dying together; Thunder-Thrash Elder devouring Grumgully; two Elders
  entering together, one devouring Samurai of the Pale Curtain; Notion Thief devoured, with
  the draws its exile causes (The Darkness Crystal, Nefarious Lich); Stunning Reversal with a
  creature dying in the same check. (Rescuer Sphinx itself isn't translated.)

## Engine bug found and fixed (1)

**A replaced loss of the game drew its cards before the rest of the state-based check** (CR
121.7, 704.3, 614.6). "The next time you would lose the game this turn, instead draw seven
cards and your life total becomes 1" (Stunning Reversal), Nira, Hellkite Duelist and Lich's
Mirror (Nira is legal in no format). 121.7: "if there are any parts of the original event that haven’t been replaced,
those parts occur first, then the card draws happen one at a time", and a check's actions
are "a single event" (704.3). Ours drew first, so an opponent's Razorkin Needlehead ("Whenever
an opponent draws a card, this creature deals 1 damage to them") dying in the same check saw
all seven draws and killed the player Stunning Reversal had just saved. Now what comes before the
draws (Lich's Mirror's shuffle) is part of the event, and the draws and what follows them
come after the whole check, or after the other players' losses for a loss an effect causes
(`Game::offer_losses`, `Game::finish_losses`, `draw_rules::split_at_draws`).
Tests: `tests/cr/r121_007_draws_after_the_rest_of_the_check.rs` (both fail without the fix). Found in the log of
`r400_examples::a_loss_replacement_that_moves_nothing_applies_though_its_source_dies_at_the_same_time`.

## Counts

(compared / agree / disagree / trivial / skipped)

@COUNTS@

## Register

- `life-floor-counts-life-gained-in-the-same-damage-event`: provisional → **decided by the
  rules** (120.4d's Worship example: the damage event as a whole). Engine unchanged.
- `first-draw-in-draw-step-is-a-card-drawn`: stays **provisional**, with the sources for and
  against it added. The reference now reads it as the engine does. (The worker had moved it
  to decided; the review put it back: no rule or ruling speaks of the attempt itself.)
- `replacing-instructions-run-as-the-effect-applies`: stays decided; the reference now reads
  it our way, and the entry covers the draws after a replaced loss.
- `as-enters-choices-that-move-nothing-may-take-leaving-objects`: stays **provisional**;
  sources added; the reference reads 614.13a the same way (its reading 22).

## Left

- `prevented-this-way-once-per-instance` stays provisional for the user. The research of
  Dec 23 (row 94: a judge-forum answer of Feb 10, 2015 on Channel Harm, topic 15946)
  supports the engine's single life gain; the reference still gains once per recipient, and
  could be brought over by a clean-room agent once it's decided.
- `entry-effects-of-a-leaving-source` stays provisional for the user. The official answers
  the research found (its row 14: applying an entering effect only chooses, and the
  sacrifices and returns happen as the permanent enters) also bear on the reference's
  reading 12, where what an effect looks at is the game after the payment (Land Equilibrium
  after Heart of Yavimaya's own effect), as in the engine.
- Out of the reference's scope: the controller's choice when two events of one step move one
  object to different zones (400.6), and `gain_life` given to it as a separate event of a
  step, which it doesn't take as part of a damage event.

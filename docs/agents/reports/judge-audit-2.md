# Judge audit 2: every hand-written card's test, plus a fresh sample

A second blind audit (item `judge-audit-2`, finish-line-plan C3), run Dec 2 on start commit
**ef540ad**. For each sampled test, an agent that saw only the Comprehensive Rules, Oracle text
and Scryfall rulings answered questions about the test's game situation. Its answers were
compared with what the test asserts, which is also what the engine does, since every test passes.

**Result:**
- **Questions:** the judge agreed on 651 of 653 questions from 200 tests.
- **Disagreements:** two.
  - One is a confirmed test error, `cr-09` (Containment Priest and "each player who does").
  - The other is ambiguous, `m-135` (Titania's Song): the rules don't settle it, so it gets a provisional register entry.
- **Wrong-test rate:** 1 confirmed wrong test in 200, so the rate is below **2.4%** (one-sided 95% Clopper-Pearson bound). For the 153 hand-written cards' tests (0 wrong, 1 ambiguous) the bound is **1.9%**.
- **A second error, outside the counted sample:** a describer flagged another test of a hand-written card, and checking it found one more confirmed error (Magnetic Web, below).
- **Fixes:** Magnetic Web is fixed in this commit series. The `cr-09` error needs an engine change and a user decision, so it is a fix item: `items/if-you-do-replaced-action.md`.

| Stratum | Tests | Questions | Agreed | Test wrong | Ambiguous | Wrong-test bound (95%) |
|---|---:|---:|---:|---:|---:|---|
| manual (every `tests/cards/m_*.rs`) | 153 | 468 | 467 | 0 | 1 (m-135) | < 1.9% |
| rulings (new since Nov 5) | 25 | 98 | 98 | 0 | 0 | |
| cr (new since Nov 5) | 12 | 44 | 43 | 1 (cr-09) | 0 | |
| engine-audit-1 tests | 10 | 43 | 43 | 0 | 0 | |
| **all** | **200** | **653** | **651** | **1** | **1** | **< 2.4%** |
| supplementary (not counted) | 1 | 3 | 0 | 1 (Magnetic Web) | 0 | |

Judge confidence: 648 answers high, 5 medium, 0 low.

## Method

Same as judge audit 1 (verification-plan "The judge audit (E)", reports/judge-audit-1.md), run in
one worker session with its own subagents, all at effort max. 20 describers, 21 judges, 4
adjudicators and 4 refuters ran: 49 agent runs.

- **Sample** (`judge-audit-2.sample.py`):
  - **Hand-written cards:** all 153 `tests/cards/m_<card>.rs` files at ef540ad. 117 of them have
    more than one test. For those, the describer picked the test that best exercises the
    hand-written block in a played game, and recorded why (`test_choice_reason` in the record).
  - **Fresh tests:** 47 drawn with `random.Random(20261109)` from test functions in files added
    since Nov 5 (`git diff --diff-filter=A` from 8f52b7e2 to ef540ad), leaving out audit 1's 60
    tests. The script found that boundary with `git log --since=2026-11-05 --reverse`, which on
    this merge-heavy history began at an evening commit (c145ac35, 18:30 UTC), so files already on
    the PR branch at 8f52b7e2 (Nov 5, 18:21 UTC) weren't in the pool. That listing has changed
    since, so the script now pins the two commits; it reproduces the draw (checked at review: all
    200 tests).
    - 25 from `tests/rulings/`. To prefer interaction rulings over restatements, the draw kept
      tests with one or two `ruling!` lines, skipping table-driven tests with three or more (370)
      and tests citing none (157): 4,997 of 5,524 tests remained.
    - 12 from `tests/cr/`.
    - 10 from the test functions the `engine-audit-1/*` commits added (431).
  - No hand-written card or its test changed under the audit: between ef540ad and the landing,
    other items' commits changed nothing in `crates/mtg-engine/src/cards` and no
    `tests/cards/m_*.rs` file (register-sweep-2 added `tests/cards/register_sweep_2.rs`, which
    sets up no hand-written card). Checked at the last pull before landing, Dec 2.
- **Describe:** each describer read its tests in a frozen worktree at ef540ad. For each test it
  wrote the game situation with every relevant card's verbatim Oracle text and every scripted or
  default choice, stated as the player's choice. It turned each outcome assertion into a question
  (at most 6), keeping the asserted values apart. All 200 tests were auditable.
- **Judge:** each judge worked in a "judge room" directory holding only `data/` (CR, Oracle cards,
  rulings), a lookup helper, and the questions without the answers. It was forbidden to read
  anything else. The lookup helper first returned art-series entries for a few names; it was fixed
  to skip them before any judge ran.
- **Transcript check:** all 703 tool calls of the 21 judges read only judge-room files: 688 of the
  20 judges of the sample, checked by script, and 15 of the supplementary case's judge, checked at
  review. One judge
  wrote its answer-building script to a sibling scratch directory, which held only its own answers.
- **Compare, adjudicate, refute:**
  - 34 answers didn't match textually. 32 of them differed only in format (lists vs comma strings,
    "graveyard" vs "Player B's graveyard"), checked by hand.
  - An adjudicator with full access classified the 2 real disagreements and the judge's 4
    partly-settled cases.
  - Two independent refuters tried to overturn each "test wrong" verdict; a test error counts only
    if neither could.
- **Files:** `judge-audit-2.json` has every situation, question, asserted value, judge answer
  with reasoning, adjudication and refutation.

## Confirmed test errors

### cr-09: a card exiled instead of returned still counts as "returned" for "each player who does"

**The test.** `tests/cr/r608_002f_planned_actions.rs`, `a_card_put_into_exile_instead_of_onto_the_battlefield_wasnt_returned`.
- A custom sorcery reads "Each player returns a creature card from their graveyard to the
  battlefield. Each player who does gains 2 life." Containment Priest is on the battlefield.
- The test asserts both cards are exiled (agreed) and that neither player gains life (20; 20).
- The judge answered 22; 22, with high confidence.

**The verdict.** Test wrong, high confidence; both refuters failed to overturn it.
- CR 118.12: in "[Do something]. If [a player] does, [effect]", the check is whether the player
  chose or "started to pay a mandatory cost, regardless of what events actually occurred".
- CR 118.11: a cost whose actions were modified by effects "has still been paid". Its own example
  is a draw replaced by nothing.
- 118.12's Dermoplasm/Gather Specimens example has a put-onto-the-battlefield modified by a
  replacement, and the cost still counts.
- The test cites 614.6 ("the event never happens"). 118.12 sets that aside for the "does" check.
- Every ruling found where "if you do" fails is about an action that couldn't start: Vanish into
  Memory's token, Booby Trap, Ib Halfheart, Primal Surge's Aura. Every ruling about a replaced
  action says it still counts: Psychic Vortex, Stall for Time, The Celestus, Sylvan Library,
  madness.
- Reflexive "when you do" (603.12) is event-based and stays as it is (Ajani, Nacatl Avenger
  ruling, 2024-06-07).

**Not fixed here: item `if-you-do-replaced-action`.**
- **The engine change:** the "did" flag of `Effect::Move`/`Plan::Move` must become "the move was
  started" rather than "the card arrived", while "it" keeps referring only to what arrived. That is
  a core change with knock-on effects on optional returns (Dermoplasm, Bone Dancer, Tempt with
  Immortality and others).
- **The register conflict:** it contradicts the existing entry `reflexive-trigger-per-specified-token`.
  That entry says Turntimber Ranger's "If you do" fails when Divine Visitation creates an Angel,
  and it rests on no rule or ruling. The user decides that entry.

### Supplementary: Magnetic Web's block requirement covers creatures that get a magnet counter later

Outside the counted sample: a describer flagged the test it didn't choose for Magnetic Web, and it
was described and judged the same way.

**The test.** `tests/cards/m_magnetic_web.rs`, `the_blockers_are_the_creatures_with_magnet_counters_as_it_resolves`.
- The block trigger resolves, then Hill Giant gets a magnet counter, and Player B declares no
  blockers.
- The test asserts the empty declaration stands: Player B at 18, Grizzly Bears alive.
- The judge said Hill Giant must block: 20, Bears dead. The adjudicator and both refuters agreed.

**Why.**
- A block requirement modifies the rules of the game (613.11), so under 611.2c it "can affect
  objects that weren't affected when that continuous effect began".
- 608.2h, which the test cites, fixes values such as a number, not the set of affected objects.
- Every ruling on a class-defined attack or block requirement from a resolving spell or ability
  checks the class when blockers are declared: Predatory Rampage (2012-07-01), Hero of Oxid Ridge,
  Temur Charm (2014-09-20), Brutal Hordechief, Gideon Jura (2010-06-15), Mournwillow, Rumbling Ruin
  (2019-01-25).
- The engine's own `fix_restriction` already follows that general rule. The hand-written
  definition opted out of it.

**Fixed** in this commit series: the definition uses the class itself, and the test, renamed
`a_creature_given_a_magnet_counter_after_it_resolves_must_block`, now asserts 20 and the Bears
dead, citing 509.1c, 611.2c and 613.11. A converse regression test was added
(`a_creature_whose_magnet_counter_is_removed_before_blocks_neednt_block`). The old test fails on
the fixed engine, and both new tests fail on the old one (checked).

This error came from a test the census didn't pick: one test per `m_` file, with the describer
choosing the most representative. The other tests of those files, 231 tests in 117 files,
were not audited. **Recommendation:** a third pass over them, since this one found an error in the
only one it looked at.

## Ambiguous cases (provisional register entries)

**m-135, Titania's Song** (`the_effect_continues_until_end_of_turn_after_it_leaves`, q4).

*The question.* After the Song leaves, its effect "continues until end of turn". Does it still
catch a noncreature artifact that enters later?
- The engine says no: the effect is locked to the artifacts it affected when the Song left.
- The judge said yes, with medium confidence: the continuing effect is still the static ability's
  effect, which 611.3a says isn't locked in, and 611.3c applies it as a permanent enters.

*The record.*
- No rule covers a static effect outliving its source.
- Titania's Song has one ruling (2008-08-01, about summoning sickness), which doesn't bear on this.
- No other card has the wording.

*Register:* provisional entry `static-effect-continuing-after-its-source-leaves-keeps-its-objects`
in characteristics-layers. The test now cites it with `interp!` instead of `cr!("611.2c")`, which
it didn't exercise.

The adjudicator also reported, from reading the code, a suspected bug that is wrong under either
reading: Titania's Song applied before a later March of the Machines.
- *The case.* Both make noncreature artifacts creatures, so their layer-4 effects form a
  dependency loop applied in timestamp order (613.8b): the Song's applies to a Mind Stone and
  March's doesn't. When the Song leaves, the Stone should stay a 2/2 with no abilities until end
  of turn under either reading.
- *Confirmed and fixed.* The engine built the continuing effect's set by re-checking "noncreature
  artifact" without the Song, so the Stone (a creature through March by then) dropped out and got
  its abilities back. The objects each static ability's continuous effect applied to (613.6) are
  now kept with the computed characteristics (`ActiveStatics::continuous_affected`) and in the
  look-back snapshot of a move, and the Song's continuing effect takes its objects from there.
  Regression test `an_artifact_it_affected_stays_affected_after_it_leaves_though_a_later_effect_animates_it`
  (failed before the fix).
- *Review.* Each set is keyed by a (source, ability uid) pair, which the whole-game comparisons
  of the determinism and snapshot properties rename (`properties::agent::rename_uids`). As first
  written, with the uid bare, a game in which the Ring tempts a player failed the determinism
  property: the Ring's emblem gets new ability uids each time the game is played. Regression test
  `ability_ids_created_during_a_game_are_renamed_in_the_whole_games_text`. Collecting the sets
  costs about 0.2% of a characteristic computation (release build, 40 permanents with 16 static
  effects: 0.8 µs of 508 µs).

**m-140, Unbound Flourishing** (`x_of_0_stays_0_and_the_doubled_x_changes_the_mana_value_on_the_stack`, q2).

The judge agreed with the test (mana value 4) but with medium confidence, and the adjudicator rated
the point ambiguous.
- 202.3e reads X as "the number chosen for it", which literally gives 2.
- Geometer's Arthropod (2026-03-20) and the Kirin rulings (2005-06-01) use "the value of X as the
  spell exists on the stack".
- Unbound Flourishing is the only card that changes a spell's X after it is announced.

*Register:* provisional entry `changed-x-on-the-stack-counts-in-mana-value` in stack-casting-costs.

**rulings-03, Shadow of the Second Sun in the starting player's first turn** (q3, q4).

The judge agreed with medium confidence. Is the extra draw step skipped under 103.8a? The point is
already covered by the decided entry `first-turn-skips-one-draw-step` (user, Nov 19), which the
test cites.

**m-127, The Book of Vile Darkness** (q3, 4 triggered abilities).

The judge agreed with medium confidence because a ruling (2021-07-23) lists only the Eye's and
Hand's abilities. The adjudicator found it settled by the Oracle text: the Book exiles itself and
Vecna gets "all triggered abilities of the exiled cards". The ruling is about the usual case, not
an exhaustive list.

## The judge's low- and medium-confidence answers

No low. Five medium, all agreeing with the test except m-135 q4:
- m-127 q3
- m-135 q4
- m-140 q2
- rulings-03 q3 and q4

## Hand-written cards the judge couldn't fully evaluate

**2 of 153** cards have a question where the card's text has no ruling and the CR is silent:
**Titania's Song** and **Unbound Flourishing**. Both have provisional register entries, and
`compile-manual-plan.md` §6 has a note on each row. Every other hand-written card's chosen test was
settled by the CR, the Oracle text and the rulings: 150 in the judge's own assessment ("settled:
yes"), and The Book of Vile Darkness ("partly" for the judge) by its Oracle text, as the
adjudicator found (above).

## Test-quality notes (not errors; found by describers)

These tests assert nothing wrong but exercise less than they claim, or cite a rule they don't
exercise. All are fixed (the fix follows each note):
- **Volcano Hellion,** `the_damage_cant_be_prevented`: it uses Holy Day, whose Oracle text prevents
  only combat damage. The test never exercises "can't be prevented".
  *Fixed:* it uses Ethereal Haze ("Prevent all damage that would be dealt by creatures this
  turn."), and fails when the card's no-prevention clause is removed (checked).
- **Vesuvan Doppelganger,** `its_copies_keep_its_own_color_and_the_upkeep_ability`: the turn-5 checks
  repeat the turn-3 ones. They would pass if the upkeep ability didn't trigger a second time.
  *Fixed:* the second upkeep copies Serra Angel, so its checks need a second trigger.
- **Shambling Swarm:** the cited ruling "don't have to be the same counters" isn't what the test
  exercises. *Fixed:* new test `the_counters_removed_need_not_be_the_ones_it_put` (the Swarm's
  counters cancel with +1/+1 counters under 704.5q, and its ability removes two -1/-1 counters
  put later by something else); the ruling is cited there.
- **Loose `cr!` citations:**
  - Soul Sculptor cites 611.2b, which is about "for as long as" durations. *Fixed:* 611.2a,
    205.1a, 613.1d, 613.1f; the test now also checks that the effect lasts into the next turn.
  - Wall of Shadows cites 115.4, which is about "any target" wording. *Fixed:* 601.2c (and 602.2b
    for the activated ability).
  - Don't Blink cites 614.1c, which is about "enters with" effects. *Fixed:* 614.1a.
  - Titania's Song cites 611.2c, which covers only resolving spells and abilities. *Fixed:* 514.2
    and `interp!` of the new entry.
- **Inferno of the Star Mounts:** the chosen test cites a ruling about power above 20 that only
  the file's other test reaches. *Fixed:* each test cites the part of the ruling it reaches.

## Review

- The engine fix for Titania's Song, as first written, broke the determinism property for a game
  in which the Ring tempts a player (above). Fixed, with a regression test.
- Properties 2–4 (determinism, snapshot, rollback) on 120 random games (seed 41) found one
  violation, in determinism and snapshot (game 18), and the base commit ef540ad has it too. Only
  the loop watch's hashed game states differ (`ShortcutState::seen`); the transcripts agree. It
  is item `loop-watch-determinism`.
- The sample script no longer reproduced the draw (see Method). It now pins the pool's boundary
  commits.
- Checked by breaking the engine: the Magnetic Web and Titania's Song regression tests fail with
  the old definitions, and Volcano Hellion's test fails without its no-prevention clause.

## Limits

- **Same kind of agent** (as in audit 1): a misunderstanding shared by the engine's authors and
  the judge stays hidden. Both errors found here were caught only because the judge read the CR
  text literally where the authors had followed an intuition.
- **The describer saw the test** and sometimes had to word an illegal scripted choice as
  "if that is not legal, …". The judge still had to decide legality.
- **One test per hand-written card,** chosen by the describer. See the recommendation under
  Magnetic Web.
- **Sample size:** 200 tests bound the wrong-test rate at about 2.4%, not 1%.

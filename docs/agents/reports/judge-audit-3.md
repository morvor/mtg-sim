# Judge audit 3: 200 tests more, most of them of once hand-written cards

A third blind audit (item `judge-audit-3`, finish-line-plan C3), run Dec 24 on start commit **f20bd74c**. For each
sampled test, an agent that saw only the Comprehensive Rules, Oracle text and Scryfall rulings answered questions about
the test's game situation. Its answers were compared with what the test asserts, which is also what the engine did, since
every test passed.

**Result:**
- **Questions:** the judge agreed on 597 of 609 questions from 200 tests.
- **Disagreements:** 12 questions, in 7 tests.
  - One test is wrong, `m-098` (Bomb Squad's state trigger), and the engine with it.
  - Three are ambiguous: `m-061` (Spellskite with Psychic Battle), `rul-024` (Tempt with Bunnies) and `cr-008` (Arixmethes
    under Worms of the Earth). The user has answered the last two, but without part of the evidence below.
  - Two, `rul-008` and `rul-027`, pin a reading the user switched on Dec 24. The judge gives the user's new answer.
  - One is the judge's error, `reg-011` (Heart of Yavimaya).
- **Wrong-test rate:** 1 confirmed wrong test in 200, so the rate is below **2.4%** (one-sided 95% Clopper-Pearson bound,
  2.35%). Without the 5 tests whose reading the user has since changed it's 1 in 195, below 2.5%. For the 130 tests of once
  hand-written cards it's 1 in 130, below 3.6%. The three audits together found 2 wrong tests in 458, a rate below 1.4%.
- **C3's target, 0 confirmed wrong tests, isn't met.**
- **More errors, outside the counted sample:** a second wrong test (Pygmy Hippo), and ten engine errors that no test asserted,
  found by describers, while fixing tests or in the review (below).
- **Fixes:** all of them are in this commit series, each with regression tests.

| Stratum | Tests | Questions | Agreed | Test wrong | Ambiguous, test and judge differ | Wrong-test bound (95%) |
|---|---:|---:|---:|---:|---:|---|
| manual (`tests/cards/m_*.rs`, not in audits 1 and 2) | 130 | 326 | 322 | 1 (m-098) | 1 (m-061) | < 3.6% |
| rulings (new since Dec 2) | 30 | 112 | 109 | 0 | 1 (rul-024) | < 9.6% |
| cr (new since Dec 2) | 15 | 50 | 47 | 0 | 1 (cr-008) | < 18.2% |
| vg (`tests/cards/vg*`, new since Dec 2) | 15 | 80 | 80 | 0 | 0 | < 18.2% |
| register (new since Dec 2, pinning an entry decided by a worker) | 10 | 41 | 39 | 0 | 0 | < 25.9% |
| **all** | **200** | **609** | **597** | **1** | **3** | **< 2.4%** |
| supplementary (not counted) | 2 | 8 | 3 | 1 (Pygmy Hippo) | 1 (Pygmy Hippo) | |

Judge confidence in the sample: 576 answers high, 32 medium, 1 low.

## Method

As judge audits 1 and 2 (verification-plan "The judge audit (E)", reports/judge-audit-2.md), run in one worker session with
its own subagents, all at effort max: 20 describers and 20 judges with 10 tests each, 1 judge
for the two supplementary cases (which the session described itself), 6 adjudicators, 4 refuters, 4 agents that strengthened tests, and
2 reviewers.

- **Sample** (`judge-audit-3.sample.py`, seed 20261224): 200 tests, none of them in audit 1 or 2.
  - **130 from the `tests/cards/m_*.rs` files**, which hold the tests of cards that had hand-written definitions (all compiled
    since). 431 tests were left after the audits before; the 130 come from 86 files.
  - **70 from tests written since Dec 2** (functions that weren't there at ef540ad, 2,923 of 36,684): 30 from `tests/rulings/`
    with one or two `ruling!` lines, as in audit 2; 15 from `tests/cr/`; 15 from `tests/cards/vg*.rs`; and 10 that cite a
    register entry of kind interpretation that `docs/DECISIONS.md` lists as decided by the coordinator or a worker.
  - Four of the tests drawn play no game or only check the engine against itself, and were replaced by the next spare of their
    stratum: two that only check that a card compiles, one that checks the mana payments planned against those made for every
    small board, one that compares two of the engine's own functions.
- **Describe:** each describer read its tests in a frozen worktree at f20bd74c and wrote the game situation with every relevant
  card's verbatim Oracle text and every scripted or default choice, stated as the player's choice. It turned the asserted
  outcomes into questions (at most 6), keeping the asserted values apart. All 200 tests were auditable. A script checked every
  Oracle text against the data, and another looked for asserted values in the text the judge would see.
- **Judge:** each judge worked in a directory with only `data/` (CR, Oracle cards, rulings), a lookup helper and the questions.
- **Transcript check:** by script, all 1,122 tool calls of the 21 judges (1,096 Bash, 5 Write, 21 hand-backs) stayed inside
  that directory. No judge was discarded.
- **Compare, adjudicate, refute:** adjudicators with full access and the web took the differences, the judge's medium and low answers and
  the two supplementary cases. Seven tests whose point the user had already answered (m-078, m-100, rul-008, rul-015, rul-017, rul-019,
  rul-027; two of the 12 differences) had no adjudicator: the session compared them with the user's recorded answer. Two independent refuters tried to overturn each
  "test wrong" verdict; an error counts only if neither could. Each reading was searched for online before it was called
  ambiguous (the judges' forum, the rules managers' and rules representatives' posts, release notes, update bulletins, the rules
  newsgroup, older editions of the CR).
- **Files:** `judge-audit-3.json` has every situation, question, asserted value, judge answer with reasoning, adjudication and
  refutation, and each describer's note on the test's quality with what was done.

## Confirmed test errors

### m-098: a state trigger waits for its turn, also for a second creature

**The test.** `tests/cards/m_bomb_squad.rs`, `it_triggers_once_for_each_creature_and_not_again_while_on_the_stack`.
- Bomb Squad's last ability reads "Whenever a creature has four or more fuse counters on it, remove all fuse counters from it and
  destroy it. That creature deals 4 damage to its controller." Craw Wurm gets its fourth counter, then Grizzly Bears gets five.
- The test asserted two abilities on the stack, one for each creature, and still two after one more counter on Craw Wurm. The judge
  answered 1 and 1, with medium confidence.

**The verdict.** Test wrong (the adjudicator: medium; the two refuters, neither of whom could overturn it: medium and high).
- It is a state trigger, and CR 603.8 limits the ability, not the ability for one object: "A state-triggered ability doesn’t trigger
  again until the ability has resolved, has been countered, or has otherwise left the stack."
- Bronze Bombshell, whose effect also refers back to what matched, has the ruling (2006-05-01): "Once it triggers, it won’t trigger
  again while the ability is on the stack."
- Eli Shiffrin, then the rules manager, changed City in a Bottle for this reason (Jan 10, 2020,
  https://archive.ormos.uk/en/articles/feature/2020/01-10-oracle-changes): "It was a state trigger that was meant to trigger a hundred
  billion times at once—but state triggers can't do that."
- *The other side,* by implication only: David DeLaney, Wizards' network representative, wrote of Bomb Squad on Nov 4, 2001
  (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/x-iWsBBVjO4) that it can't trigger again "for that same creature",
  and a week earlier "for that state" (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/vzzV-0z5ryU), both times about
  one creature that gets a fifth counter. No source found treats one Bomb Squad with two creatures.
- *How it got in:* a worker decided the reading on Dec 3 (`state-trigger-for-each-object`). The user was asked to confirm it in the two
  decisions briefs, and no answer is recorded. The online research of Dec 23 had called it settled on DeLaney's words alone
  (reports/online-research-dec23-2, `out_d7.md` and `out_a4.md`).

**Fixed.** At most one instance of the ability waits or is on the stack, and it triggers again for the other creature once that one has
left. The entry is replaced by `state-trigger-one-at-a-time`. It is provisional, because no rule says which creature the ability is
about when several are in the state as it triggers: the engine has its controller choose. A copy of the ability (Strionic Resonator)
doesn't count as an instance of it. Tests: `it_triggers_for_one_creature_at_a_time`,
`its_controller_chooses_among_creatures_that_come_to_the_state_together`, `a_copy_of_the_ability_doesnt_count_as_the_ability`.

### Supplementary: Pygmy Hippo's drain can't be chosen when every land is tapped

Outside the counted sample: the describer of two other tests of the file doubted this one. The session wrote up its situation itself, and a
blind judge, an adjudicator and two refuters took it like the sampled tests (`sup-001`).

**The test.** `tests/cards/m_pygmy_hippo.rs`, `with_nothing_to_lose_it_still_assigns_no_combat_damage`.
- Pygmy Hippo attacks and isn't blocked: "you may have defending player activate a mana ability of each land they control and lose all
  unspent mana. If you do, this creature assigns no combat damage this turn and at the beginning of your next main phase this turn, you
  add an amount of {C} equal to the amount of mana that player lost this way." The defending player's only land is tapped.
- The test had the drain chosen for nothing: no combat damage (20 life), and an ability for the next main phase. The judge said that it
  can't be chosen: 18 life, and no ability.

**The verdict.** Test wrong (the adjudicator and both refuters, neither of whom could overturn it: high).
- The drain is a cost paid as the ability resolves (118.12), a cost has to be paid fully, and "a permanent that’s already tapped can’t be
  tapped to pay a cost" (118.3). So it is an impossible option, which can't be chosen (608.2d).
- The test leaned on 118.12's "regardless of what events actually occurred". That is about an action that was chosen and then replaced or
  modified, as in the user's own `if-you-do-holds-though-the-action-was-replaced`: "An action that can't be started wasn't done".
- Rulings on the same shape: Dreamshaper Shaman (2020-01-24), "The cost must be paid in full or not at all."; Timothar, Baron of Bats
  (2021-11-19), "you can't pay {1} and won't create a token."; Charismatic Conqueror (2023-11-10), "the opponent can't choose to tap it".
- David DeLaney, on those words when they came into the rules (Oct 2003,
  https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/YD63b6t4_jE): "It was not meant to have Z occur if you were unable to
  do Y in whole or in part but "chose to do so anyway"."

**Fixed,** in the engine too: whether an optional "activate a mana ability of each ..." or "untap all ..." can be chosen is now checked.
What happens when only *some* of the lands are tapped is ambiguous, below.

## Engine errors no test asserted

Found by describers, while fixing the tests, or in the review (9 and 10). Each is fixed, with a regression test that fails without the fix.
1. **Xenosquirrels could change only one die of a roll** (`sup-002`, judged blind like a sampled test; the adjudicator and both refuters:
   engine wrong, high). Two dice rolled together are two die rolls ("the result of each of those rolls", 706.5), so "After you
   roll a die, you may remove a +1/+1 counter from this creature. If you do, increase or decrease the result by 1." can be used on each
   of them, for a counter each. The engine applied the limit of Night Shift of the Living Dead, which says "Do this only once each turn".
2. **Monitor Monitor rerolled dice one by one:** "reroll one or more dice" asked about each die after the one before it had been rerolled.
   All the dice are now chosen first.
3. **Innocuous Researcher's untapping could be chosen with every land untapped already** (the Pygmy Hippo error on another action).
4. **A state trigger removed as the turn was ended never triggered again** (Veiled Crocodile with Day's Undoing).
5. **Nor did one whose controller left the game before it was put on the stack,** for the permanent's next controller. For both: provisional
   entry `state-trigger-never-put-on-the-stack-triggers-again`.
6. **"For each ..., you draw a card" was one instruction for each,** so Alms Collector never saw two or more cards. Its ruling
   (2017-08-25): "count how many times the word “draw” is used". It's now one instruction to draw that many cards (Refurbished Familiar,
   Hollow Marauder, Martyr's Cry and others). So are the draws of a part that does more than draw: Tempt with Bunnies, Seize the Spotlight,
   Braids, Arisen Nightmare. That follows the user's reading of such parts, which item 78 asks them about again (`rul-024` below). And so
   are the cards several opponents "have you draw" (Decoy Gambit).
7. **"For each flip you lose, Yusri deals 2 damage to you" was one damage event for each flip** (Yusri, Fortune's Flame); it's one event now.
8. **Illusionary Mask's effect went on after the creature had been turned face up** another way and face down again ("If the creature ...
   has not been turned face up and would ...").
9. **No effect made a state trigger trigger an additional time** (603.2d): with Delney, Streetwise Lookout, Bomb Squad's ability triggers
   twice for a creature.
10. **Illusionary Mask's effect ended when the creature couldn't be turned face up** (Karlov Watchdog, on its controller's turn). It "has not
    been turned face up", so the effect applies again the next time.

## Ambiguous cases

### m-061, Spellskite with Psychic Battle (q2, q3; test 0 and 1, judge 1 and 2 triggers)

*The question.* Spellskite: "Change a target of target spell or ability to this creature." The effect names the new target. Has its
controller "chosen one or more targets", so that Psychic Battle triggers?

*The record.* No source found is about a target the effect names.
- For yes, about 4 to 1 in the adjudicator's weighing: the glossary, "Change a Target": "To choose a new, legal target for a spell or
  ability."; Matt Tabak, then the rules manager, on Psychic Battle (Jan 28, 2014,
  https://archive.ormos.uk/en/articles/feature/2014/01-28-born-of-the-gods-update-bulletin): "Given that you choose new targets when you
  change them, Psychic Battle's ability would just trigger itself, over and over and over again."
- For no: the CR sets "specify" against "choose" (707.10e, 707.10c), and the official Torment FAQ says of Radiate, whose effect dictates
  the copies' targets: "You're not choosing targets"
  (https://archive.ormos.uk/en/articles/faq/2003/05-18-torment-frequently-asked-questions).
- The engine's "no" came from an agent's review on Dec 3, not from the user or a source.

*Register:* provisional entry `changing-a-target-to-a-named-one-is-choosing-it`. The engine now follows the better supported reading: it
triggers.

### rul-024, Tempt with Bunnies with Peregrin Took (q1; test 2 Foods, judge 3)

*The question.* "For each opponent who does, you draw a card and you create a 1/1 white Rabbit creature token.", with two such
opponents: two cards and then two Rabbits together (one Food more), or a card and a Rabbit, twice (a Food with each)?

*The record.* The test follows the user's decision of Nov 20 (`for-each-tokens-counters-life-one-event`), and **the tokens stay as they are
until the user answers item 78** of docs/agents/items/user-list-dec23.md, which asks this. What did change, under the same reading, is the
other half: the two draws are now one instruction to draw two cards (engine error 6 above), which matters only with a card like Alms
Collector. If the answer is a sequence, both go back. On the texts alone it's about even, and the user hasn't seen all of it:
- For 3, a sequence: 608.2f's Soulfire Eruption example; Jess Dunks, who leads the rules team, on this card, Aug 2, 2026
  (https://bsky.app/profile/wotcjess.bsky.social/post/3ms4ptrpyuc2d): "it must be a sequence"; Charlotte Sable on Tempt with Discovery,
  Aug 4, 2023 (https://magicjudge.tumblr.com/post/724740766476500992).
- For 2, each action once for all: Matt Tabak on this card, Feb 19 and 20, 2025
  (https://bsky.app/profile/wotcmatt.bsky.social/post/3likcn5ciis2a and .../3limcwq7syc2f): "the tokens enter as one just before"; Dunks
  on Braids, Arisen Nightmare, Feb 20, 2026 (https://bsky.app/profile/wotcjess.bsky.social/post/3mfdcrygxu22g): "you draw two cards";
  Eli Shiffrin, Dec 15, 2014 (https://www.cranial-insertion.com/article/1471); the rulings of Wurmquake, Tempting Contract and Decoy
  Gambit.
- Asked on Aug 3, 2026 whether the two answers fit together, Dunks wrote (https://bsky.app/profile/wotcjess.bsky.social/post/3ms5jxooz7226):
  "One of these answers is probably wrong."

### cr-008, Arixmethes, Slumbering Isle cast under Worms of the Earth (q1 to q3; test battlefield, 5, yes; judge graveyard, 0, no)

*The question.* Arixmethes enters with five slumber counters, and with one it's a land. Does "Lands can't enter the battlefield" stop it?

*The record.* The test follows the user's decision (row 72, "keep", Dec 24, `entering-counters-dont-count-as-it-enters`), which names this
case, and the adjudicator puts that reading at about 80%. What the entry doesn't tell the user:
- Read literally, 614.17d counts the counters and the static ability, and then Worms of the Earth stops Arixmethes outright: the card goes
  to the graveyard (608.3e).
- The only source found that names the two cards says so: Ask a Magic Judge (Charlotte Sable), July 25, 2018,
  https://magicjudge.tumblr.com/post/176280133564/arixmethes-homework. It came out two days before Wizards' ruling on the card.
- For the user's answer: that ruling (release notes of July 27, 2018,
  https://archive.ormos.uk/en/articles/feature/2018/07-27-commander-2018-edition-release-notes), "Arixmethes isn’t a land until after it has
  entered the battlefield"; Eli Shiffrin on 614.17d as "the parallel rule about "can't" effects" (Sept 28, 2017,
  https://archive.ormos.uk/en/articles/feature/2017/09-28-ixalan-comprehensive-rules-changes); Nathan Long, May 9, 2019
  (https://apps.magicjudges.org/forum/topic/49958/).
- The entry's Status still says provisional. Work item
  user-decisions-dec23-d is changing entries around it, so this evidence isn't in the entry yet (see "What's left").

### sup-001, Pygmy Hippo with one of two Forests tapped (q3, q4; engine 20 life and {C}, judge 18 and none)

*The question.* "You may have defending player activate a mana ability of *each* land they control": can it be chosen when one of the
lands can't do it?

*The record.* No rule or ruling says. The letter of 118.3 ("fully") and the user's decision of Dec 23 on a cost that names a number
(`enter-sacrifice-instead-partial`; the records quote "a cost isn't paid in part" beside it, which is that entry's wording, not the user's)
point to 18. The only official answer on this card that mentions a tapped land skips it (David DeLaney, June 25, 2002,
https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/3PiWu3C-PLc): "if able; the ones already tapped he/she can't do this for,
of course". The adjudicator and both refuters would keep 20, narrowly.

*Register:* provisional entry `optional-action-on-each-when-some-cant`, with both sides. The engine keeps 20.

### sup-002, Xenosquirrels twice on one die (q2; engine and judge: no)

*The question.* The ability is static and has no limit. Can a 5 become a 7 for two counters?

*Register:* provisional entry `die-modifier-once-for-each-die-rolled`: once for each die rolled. No source either way was found.

### Agreed, but resting on a reading of the register

The judge gave the test's answer with medium confidence, and the adjudicators found the point open. Each is covered by an entry that a
worker decided, now with the sources they found:
- `rul-014` q3, Promise of Loyalty with an opponent's Vorinclex: `kept-for-counters-none-able-all-sacrificed`.
- `cr-001` q6, where a dependency loop starts: `dependency-loop-starts-with-its-oldest-member`.
- `reg-004` q2, a tie for the highest life total: `highest-life-total-tie-is-part-of-the-win`.

## Tests that pin a reading the user has since changed

The user answered these on Dec 23 and 24, and work item user-decisions-dec23-d is changing them. They aren't errors of the test against
its register entry, so they aren't counted as wrong; the rate without them is given above.

| Test | Question | Test | User's answer | Judge |
|---|---|---|---|---|
| m-078, `m_liesa_shroud_of_dusk.rs` | can the tax of 4 life be paid with 3 life left and Ashiok, Wicked Manipulator | yes | no (item 23: one payment) | yes, medium |
| m-100, `m_liesa_shroud_of_dusk.rs` | life total; cards left in the library of three (Ashiok exiles two for 2 of the 4 life) | 38; 1 | 36; 3 (item 23) | 38; 1, high |
| rul-015, `one_player_chooses_for_several.rs` | can Clone copy the creature returned before it (Tempt with Immortality) | yes | no (item 22) | yes, low |
| rul-008, `r_unpreventable_once_per_source.rs` | shield counters left after unpreventable damage from two sources at once | 8 | 9 (item 69) | 9, medium |
| rul-027, `r_unpreventable_once_per_source.rs` | the same, with preventable damage beside it | 8 | 9 (item 69) | 9, high |

For the user's information: on Liesa the judge read "that many times" as separate payments, against the new answer; on Tempt with
Immortality it found the two readings "close to even".

## The judge's error

`reg-011`, `heart_of_yavimaya_keeps_the_counter_of_the_grumgully_it_has_you_sacrifice` (q1, q3; test 1 counter, judge 0, both medium).
Heart of Yavimaya's own effect has its controller sacrifice Grumgully, the Generous. The judge took the sacrifice as done before Grumgully's
counter could apply. But 616.1f repeats the process for the effects that apply to the rewritten event, and nothing of it has happened yet.
The user's low-confidence decision of Nov 20, `simultaneous-entries-ordered-by-controller`, says the same.

## The judge's low- and medium-confidence answers

One low: `rul-015` q1. 32 medium, all agreeing with the test except where marked:
- manual: m-095 q1; m-098 q1, q2 (differ); m-078 q2; m-061 q2, q3 (differ); m-005 q3, q4.
- rulings: rul-014 q3; rul-019 q4, q5; rul-017 q1, q3; rul-008 q3 (differs).
- cr: cr-001 q6; cr-008 q1, q2, q3 (differ); cr-016 q4, q5.
- register: reg-002 q3; reg-004 q2; reg-006 q1, q3; reg-008 q1, q2; reg-010 q1, q3; reg-011 q1, q3 (differ), q4, q5.

Two differences came with high confidence: `rul-024` q1 and `rul-027` q1. The agreeing ones were settled, most from sources the
judge couldn't see, except the three under "Agreed, but resting on a reading of the register".

In 24 tests, two of them also in the list above, the judge answered "high" and said in its closing message which reading, ruling or rule the
answer rests on: m-011, m-013, m-020, m-021, m-039, m-050, m-051, m-059, m-063, m-065, m-069, m-074, m-094, m-100, m-102, m-105, m-120,
m-132, rul-012, rul-023, vg-007, cr-001, cr-007, reg-002. All agree with the tests. Only m-039, m-100, cr-001 and reg-002 were adjudicated;
the others weren't looked into further. One is worth knowing: in `rul-012` a ruling on Dread Defiler (2016-01-22) and 608.2h read
differently; the register's `exiled-card-power-as-it-last-existed-in-the-graveyard` covers it.

## Hand-written cards the judge couldn't fully evaluate

5 of the 130 tests have a question the judge called only partly settled:
- **Bomb Squad** and **Psychic Battle:** above.
- **Liesa, Shroud of Dusk:** above (the user's item 23).
- **Sorrow's Path** (m-005): could a creature with menace be blocked by the blockers it would be left with? Settled by the user's answer
  (row 6).
- **Akroma, Vision of Ixidor** (m-095): a ruling of 2020 contradicts the rules on partner with a text, which changed in January 2026
  (702.124n). Already in `docs/RULING_DISCREPANCIES.md`; the rules win.

## Test-quality notes (not errors; found by describers)

The describers wrote a note on 130 of the 200 tests: an outcome that would hold also if the card did nothing, a missing control, or a rule
or ruling cited but not reached. **119 are acted on in this commit series;** each note and what was done is in the JSON (`quality`,
`quality_fix`). No asserted outcome was wrong. The larger changes:
- `m-021` (The Chain Veil): the second half set up a position no game can reach; replaced by one a game can.
- `m-050` (Vesuvan Shapeshifter): the two creatures are swapped, so that the cited ruling is reached.
- `m-071` (Butcher Orgg): the scripted division was also the engine's default; it's now 4 and 2.
- `m-009` (Illusionary Mask): the Mask wasn't used in the test. Using it showed the engine error above.
- `cr-016`: a control shows what Lizard Blades changes.
- Three files gained a test: Dead Ringers ("they can't be regenerated"), Dimensional Breach (a returned card exiled again), Illusionary
  Mask.

Not acted on, 11:
- Nothing to do: m-012 (its citations are general but right), m-027 and m-122 (the control is the file's first test), rul-026 (no legal
  position shows more).
- Left to user-decisions-dec23-d, which is changing these entries or files (see "What's left"): m-068, m-115, rul-008, rul-015, rul-020,
  rul-027, cr-013.

## Review

Two reviewers read everything before the landing: one the engine changes, their regression tests and the register entries, the other the
changed test files, this report and its JSON. The first then read the fixes for what it had found. Everything is fixed but two older
errors in Grand Melee, which are in engine-gaps.md.

**Wrong in play:**
- A copy of Bomb Squad's ability (Strionic Resonator) let the ability trigger again while the original was still on the stack: an error in
  this item's own fix. A copy no longer counts. Nor, in Grand Melee, does the ability trigger again while a second instance of it waits on
  another turn marker's stack.
- Engine errors 9 and 10 above, both older than this item.

**In the tests:**
- Half of the regression test for error 5 tested nothing: no ability was waiting when the player left. Now one is.
- Nothing tested that mana made in response to Pygmy Hippo's ability isn't taken, nor the draws of Tempt with Bunnies, Seize the Spotlight,
  Braids and Hollow Marauder. Now something does.
- Five citations of rules the tests don't exercise are gone.

**In this report and the register:**
- The report said that nothing changes for Tempt with Bunnies until the user answers item 78. Its draws did change.
- `optional-action-on-each-when-some-cant` quoted as the user's a sentence that a work item had written.
- The report said that adjudicators took all differences, named the wrong source for its list of high answers that rest on a reading, and
  mislabelled two rows on Liesa.

The second reviewer found no wrong assertion in the 108 changed test files. The first played 350 random games with 71 cards the changes
touch, without a crash, hang or rule violation. Every regression test of this item was run against the engine without its fix, and fails.
The engine agreed with the clean-room references everywhere they were compared: state-based actions and triggers in 835 settle loops (595
recorded from the state-trigger and related tests, 51 stress boards, 189 from 24 random games), targets and resolution in 384 records (its
scenarios and 16 random games). A script looked up every quotation of the provisional entries and of this report in the CR, the card data
and the pages they cite: all stand there.

## What's left

**For the user to decide.** The engine follows the reading each provisional entry gives.
- `optional-action-on-each-when-some-cant`: Pygmy Hippo and Innocuous Researcher when only some of the lands can do it.
- `die-modifier-once-for-each-die-rolled`: Xenosquirrels twice on one die.
- `changing-a-target-to-a-named-one-is-choosing-it`: Spellskite and Psychic Battle.
- `state-trigger-one-at-a-time`: who chooses the creature when several are in the state (that there is only one ability is settled).
- `state-trigger-never-put-on-the-stack-triggers-again`.
- Item 78 of docs/agents/items/user-list-dec23.md (Tempt with Bunnies): the evidence for both answers is under `rul-024` above. If the
  answer changes, the draws and tokens of "for each ..., you draw a card and you create ..." become a sequence again
  (`simultaneous::combine_draws`).
- Item 72 (Arixmethes under Worms of the Earth): the user kept the reading without the sources under `cr-008` above.

**In the engine** (docs/agents/engine-gaps.md, "Left by judge-audit-3"): Mutalith Vortex Beast and Starving Revenant still perform their
"for each" parts one after another; and two older errors in Grand Melee, about the stacks of the other turn markers when a player leaves.

**In the register,** once user-decisions-dec23-d has landed:
- `entering-counters-dont-count-as-it-enters` (item 72): the sources under `cr-008`; its Status still says provisional.
- `noted-mana-excludes-cost-increases` (item 59, Ice Cauldron): CR 118.7's last sentence, "Paying a cost changed or reduced by an effect counts
  as paying the original cost.", which the entry doesn't quote.
- `replaced-entry-is-the-entry-as-modified` (item 71): the user kept it on Dec 24, and its Status still says provisional.

**In the tests:** the seven notes listed above. And `land_equilibrium_applied_after_heart_of_yavimaya_counts_the_lands_after_the_sacrifice`
(r616_001_reference_comparison_readings.rs) carries out Heart of Yavimaya's sacrifice before Land Equilibrium applies, against the reading
that settles `reg-011`; the register says so already (`replacing-instructions-run-as-the-effect-applies`: "only how the engine does it").

## Limits

- **Same kind of agent,** as in audits 1 and 2: a misunderstanding shared by the engine's authors and the judge stays hidden. The error in
  the sample was caught because the judge took 603.8 at its word where the author had reasoned from the effect.
- **The describer saw the test** and sometimes had to word an illegal scripted choice as "if the rules allow it". The judge still had to
  decide whether they do.
- **The judge had no web access,** and where it was unsure its doubt was often one that only an official answer online settles.
- **What the rate is about:** this mix of tests, 130 of the 200 from the `m_*.rs` files and the rest written since Dec 2. It isn't a rate for
  the suite's 36,684 tests, nor is the one pooled over three audits, whose samples were drawn in three ways. The bounds of the small strata
  say little.

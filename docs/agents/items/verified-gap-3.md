# verified-gap-3: the next unexercised structures — spell, triggered and static structures (the ~5,000 single-card structures, by payoff family)

WHY (user approved #3, Dec 10): verified-gap-1 (93a9b178) raised verified from 19,913 to 21,102 (65.7%) by testing
938 structures, with 0 engine bugs and 95 test errors caught in review. Its "Next ranking" section in
docs/agents/items/verified-gap-1.md lists what's left: 7,678 round-trip cards, nearly all blocked by a single
structure. This item takes the spell, triggered and static structures (the ~5,000 single-card structures, by payoff family) part of that ranking; verified-gap-2 takes the other part (it may run at the
same time; stay in your part).

## Work
Same method and rules as docs/agents/items/verified-gap-1.md (read it and its report sections): rank by cards
completed (`mtg-tools verified --gain N --gain-tsv`, `mtg-tools structure-coverage --dump`), test real cards, every test asserts the
result the Oracle text and CR give with a decoy where a filter, restriction, cost or choice could be wrong (the review
of verified-gap-1 found 95 tests that didn't — read its list of test-error kinds and avoid them), cite rules and
quote rulings. Group by family (pumps, tokens, counters, bounce, destroy, draw with riders, search, prevent, exile,
tap/untap, life, counterspells, regenerate, ...). Families verified-gap-1 skipped (echo, cumulative upkeep, madness,
squad, blitz, sneak, warp, escape, devour, replicate, splice, champion, equip, firebending X, combat-only abilities,
prepare, venture, morph turned face up, commander triggers) may be taken if they're in your part. Every failing test
is a finding (engine/compiler bug with a regression test, or test error). At the end regenerate the tier file and
coverage reports (structure logs + `verified --fuzz-from docs/verified-cards.tsv`; `--names` re-sweep any card a fix
touches) and write the next ranking.

MEMORY (verified-gap-1 was OOM-killed once): one full cargo build at a time in the whole session, subagents included;
CARGO_BUILD_JOBS=1 whenever a subagent may build while another does.

Effort high; reviewer at max samples at least 30 tests per family against the Oracle text, the CR and the rulings,
and mutates expected values to show tests can fail. Parallel sessions: several. Merge the branch before landing; the
tier files may conflict with verified-gap-2: regenerate rather than hand-merge. `cargo test --workspace`
passes; yield row; notify the coordinator.

## Done (Dec 11)
Landed in two rounds, each reviewed at max effort: round 1 (644 structures, `tests/cards/vg3_*.rs`, landed at
d665dae) and round 2 (582 structures, `tests/cards/vg3b_*.rs`). Results:
- **Structures:** 1,586 more are exercised: 19,628 → 21,214 of 28,785. Spell, triggered and static went up by 1,234:
  this item's 1,226 (644 + 582) and 8 that other tests reach; activated, mana and keyword by 352, from tests other
  items landed since the last regeneration (chiefly verified-gap-2).
- **Verified:** 21,102 → 22,698 of 32,111 (70.7%, +1,596; the tier file had 21,103 before the regeneration, after
  forge-compare-2's re-sweep of one card). Of the 1,595 cards that moved up, 1,226 are the cards this item's tests
  name (all 644 of round 1 and all 582 of round 2 are now verified); the other 369 come from tests other items
  landed. Round-trip or better is unchanged at 28,780 (6,082 of them not verified, down from 7,677); no card lost a
  tier. Tiers were regenerated once, after both rounds, with `verified --fuzz-from`; there were no behavior fixes,
  so nothing was re-swept. A fresh structure log has the blocking structure of every one of the 582 round-2 cards.
- **Engine bugs:** 0 (and no compiler fix) in either round: every strengthened case passed on the engine as it is.
- **Round 1:** 644 cases (spell 167, triggered 354, static 123). Test errors 176: implementer 10, review 166 (durations
  never checked to their end, "this turn" counts never checked a turn later, "may" never declined, trigger qualifiers
  without a near miss, untested halves of trigger conditions, target restrictions without a decoy, choices whose
  offered options were never checked, riders never asserted, a wrong citation). Rulings: 34 citations on 32 cards.
- **Round 2:** 582 structures in ten families, 599 cases (17 of them ruling cases): triggered tokens 62, triggered
  +1/+1 counters 48, triggered damage 51, triggered pumps 68, static pumps 65, spell damage 60, spell destroy 63,
  spell tokens 60, triggered draw 53, triggered bounce and return 52. The review read all 599 cases against the
  Oracle text, the cited rules and every ruling of each card. Test errors 310:
  - implementer 15: 12 cases (Flame Blitz, Sanguinary Priest, Bellowing Fiend, Jeskai Shrinekeeper, Goblin Elite
    Infantry, Silverquill Apprentice, Dreamspoiler Witches, Mystic Familiar, Bumi Bash, Cloud Cover, Surgespanner,
    Entrails Feaster) and 3 citations of rules the tests didn't exercise (507.1, now 603.2b; 111.4, dropped; 118.12,
    now 118.12a);
  - review 295 cases (a case can have several kinds): ≈145 target or choice restrictions without a decoy or with
    their offered options unchecked (≈70 bare "target creature" rows, "you control", "your graveyard", sacrifice and
    "return a land you control" choices, the bounce lands' second game passing on the default answer); ≈97 trigger
    qualifiers without a near miss ("another", "nontoken", "you cast", "you attack", "an opponent", your upkeep or
    end step, an opponent's turn); ≈84 results not pinned (damage amounts on creatures that die either way, "N or
    greater/less" never tested at N); ≈41 "this turn"/"each turn" never checked in another turn and durations never
    checked to their end; 25 untested modes or halves of a disjunction ("instant or sorcery", "Spirit or Arcane",
    "creature or Vehicle", "cast or copy", "you or a planeswalker you control"); 24 "may"/"unless" never declined, or
    declined only when the player couldn't have paid; 16 token abilities never used (the Eldrazi Spawns' mana, Form a
    Posse's Mercenaries, Into the Fae Court's blocking restriction, flying); rulings cited without being exercised
    (Ogre Slumlord, Serene Steward, Forgeborn Oreads); a near miss asserting the wrong object (Leonin Lightscribe).
  - Rulings: 38 citations on 36 cards; no ruling contradicts the Oracle text or the current rules, none is outdated.
- **Mutation (round 2, final tests):** the card replaced by an inert stand-in: 599 of 599 cases fail (592 on the
  implementer's version: 7 negative ruling cases passed by coincidence, made robust, not counted); the last
  assertion inverted: 599 of 599 fail; 17 engine-break mutants over the 40 vg3b tests (cases failing, implementer's
  version → final): durations never end 97 → 105; "may" forced yes 56 → 67; target filters ignored 130 → 220; "your"
  step triggers on every step 22 → 36; trigger player qualifiers ignored 50 → 85; "can't be regenerated" ignored
  11 → 11; "another" ignored 37 → 57; controller and owner filters ignored 180 → 221; "nontoken" and "card" filters
  ignored 7 → 11; effect damage + 1: 95 → 119; token abilities dropped 46 → 58; choices offering every permanent
  0 → 23; per-turn history never reset 2 → 21; mode 0, 1, 2 skipped 54 → 58, 50 → 57, 12 → 15; mode 3 skipped 0 (no
  four-mode card). Every survivor was read: unobservable for its card or checked by a test the mutant's code path
  doesn't reach.
- **Register:** no change in either round.

Notes for test writers:
- `TestGame::battlefield` objects count as having entered this turn; use an earlier turn for "didn't enter this turn".
- Queue answers in the order the decisions come. An answer queued for a decision that never comes (a "yes" for an
  "unless pays" the player can't afford) stays queued and answers the next decision of its kind: `clear_answers()`.
- A decline is a decline only if the player could have accepted: give it the mana or the candidates and check that
  the question was asked.
- `advance_to` the step you are already in doesn't move; `next_turn` first.
- Illegal blocks silently leave the attacker unblocked: check the block happened.
- A near miss must be observable: an opponent's attack can't show a "whenever you attack" trigger that targets
  "attacking creatures you control"; pick a qualifier whose wrong reading would have a legal target.

### Next ranking (for the next item)
6,082 round-trip cards are left unverified; 5,202 of them are blocked by a single structure each (5,131 structures,
nearly all single-card). Rank with `verified --logs <dir> --fuzz-from docs/verified-cards.tsv --gain 100000
--gain-tsv target/gain.tsv`.
- **Spell, triggered and static:** 3,774 structures, 3,784 cards (10 structures block two cards each, the rest one).
  By payoff family, the first that matches the ability's text in the order search, look at the top, create, +1/+1
  counter, other counter, destroy, exile, return, damage, prevent, draw, discard, mill/surveil/scry, life, pump,
  keyword, tap/untap, sacrifice, cost (so a pump with a keyword is a pump, a keyword alone a keyword grant):

  | Family | Triggered | Spell | Static | Cards |
  |---|---:|---:|---:|---:|
  | Create tokens | 271 | 88 | 14 | 373 |
  | Pumps | 157 | 90 | 111 | 358 |
  | Other or mixed | 206 | 54 | 73 | 333 |
  | +1/+1 counters | 209 | 70 | 27 | 306 |
  | Damage | 196 | 76 | 26 | 298 |
  | Bounce or return | 133 | 116 | 3 | 252 |
  | Keyword grants | 114 | 31 | 73 | 218 |
  | Draw with riders | 116 | 56 | 16 | 188 |
  | Search | 84 | 79 | 0 | 163 |
  | Other counters | 107 | 29 | 24 | 160 |
  | Destroy | 84 | 66 | 3 | 153 |
  | Life | 110 | 31 | 11 | 152 |
  | Exile | 81 | 49 | 9 | 139 |
  | Tap and untap | 78 | 9 | 29 | 116 |
  | Look at the top | 76 | 32 | 0 | 108 |
  | Mill, surveil, scry | 62 | 18 | 7 | 87 |
  | Discard | 39 | 34 | 8 | 81 |
  | Sacrifice | 46 | 13 | 11 | 70 |
  | Costs | 6 | 0 | 55 | 61 |
  | Others (counterspells, prevent, mana, restrictions) | 51 | 70 | 47 | 168 |
  | **Total** | 2,226 | 1,011 | 547 | 3,784 |

  Round 2's families (tokens, pumps, +1/+1 counters, damage, bounce and return, draw, destroy) still hold 1,928 of
  these cards: the long tail of the same shapes (more trigger events and riders per effect), which the `vg3b_*.rs`
  harnesses take as they are.
- **Activated:** 1,356 structures, 1,417 cards. **Mana:** 1 structure, 1 card. **Keyword:** none.

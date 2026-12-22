# verified-gap-2: the next unexercised structures — activated, mana and keyword structures (the ~1,700 activated/mana structures, ~1,770 cards)

WHY (user approved #3, Dec 10): verified-gap-1 (93a9b178) raised verified from 19,913 to 21,102 (65.7%) by testing
938 structures, with 0 engine bugs and 95 test errors caught in review. Its "Next ranking" section in
docs/agents/items/verified-gap-1.md lists what's left: 7,678 round-trip cards, nearly all blocked by a single
structure. This item takes the activated, mana and keyword structures (the ~1,700 activated/mana structures, ~1,770 cards) part of that ranking; verified-gap-3 takes the other part (it may run at the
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
tier files may conflict with verified-gap-3: regenerate rather than hand-merge. `cargo test --workspace`
passes; yield row; notify the coordinator.

## Done (Dec 11)
Landed in five chunks, each written by an implementer at high effort and reviewed at max effort, then a final step. The chunks covered:
A, pumps, tap/untap, damage, keyword and mana (bc82382); B, draw, life and search (ea3a9c1); C, counters and tokens
(aea4091); D, destroy, bounce/return and exile (51935376); E, prevent, regenerate, counterspells and other (1460bddf).
The final step fixed a reveal regression and regenerated the tiers. Tests are in `tests/cards/vg2{a,b,c,d,e}_*.rs`:
table-driven rows on real cards. Each asserts the result the Oracle text gives, with a decoy, differing only in the
filtered quality, for every filter, target restriction, cost filter, activation restriction and choice. Each chunk's
review mutated expected values and ran env-switched engine mutations: target, cost and spell filters, timing,
conditions, durations, "may", regeneration, prevention shields, "unless pays", the owner's zone, among others.
- **Structures:** all ~1,700 activated, mana and keyword structures of the part, the only structure blocking each of
  1,774 cards, are now exercised. None of the part's cards is still blocked by a single structure. Distinct structures
  exercised: 22,567 of 28,785 (with verified-gap-3's work).
- **Verified:** 21,102 at the start → 24,112 of 32,111 (75.1%; the total includes verified-gap-3's spell, triggered
  and static work landed meanwhile). All 1,774 cards of this part are verified, and no card lost a tier. The 109
  cards the fixes touch were re-swept at 063e065e (`--names`, 218 games, 0 failures) and merged with `verified
  --fuzz-from`.
- **Engine bugs (4), each with a regression test:**
  - Agency Coroner: the "suspected" filter didn't read last known information for an object that has left the
    battlefield (CR 608.2h; `kwa/suspect_detain.rs`).
  - "Reveal cards from the top of your library until …" never revealed the cards (CR 701.20a; `library.rs`
    `reveal_until`; Page, Loose Leaf).
  - A forecast card wasn't revealed (CR 702.57b; `kw/forecast.rs`; `tests/keywords/k702_057_forecast.rs`).
  - A card revealed twice became two new objects when its library was shuffled (CR 701.20d; `reveal.rs`
    `library_reordered`). This regression of the reveal fix was found by the final re-sweep (Indomitable
    Creativity's zone-list check); `c4_reveal_until.rs`.
- **Compiler fixes (3):**
  - "~ and it …" means ~ (Harsh Deceiver, Ace, Fearless Rebel; `oracle_hardening_referents.rs`).
  - "equal to the result" sets X after the roll (CR 706.4; Bucknard's Everfull Purse, Jumbo Imp; `r705_706_dice.rs`).
  - Indomitable Creativity's "then shuffle" happens once per player, not once per destroyed permanent
    (`card_flow_5.rs`).
- **Test errors: 459.**

  | Chunk | Implementer | Review | Total |
  |---|---:|---:|---:|
  | A | 11 | 78 | 89 |
  | B | 22 | 55 | 77 |
  | C | 24 | 31 | 55 |
  | D | 35 | 78 | 113 |
  | E | 47 | 77 | 124 |
  | Final | — | 1 | 1 |

  The kinds, most frequent first:
  - decoys differing in more than the filtered quality, or missing;
  - hidden cost filters, and "remove counters from ~" never refused with counters elsewhere;
  - refusals for the wrong reason;
  - "may" or "up to" never declined;
  - "this turn" or "once each turn" never checked a turn later;
  - shields never shown to spare other recipients;
  - "X or Y" halves untested;
  - coincident values;
  - reveals and riders unasserted;
  - vacuous can't-block checks with no attacker;
  - citations of rules not exercised.
- **Register entries:** none new. Rows cite `shuffle-into-owners-library-by-the-instructions-player`.
- **Follow-ups, found, not fixed:**
  - Winds of Abandon overloaded (`search_grammar_2.rs` `those_players_put_found`): each search shuffles, so a player
    who lost 3 creatures shuffles 3 times, and a later search can find a card an earlier one already found.
  - `library_reordered` also turns cards into new objects from expired reveal records not yet pruned.
  - "Otherwise reordered" (CR 701.20d), such as the rest put on the bottom in any order, doesn't make revealed cards
    new objects.
  - `cargo fmt --check` doesn't reach `tests/cards/` (included by build.rs), so unformatted card tests can land.

### Next ranking (for the next item)
4,668 round-trip cards are left unverified. 3,806 of them are blocked by a single structure each (3,796 structures:
20 block two cards each, the rest one). The rest are blocked by several structures, or by the sweep (65 never cast,
1 unclean). Rank with `verified --logs <dir> --fuzz-from docs/verified-cards.tsv --gain 100000 --gain-tsv
target/gain.tsv`.

Families are assigned by the first pattern that matches the ability's text, in this order: search, look at the top,
create, +1/+1 counter, other counter, destroy, exile, return, damage (prevention included), draw, discard,
mill/surveil/scry, life, pump, keyword, tap/untap, sacrifice, cost.

| Family | Triggered | Spell | Static | Activated | Mana | Cards |
|---|---:|---:|---:|---:|---:|---:|
| Pumps | 170 | 99 | 108 | 1 | 0 | 378 |
| Create tokens | 262 | 86 | 14 | 1 | 0 | 363 |
| Damage | 211 | 92 | 36 | 1 | 0 | 340 |
| Keyword grants | 166 | 49 | 121 | 0 | 0 | 336 |
| Other or mixed | 195 | 63 | 66 | 0 | 1 | 325 |
| +1/+1 counters | 209 | 70 | 27 | 1 | 0 | 307 |
| Bounce or return | 132 | 115 | 3 | 0 | 0 | 250 |
| Draw with riders | 117 | 63 | 16 | 2 | 0 | 198 |
| Life | 120 | 35 | 31 | 0 | 0 | 186 |
| Search | 86 | 82 | 0 | 2 | 0 | 170 |
| Destroy | 88 | 68 | 3 | 0 | 0 | 159 |
| Exile | 82 | 57 | 9 | 2 | 0 | 150 |
| Other counters | 93 | 22 | 19 | 1 | 0 | 135 |
| Look at the top | 76 | 35 | 0 | 0 | 0 | 111 |
| Tap and untap | 74 | 9 | 21 | 2 | 0 | 106 |
| Mill, surveil, scry | 62 | 20 | 8 | 0 | 0 | 90 |
| Discard | 39 | 34 | 8 | 2 | 0 | 83 |
| Sacrifice | 45 | 12 | 6 | 0 | 0 | 63 |
| Costs | 5 | 0 | 51 | 0 | 0 | 56 |
| **Total** | 2,232 | 1,011 | 547 | 15 | 1 | 3,806 |

The activated and mana part is down to 16 cards. Their other structures were covered meanwhile, so each is now blocked
by one structure:
- Consulate Turret
- Herd Migration
- Tidewater Minion
- Sunstrike Legionnaire
- Idol of Oblivion
- Firemind's Research
- Narcissism
- Mortiphobia
- Postmortem Professor
- Plaza of Harmony
- Draconautics Engineer
- Tamiyo's Journal
- Ghost-Lit Warder
- Garruk Relentless
- Fungal Plots
- Forsworn Paladin

The rest is verified-gap-3's part (spell, triggered, static).

# verified-gap-1: raise the verified share by testing the unexercised ability structures that block the most cards

WHY (user approved, Dec 10): verified is the headline number, 19,913 of 32,111 (62.0%). 28,780 cards round-trip; most
of the ~8,867 round-trip cards that aren't verified fail only because one or more of their ability structures is
exercised by no test (docs/STRUCTURE_COVERAGE.md: 10,095 of 28,785 structures unexercised; docs/verified-cards.tsv:
"structure (n of m unexercised)").

## Work
1. Rank unexercised structures by the number of round-trip cards each would make verified (a card counts only when all
   its unexercised structures are covered; prefer structures that complete cards). `mtg-tools structure-coverage
   --card X --show-fingerprints` shows a card's structures.
2. For each structure in that order, write a test on a real card with that structure that checks the behavior the
   Oracle text and CR give — not just that it runs. A test that only exercises a structure without asserting its
   result games the metric and is a test error. Cite the rules (`cr!`) and quote rulings (`ruling!`) where one
   applies. Group tests by family in `tests/cards/` or `tests/cr/` files.
3. Where one family has many structures differing only in the shape the fingerprint keeps (e.g. trigger event ×
   effect), a table-driven test over several real cards is fine, as long as each row asserts that card's own result.
4. Every test that fails is a finding: an engine or compiler bug (fix, regression test) or a test error. Record both.
5. Re-run the tier computation (structure logs + `verified --fuzz-from docs/verified-cards.tsv` with the committed
   sweep results; re-sweep with `--names` any card a fix touches) and commit docs/verified-cards.tsv,
   docs/CARD_COVERAGE.md and docs/STRUCTURE_COVERAGE.md at the end.
Aim for the largest gain in verified cards in the session; stop at a clean landing point. Report: structures covered,
cards newly verified, bugs found, and the next ranking for verified-gap-2.

Effort high; reviewer at max checks that every new test asserts the right behavior (sample at least 30 tests against
Oracle text and CR). Parallel sessions: several. Merge the branch before landing. `cargo test --workspace` passes;
yield row; notify the coordinator.

## Done (Dec 11)
Landed in two halves (A: activated, mana, keyword, in `tests/cards/vg1a_*.rs`, landed at aaed1a32; B: spell, triggered, static, in
`tests/cards/vg1b_*.rs`, landed at adc3af03), each reviewed at max effort. Results:
- **Structures:** 938 more are exercised: 18,690 → 19,628 of 28,785. Half A covered 494 of them and half B 384; the rest
  come from two structure-log fixes.
- **Verified:** 19,913 → 21,102 of 32,111 (+1,189); no card lost a tier. Tiers were regenerated with
  `verified --fuzz-from`; there were no behavior fixes, so nothing was re-swept.
- **Engine bugs:** 0.
- **Logging fixes:** two, logging only:
  - Mana replacement effects in `mana_abilities.rs::add_mana_with` (Mana Reflection, Nyxbloom Ancient).
  - "Spells you cast have …" statics in `next_spell.rs` (Eirdu, Dazzling Theater).
- **Test errors:** 95 in all. Half A had 55: 14 by the implementer, 41 in review (one-way spending restrictions, ward
  rows covering only the unpayable case, protection and landwalk qualities not checked, target restrictions without a
  decoy, wrong 602.5b citations). Half B had 40: 6 by the implementer, 34 in review (search filters never checked,
  assertions that couldn't fail, citations of rules the tests didn't exercise).
- **Tools:**
  - `structure-coverage --dump PATH`: one TSV row per card ability, with its exercised flag.
  - `verified --gain N --gain-tsv PATH`: one row per card that a single structure blocks alone, with that structure.

### Next ranking (for verified-gap-2)
About 7,678 round-trip cards are left, 8,317 of them failing the structure check; nearly all are blocked by one
structure each. Rank with `verified --logs <dir> --fuzz-from docs/verified-cards.tsv --gain 100000 --gain-tsv
target/gain.tsv`.
- **Activated and mana** (≈1,700 structures, ≈1,770 cards). By family, with the number of cards each completes:

  | Family | Cards |
  |---|---:|
  | Other or mixed | 375 |
  | Pumps and grants (enchanted creature, "creatures you control", combat-only) | 219 |
  | Create tokens | 173 |
  | Put counters | 149 |
  | Return or bounce | 138 |
  | Destroy | 126 |
  | Draw with riders | 96 |
  | Search | 82 |
  | Prevent damage | 70 |
  | Exile | 68 |
  | Tap and untap with riders | 67 |
  | Life | 55 |
  | Combat-only damage | 53 |
  | Counterspells | 40 |
  | Regenerate | 39 |

  Top structures, two or three cards each:
  - "counter target <color> spell" (Lifeforce, Deathgrip, Douse)
  - prevent all combat damage to and by ~ (Moonlight Geist)
  - prevent the next 1 damage (Oasis)
  - {T}: regenerate target creature (Yavimaya Hollow)
  - surveil and scry 1
  - the Circle-of-Protection "source of your choice" cards
- **Spell, triggered and static** (≈5,000 single-card structures). The largest payoff families, by structure count,
  fit `vg1b_payoffs.rs`'s table harness:

  | Payoff | Structures |
  |---|---:|
  | draw a card | 21 |
  | it gets +N/+N | 17 |
  | may draw | 15 |
  | +1/+1 counter on ~ | 14 |
  | counter on target creature you control | 14 |
  | gain life | 13 |
  | ~ gets +N/+N | 13 |
  | may gain life | 13 |
  | target creature gets +N/+N | 13 |
  | counters on each creature you control | 12 |
  | scry | 12 |
  | counter on target creature | 11 |

  Also open:
  - 15 "destroy target X" with special setups.
  - 13 "counter unless it pays X" counterspells.
  - 9 more "destroy all".
  - 10 structures that each block two cards: Merfolk Observer/Dewdrop Spy, The First Doctor/Tower Winder, Gitaxian
    Mindstinger/Rooftop Saboteurs, Vicious Verse, Woodcloaker/Temur Charger, Endless Ranks of HYDRA/Vivi's
    Persistence, Planar Ally/Triumphant Adventurer, Thor/Virtue of Courage, They Came from the Pipes/Kadena, and
    Eirdu/Dazzling Theater (now logged).
- **Skipped so far:**
  - Echo, cumulative upkeep, madness, squad, blitz, sneak, warp, escape, devour, replicate, splice, champion, equip,
    firebending X.
  - Combat-only abilities, prepare spells, venture, morph turned face up, commander triggers.
  - Shaile, Dean of Radiance: its data has an empty modal double-faced entry.
- **Notes for test writers:**
  - Scripted answers that always pick the right card don't test a filter. Check the offered options (`last_offered`,
    `last_options`) and give every restriction a decoy.
  - The test library's filler cards have no card types.
- **Machine:** two mtg-engine compiles at once ran this machine out of memory. Run one full build at a time, with
  CARGO_BUILD_JOBS=1 when two worktrees are active.

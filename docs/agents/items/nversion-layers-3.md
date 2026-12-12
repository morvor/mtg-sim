# nversion-layers-3: compare the states the layer comparison still skips

WHY: nversion-layers-2 (2b953bf; docs/agents/reports/nversion-layers-2.md) compared 128,699 board states with the
clean-room layer reference and left 0 unexplained, but skipped about 45% of random-game states (89,587 of 200,824)
and 940 test boards, because the export can't translate some effects into the reference's vocabulary. The skip reasons,
largest first: custom filters (18,042), "max" values (7,376), "has all activated abilities of" (6,824), custom values
(6,597), domain (5,662), aggregates (4,391), difference (4,254), counters on another object (3,750), distinct names
(2,742), custom modifications (2,731), shares a creature type (2,179), "has the keywords of" (1,922), per-affected-
object atoms (1,780), modified (1,755), constant condition under a text change (1,019); for test boards also stickers,
Rooms, copy exceptions, emblems, planechase, limited range of influence, CopyOf.

## Work
1. For each skip reason, largest first: extend the reference's input vocabulary (crates/mtg-layers-ref — this item
   may read and change it, it is no longer clean-room; keep every reference test passing and add tests from the CR or
   rulings for each new construct) and/or the export (crates/mtg-engine/src/layers_export.rs) so the states translate.
   Where a construct is a value the engine computes that the reference can't (a custom value), pass it as a constant
   evaluated at the right moment, as nversion-layers-2 did for conditions, and say so.
2. Re-run (a) the test-suite boards, (b) 1,000+ random games and (c) the stress boards; report the new skip counts.
3. Triage every new disagreement exactly as nversion-layers-2 did: our bug (fix with a regression test on real cards
   citing the rule; re-sweep with `--names`), reference bug (fix with a test), a reading (cite the register entry or
   register it provisional with both readings, every ruling of the cards quoted), or a harness limit (fix or count).
Report: skip counts before/after per reason, disagreements by class, bugs fixed, entries registered.

Effort high; every classification as our bug or a reading reviewed at max. Check EVERY ruling of the cards involved
before calling anything provisional; standing user policies apply. Parallel sessions: several. Merge the branch before
landing. `cargo test --workspace` passes; yield row; notify the coordinator.

STATUS (review, Dec 11): done. The export translates what nversion-layers-2 skipped into ~25 new reference
constructs (`crates/mtg-layers-ref/tests/vocabulary.rs`, README readings 23–29) and engine-evaluated data where the
layers can't change it. Skips: (a) 940 → 263 test boards, (b) 89,587 → 3,489 states of the same 1000 games, (c) 0;
0 unexplained everywhere (also 1,000 more games the review played). No engine bug. Harness bugs: three of the
implementer's (Henzie's granted blitz, changeling's CDA, a double-faced token copy's exceptions) and one the review's
games found (a static copy effect's abilities translated for Metamorphic Alteration instead of the creature), all
fixed; the review also stopped evaluating abilities granted to several objects in the granting object's context,
skipped fixed lists that depend on characteristics and mana values the reference doesn't model, removed known.rs's
constant-condition explanation (it had hidden the Henzie bug), fixed a reference bug (base power of a creature
without one after layer 7b) and six reference tests a mutant passed. Register: provisional
`copy-exception-adding-a-color-copies-color-defining-abilities` (an engine reading the harness can't compare).
Report: docs/agents/reports/nversion-layers-3.md (Review).

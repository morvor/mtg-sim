# nversion-replacement-3: widen the replacement comparison's corpus

WHY: nversion-replacement-2 (ecc9912; docs/agents/reports/nversion-replacement-2.md) compared 6,322 replacement
events with the clean-room reference (3 engine bugs fixed) but its translation covers only ~45 cards: 14,881 engine-test
events were skipped (8,593 with an effect outside the corpus from 1,780 sources — Lich's Mirror 1,026, Solitary
Confinement 201, Copy Enchantment 193, Sculpting Steel 174 — plus 830 "can't" effects, 2,419 entering as a copy, 495
token copies, 2,185 destructions compared only as zone changes), and random decks yielded no comparable groups.

## Work
1. Extend `crates/mtg-replace-compare`'s translation (and the reference's vocabulary where it lacks a construct, with
   reference tests citing the CR or rulings) to the largest skip sources first: the top source cards by skipped events,
   then entering as a copy and token copies (copy enter effects are 616.1c's own class), destructions as their own
   event (regeneration, indestructible, "dies" replacements), "can't" effects outside the corpus. Aim to translate a
   class of effects (by AST shape), not card by card.
2. Make random decks yield comparable groups: a corpus-biased deck generator (decks drawn from cards with replacement
   or prevention effects) for `scripts/replace_compare.sh`.
3. Also compare what nversion-replacement-2 listed as not compared: non-damage "next time" effects, Ashiok, shield and
   finality counters, marked damage, removed counters, life paid.
4. Triage every new disagreement exactly as nversion-replacement-2 did (our bug with a regression test on real cards
   and a `--names` re-sweep; reference bug with a test; a reading cited or registered provisional with every ruling
   quoted; harness limit).
Report: events compared/skipped per reason before and after, disagreements by class, bugs fixed, entries registered.

Effort high; every classification as our bug or a reading reviewed at max. Check EVERY ruling of the cards involved
before calling anything provisional; standing user policies apply. Parallel sessions: several. Merge the branch before
landing. `cargo test --workspace` passes; yield row; notify the coordinator.

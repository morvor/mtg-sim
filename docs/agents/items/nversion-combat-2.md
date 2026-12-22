# nversion-combat-2: compare our combat with the clean-room combat reference

WHY (user approved #4, Dec 10): nversion-combat-1 (d551daf) built `crates/mtg-combat-ref`, a reference for CR
506–511 and the combat keywords written from the rules alone (report: docs/agents/reports/nversion-combat-1.md; its
19 readings, 4 marked debatable: crates/mtg-combat-ref/README.md). This item compares it with crates/mtg-engine's
combat.rs. Unlike nversion-combat-1, this item reads both. Same method as nversion-layers-2 (2b953bf): a harness that
exports engine states, a `mtg-tools combat-diff` command, explained/unexplained/skipped counts by reason.

## Work
Follow the report's "nversion-combat-2 needs":
1. Export engine state into the reference's JSON (granted abilities mapped to its Ability/Effect values; states with
   unmodeled abilities, or large boards with requirements, skipped and counted by reason); export Combat including
   attacked planeswalkers/battles and their controllers.
2. Declarations: the engine's legality of random attack/block declarations vs the reference's `legal`, and every
   declaration the engine's agents choose must be legal and obey the maximum number of requirements
   (`max_obeyable`, with the reference's witness when it disagrees).
3. Damage: replay the engine's damage choices as `Policy::Scripted` (one assignment per player — per team under shared
   turns — per step in APNAP order); compare results before prevention/replacement; re-export between the
   first-strike and regular damage steps (after SBAs).
4. Scenarios: our engine's combat tests (snapshot at declarations and damage), the reference's own test inputs built
   with TestGame where possible, and `mtg-sim --random-decks` games restricted to combat-heavy cards.
5. Triage every disagreement against the CR text and every ruling of the cards involved: our bug (fix with a
   regression test on real cards citing the rule; re-sweep the cards with `--names`), reference bug (fix in the
   reference with its tests), or a reading where the two differ (cite the register entry if ours is registered —
   e.g. requirement-search-budget, decided by the user; if not, register it provisional with both readings). The
   reference's debatable readings (1, 4, 5, 7) get that treatment explicitly.
6. Add the outdated Banding Sliver ruling ("damage assignment order", superseded by CR 510.1c/d) to
   docs/RULING_DISCREPANCIES.md if not already there.
Report: states compared and skipped (by reason), disagreements by class, bugs fixed, entries registered, and whether
to run `combat-diff` nightly (time per 1,000 games).

Effort high; every classification as our bug or a reading reviewed at max. Check EVERY ruling of the cards involved
before calling anything provisional; standing user policies apply. Parallel sessions: several. Merge the branch before
landing. `cargo test --workspace` passes; yield row; notify the coordinator.

STATUS (review, Dec 11): done. `mtg-tools combat-diff` (export `crates/mtg-engine/src/combat_export.rs`, harness
`crates/mtg-tools/src/combat_diff/`) compares the engine with `crates/mtg-combat-ref` at every combat decision point: 22,609
records of the test suite (`MTG_COMBAT_SNAPSHOT`), 136 records of 48 scenarios rebuilt from the reference's tests (a cargo
test), 15,783 records of 1000 random combat-heavy games (75-85 s at 2 jobs); no unexplained disagreement, 17 explained by
registered readings, 411 + 176 records skipped by reason. One engine bug: a creature whose cost to block was paid could
ignore its blocking requirements (`best_blocks_paying`, register `block-requirements-once-a-cost-is-paid`, provisional).
Four reference bugs (800.4e; "as though unblocked" while attacking nothing and with no blockers left; duplicated
recipients). Readings: 7 differs (`banding-assigner-may-trample-over`, provisional), 4 agrees
(`band-requirements-on-declared-pairs`, provisional), 5 agrees (decided `marked-deathtouch-damage-isnt-lethal-for-trample`),
1 agrees for attacks (decided) and now for blocks. Banding Sliver's "damage assignment order" ruling logged as outdated
(CR 2024-11-08). The review made the harness's explanations exact (they could hide real disagreements), narrowed the
results guard and the offers' interplay, added a dealt-equals-assigned check, compared chooser effects and range of
influence, fixed register quotes and two weak tests, and ran mutants (all caught). Nightly: (b) and (c); (a) weekly.
Report: docs/agents/reports/nversion-combat-2.md (Review).

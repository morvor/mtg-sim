# nversion-stack-2: compare the engine's targeting and resolution with the clean-room stack reference

WHY (user approved #4, Dec 10): nversion-stack-1 (649bdbf7) built crates/mtg-stack-ref (CR 115, 601.2c–d, 608.2b–c,
608.3, 701.6, 707.10; 85 tests; its README lists 22 numbered readings and what it doesn't model). Compare it with the
engine the way nversion-combat-2 and nversion-costs-2 did (docs/agents/reports/nversion-costs-2.md is the newest model).

## Work
1. Engine export (`crates/mtg-engine/src/stack_export.rs`, off unless a thread-local sink or `MTG_STACK_SNAPSHOT=<dir>`;
   hooks only, no behaviour change, cost measured; use record_file::write_record): at each announcement the legal target
   sets the engine offered and the targets chosen (601.2c–d, modes, divisions); at each resolution which targets were
   still legal, whether it resolved, which instructions acted on what; each target change (115.7) and copy (707.10c)
   with the options offered and the choice.
2. `mtg-tools stack-diff` (snapshots of the engine test suite; random games with a target-heavy deck mix — redirection,
   copies, ward, hexproof/protection, modal and divided spells; scenarios rebuilt from the reference's tests with real
   cards; per-record panic guard and per-game timeout as the other diffs have): compare legal target sets, announcement
   legality, resolution outcomes and change/copy options, replaying the engine's choices as Scripted. Skip, with a named
   reason, every construct the reference doesn't model (its README).
3. Check each of the reference's 22 readings against the engine: agree, differ (triage), or engine untested (add a test).
4. Triage every disagreement: our bug (regression test on real cards citing the rule, `--names` re-sweep --threads 2),
   reference bug (test in the reference, written from CR/rulings only — keep the clean-room rule for reference code),
   reading (cite a decided entry or register provisional with every ruling of the cards quoted verbatim with dates),
   harness limit.
5. Recommend nightly/weekly jobs (don't edit workflows).
Report: records compared/skipped per reason, disagreements by class, bugs fixed, readings checked, entries registered.
Effort high; every classification as our bug or a reading reviewed at max. Merge the branch before landing
(cr-update-2026-11 is renumbering citations in parallel: merge carefully). `cargo test --workspace` passes; yield row;
notify.

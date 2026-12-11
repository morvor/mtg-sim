# nversion-costs-2: compare the engine's cost determination and payment with the clean-room costs reference

WHY (user approved #4, Dec 10): nversion-costs-1 (e176335a) built crates/mtg-costs-ref (CR 601.2b–h, 602.2, 118,
107.3, 202.3; 120 tests; its README lists 28 numbered readings and what it leaves out). Costs had two engine bugs today
(ci-2's Chorus amount, coverage-fuzz-1's X overflow) and a solver hang (mana-solver-x-color-hang, running in parallel).
Compare the two the way nversion-combat-2 compared combat (docs/agents/reports/nversion-combat-2.md is the model).

## Work
1. Engine export (`crates/mtg-engine/src/costs_export.rs`, off unless a thread-local sink or `MTG_COSTS_SNAPSHOT=<dir>`;
   hooks only, no behaviour change, cost measured): at each casting/activation, the announced choices (601.2b), the
   cost-changing effects that applied, the total cost the engine computed (601.2f), the mana value on the stack, whether
   it was paid and how (601.2g–h: mana abilities, convoke/improvise/delve, life, sacrifices, discards), and at each
   decision the options the engine offered (payable/unpayable announcements, legal payments).
2. `mtg-tools costs-diff` (snapshots of the engine test suite; random games with a cost-heavy deck mix; scenarios rebuilt
   from the reference's tests with real cards): compare total cost, mana value, payability, the set of legal payment
   shapes (where the reference can enumerate them) and the engine's chosen payment replayed as Scripted. Skip, with a
   named reason, every construct the reference doesn't model (its README "what's left").
3. Check each of the reference's 28 readings against the engine: agree (note it), differ (triage), or engine untested
   there (add a test).
4. Triage every disagreement: our bug (regression test on real cards citing the rule, `--names` re-sweep --threads 2),
   reference bug (test in the reference, written from CR/rulings only — keep the clean-room rule for reference code),
   reading (cite a decided entry or register provisional with every ruling of the cards quoted verbatim with dates),
   harness limit.
5. Recommend a nightly/weekly job (don't edit workflows; a later ci item does).
Report: records compared/skipped per reason, disagreements by class, bugs fixed, readings checked, entries registered.
Effort high; every classification as our bug or a reading reviewed at max. Merge the branch before landing.
`cargo test --workspace` passes; yield row; notify.

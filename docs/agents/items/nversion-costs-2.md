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

STATUS (review, Dec 11): done. `mtg-tools costs-diff` (export `crates/mtg-engine/src/costs_export.rs`, harness
`crates/mtg-tools/src/costs_diff/`) compares the engine's total costs, order of reductions, mana values, payability,
greatest X offered and payments with `crates/mtg-costs-ref`: 49,545 records of the test suite (`MTG_COSTS_SNAPSHOT`),
71 records of 69 scenario boards (a cargo test), 17,795 records of 1000 random cost-heavy games (68 s at 2 jobs); no
unexplained disagreement, 2 + 2 explained by registered readings, 2,902 + 0 + 779 records skipped by reason. Four
engine bugs: the reductions applied in the order found (implementer, provisional `cost-reductions-in-the-cheapest-order`);
the "{G} less for each" kind (Khalni Hydra's) still before Morophon's, which that fix missed (review); and, found by the
review's X + 1 check, the greatest X offered counting neither what convoke, improvise and delve could pay nor an activated
ability's reductions (review, two). No reference bug. Readings: 1, 9 and 13 differ (registered), the rest agree (12 structurally, 26 is the reference's own).
The review added the order-of-reductions and X + 1 checks (the old X check was skipped for nearly every spell with a colored
symbol beside X), made `known.rs`'s Phyrexian explanation exact, compared the total cost of records skipped only for
their payment, and ran 13 engine mutants (all caught by (b) or (c)). Nightly: (b) and (c); (a) weekly. Report:
docs/agents/reports/nversion-costs-2.md (Review).

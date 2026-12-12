# nversion-replacement-4: close the replacement comparison's remaining gaps

WHY: nversion-replacement-3 (b25c0679; docs/agents/reports/nversion-replacement-3.md, "LEFT" and "Remaining gaps")
compared 17,668 groups with crates/mtg-replace-ref (1 engine bug: batch statics of moved sources, 614.4) but ~4,000
engine-test groups are still untranslated, and two engine behaviours it found are only partly fixed.

## Work
1. Engine, first: (a) damage batches and destroy-all loops still run a replacement's instructions before the batch's
   later events are offered (its fix covered zone-change batches only) — find a card or construct where a source moves
   there, test it, fix it the same way (614.4, 614.6, 616.1); if no card can reach it, register that finding instead;
   (b) the reverse case: an effect of a permanent the instructions put onto the battlefield reaching the batch's later
   events (Clone copies, skipped as "entered during the event", 101 in tests) — compare or decide by the rules.
2. Widen the translation by class (AST shape), largest first (`mtg-replace-compare logs --shapes`): conditional statics,
   enters costs, copies of nonpermanents, layer-dependent choices; "can't" effects beyond life/lose/win/enter/sacrifice
   (Grafdigger's Cage, Sigarda); the top untranslated sources (Dynamic Cloner, Vesuva, Aven Riftwatcher, Kavu Titan,
   Meddling Mage); a game-afterwards snapshot for single events outside a batch. Extend the reference where it lacks a
   construct (clean-room rule: reference code from the CR, rulings and Oracle text only; never from crates/mtg-engine/src,
   other *-ref crates, docs/interpretations or engine reports; its tests cite the CR/rulings).
3. Triage every new disagreement as nversion-replacement-3 did: our bug (regression test on real cards, `--names`
   re-sweep --threads 2), reference bug (test), reading (cite a decided entry or register provisional with every ruling
   of the cards quoted verbatim with dates), harness limit.
Report: groups compared/skipped per reason before and after (all sources of scripts/replace_compare.sh), disagreements
by class, bugs fixed, entries. Effort high; every classification as our bug or a reading reviewed at max. Merge the
branch before landing. `cargo test --workspace` passes (and `scripts/replace_compare.sh 300` exits 0); yield row; notify.

## Status (worker, Dec 11)

Done: item 1 (engine: damage batches, destroy-all and state-based destructions keep the
effects that existed as they were proposed, and the effects of permanents a replacement's
instructions put onto the battlefield don't reach the batch, CR 614.4), item 3 (every
disagreement triaged; one more bug of ours fixed: "as this enters, choose ..." compiled as
self-replacement effects, CR 614.15, 616.1), and item 2 for everything the reference can
already express. Not done: the reference constructs the worker could not have added (no
clean-room agent could be spawned from its session); each is specified in rules terms in
`docs/agents/reports/nversion-replacement-4.md`, "Reference constructs needed", with the
shapes the harness should then translate. A successor (or the coordinator) runs a
clean-room agent on that list, then adapts `ast.rs`/`translate.rs`.

Update (worker, Dec 12): the coordinator ran a clean-room agent on the specified constructs
(commits 351f41716, 5fbac3aa0, d5360f9ee; reference readings 14–21); the harness now
translates them, every source was re-run and triaged (all new disagreements the harness's
or at registered readings), and the report has the final counts and a "Reference
constructs added (clean-room agent)" section. The item is done.

Review (Dec 12): landed after a max-effort review (report, "Review"): every fix, class,
register change and reference construct checked; two more engine deviations fixed (a batch
inside a batch keeps the enclosing batch's effects, CR 614.4; a shield of 0 isn't offered
among the effects to choose between, CR 615.7), three test errors, three labels narrowed
to their reading's effects; two reference behaviours no test pins are left to a clean-room
agent (`nversion-replacement-ref-tests-1`).

# layers-perf-1: layer recomputation hot spots, and the payment planner's leftover gaps

WHY: two items independently found time going into layer recomputation: coverage-fuzz-2 (a 9 s two-player game on a
rare-mechanics board, in `static_affected` / `depends_on`) and mana-solver-x-color-hang (the replay property slow at
`mtg-sim --properties --property replay --seed 1 --only 83 --players 4 --max-turns 40`, gdb in
`priority_options -> can_take -> recompute`). Slow games limit fuzzing and the comparisons' throughput.
mana-solver-x-color-hang also left payment-planner gaps (docs/agents/items/mana-solver-x-color-hang.md, Review).

## Work
1. Profile both repros (perf/flamegraph if available, else gdb sampling); find the hot spots; fix where there's a clear
   win without changing results: e.g. avoid recomputing when nothing is dirty between `can_take` calls, cache
   `static_affected` per recompute, cheaper `depends_on` (613.8) checks. Prove results unchanged: the test suite, the
   layers comparison (`mtg-tools layers-diff --stress --games 200 --jobs 2`), properties (`--properties --games 100`).
   Report before/after timings on both repros and `cargo bench -p mtg-engine --bench engine` (baseline docs/BENCHMARKS.md;
   update it).
2. Payment planner gaps (each with a test on real cards citing the rule, and a `--names` re-sweep --threads 2):
   (a) "one mana of any type that land produced" (Heartbeat of Spring, Mana Flare, Zhur-Taa Ancient) planned apart from
   a multi-type land's actual choice (City of Brass tapped for W planned with an extra R): plan the triggered mana as the
   type the land actually made (CR 605.4a, 106.12a); (b) triggered mana abilities with intervening-if conditions
   (Barbflare Gremlin, Rikala, Homarid King) and tapped-for-{C} triggers (Forsaken Monument) aren't planned.
3. The commander-damage key changing after a Shahrazad subgame (commanders recreated without `prev`; coverage-fuzz-2's
   LEFT): fix so damage stays attributed (CR 903.10a, 729), with a test.
Check EVERY ruling of the cards involved before calling anything provisional. Report: timings, fixes, tests, re-sweeps.
Effort high; reviewer at max. Merge the branch before landing. `cargo test --workspace` passes; yield row; notify.

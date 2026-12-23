# diff-triage-2: the first nightly run's layer disagreements

The first nightly run on main (Dec 23, 10:20 UTC, https://github.com/morvor/mtg-sim/actions/runs/51307994704, commit ef9788bd7) failed in two jobs. costs-diff failed on seed 1000674, which is
diff-triage-1's. layers-diff (`--stress --games 1000 --seed 1000000`) disagreed on 55 of 193,853 states, of two kinds. Reproduce with
`cargo run --release -p mtg-tools -- layers-diff --stress --games 1 --seed N`, or `--state FILE` on a state of the run's `layers-diff` artifact (`gh api repos/morvor/mtg-sim/actions/artifacts/17653041333/zip`).
1. Seed 1000212, turn 11: a Shapeshifter token with changeling (Black Market Connections) under Etchings of the Chosen: engine 4/3, reference 3/2 (its trace shows no +1/+1). A changeling is every creature
   type, so the engine looks right: was the chosen type exported, and does the reference know it as a creature type?
2. Seed 1000482, turn 12: Mistform Dreamer made one creature type after another: engine "Ocampa", reference "Android" and "Ocampa". The later effect replaces the earlier type (205.1a, 613.7), so the engine
   looks right: does the reference not know Android as a creature type (205.3m)? The two may have one cause: compare its list with 205.3m in data/comprehensive-rules.txt.
For each: say which side is wrong and why, by rule. The coordinator's guesses above were made from the dumps only. Fix the reference by a clean-room subagent (only that crate, data/ and a rules-only brief),
the exporter or the engine as needed, with a test in each. Check the other references for the same list. Then run layers-diff again at seeds 1000000 and 2000000 (1,000 games each; about 5 minutes each).
Reviewer at effort max. Yield row; notify.

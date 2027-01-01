# nightly-dec31: three disagreements with the references on main

WHY: the nightly run of Dec 31 on main (eeb81695a, run 52954185208; the runs of Dec 27-30 passed) disagreed in three jobs, each once:
1. layers: 96 of 197,004 states, all one kind: the toughness of Castle Raptors ("As long as this creature is untapped, it gets +0/+2."), game 9000439, turn 8, action 146 and on (artifact `layers-diff`).
2. settle: 2 of 2,402 loops, "check: actions", game 9000227, archenemy, turn 8, settle 17 (artifact `settle-diff`).
3. costs: 2 of 17,302 records, activate: "paid" (record 10) and "payment replay" (record 16), game 9000082 (artifact `costs-diff`).

On the development branch (Dec 31, 06:51 UTC) each of the three games, run with `--games 1 --seed N` (the job also has `--stress` for layers and settle), agrees. That isn't proof of a fix: random decks change with the card pool.

DO: play the games at eeb81695a (a worktree outside the checkout, one build; or read the artifacts' files), find for each whether the engine, the export or the reference is wrong, and whether the development branch still has it; then a test that pins it there. The references are changed by a clean-room agent only.

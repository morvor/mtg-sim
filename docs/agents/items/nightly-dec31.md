# nightly-dec31: three disagreements with the references on main

WHY: the nightly run of Dec 31 on main (eeb81695a, run 52954185208; the runs of Dec 27-30 passed) disagreed in three jobs, each once:
1. layers: 96 of 197,004 states, all one kind: the toughness of Castle Raptors ("As long as this creature is untapped, it gets +0/+2."), game 9000439, turn 8, action 146 and on (artifact `layers-diff`).
2. settle: 2 of 2,402 loops, "check: actions", game 9000227, archenemy, turn 8, settle 17 (artifact `settle-diff`).
3. costs: 2 of 17,302 records, activate: "paid" (record 10) and "payment replay" (record 16), game 9000082 (artifact `costs-diff`).

On the development branch (Dec 31, 06:51 UTC) each of the three games, run with `--games 1 --seed N` (the job also has `--stress` for layers and settle), agrees. That isn't proof of a fix: random decks change with the card pool.

DO: play the games at eeb81695a (a worktree outside the checkout, one build; or read the artifacts' files), find for each whether the engine, the export or the reference is wrong, and whether the development branch still has it; then a test that pins it there. The references are changed by a clean-room agent only.

FOUND (from the artifacts' files; the references were right in all three):
1. layers, the export was wrong, on the development branch too. Volrath's Shapeshifter had the full text of the Castle Raptors on top of its graveyard (CR 612.6), so "this creature" is the untapped Shapeshifter: 3/5, as the engine had it. The export gave the card's ability a condition about the card itself. Now a static ability of a card whose text a permanent takes over is exported about the object(s) it functions on (`Tx::static_effect`, `layers_export.rs`). Boards "Volrath's Shapeshifter on Castle Raptors" and five others (`layers_diff/stress.rs`).
2. settle, the comparison was wrong, on the development branch too. Space Beleren with no loyalty dies (704.5i) and every sector designation is lost with it (702.158b), which isn't a state-based action; the reference's README says it doesn't do that. `sectors_lost` (`settle_diff/mod.rs`) now judges the losses by 702.158b instead. Three boards and `sectors_kept_or_lost_wrongly_are_a_disagreement`. Two engine errors nearby fixed: sectors survived a Space Beleren that left and returned within one resolution, and a sector chosen in the check in which it died with its ability on the stack wasn't given (`kw/space_sculptor.rs`).
3. costs, the engine ("paid") and the export ("payment replay") were wrong on main; fixed on the development branch before this item by f62c83ee and 3eddde45. Merchant's Dockhand's {T} and "Tap X untapped artifacts": the engine tapped the Coldsteel Heart for mana, then the Dockhand for X. Pinned by the two Dockhand scenarios (`costs_diff/scenarios.rs`). A remainder fixed here: with the other permanents tapped before the mana, the source could still be chosen among them (`tests/cr/r601_2h_its_own_tap_and_others.rs`).

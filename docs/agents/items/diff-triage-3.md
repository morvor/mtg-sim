# diff-triage-3: 83 differences over the engine tests' records (before the weekly run of Dec 26, 05:41 UTC, if possible)

user-decisions-dec23-c's last comparison found them in five tests that engine-fixes-dec23-3 and -5 added; none from generated games. See docs/agents/engine-gaps.md for each.
1. costs-diff: "greatest X offered" 73 and "order of reductions" 3 (harness); "total cost" 2, a real bug: a hybrid Phyrexian symbol announced as one color is still removed by a reduction of the other (Tamiyo, Compleated Sage with two
   Defilers of Vigor; 601.2b). Fix it (item 60 of user-list-dec23.md is the neighbouring reading: don't change that one).
2. settle-diff 4 (umbra armor); layers-diff 1 (trample over planeswalkers counters).
3. mtg-replace-compare: the reference still sacrifices the single land for Lotus Vale: labelled `enter-sacrifice-instead-partial`; a clean-room subagent updates the reference from a rules-only brief (118.3, 118.12).
4. "What's left" of user-decisions-dec23-c: Stangg, Echo Warrior and Arna Kennerüd, Skycaptain and last known attachments (608.2h); two questions with garbled words (prompts.rs; seat property, seed 241223, games 20 and 52); the automatic
   payment paying a {2/C} symbol with two mana where one would do; a test that fails when Trinisphere's stricter payment check is undone.
A difference is the engine's, the harness's or the reference's fault: decide from the CR. Run all the weekly job's comparisons at the end. Reviewer at effort max. Notify.

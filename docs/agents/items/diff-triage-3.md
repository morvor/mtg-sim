# diff-triage-3: 83 differences over the engine tests' records (before the weekly run of Dec 26, 05:41 UTC, if possible)

user-decisions-dec23-c's last comparison found them in five tests that engine-fixes-dec23-3 and -5 added; none from generated games. See docs/agents/engine-gaps.md for each.
1. costs-diff: "greatest X offered" 73 and "order of reductions" 3 (harness); "total cost" 2, a real bug: a hybrid Phyrexian symbol announced as one color is still removed by a reduction of the other (Tamiyo, Compleated Sage with two
   Defilers of Vigor; 601.2b). Fix it (item 60 of user-list-dec23.md is the neighbouring reading: don't change that one).
2. settle-diff 4 (umbra armor); layers-diff 1 (trample over planeswalkers counters).
3. mtg-replace-compare: the reference still sacrifices the single land for Lotus Vale: labelled `enter-sacrifice-instead-partial`; a clean-room subagent updates the reference from a rules-only brief (118.3, 118.12).
4. "What's left" of user-decisions-dec23-c: Stangg, Echo Warrior and Arna Kennerüd, Skycaptain and last known attachments (608.2h); two questions with garbled words (prompts.rs; seat property, seed 241223, games 20 and 52); the automatic
   payment paying a {2/C} symbol with two mana where one would do; a test that fails when Trinisphere's stricter payment check is undone.
A difference is the engine's, the harness's or the reference's fault: decide from the CR. Run all the weekly job's comparisons at the end. Reviewer at effort max. Notify.

**Done, Dec 24.** 1: `hold_announced` (`cost_rules.rs`), the harness's "greatest X offered" (each choice of targets tried is recorded) and "order of reductions" (a Phyrexian symbol's 2 life counts as one mana).
2: `kept_by_replacement` (`settle_diff/known.rs`); the layers reference has the variants of CR 122.1b. 3: the replacement reference pays a cost in full or not at all; the label is gone, and so is the skip for Assault Suit.
4: `Effect::ForEach` over `left_attachments_matching`; `performed_by_others` (`prompts.rs`), with the two questions of engine-fixes-dec24-1's point 8; `cheapest` (`mana_abilities.rs`). Tests: `tests/cr/diff_triage_3.rs`.
**Reviewed, Dec 24.** The loop for {2/C} symbols sacrificed a creature or took damage to save a land; payments are compared as a whole now, whatever the cost (`cheapest`), since {W}{B} could sacrifice one too. A colored reduction takes a hybrid
Phyrexian symbol left open last (`reduce_one_colored`). More questions about several players say who does what (`decide`, `accepted`, `on_their_turn`, the renderer's `each_in_turn`), and two no longer name the wrong player (Risky Move, Order of Succession). `costs-diff` records every choice of targets for the greatest X, `settle-diff`
explains only an Aura that goes instead of what it's on. A power-up ability's own reduction is one of those its
player orders, and `costs-diff` compares those abilities instead of skipping them (`KeywordRules::activation_cost_changes`).
Left: the last section of engine-gaps.md.

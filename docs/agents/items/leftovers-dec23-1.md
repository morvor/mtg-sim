# leftovers-dec23-1: small gaps the Dec 23 workers left

DONE Dec 24, all four points. The user's answer on item 1 of user-list-dec23.md was in the engine by then, so point 4's check has no
known difference to mark. Left: docs/agents/engine-gaps.md, "Left by leftovers-dec23-1".

Each with a regression test (rule and rulings cited); strike it from its list when done.
1. "Left by diff-triage-1" in docs/agents/engine-gaps.md: Vault Robber's graveyard-exile cost paid with a permanent sacrificed for mana; discarded cards exiled instead in the costs export; Phoenix Down
   listed when no mode has a target; three-color decks that get Wastes in the every-card sweep (Titans' Nest).
2. "Left" in docs/agents/items/diff-triage-2.md: nine oracle patterns rebuild a subtype by capitalizing its first letter (wrong for Jem'Hadar and Vau-N'Akat): use one shared lookup. Needed before the
   card-data refresh.
3. By a clean-room subagent for each crate (it reads only that crate, data/ and a rules-only brief): old rule numbers in crates/mtg-settle-ref (README 712.14a, 712.8a; src/model.rs 714.2e) and the READMEs of the
   combat, costs, settle and replace references, which name the CR of 2026-09-25: compare the rules each models with the CR of 2026-11-06 and say what changed. Also
   nversion-replacement-ref-tests-1's "Work" section for crates/mtg-replace-ref (done by replace-ref-update, Dec 23).
4. costs-diff doesn't check that every legal hybrid total is offered (docs/agents/reports/online-research-dec23-2/skeptic_2.md, case 1): add the check to the harness. The engine fails it until item 1 of
   user-list-dec23.md is decided and done: mark the known difference, don't change the engine.
Reviewer at effort max. Notify.

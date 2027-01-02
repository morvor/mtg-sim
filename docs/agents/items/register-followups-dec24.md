# register-followups-dec24: evidence and test notes that waited for user-decisions-dec23-d

Start only when user-decisions-dec23-d has landed. No reading changes.
1. From docs/agents/reports/judge-audit-3.md: sources for `entering-counters-dont-count-as-it-enters` (item 72, both ways: say that the literal reading of 614.17d and a judge's answer of July 25, 2018 go against it); CR 118.7's last
   sentence for `noted-mana-excludes-cost-increases` (item 59); the seven describers' notes left (m-068, m-115, rul-008, rul-015, rul-020, rul-027, cr-013; each is in judge-audit-3.json).
2. Every row of docs/agents/items/user-decisions-dec23.md has its entry marked "Decided by the user" with the words and date; list any that doesn't.
3. (The user's answers of Dec 24: deep-review-dec24.md.)
4. From the review of user-decisions-dec23-d's last chunk: the evidence corrections docs/agents/reports/decisions-brief-2.md lists were never made for its rows 67, 68, 70, 73, 75, 80, 86 (only CR 810.9h), 87, 89, 94, 100, 105 and 106.
   Row 73 also needs a test (Evil Twin copying a Vesuvan Doppelganger). The entry of item 59 could say whether Ice Cauldron's controller should name the mana at payment, as the official answer on Jeweled Amulet has it (an engine change).
5. By a clean-room subagent: crates/mtg-combat-ref/README.md (lines 441, 467, 484, 777-781) and crates/mtg-layers-ref/README.md (lines 418 and 444) call entries provisional that have been decided, and line 779 of the first names the
   removed entry `banded-attackers-damage-counts-for-trample`.
Points 1-4 go with deep-review-dec24.md, in the same session; point 5 with the next session that has a clean-room subagent.

Points 1, 2 and 4: done with deep-review-dec24, Dec 25 (rul-008, rul-020 and rul-027 had been done before; under point 2, only item 101, `automatic-mana-payment`, waits, for its own item). Point 5 was done with engine-fixes-dec25-1.

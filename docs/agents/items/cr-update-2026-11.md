# cr-update-2026-11: adopt the Comprehensive Rules of November 6, 2026

WHY: the engine's source of truth is data/comprehensive-rules.txt (effective 2026-09-25). ci-1's new-set dry run
(docs/agents/reports/ci-1.md, "Findings") found a newer CR dated 2026-11-06: it adds section 713 for meld and renumbers
most of 712–732; 135 rules added, 117 removed (116 of them still cited by tests), 230 changed. "Simulate precisely by
the CR" means the current CR. Run this when no test-writing item is landing citations at the same time (verified-gap-2
and -3 have landed), since it renumbers citations across the test tree.

## Work
1. Get the new CR text the way scripts/new-set.sh does (it downloads the newest CR; if the host is blocked by the
   environment, stop and report the host). Keep the old file's history in git; replace data/comprehensive-rules.txt and
   update the "effective" date in CLAUDE.md.
2. A rule map old → new (by text identity, then by close text match, checked by hand for every renumbered rule that a
   test, a register entry, an exemption file, a report the tooling reads, or code comments cite). Renumber every
   `cr!` citation, `docs/cr-exemptions/*.tsv` row and register entry's quoted rule number mechanically from the map,
   with a script committed under scripts/ so it can be re-run for the next CR.
3. Every CHANGED rule (230) and every ADDED rule (135): read the old and new text side by side and classify — wording
   only (no behavior change), or a behavior change. For each behavior change: implement it in the engine with a test
   citing the new rule (and the card(s) it affects), or, if large, list it in docs/agents/engine-gaps.md with the cards
   it affects as a follow-up item. For each REMOVED rule: drop or re-point its citations; if a removed rule's behavior
   is no longer in the CR, check whether the engine still does it and fix.
4. Register entries whose quoted rule text changed: update the quote; if the change touches the entry's reading, mark
   it in the report for the user (a decided entry whose basis changed goes back to provisional only if the new text
   actually leaves the question open again).
5. Rulings dated after 2026-09-25 that the new data might bring are out of scope (Scryfall data refresh is blocked).
6. `mtg-tools cr-coverage --write docs/CR_COVERAGE.md`; every new rule either cited by a test, covered via subrules, or
   exempted with a reason; nothing uncovered. Regenerate the interpretations index.
Report (docs/agents/reports/cr-update-2026-11.md): the rule map summary, every behavior change with its fix or
follow-up, register entries touched, and coverage before/after.

Effort high; every behavior-change classification and every register touch reviewed at max. Check EVERY ruling of the
cards involved before calling anything provisional; standing user policies apply. Parallel sessions: avoid running
alongside items that add many citations. Merge the branch before landing. `cargo test --workspace` passes; yield row;
notify the coordinator.

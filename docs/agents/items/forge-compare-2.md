# forge-compare-2: sharpen the static Forge comparison where it can still find our bugs

WHY: forge-compare-1 (a25e61f; docs/agents/reports/forge-compare-1.md) built `mtg-tools forge-compare` and compared
32,121 cards. 69.9% of raw differences are representation; of ~4,100 rows examined, 1 was our bug (Planar Nexus: a
characteristic-defining ability compiled as battlefield-only) and 23 cards were Forge's deviations. Its report
recommends, before any dynamic Phase 2, one session extending the static tool into its blind spots. Same license rule
as forge-compare-1: Forge is GPL-3.0, read at run time from outside the tree; commit only our code and findings.

## Work
1. Extend the per-card summaries on both sides and diff:
   - cost amounts (mana, life, counters, cards, sacrifices: how many and of what), not just cost kinds;
   - which player acts or chooses (you / target player / each opponent / an opponent chooses — the user's standing
     policy: "an opponent chooses" means the controller picks the opponent unless text, ruling or CR says otherwise),
     and who controls created objects;
   - keywords granted versus lost, and "can't" restrictions;
   - abilities inside copy exceptions, created tokens' abilities and created delayed/reflexive triggers;
   - the zones an ability functions in (characteristic-defining abilities, graveyard/hand/exile/command abilities,
     CR 113.6, 604.3) — the class that found Planar Nexus: sweep it fully, every card.
2. Triage as forge-compare-1 did: (a) our bug (fix with a regression test on the real card citing the rule; re-sweep
   the card with `--names`), (b) Forge deviation (report only), (c) representation (mapping rule), (d) judgment call
   (register entry, provisional, every ruling of the cards quoted). Examine every row of classes (a)-likely fields
   (zones, who chooses, cost amounts) in full; sample the rest.
3. Report noise rates per field, so the coordinator can decide whether a narrow dynamic Phase 2 (30–50 scripted
   scenarios: durations with no stated end, "for as long as", requirement durations, mana-ability status, intervening
   ifs, replacement/batching) is worth its 4–6 sessions.
Effort high; every (a) and (d) classification reviewed at max. Check EVERY ruling of the cards involved before calling
anything provisional; standing user policies apply. Parallel sessions: several. Merge the branch before landing.
`cargo test --workspace` passes; yield row; notify the coordinator.

STATUS (review, Dec 11, landed): done. Report `docs/agents/reports/forge-compare-2.md` (Review section). Eight new
compared fields (cost amounts, players, lost keywords, restrictions, created tokens, copy exceptions, created triggers,
CDAs) and the extended zone class; 24,448 raw differences, 7,603 remaining. (a) 4 bugs of ours, all compiler
misreadings, fixed with regression tests: Say Its Name (CR 113.6m), Zenith Chronicler and Oft-Nabbed Goat ("each
other player" of a named player), and, found by the review in rows called representation, Elesh Norn ("unless they
pay {1}" offered no one the payment, CR 118.12a); each fix changes only its own card's compiled abilities in the whole
pool. (b) 15 cards in 9 Forge patterns. (d) none new. Phase 2: not yet; a static referent sweep first, including a
distinct mark for a trigger with no single player (now `PlayerRef::Iterated`, which is also the loop variable).

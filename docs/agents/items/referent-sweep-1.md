# referent-sweep-1: who acts, who chooses, who pays — a sweep of every compiled player and zone referent

WHY: forge-compare-2 (d8f2e5cb; docs/agents/reports/forge-compare-2.md) found 4 compiler bugs, every one a referent or
zone misreading visible in our own compiled AST: Say Its Name (activation zone), Zenith Chronicler and Oft-Nabbed Goat
("each other player" excluding the wrong player), Elesh Norn // The Argent Etchings ("unless they pay" with no payer:
the trigger grammar's "no single player" mark reused the loop's `PlayerRef::Iterated`). Its implementer and reviewer
both recommend a static sweep of our own ASTs, without Forge, before any dynamic Forge Phase 2.

## Work
1. Give the trigger grammar's "no single player" its own `PlayerRef` variant (distinct from the for-each loop's
   `Iterated`) and make the compiler reject (leave unsupported, with a reason) any body that still uses it where a
   player must be named. Handle the new variant everywhere it's matched.
2. Sweep every compiled ability (all 32,076 compiled cards), listing each player and zone referent with the Oracle
   phrase it came from, and check each class against the text and the CR (608.2c, 109.5, 603.3a, 113.6, 118.12a):
   - "each other player", "each other opponent", "other players": excluded player = the antecedent the text names
     (the controller only when the antecedent is "you");
   - "that player", "they", "its controller", "its owner", "that creature's controller", "the defending player",
     "the chosen player", "target player's": antecedent and when it's looked up (resolution vs. as it triggered);
   - payers and choosers of "unless [someone] pays", "[someone] may", "an opponent chooses" (the user's standing
     policy: the controller picks the opponent unless text, ruling or CR says otherwise), "that player chooses";
   - abilities any player may activate ("Any player may activate", "An opponent may activate", Oft-Nabbed Goat-like
     restrictions) and from which zones every ability functions (graveyard, hand, exile, command, stack; CR 113.6).
   Automate what's mechanical (e.g. compare the referent with the nearest antecedent noun phrase in the Oracle text)
   and read every flagged row; sample unflagged rows per class (at least 30 each).
3. Every misreading: fix the compiler with a regression test on a real card citing the rule (and the card's rulings),
   re-sweep the affected cards with `--names`, and regenerate the tier file for them. A real ambiguity: register
   entry, provisional, every ruling of the cards quoted.
Report (docs/agents/reports/referent-sweep-1.md): classes, rows read, bugs per class, fixes, tier changes, and whether a
narrow dynamic Forge Phase 2 (replacement ordering, simultaneous-trigger order, layer dependencies) is still worth it.

Effort high; every fix and every "correct" verdict on a flagged row reviewed at max. Check EVERY ruling of the cards
involved before calling anything provisional; standing user policies apply. Parallel sessions: several. Merge the
branch before landing. `cargo test --workspace` passes; yield row; notify the coordinator.

STATUS (review, Dec 11): done. Report `docs/agents/reports/referent-sweep-1.md` (Review section).
The trigger grammar's "no single player" mark is `PlayerRef::NoSinglePlayer`, rejected in any
compiled ability by `has_no_referent` (whole-pool AST byte-identical with and without the change,
rebuilt by the review: no card changed, none became unsupported). `mtg-tools referent-sweep`: 13,848
rows over the five classes, 270 flagged, all correct; the review re-read every flagged row, all
other and activator rows, every payer row whose subject isn't "you" (713), 80 + 40 + 40 random
unflagged anaphor, payer and zone rows and 250 zone rows accepted by a CR 113.6 exception, and
scanned the whole pool for the antecedent of every triggered "that player / they" (1,721
abilities by trigger event), delayed triggers' event references (137) and the loop's player
outside a loop (none): no misreading, no compiler fix, no register entry, no tier change. Test
errors 1 (the payer test only checked that its texts compile; it now pins the payer). Phase 2:
not against Forge; a clean-room reference for simultaneous-trigger order is the remaining gap.

# engine-fixes-dec24-1: what replace-ref-update found and didn't fix

From docs/agents/reports/replace-ref-update.md, "Left" (read it for the details). Each with a regression test on real cards (rule and rulings cited).
1. Ravenous Slime exiling a merged creature adds every component's power (Gemrazer on Grizzly Bears: 6, not 4). 2. Enduring Angel at 5 life, dealt 6 and gaining 2 in one damage event, transforms against 120.4d.
3. "Each player loses N life" is performed one player at a time. 4. Hostility and The Mindskinner do their additional effect once over all recipients: read the rulings and research online; provisional if open.
5. With 3 or more players, a losing player loses a stolen creature too early. 6. "Can't" effects that last while a creature stays (Suncleanser), and type or color effects leaving in the event (Conspiracy), aren't kept for it.
7. Dralnu dealt damage by two sources with a creature held through Control Magic; a delayed trigger made inside an "instead" that doesn't find what arrived meanwhile; the order of Nefarious Lich, Lich's Mirror and Szadek's mill
   isn't asked. 8. Two questions in prompts.rs worded by seat (diff-triage-3 has two garbled ones: whoever lands first does all four). **8 is done (diff-triage-3, Dec 24).**
9. Land Equilibrium applied after Heart of Yavimaya's own effect: count the Forest that will be sacrificed, also when nothing else enters: drop the exception (`at_once` in entry_actions::instead_of_entering). It follows from
   `entries-worked-out-before-anything-moves` (nothing has moved while the entry is worked out), and the clean-room reference and two reviewers read it so. Say it in the entry, as decided by the coordinator, Dec 24.
10. Clean-room agent for crates/mtg-replace-ref, rules-only brief: the "Reference" list of the same section. Reading 4 (Lotus Vale) is diff-triage-3's.
11. Run what that item didn't: the every-card sweep of the cards touched, the tier refresh, layers-diff, combat-diff and costs-diff.
Reviewer at effort max. Notify.

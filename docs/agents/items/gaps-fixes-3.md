# gaps-fixes-3: what gaps-fixes-2 left, and the gaps other items found since

Implementation item (effort high; review at max). Background: docs/agents/engine-gaps.md, "Left for gaps-fixes-3
(gaps-fixes-2, Dec 3)". Quote every CR rule and ruling you rely on verbatim; check EVERY ruling of the cards involved,
of every date, before calling anything provisional.

In this order, each with a regression test citing its rule or ruling:
1. Delve, improvise and convoke paying colored symbols under a spend-as-any-type permission (North Star + Treasure
   Cruise with no mana, delve exiling 8 cards): CR 609.4b, 702.66a; Treasure Cruise (2021-03-19) "You can exile cards to
   pay only for generic mana...". Suggested: always ManaSymbol::AnyType, convoke only by a creature of the symbol's
   colors.
2. Leftovers from turn.rs's mutation sample: a departed player's "last turn" information kept past their next turn
   (CR 800.4i, `history_query::players_last_turn`); the older 800.4m test in r800_multiplayer_general.rs still uses
   the digital-only Hag of Inner Weakness (out of scope: use an in-scope card); Grand Melee: a departed player's turns
   still found by seat.
   (The 800.4i part was done by register-sweep-3, `2886e0c`: `history_query::last_turn_findable`.)
3. Leftovers from compile-manual-casting-costs: casting with a keyword cost accepts suspend only.
4. GI14, GI16, the rest of GI17, GI18, GI19, GI22, GI23 (every OfChosen value shares one store, vars::CHOSEN_FOR_VALUE),
   permissions.rs' two gaps, the per-player required target, the loop fingerprint's remaining ids, as time allows.
Not: anything in triggers.rs (Lifeline, GI13, GI15, the delayed-trigger stamps, the cleanup list: they wait for the
triggers.rs half-2 mutation run); Krenko's Buzzcrusher and Thieves' Auction (held for the user); if-you-do-replaced-action
(held for the user).

Mark each gap fixed in engine-gaps.md with its commit; list what's left for gaps-fixes-4. Re-run the every-card sweep
for the affected cards (`--names`) and commit the tier changes; report any card whose tier drops.

`cargo test --workspace` passes; yield row; follow worker.md's one-item-per-session rule and notify the coordinator.

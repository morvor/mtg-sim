# gaps-fixes-1: the supported cards' open gaps from the inventory, then the latent ones

Implementation item (effort high; review at max). Background: docs/agents/engine-gaps.md, "Inventory since Nov 10"
(GI01–GI30) and "Left for a gaps-fixes-1 item (gaps-inventory, Dec 2)", which lists the work in order. Quote every CR
rule and ruling you rely on verbatim; check EVERY ruling of the cards involved, of every date, before calling anything
provisional.

Do the list's steps 0–3 in order (North Star and Phyrexian mana; Teferi, Temporal Pilgrim's shuffle; Sacred Boon,
Tempt with Bunnies, token copies of several objects; Kathril, Henzie, Tolarian Contempt), each with a regression test
citing its rule or ruling. Tempt with Bunnies: the user decided `for-each-tokens-counters-life-one-event`; its ruling
(2024-07-26) reads against that decision, already recorded there; don't change the decided behavior, only what the
decision leaves open. Then step 4 (the latent ones with no card) as time allows. Not step 5 (the cleanup list waits
for the triggers.rs half-2 mutation run), not `if-you-do-replaced-action` (held for the user) and not
`loop-watch-determinism` (its own session).

Mark each gap fixed in engine-gaps.md with its commit; list what's left for gaps-fixes-2. Re-run the every-card sweep
for the affected cards (`--names`, CLAUDE.md's incremental refresh) and commit the tier changes; report any card whose
tier drops.

`cargo test --workspace` passes; yield row; follow worker.md's one-item-per-session rule and notify the coordinator.

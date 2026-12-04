# gaps-fixes-5: the latent gaps left by gaps-fixes-4, outside triggers.rs

Implementation item (effort high; review at max). Background: docs/agents/engine-gaps.md, "Left for gaps-fixes-5
(gaps-fixes-4, Dec 3)". These gaps affect no printed card today (or only a corner of one), so each fix must be shown by
a test with a custom card (`CardDef::custom`) or a real card where one exists, citing the rule. Quote every CR rule and
ruling you rely on verbatim; check EVERY ruling of the cards involved, of every date, before calling anything
provisional.

In this order:
1. GI16 L1, L2: a part's "that many" detected by a change of value. Add a "number was set" flag (in `Ctx`, or at the
   places that set `ctx.prev_value`; the eval.rs mutation sample has landed, so eval.rs is free). L3 is a judgment call
   no rule or card settles: register it (provisional) if it isn't.
2. Item 6 of "Left for gaps-fixes-5": two static permissions of one source told apart by their link only when the
   permission with the rider can take a new link (`played_this_way::link_riders`); make the use record the permission
   ability itself.
3. GI17's other parts: keyword counters' timestamps in the hypothetical permanent; the face-down characteristics in
   layer 1b rather than 4-7 (a layers change: do it only if it can be done without moving other layer results; else
   explain and leave it). The replacement step bound stays the registered deviation `replacement-chain-step-bound`.
4. Anything register-sweep-4 hands over (it runs at the same time and writes under "Handed over by register-sweep-4"
   in engine-gaps.md): pull before each step.
Not: anything in triggers.rs or the trigger-event LKI in eval.rs (triggers-fixes runs at the same time); GI22's
recomputation-point check (no engine action can show it); Krenko's Buzzcrusher, Thieves' Auction,
`if-you-do-replaced-action` (held for the user).

Mark each gap fixed in engine-gaps.md with its commit; list what's left. Re-run the every-card sweep for any affected
card (`--names`) and commit tier changes; report any card whose tier drops. New readings go in the register
(provisional), then `mtg-tools interpretations --write`.

Parallel sessions: mutation samples of resolve.rs and actions.rs, triggers-fixes, compile-manual-triggers-memory-3,
register-sweep-4. Merge the branch before landing.

`cargo test --workspace` passes; yield row; follow worker.md's one-item-per-session rule and notify the coordinator.

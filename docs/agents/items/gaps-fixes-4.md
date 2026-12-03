# gaps-fixes-4: the latent gaps outside triggers.rs

Implementation item (effort high; review at max). Background: docs/agents/engine-gaps.md, "Left for gaps-fixes-4
(gaps-fixes-3, Dec 3)". These gaps affect no printed card today (or only a corner of one), so each fix must be shown
by a test with a custom card (`CardDef::custom`) or a real card where one exists, citing the rule. Quote every CR rule
and ruling you rely on verbatim; check EVERY ruling of the cards involved, of every date, before calling anything
provisional.

In this order:
1. GI23, widened by gaps-fixes-3: every OfChosen value shares one store (vars::CHOSEN_FOR_VALUE), and inline OfChosen
   values ("Draw X cards, where X is the power of a creature you control. Then you gain X life, where X is the toughness
   of ...") are never asked and take the first candidate.
2. The per-player required target; permissions.rs' two gaps.
3. GI14, GI16, GI17's other three parts, GI18, GI19, GI22.
4. The loop fingerprint's remaining ids (effect modifications, mana, gained-ability links).
5. Grand Melee phase-in timing under 702.26n (the approximation in `grand-melee-departed-turn-as-the-marker-passes`).
6. Player-level "can't be attacked" as a GameRule; resolved-effect rules rendering for scopes other than "you".
Not: anything in triggers.rs (Lifeline, GI13, GI15, the delayed-trigger stamps, the cleanup list: they wait for the
triggers.rs half-2 mutation run); Krenko's Buzzcrusher, Thieves' Auction, if-you-do-replaced-action (held for the user);
emerge for the keyword-cost instruction (no card prints it).

Mark each gap fixed in engine-gaps.md with its commit; list what's left. Re-run the every-card sweep for any affected
card (`--names`) and commit tier changes; report any card whose tier drops.

`cargo test --workspace` passes; yield row; follow worker.md's one-item-per-session rule and notify the coordinator.

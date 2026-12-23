# engine-fixes-dec23-5: what verified-gap-5 left

"Left by verified-gap-5" in docs/agents/engine-gaps.md. Each with a regression test on real cards (rule and rulings cited); strike it from the list when done.
1. Confirmed defects: Awaken the Blood Avatar isn't listed when only sacrifices make it affordable; Jötun Grunt survives on a partial payment of cumulative upkeep (702.24a; ruling 2006-07-15); Psychic Vortex
   survives when its controller can draw only one card (121.2b); Torgaar, Dargo and Explosive Singularity are listed with objects that can't pay; Hierophant Bio-Titan with Falco Spara or Dawnhand Dissident.
2. The list's second bullet: a target "defending player controls" after a change of control; X offered without target-dependent reductions (Killian with Fireball); costs offered too often in combination;
   questions asked for nothing (Amnesia, "pay any number of times"); Gilgamesh and Lynde.
3. Phoenix Fleet Airship: recompute time grows with about the cube of the number of copies: profile and fix, with a benchmark, without changing results (layers-diff before and after).
4. The 36 cards the every-card sweep never casts: decks in every_card.rs for them.
user-decisions-dec23-c changes hybrid cost reductions at the same time: leave those. Reviewer at effort max. Re-sweep the cards touched (`--names`, --threads 2). Regenerate the tier file at the end. Notify.

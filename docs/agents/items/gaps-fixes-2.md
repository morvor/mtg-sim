# gaps-fixes-2: what gaps-fixes-1 left, and the gaps other items found since

Implementation item (effort high; review at max). Background: docs/agents/engine-gaps.md, "Left for gaps-fixes-2
(gaps-fixes-1, Dec 2)" and "Inventory since Nov 10". Quote every CR rule and ruling you rely on verbatim; check EVERY
ruling of the cards involved, of every date, before calling anything provisional.

Do, in this order, each with a regression test citing its rule or ruling (supported cards first):
1. K'rrik under spend-as-any-type permissions: colored symbols become generic, so "pay 2 life for each {B}" stops
   applying (CR 609.4b; repro: Doom Blade with one Mountain fails to cast).
2. A create instruction naming several kinds (Bestial Menace + Peregrin Took = 3 Foods) is still one creation per kind.
3. Indominus Rex, Alpha gives one hexproof counter for any variant (register entry if it's a reading; its rulings only
   say "one of each kind of counter").
4. Gaps other items found (each listed in engine-gaps.md or the item named):
   - Lifeline doesn't trigger when all creatures die at once (its ruling: it triggers, then does nothing) — compile-manual-grammar.
   - Wonderscape Sage's compiled land-type list has a nondeterministic order (referents_values_5.rs) — compile-manual-grammar.
   - Player-level "can't be attacked" (Island Sanctuary, Personal Decoy) as a GameRule — compile-manual-rule-statics.
   - Rules created by a resolved effect render only for "you" scopes — compile-manual-rule-statics.
   - Several Vedalken Squirrel-Whackers' exchanges offered in source order, not the order the rolling player chooses
     (CR 616.1) — compile-manual-rule-statics.
   - Liesa's tax paid in life as one payment — compile-manual-rule-statics (only if a card's behavior differs).
   - Krenko's Buzzcrusher's per-object search process performed for all players at once (register entry
     `processes-of-several-players-one-after-another`, "Affects") — ruling-conflicts-14.
   - The loop fingerprint names objects by id (loops whose source changes zones never repeat, CR 400.7) and leaves out
     the command zone, monarch and initiative; the properties' id-ordered sets — loop-watch-determinism.
   - Show and Tell offers an Aura with nothing it could enchant (CR 303.4g) — mutation-2 sba.rs.
5. Step 4 of gaps-fixes-1's list, the latent ones with no card (GI13–GI20, GI22, GI23 — every OfChosen value shares one
   store, vars::CHOSEN_FOR_VALUE —, permissions.rs' two, the per-player required target), as time allows. Not GI13, GI15,
   the delayed-trigger stamps or the cleanup list: they are in triggers.rs and wait for the triggers.rs half-2 mutation run.
Not `if-you-do-replaced-action` (held for the user).

Mark each gap fixed in engine-gaps.md with its commit; list what's left for gaps-fixes-3. Re-run the every-card sweep for
the affected cards (`--names`) and commit the tier changes; report any card whose tier drops.

`cargo test --workspace` passes; yield row; follow worker.md's one-item-per-session rule and notify the coordinator.

## Status (gaps-fixes-2, Dec 3)

Done: 1–3; of 4, Wonderscape Sage, the Squirrel-Whackers, Liesa, the loop fingerprint (and the
properties' sets), Show and Tell; of 5, GI20 and GI17's first part. Each is marked in docs/agents/engine-gaps.md with
its commit. Left for gaps-fixes-3, with reasons: engine-gaps.md, "Left for gaps-fixes-3 (gaps-fixes-2, Dec 3)"
(Lifeline is in triggers.rs; player-level "can't be attacked" and the resolved rules' rendering have no card whose
behavior differs; Krenko's Buzzcrusher conflicts with the decided `choices-for-each-player-made-in-turn` and waits for
the user; the other latent ones).

Review (Dec 3): K'rrik's fix extended to the path the item missed ("You may spend mana as though it were mana of any
color" for every cost: Chromatic Orrery, Mycosynth Lattice); Liesa's separate payments checked in turn (they had been
checked one by one against the whole life total, so the cast was offered and then failed); Frost Fair Lure Fish's two
"create"s told apart by the compiler instead of by their tapped status (register
`create-verbs-of-one-sentence-separate-instructions`, provisional); test citations corrected (Show and Tell's,
Indominus Rex's, the loop test's); register entries completed with every ruling of their cards (Thieves' Auction's
2005 ruling, Ashiok's and Font of Agonies', Knight of Grace's). See the yield row.

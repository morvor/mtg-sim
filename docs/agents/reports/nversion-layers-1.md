# nversion-layers-1 — clean-room reference implementation of the layer system

## What was built

`crates/mtg-layers-ref` (added to the workspace members; no dependency on `mtg-engine`; deps
`serde`, `serde_json`; dev-dependency `mtg-data` for `cr!`/`cr_example!`/`ruling!`). Written
from `data/comprehensive-rules.txt` (CR 2026-09-25: 613, 611, 612, 604.3, 205, 208, 305.6–7,
702.26, 702.73, 707, 708, 710, 122.1, 113.10–12), card rulings and Oracle text only. The
crate's `README.md` documents the model, the JSON input format (with a complete example,
`tests/fixtures/example.json`), coverage, and every reading taken.

- `src/model.rs` — the input: `GameState { players, objects, effects }`. Objects carry printed
  (copiable base) characteristics whose abilities list the continuous effects they generate
  (so copying, text-changing and removing an ability affects its effect), counters with
  timestamps, attachment, face-down (+ listed characteristics), flip, phasing, choices.
  Effects: source, controller, timestamp, kind (resolved / static), CDA flag, affected set
  (source / attached / fixed ids / characteristic filter in zones / players) and
  modifications, each belonging to one layer (1a copy with 707.9 exceptions, 2 control, 3
  text swap / full text / set name, 4 type add/set/remove incl. "every creature type", 5 color
  set/add, 6 ability add/remove/remove-all/can't-have, 7a/7b set P/T, 7c modify, 7d switch,
  613.10 player abilities).
- `src/engine.rs` — `compute()`: layers in order; CDAs first; timestamps (613.7a sort key
  that keeps own/granted order across new timestamps, 613.7c counters, 613.7n); dependencies
  by counterfactual application within the layer (existence, text, affected set, resolved
  modifications), loops via strongly connected components, re-evaluation after every applied
  effect; 613.6 continuation with the affected set fixed at first application; resolved
  effects' sets and copy values fixed "when the effect began" by computing the prefix of
  earlier-timestamp effects (611.2c, 707.2b); 305.7 + intrinsic mana abilities; subtype
  correlation; face-down and flip in layer 1; phasing; player effects last.
- `src/output.rs` — `ComputedState`: per object the final characteristics, base P/T,
  copiable values, controller; players' abilities; a trace of every effect applied per layer.

## Tests (110 after the review; 102 as implemented)

`cargo test -p mtg-layers-ref`: 5 unit + 1 doctest + 104 integration tests.

- `cr613_examples.rs` (14): all 12 examples of CR 613 (613.4d ×3, 613.5 ×2, 613.6 ×4, 613.7a,
  613.9 ×2) cited with `cr_example!`, plus 611.2c and 611.3b examples.
- `cr707_examples.rs` (18): every 707 example about characteristics (707.2 ×2, 707.3 ×4,
  707.4, 707.6, 707.9a, 707.9b, 707.9d ×2, 707.9f, 707.10 Fork), 707.2b, and 707.9f judged on
  the resulting permanent (review). Not tested (not characteristics): 707.5 ×2 (entering;
  the copied abilities are checked, citing 707.2a), 707.8a ×2, 707.9e, 707.10 Fling and
  Dawnglow Infusion, 707.10e, 707.11.
- `dependencies.rs` (12): Blood Moon/Urborg both orders, Magus of the Moon + Humility,
  Mycosynth Lattice before March of the Machines, Life and Limb/Blood Moon loop both orders,
  a loop waiting for an outside effect, Starfield of Nyx's existence depending on Song of the
  Dryads, Conspiracy waiting for March, Humility vs a lord, Humility/Opalescence (both orders;
  Opalescence ×2 in three orders), 613.10 with Leyline of Sanctity.
- `rules.rs` (24): 613.1 order, 613.3 CDA first, changeling/ability loss (Maskwood Nexus
  and its token), 604.3a criteria, 613.4 sublayers, 208.5, 122.1a, 613.7c, 613.7n, 702.26
  phasing, 205.1a/b, 305.6/305.7 (Song of the Dryads, Sea's Claim on Dryad Arbor, Humility
  on an animated Forest), 708 disguise, layer-2 control (also for listed static effects),
  113.11 with 702.11d–e, 122.1j, loyalty and defense, bounded pathological inputs.
- `rulings.rs` (33): Painter's Servant, Darksteel Mutation, Mirrorweave, Volrath's
  Shapeshifter (also with another one on top of the graveyard), Ensoul Artifact, March of
  the Machines, Chimeric Staff, Conspiracy, Arcane Adaptation (Oracle text only), Urborg,
  Clone, Quicksilver Gargantuan, Vesuvan Doppelganger, Unstable Shapeshifter, Cemetery Puca,
  Magical Hack, Sleight of Mind, Artificial Evolution, Dryad Arbor, Lignify, Turn to Frog
  (incl. the Theros God ruling), Colossus Hammer, Tarmogoyf.
- `json.rs` (3): the README example file, a JSON round trip of a state using most of the
  vocabulary (and of the output), invalid inputs.

Rulings are quoted with `ruling!` (93 citations over 33 cards after the review; 91 over 34
as implemented); 28 CR examples with `cr_example!` (30 as implemented, less 707.5's two). Key behaviours were checked
by mutation: disabling dependencies, 613.6 continuation, the 613.6 locked set, CDA-first,
305.7, 7b/7c order, copy locking, or changeling/creature-type correlation each makes tests
fail. (Two mutations are equivalent: the 613.7a secondary key is implied by ability order, and
text changes can't meet granted abilities because grants happen in layer 6.)

## Readings (summary — the full numbered list with reasons is in the crate README)

1. A static ability's effect exists while its source has the ability at that point of the
   computation (re-checked after every effect), is phased in, functions in its zone, and its
   condition holds.
2. 613.6: an effect that has applied in a layer continues in its later layers on the same
   objects even if its ability is lost (Humility/Opalescence rulings follow); also if its
   condition stops holding (debatable extension).
3. Abilities granted in layer 6 produce effects in layers 6–7 only.
4. Dependency = applying the other effect (this layer, current state) changes existence, text,
   affected set (if not fixed) or the effect's resolved modifications per object.
5. Order: earliest timestamp among effects that may apply; a dependency loop is ordered by
   timestamp but waits as a whole for outside effects its members depend on. Debatable: "just
   after" read as "not before" (not "immediately after"), and the loop's outside dependencies.
6. 613.7a sort key keeps an object's own abilities' effects before granted ones; abilities
   from copy effects (707.9a included) have the object's timestamp. (Engine and reference alike then.
   Since Jan 1, 2027 both give them the later of the object's and the copy effect's: register
   `copied-static-ability-timestamped-from-the-copy-effect`; the reference's README, reading 6.)
7. Own static before simultaneous resolved effect (613.7n); APNAP left to the caller.
8. Counters applied as pseudo-effects with their timestamps (7c, layer 6 keyword, hone).
9. Intrinsic land mana abilities materialized after layer 4 (removable in layer 6).
10. 305.7 when every land type set is basic; removes text, copy-acquired and intrinsic
    abilities.
11. Subtype correlation enforced after every layer-4 modification (not restored later).
    Debatable (205.1a "for the entire time the object's card type is removed").
12. Setting subtypes replaces only the kinds set; setting card types keeps instant/sorcery.
13. Text changes: own text + type line, whole words incl. plural/"-walk"; not names, color
    indicators, granted abilities, chosen values.
14. Full text (612.6) uses the other object's copiable values; applied though it removes its
    own ability.
15. Resolved effects' sets and copy values are fixed by computing the earlier-timestamp prefix;
    all input objects are assumed to have existed then.
16. Copy exceptions: retained values from the copy at application; 707.9d details; 707.9f
    decided once on the resulting permanent (review fix).
17. Flip selection after copy effects; face-down only for permanents/spells.
18. Phased-out objects: no effects to/from them except own CDAs and counters.
19. P/T output per 208.3/208.5.
20. Player effects in timestamp order; no dependency can arise among them in this model.
21. "You" = the source's current controller (owner off the battlefield/stack), also for a
    listed `static` effect (review fix).
22. Within one effect, a layer's modifications apply in listed order; values computed before
    changes.

Rulings not cited (reasons in the README): Volrath's Shapeshifter's 2004 "undefined
characteristics" ruling (not followed: the crate takes 612.6's full text), Lignify's Verduran
Enchantress example (the named ability is triggered), Arcane Adaptation's two rulings
(replacement effects as creatures enter; choosing the type). Starfield of Nyx has no layer ruling (tested from the CR). The
item's "Mirrorweb" doesn't exist; Mirrorweave was used. No ruling was found contradicting the
CR or Oracle text.

## Not covered

613.11 rule-modifying effects; replacement/prevention and entering-the-battlefield mechanics
(611.2e, 611.3c, 707.5, 707.9e/g; 613.2a's "as enters" P/T go in `printed`); durations (every listed effect is active); merged
permanents, stickers, planes/vanguards/schemes/conspiracies (613.7h–k); 612.5, 612.7, 612.10;
DFCs/melds beyond "give the face that's up" (707.8a, 707.10g, 202.3b–d); 707.10–707.14 (spell
copies' choices, name tracking); APNAP ordering (613.7m); static copy effects' values "when it
first started" (707.2c) — they read current values unless given `values`, and their 707.9f
conditions are judged on the copied values unless given `decided`; qualities like protection
are opaque ability names.

## What nversion-layers-2 (the differential harness) needs

Mapping the engine's state to `mtg_layers_ref::GameState` (or its JSON):

- **Objects**: every object in every zone that a filter or CDA could see (battlefield, stack,
  graveyards, hands; libraries/exile if a Painter's Servant-like effect is present). Fields:
  a stable id, owner, the *base* controller (the player it entered under, before
  control-changing effects — not the current controller), zone, timestamp (613.7d–g, updated
  on attach / face up-down / transform), token flag, `printed` = the copiable base before any
  continuous effect (card face up; for tokens and card copies the values the creating effect
  defined; "as enters" P/T choices baked in), counters with their timestamps, `attached_to`,
  `face_down` (+ listed characteristics for disguise/cloak/manifest), `flipped`,
  `phased_out`, and `choices` (chosen color/creature type).
- **Static abilities**: translate each static ability that generates a continuous effect
  into an `Ability` with `effects` (affects + condition + mods) in this vocabulary;
  everything else becomes an opaque `Ability { name }`. Conditions needing game state the
  reference doesn't model (devotion, "as long as it's attacking") are given as
  `{"const": bool}` evaluated by the engine. States containing a construct the translator
  can't express should be skipped and counted, not compared.
- **Resolved effects**: id, controller, timestamp, a fixed `objects` list (the engine's locked
  set — preferable to `matching`, see reading 15), the mods; copy effects with `values` = the
  locked copiable values when the engine has them, and for a conditional exception (Moritte)
  `decided` = what the engine decided when the copy began. Drop expired effects.
- **CDA flags**: mark `cda` only on abilities printed, token-defined or copied, affecting their
  source, unconditional (604.3a); the reference ignores the flag otherwise. A `static` listed
  effect's "you" follows its source's controller.
- **Comparison**: name, mana value, colors, card types, subtypes (+ the every-creature-type
  flag), supertypes, ability names as a multiset (normalize names: the reference's intrinsic
  mana abilities are named `{T}: Add {G}.`), power/toughness, base P/T, controller, and the
  copiable values for copy scenarios; on a mismatch print the reference's `trace`.
- **Known modelling gaps** to filter or handle: the "Not covered" list above; abilities
  granted in layer 6 that would act in layers 1–5 (reading 3); objects that entered after a
  resolved `matching` effect began (give fixed lists); distinct timestamps for simultaneous
  events (613.7m); text-changing only rewrites the reference's own effect parameters and
  ability names (the engine's AST must be translated after its own text changes, or the
  text-changing effect translated as a `text_swap`).
- Disagreements should first be checked against the README's readings and the engine's
  interpretation register before being treated as engine bugs.

The clean-room rule was kept: nothing under `crates/mtg-engine`, `crates/mtg-api`,
`crates/mtg-sim`, `docs/interpretations`, `docs/INTERPRETATIONS.md` or `docs/agents/reports`
was opened or searched.

## Review (adversarial reviewer, Dec 11)

Clean-room check: the crate depends only on `serde`/`serde_json` (dev-dependency `mtg-data`
for the citation macros); its `use` lines are crate-internal, `serde`, `std` and the macros;
`git diff origin/claude/mtg-rules-engine-lkr27h...HEAD --stat` touches only the new crate, the
root `Cargo.toml` members, `Cargo.lock` and this report. Every construct is justified by CR
text (layer and sublayer names, 613.7a's sort key, 305.6/707.9a/113.10 ability origins). The
reviewer read nothing under the engine, API, simulator, interpretations or other reports.

Rules reading, CR text checked against the code: 613.1–613.11 (current sublayers 7a CDA, 7b
set, 7c modify + counters, 7d switch), 611.2c/611.3, 612, 604.3, 205.1a/205.3d, 305.6/305.7,
707, 708, 702.26. Problems found and fixed:

- **Granted abilities treated as characteristic-defining** (604.3a(2), (4)): a granted
  ability flagged `cda` applied first and in 7a; the 613.6 Svogthos example applies the
  granted P/T ability in 7b. Also not CDAs now: abilities affecting other objects or applying
  under a condition (604.3a(3), (5)).
- **Hang**: a Volrath's Shapeshifter whose top graveyard card is another Volrath's
  Shapeshifter re-created its "full text" ability under a new key on every application and
  ran 100,000 iterations with growing keys (over 60 s, effectively a hang — reachable in any
  fuzzed state with two Shapeshifters). Keys now depend on the object whose text is taken;
  each layer has an input-proportional iteration budget with a trace marker.
- **707.9f judged on the copied values only**: the rule says "the resulting permanent's
  characteristics" (Moritte ruling: "Use the characteristics of Moritte as it enters"). A
  resolved copy effect's condition is now decided once, on the game with the earlier effects
  plus the copy without the exception: Moritte copying an enchantment under Opalescence has
  changeling; copying a God whose copied ability keeps it from being a creature, it doesn't.
  New optional `decided` field for callers.
- **Listed `static` effects** used the listed controller as "you", against reading 21; they
  now follow the source's current controller.
- "Can't have hexproof" didn't block gaining "hexproof from [quality]" and "has hexproof"
  filters didn't find it (702.11d–e); +X/+Y counters changed a noncreature card's P/T
  (122.1a); a text swap into "Plains" made "Plainss"; P/T, counter, sum and mana-value
  arithmetic could overflow (now saturating).

Tests: 19 tests had citations or setups that didn't match what they assert, or couldn't fail:
`ruling!` citations in tests that never set up the card (Moritte's and Maskwood Nexus's
changeling rulings ×3, Lignify's P/T ruling on a plain 0/4 effect, the Vesuvan ruling about
another creature copying it), a ruling the test doesn't exercise (Arcane Adaptation's
replacement-effect ruling), rules cited but not exercised (707.2c, 613.7b, 613.6 ×2, 613.3 ×2,
611.2e, 611.3c, 208.5, 310.4c, 613.7e ×2 where 613.7a is what's exercised, 707.5's examples
×2), a 613.7n test that passed by input order, and a 613.6 example tested only with a
resolved effect (whose set 611.2c locks anyway). Each is fixed: cards set up (and a
Maskwood token test added), citations removed or replaced, assertions added for 208.5,
310.4c and 613.7n, a static variant of the 613.6 example. 8 new tests pin the engine fixes.

Mutation sample (each change built and the suite run): 28 mutants — the 8 engine fixes, and
20 core rules (613.6 continuation, CDA first, dependencies, loop waiting, 613.7a bump, 305.7,
correlation, 707.9d, face-down copies, 611.2c and 707.2b locks, 7c/7d order, phasing,
intrinsic mana abilities, type-line text swaps, 613.7n, counter timestamps, 205.1a instants,
707.9c colors). 27 caught after the review (613.7n's needed the stronger test); 1 equivalent
(text changes can't reach granted abilities, which arrive in layer 6).

Readings: the README now flags 2 (condition extension), 5 ("just after" and loops) and 11
(205.1a restoration) as debatable, states 6's copy-ability timestamps, rewrites 16 (707.9f),
20 and 21. Flagged for the coordinator, not changed: Volrath's Shapeshifter's 2004 ruling
("undefined characteristics ... uses the characteristic from its own card") is not followed
(the crate takes 612.6's full text); Lignify's 2007 ruling names Verduran Enchantress, whose
ability is triggered (likely meant a card like the same set's Dauntless Dourbark) — both are
candidates for docs/RULING_DISCREPANCIES.md, which this item doesn't touch.

Remaining gaps: as "Not covered" above; reading 15's prefix computation assumes every input
object existed when a resolved effect began (callers give fixed lists).

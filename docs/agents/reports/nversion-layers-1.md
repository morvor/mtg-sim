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

## Tests (102)

`cargo test -p mtg-layers-ref`: 5 unit + 1 doctest + 96 integration tests.

- `cr613_examples.rs` (14): all 12 examples of CR 613 (613.4d ×3, 613.5 ×2, 613.6 ×4, 613.7a,
  613.9 ×2) cited with `cr_example!`, plus 611.2c and 611.3b examples.
- `cr707_examples.rs` (17): every 707 example about characteristics (707.2 ×2, 707.3 ×4,
  707.4, 707.5 ×2 (copied abilities only), 707.6, 707.9a, 707.9b, 707.9d ×2, 707.9f, 707.10
  Fork) and 707.2b/c. Not tested (not characteristics): 707.8a ×2, 707.9e, 707.10 Fling and
  Dawnglow Infusion, 707.10e, 707.11.
- `dependencies.rs` (12): Blood Moon/Urborg both orders, Magus of the Moon + Humility,
  Mycosynth Lattice before March of the Machines, Life and Limb/Blood Moon loop both orders,
  a loop waiting for an outside effect, Starfield of Nyx's existence depending on Song of the
  Dryads, Conspiracy waiting for March, Humility vs a lord, Humility/Opalescence (both orders;
  Opalescence ×2 in three orders), 613.10 with Leyline of Sanctity.
- `rules.rs` (18): 613.1 order, 613.3 CDA first, changeling/ability loss, 613.4 sublayers,
  613.7c, 613.7n, 702.26 phasing, 205.1a/b, 305.6/305.7 (Song of the Dryads, Sea's Claim on
  Dryad Arbor, Humility on an animated Forest), 708 disguise, layer-2 control, 113.11,
  122.1j, loyalty.
- `rulings.rs` (32): Painter's Servant, Darksteel Mutation, Mirrorweave, Volrath's
  Shapeshifter, Ensoul Artifact, March of the Machines, Chimeric Staff, Conspiracy, Arcane
  Adaptation, Urborg, Clone, Quicksilver Gargantuan, Vesuvan Doppelganger, Unstable
  Shapeshifter, Cemetery Puca, Magical Hack, Sleight of Mind, Artificial Evolution, Dryad
  Arbor, Lignify, Turn to Frog (incl. the Theros God ruling), Colossus Hammer, Tarmogoyf.
- `json.rs` (3): the README example file, a JSON round trip of a state using most of the
  vocabulary (and of the output), invalid inputs.

Rulings are quoted with `ruling!` (91 citations over 34 cards); 30 CR examples with `cr_example!`. Key behaviours were checked
by mutation: disabling dependencies, 613.6 continuation, the 613.6 locked set, CDA-first,
305.7, 7b/7c order, copy locking, or changeling/creature-type correlation each makes tests
fail. (Two mutations are equivalent: the 613.7a secondary key is implied by ability order, and
text changes can't meet granted abilities because grants happen in layer 6.)

## Readings (summary — the full numbered list with reasons is in the crate README)

1. A static ability's effect exists while its source has the ability at that point of the
   computation (re-checked after every effect), is phased in, functions in its zone, and its
   condition holds.
2. 613.6: an effect that has applied in a layer continues in its later layers on the same
   objects even if its ability is lost (Humility/Opalescence rulings follow).
3. Abilities granted in layer 6 produce effects in layers 6–7 only.
4. Dependency = applying the other effect (this layer, current state) changes existence, text,
   affected set (if not fixed) or the effect's resolved modifications per object.
5. Order: earliest timestamp among effects that may apply; a dependency loop is ordered by
   timestamp but waits as a whole for outside effects its members depend on.
6. 613.7a sort key keeps an object's own abilities' effects before granted ones.
7. Own static before simultaneous resolved effect (613.7n); APNAP left to the caller.
8. Counters applied as pseudo-effects with their timestamps (7c, layer 6 keyword, hone).
9. Intrinsic land mana abilities materialized after layer 4 (removable in layer 6).
10. 305.7 when every land type set is basic; removes text, copy-acquired and intrinsic
    abilities.
11. Subtype correlation enforced after every layer-4 modification (not restored later).
12. Setting subtypes replaces only the kinds set; setting card types keeps instant/sorcery.
13. Text changes: own text + type line, whole words incl. plural/"-walk"; not names, color
    indicators, granted abilities, chosen values.
14. Full text (612.6) uses the other object's copiable values; applied though it removes its
    own ability.
15. Resolved effects' sets and copy values are fixed by computing the earlier-timestamp prefix;
    all input objects are assumed to have existed then.
16. Copy exceptions: retained values from the copy at application; 707.9d/707.9f details.
17. Flip selection after copy effects; face-down only for permanents/spells.
18. Phased-out objects: no effects to/from them except own CDAs and counters.
19. P/T output per 208.3/208.5.
20. Player effects in timestamp order, no dependencies.
21. "You" = the source's current controller (owner off the battlefield/stack).
22. Within one effect, a layer's modifications apply in listed order; values computed before
    changes.

Rulings not cited (reasons in the README): Volrath's Shapeshifter's 2004 "undefined
characteristics" ruling (predates 612.6, unclear), Lignify's Verduran Enchantress example (the
named ability is triggered). Starfield of Nyx has no layer ruling (tested from the CR). The
item's "Mirrorweb" doesn't exist; Mirrorweave was used. No ruling was found contradicting the
CR or Oracle text.

## Not covered

613.11 rule-modifying effects; replacement/prevention and entering-the-battlefield mechanics
(611.2e, 611.3c, 707.5, 707.9e/g); durations (every listed effect is active); merged
permanents, stickers, planes/vanguards/schemes/conspiracies (613.7h–k); 612.5, 612.7, 612.10;
DFCs/melds beyond "give the face that's up" (707.8a, 707.10g, 202.3b–d); 707.10–707.14 (spell
copies' choices, name tracking); APNAP ordering (613.7m); static copy effects' values "when it
first started" (707.2c) — they read current values; qualities like protection are opaque
ability names.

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
  locked copiable values when the engine has them. Drop expired effects.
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

# layers-perf-1: layer recomputation hot spots, and the payment planner's leftover gaps

WHY: two items independently found time going into layer recomputation: coverage-fuzz-2 (a 9 s two-player game on a
rare-mechanics board, in `static_affected` / `depends_on`) and mana-solver-x-color-hang (the replay property slow at
`mtg-sim --properties --property replay --seed 1 --only 83 --players 4 --max-turns 40`, gdb in
`priority_options -> can_take -> recompute`). Slow games limit fuzzing and the comparisons' throughput.
mana-solver-x-color-hang also left payment-planner gaps (docs/agents/items/mana-solver-x-color-hang.md, Review).

## Work
1. Profile both repros (perf/flamegraph if available, else gdb sampling); find the hot spots; fix where there's a clear
   win without changing results: e.g. avoid recomputing when nothing is dirty between `can_take` calls, cache
   `static_affected` per recompute, cheaper `depends_on` (613.8) checks. Prove results unchanged: the test suite, the
   layers comparison (`mtg-tools layers-diff --stress --games 200 --jobs 2`), properties (`--properties --games 100`).
   Report before/after timings on both repros and `cargo bench -p mtg-engine --bench engine` (baseline docs/BENCHMARKS.md;
   update it).
2. Payment planner gaps (each with a test on real cards citing the rule, and a `--names` re-sweep --threads 2):
   (a) "one mana of any type that land produced" (Heartbeat of Spring, Mana Flare, Zhur-Taa Ancient) planned apart from
   a multi-type land's actual choice (City of Brass tapped for W planned with an extra R): plan the triggered mana as the
   type the land actually made (CR 605.4a, 106.12a); (b) triggered mana abilities with intervening-if conditions
   (Barbflare Gremlin, Rikala, Homarid King) and tapped-for-{C} triggers (Forsaken Monument) aren't planned.
3. The commander-damage key changing after a Shahrazad subgame (commanders recreated without `prev`; coverage-fuzz-2's
   LEFT): fix so damage stays attributed (CR 903.10a, 729), with a test.
Check EVERY ruling of the cards involved before calling anything provisional. Report: timings, fixes, tests, re-sweeps.
Effort high; reviewer at max. Merge the branch before landing. `cargo test --workspace` passes; yield row; notify.

## Status (Dec 12): done

Branch `wip/layers-perf-1`. CR numbers below are the CR of 2026-11-06 (subgames are 730 since
cr-update-2026-11).

### 1. Performance

**Profiling.** `perf` wasn't installed; `apt-get install linux-tools-6.8.0-31-generic` worked and
its `perf` (software clock events, DWARF call graphs) ran in the VM, so no gdb sampling was
needed; `valgrind --tool=callgrind` gave the instruction counts (the VM has no hardware counters,
and its speed drifts 20–30% between restarts, so wall times are compared only back to back).

- **Repro A** (`mtg-sim --properties --property replay --seed 1 --only 83 --players 4 --max-turns
  40`; the default `--slow 120` stops a replay at 360 s, so `--slow 1800`): 85% of the time in
  `Game::recompute`, nearly all in `apply_layer`'s loop: each iteration gathered every candidate
  effect again (`layer_candidates`: every effect of a resolved spell, every live object's
  abilities, every effect started in an earlier layer, with a linear "already listed" check), and
  hashed `EffKey`s with SipHash: `compute_characteristics` self 34%, `hash_one<EffKey>` + SipHash
  20%, collecting `st.started`'s keys 9%. The game piles up dozens of "until end of turn" effects,
  so a layer with n of them cost O(n²)–O(n³).
- **Repro B**: coverage-fuzz-2's 9-second game wasn't recoverable: its fuzz corpus and
  `slow-unit-` artifacts were never committed (only the README sentence), and 3,400 random
  second-format inputs (two players, rare-mechanics decks, 10-permanent boards; 400 + 3,000 replayed
  with `cargo run --release -p mtg-fuzz --example replay -- game_fast DIR`, the top 30 with `game`)
  ran at most 2 s. Equivalent game: 400 random-deck games drawn from the same rare-mechanics pool
  (`mtg-sim --random-decks --random-pool crates/mtg-fuzz/data/rare-cards.txt --games 400 --seed 1
  --slow 4`) had three over 4 s: games 144, 162 (18 s, 101 turns) and 391. Game 162
  (`... --seed 1 --only 162`) is the repro: 62% in recompute, `depends_on` 33% (trial applications
  of equipment's "equipped creature has ..." effects, two to sixteen in layer 6, each checked against
  the earliest), `static_affected` 16% (inside the footprints), keyword debug formatting 10%
  (`derived_by_keyword` formatting each keyword again on every rescan), spell previews 24%
  (`spell_preview::spell_characteristics`: a game copy and two recomputes per castable card).

**Fixes** (`layers.rs`, `keyword_impls.rs`; none changes what is computed):

1. Candidate effects are gathered per object and kept between the iterations of a layer; only
   the objects the applied effect was applied to are gathered again (`LayerCandidates`,
   `object_candidates`). Why exact: an object's candidates (its static abilities with a mod in the
   layer that function where it is, the effects started earlier with it as source, its keyword
   counters, their timestamps) read only that object's characteristics and the bookkeeping kept for
   it (`st.grants`/`st.abilities` entries keyed by it, written only by its own scan or by applying
   an effect to it), and applying an effect changes only the characteristics/controller of the
   objects it applies to (`apply_effect_in_layer` now returns them; a trial application in
   `depends_on` restores them). The list's order doesn't matter: it's sorted by (timestamp, key),
   a total order (keys unique, `key_order` injective for uids below 2^32), and the started effects
   came from a `HashMap` whose order was already random per run.
2. Effects of resolved spells are kept sorted once per layer; when the earliest candidate isn't a
   static ability's effect, it's applied without listing the rest (`pick_next_effect` returns 0
   whenever `effs[0]` isn't `EffKey::Static`, and a resolved effect never waits, so resolved effects
   are applied in timestamp order); the full list and the dependency analysis are built exactly
   as before otherwise.
3. Dependency analysis memoized per choice (`DependencyMemo`): each effect's footprint as things
   stand is computed once (every trial is undone, so it's the same each time), each pair once, and
   a trial whose applied effect touches no object is skipped (nothing changes). Fewer trials also
   draw fewer ability uids from the process counter; uids keep their relative order, which is all
   that's compared.
4. A fast hasher (`FastHasher`, FxHash-like) for the layer bookkeeping maps (keys are small
   integers; no map's iteration order is relied on).
5. `derived_by_keyword` memoized per computation by keyword ability allocation (`DerivedMemo`, kept
   alive in the memo so no other ability can take its address): the debug text that keys a
   keyword's abilities and each instance's abilities are the same each time (the global caches keep
   the first abilities made for a key). A thread-local memo across computations was tried first:
   effects grant keyword abilities anew each computation, so it filled with dead entries and slowed
   the combat benchmark; per computation it isn't.
6. An applied resolved effect's modifications are cloned alone (not the whole effect); positions of
   objects in a vector per computation; the per-layer bookkeeping is allocated only when a layer has
   effects (most have none: without this, plain boards paid 8% more instructions in
   `compute_characteristics`).

Not done (would change results or need an argument that doesn't hold): skipping
`spell_characteristics`' second recompute (a recompute isn't idempotent in general: "for as long
as" effects can expire one recompute later); skipping recomputes in `can_take` (each tries an
action, which changes the game). The dependency trials themselves stay O(n²) per layer: no sound
shortcut tells which objects an effect's filter, condition or values read.

**Timings** (back to back on the same VM state, same tier file):

| | Base (`39ce7dbb`) | After |
|---|---:|---:|
| Repro A (replay property, game 83, 4 players) | 477 s (first host); 604 s (later host) | 55 s (first host, at `81f1184f`); 73 s (later host, final) |
| Repro B (rare-pool game 162) | 18.1 s | 17.7 s (first host, at `3eea94f2`); on the later host the two binaries' wall times varied ±15% from run to run; instructions (callgrind, rare-pool game 391): 55.85 → 51.58 billion (−7.6%) |
| 300 random-deck games `--seed 11` | 112.7 s | 100.3 s (at `81f1184f`) |
| 60 four-player random-deck games `--seed 5` | 126.7 s | 104.0 s |
| 200 corpus-deck games `--seed 3` | 67.0 s | 63.6 s |
| 150 rare-pool games `--seed 2` | 79.6 s | 75.5 s |
| `mtg-sim --properties --games 100 --jobs 2` | replay slow on game 83 (mana-solver-x-color-hang's run) | 496 s, all five properties held on all 100 games (replay 381 s) |

Benchmarks: docs/BENCHMARKS.md (updated): `recompute` −16%, the others within noise; instruction
counts equal on plain games (19.16 vs 19.17 billion for 20 default-deck games).

**Results unchanged**:
- Bit-identical games: 810 fixed-seed games recorded with the base binary before any change
  (`--log`, the full log of every game; 300 random-deck `--seed 11`, 60 four-player random-deck
  `--seed 5`, 200 corpus-deck `--seed 3`, 100 default-deck `--seed 9`, 150 rare-pool `--seed 2`,
  plus the three slow rare-pool games): identical logs after each perf commit and with the final
  engine (the payment planner change included: no game in them has a triggered mana ability whose
  plan changes). The base's logs were checked reproducible first (same md5 twice).
- `mtg-tools layers-diff --stress --games 200 --jobs 2`: 50 stress boards and 38,217 game states,
  all agree (at `81f1184f`); at the final head (merged): 50 boards and 38,204 states, all agree.
- `mtg-sim --properties --games 100 --jobs 2`: seat, snapshot, rollback, determinism and replay
  held on all 100 (game 83's replay, slow before, held in time), at `81f1184f` (496 s) and at the
  final head (552 s).
- `cargo test --workspace` at the final head: 36,325 passed, 0 failed (6 ignored, as before);
  `cargo build --workspace --all-targets` without warnings.

### 2. Payment planner gaps (`mana_abilities.rs`)

- (a) `with_triggered_mana`: when a unit of a tapped permanent could be one of several types and
  what the triggered mana abilities add depends on the type chosen, each way of choosing
  (`each_choice`, at most 16) is an alternative of its own with what they add for it (alternatives
  of one ability conflict, so one is used). City of Brass under Heartbeat of Spring: {W}{W} or
  {R}{R}, never {W}{R} (CR 106.12a, 605.4a; Heartbeat's ruling "you choose one type that was
  produced"). It also lets a "tapped for mana of the chosen color" trigger (`TriggerCond::Where`)
  count with a multi-type land, which was skipped.
- (b) Intervening "if" clauses of triggered mana abilities are evaluated with the trigger's event
  (CR 603.4): Barbflare Gremlin adds nothing while untapped. `TappedForManaOfType` ("Whenever you
  tap a permanent for {C}", Forsaken Monument) is planned when a unit is of that type alone
  (CR 106.12a). Rikala, Homarid King has the same intervening-if form but isn't legal in any format
  (outside the pool, docs/DEFERRED.md): tested through Barbflare Gremlin.
- Tests: `tests/cr/r605_004a_triggered_mana_payment_plans.rs` (4 tests: Heartbeat of Spring and City
  of Brass with a Mountain; Mana Flare and Zhur-Taa Ancient; Barbflare Gremlin tapped and untapped;
  Forsaken Monument with Wastes, Ancient Tomb, a Forest and an opponent's Monument). Each fails
  without the fix (the plan and the payment disagreed, or {C}{C} from one Wastes wasn't planned).
  Every ruling of Heartbeat of Spring, Mana Flare, Zhur-Taa Ancient, Barbflare Gremlin, Forsaken
  Monument, City of Brass, Gauntlet of Power and Rikala read: no judgment call (no register entry).
- Tier file: merged over the development branch's with a fresh structure log: no card lower;
  Tetzin, Gnome Champion // The Golden-Gear Colossus round-trip -> verified (its last unexercised
  structure is exercised in the merged test suite: the incoming tier file's structure log predated
  that test).
- Re-sweep: 64 names, the 61 cards whose Oracle text has a "tapped for mana" / "tap ... for mana"
  trigger adding mana, plus City of Brass, Mana Confluence and Shahrazad (60 in the pool): 120 games, 0
  failures; merged with `verified --fuzz-from`: no tier changed.

### 3. Commander damage after a subgame (`subgame.rs`)

The main game's commanders whose cards move into a subgame (from the command zone, CR 730.2c, or
with the library, CR 730.2) are listed (`SubgameState::commanders_away`); as each card comes back
(CR 730.5, 730.5c, or into the library), its new object follows the object it was (`prev`/`next`,
CR 400.7), so `commander_damage_key` (which walks `prev` to the card's first object when two
players' commanders share a name) gives the same key and the damage dealt before the subgame
counts (CR 903.10a "over the course of the game"; 903.3: the designation is the card's). A commander
card that comes back into the library stays a commander (it lost the designation before). Test:
`r729_subgames::a_commander_back_from_a_subgame_deals_damage_as_the_same_commander` (fails without
the fix: the key changed and 12 + 12 damage didn't add up to a loss).

### Left
- Repro B's time is mostly inherent: the dependency trials (O(n²) per layer, each applying an
  effect to interim characteristics and recomputing another's footprint) and spell previews (a game
  copy and two recomputes per castable card per priority listing). A sound read-set analysis of
  filters/values would be needed to skip trials.
- coverage-fuzz-2's original 9-second input wasn't recoverable (not committed).
- Every-card tiers: the planner change could move cards with triggered mana abilities in games the
  sweep builds around other cards; the 60-card re-sweep found none.

## Review (Dec 12)

Everything reported as done was checked. The layer changes give the same results as the code they
replaced, checked step by step; the payment planner had three more ways to plan or make mana that
couldn't be made, fixed by the review.

### Layers: the same results, step by step

- Read line by line against the code replaced. An object's candidate effects read only that object:
  its interim characteristics (its abilities and the static abilities its keywords stand for), its
  zone, phasing and face-down status (`ability_functions`, `command_object_functions`), its counters
  and timestamps, and the bookkeeping kept under its id (`st.grants`, `st.abilities`); conditions and
  affected sets are evaluated only as an effect is applied or its footprint taken, never while
  gathering. Applying an effect writes only the characteristics and controller of the objects
  `apply_effect_in_layer` returns (`apply_mod` takes the game immutably; `st.grants` only for those
  objects), so no other object's candidates can change. A trial application restores every object it
  can have changed (a footprint's objects are a superset of those the trial applies to: a resolved
  effect's listed objects unfiltered, a static's affected set before its condition is checked), and
  writes no bookkeeping, so the dependency memo's footprints stay valid for the whole pick; a trial
  whose effect would apply to nothing changes nothing. The fast path applies the earliest effect when
  it isn't a static ability's, which `pick_next_effect` does too (every early return gives 0, and
  `depends_on_any` is false for a non-static). The keyword memo keeps each keyword ability's `Arc`
  for the computation (no address reuse), and `derived_abilities_keyed` and `linked_derived` return
  the same abilities whenever asked.
- Differential check (temporary instrumentation, not committed): a build carrying the base's
  `layer_candidates`, `pick_next_effect` and `depends_on` (no per-object lists, no fast path, no
  memo) that, at every iteration of every layer of every computation with `MTG_LAYERS_CHECK` set,
  gathers the candidates the old way on a copy of the bookkeeping and picks the old way, and
  asserts the same candidates (key, timestamp, CDA flag), the same ability behind each static
  candidate (by allocation) and the same pick; and every keyword-memo result against a fresh
  `derived_by_keyword` (uids and allocations). Disabling the rescans of touched objects made it fail
  in 8 tests of `r613` at once (layer 6 and layer 4; the suite's own assertions caught it too, in 7).
  With the check on, no difference anywhere: the engine's whole test suite (35,215 tests, all
  passed); the implementer's five fixed-seed game sets (810 games: 300 random-deck `--seed 11`, 60
  four-player `--seed 5`, 200 corpus-deck `--seed 3`, 100 default `--seed 9`, 150 rare-pool
  `--seed 2`; no panic); `mtg-tools layers-diff --stress --games 200 --jobs 2` (50 stress boards and
  38,211 states, all also agreeing with the reference crate); and repro A, game 83's replay (the
  most layer-heavy game; held, 1,195 s with both algorithms run).
- At the review's final engine (no instrumentation): `layers-diff --stress --games 200 --jobs 2`:
  50 boards and 38,211 states, all agree (7 more states than the implementer's 38,204: the review's
  planner fixes change a few games); `mtg-sim --properties --games 100 --jobs 2`: seat, snapshot,
  rollback, determinism and replay held on all 100 (515 s).

### Payment planner: the review's fixes (`mana_abilities.rs`)

1. **More than 16 ways planned mana that can't be made.** `with_triggered_mana` fell back to the
   triggered mana for every type any unit could be: Lotus Field ("three mana of any one color", 125
   ways unit by unit) under Heartbeat of Spring planned {R}{R}{R}{G}, and Kinnan, Bonder Prodigy
   with Zaxara, the Exemplary {B}{B}{G} (by the same fallback Kinnan with Gilded Lotus, Sage of the
   Maze or Axebane Guardian with X = 3 planned a fourth color); the payments then failed (CR
   106.12a, 605.4a). Now the ways are listed with the "one type" units as one choice (Lotus
   Field: 5) and units with the same types as multisets (two mana in any combination of colors:
   15 ways, not 25, `each_type_choice`); beyond 16, for each type one unit could be, `units` with
   that unit of that type and the others as they are, with what the abilities add for the mana
   surely made (`each_type_of_one_unit`): every printed triggered mana ability the planner counts
   adds one of the types made, or mana for a type being made, so what it adds for the types surely
   made it adds whatever else is made; no alternative has mana that can't be made, and every
   payment one such ability allows is listed.
2. **The payment made a triggered ability's mana as the first planned type it could be, not the type
   planned for it** (pre-existing): Azorius Chancery under Heartbeat planned {W}{U} + {U} for
   {W}{U}{U} and made {W}{U}{W}. The types an activation makes are now taken off the payment's hint
   as they're added (`add_mana_with`), so the triggered abilities choose among the types left.
3. **A source's own choice could take the type planned for the triggered ability** (pre-existing):
   the plan's types for a source were listed in the order the planner assigned them, so Relic of
   Sauron with Kinnan planned {U}{B} + {U} for {U}{U}{B} and the Relic made {U}{U}. They're listed in
   the order of the source's units now (its "one type" units first, the triggered abilities' last).

Tests (`tests/cr/r605_004a_triggered_mana_payment_plans.rs`): Azorius Chancery under Heartbeat
(Heartbeat's "choose one type that was produced" ruling), Lotus Field under Heartbeat, Kinnan with
Zaxara, Gilded Lotus, Relic of Sauron, Sage of the Maze and Axebane Guardian, Leyline of Abundance
with Axebane Guardian (mana that doesn't depend on the types is planned with any choice), and a
sweep: every multiset of two to five symbols of the six types on nine boards is planned exactly when
the payment then makes it. Without fix 1 the Lotus Field and Kinnan tests fail ({R}{R}{R}{G},
{B}{B}{G} planned and not paid); without fix 2 the Chancery test ({W}{U}{U}); without fix 3 the
sweep (Relic of Sauron {U}{U}{B}, Sage of the Maze {W}{W}{U}, and many Axebane Guardian costs).

### Subgame, tests, rulings, documents

- Subgame: CR 730.2, 730.2c, 730.4a, 730.5, 730.5c, 903.3, 903.10a and 400.7 read. Linking the
  returning card's object to its main-game object (`prev`/`next`) is what every zone change does:
  the old object (in `Zone::Nowhere` since the subgame began) stays last known information and is
  never live; nothing that tracks an object acts at that point (the leaving was at the start, CR
  730.4a). A commander card returning into the library keeps the designation: 903.3, "The card
  retains this designation even when it changes zones." The test fails without the fix (the key
  changed: `Colossal Dreadmaw#93` against `#90`). The test file keeps its old number
  (`r729_subgames.rs`), as cr-update-2026-11 kept every file name; its citations are the current
  730.x.
- The implementer's tests: citations match what they assert (CR 605.4a, 106.12a, 603.4, 903.3,
  903.10a, 730.2c, 730.5c; Barbflare Gremlin's mana-ability ruling, Forsaken Monument's "only one
  additional {C}"). Every ruling of the cards the review's tests set up read (Lotus Field, Azorius
  Chancery, Kinnan, Zaxara, Gilded Lotus, Relic of Sauron, Sage of the Maze, Axebane Guardian, Wall
  of Wood, Wall of Stone, Leyline of Abundance, Heartbeat of Spring, Mana Flare, City of Brass, and
  for the hand-over Mana Reflection and Nyxbloom Ancient): none disagrees; no judgment call, so no
  register entry. `mtg-tools rulings-coverage --check` and
  `interpretations --check` pass.
- docs/BENCHMARKS.md matches the raw criterion results (the item's last run against the base's,
  back to back); the combat row's +10% is accounted for in the text (three alternating runs within
  -1.5 to +5%, and 16% fewer instructions in its characteristic computations). Accurate.
- Re-sweep (`--every-card --threads 2 --names`): the implementer's 64 names and the 171 cards whose
  tap abilities make several mana of chosen types (two or three of one color, in any combination,
  the bounce lands' two colors), 218 in the pool: 436 games, 0 failures, 212 of 213 cast or played.
  None of them had a sweep failure in the tier file, so it stands.
- Left (handed over in docs/agents/engine-gaps.md, "Handed over by layers-perf-1's review"):
  multiplied mana of chosen types (pre-existing): Relic of Sauron under Mana Reflection is planned
  {U}{U}{B}{B} and makes {U}{U}{U}{U} (the payment's hint lists the multiplied units, so the
  ability's own choice takes {U}{U}), and Gilded Lotus or Sage of the Maze under Mana Reflection
  are planned unmultiplied (more than 16 ways unit by unit), 3 and 2 mana for 6 and 4; listing the
  ways as above alone made Sage's plan fail like the Relic's, so it was left whole. Two
  type-dependent triggered mana abilities on a source with more than 16 ways (two Kinnans with
  Axebane Guardian) can miss a payment needing their mana of two different types.

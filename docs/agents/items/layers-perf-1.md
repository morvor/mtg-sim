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

# mana-solver-x-color-hang: the payment solver's search explodes on an X that must be paid with mana of particular colors

WHY: found by nversion-replacement-3 (docs/agents/reports/nversion-replacement-3.md, "Found on
the way"; Dec 11) in its corpus-biased random games, and confirmed by its review. `mtg-sim`
makes no decision for 60 s and reports a hang (exit status 2) while a player activates
Atalya, Samite Master's "{X}, {T}: Choose one — ... Spend only white mana on X." The stack
the review took with gdb (Dec 11): `turn.rs` `take_action` → `casting.rs`
`activate_ability` → `pay_total_cost` → `mana_abilities.rs` `pay_mana` → `plan_payment` →
`solve_payment` → `Planner::solve` → `pay_x` → `try_each` → `solve` → `pay_x` → ... (one
`pay_x`/`try_each` level per unit of X, 13 and more deep), the innermost in
`enough_units` → `capacity` → `sac_blocked_all`. It isn't an infinite recursion: `pay_x`
pays X one unit at a time (`Req::XOf(colors)`), and `try_each` tries every candidate unit
for each, backtracking on failure, so an X that can't be paid with the allowed colors (or
can be paid only one way) is searched over every ordering of interchangeable units (the
Plains, Manascape Refractor's copies of the lands' mana abilities, Gauntlet of Power's
additional mana): exponential in X. `enough_units` prunes colored symbols by the capacity of
the units that can pay them, but not X's color restriction.

Reproduce (about a minute to the hang report):

```
cargo build --release -p mtg-replace-compare -p mtg-sim
target/release/mtg-replace-compare pool target/pool.txt   # the 2,316 fully supported cards with a replacement or prevention effect
target/release/mtg-sim --seed 7 --only 146 --players 2 --random-decks --random-pool target/pool.txt --max-turns 100
```

prints `HANG: game 146 (seed 7000167): no decision for 60s`, deck 1: 24 Plains, 3 each of
Sphere of Grace, Sphere of Purity, Dawnfluke, Abandoned Sarcophagus, Metallurgeon,
Manascape Refractor, Black Vise, Atalya, Samite Master, Vanquisher's Banner, Bronze Horse,
Jeweled Torque, Gauntlet of Power. (The pool depends on the card data and the compiler: if
either changes, the game that hits it may be another. Any deck with a "Spend only [color]
mana on X" ability and many mana sources can.)

Effect: a hang ends the whole `mtg-sim` run, so the weekly comparison's corpus-biased source
(`scripts/replace_compare.sh`, which prints the HANG line and compares the games played
before it) and any fuzzing run stop at the first such game; an embedding through
`mtg_api::Session` or `ExternalAgent` would hang on the same payment.

## Work

1. Make paying X polynomial: X's units are interchangeable symbols, so pay them as a count
   rather than one by one — for `Req::XOf(colors)` without `x_distinct`, take the units in
   nondecreasing candidate order (combinations, not permutations) or fill them greedily as
   `fill_generic` does, restricted to units that make mana of the allowed colors; keep the
   search only where the units differ in what else they can pay.
2. Prune before searching: `enough_units` counts the `XOf` requirements against the
   capacity of the units that make mana of the allowed colors (with `x_distinct`, also
   against the number of such colors).
3. Regression tests (`tests/cr/` or `tests/cards/`, citing CR 107.3a, 602.2b and 601.2g–h): Atalya,
   Samite Master with 20 Plains and X = 25 (unpayable) and X = 20 (payable), and the same
   with Manascape Refractor and Gauntlet of Power on the battlefield, each deciding in well
   under a second with the right answer; and the repro above plays to the end.
4. Re-run the corpus-biased source (`mtg-sim --random-decks --random-pool target/pool.txt
   --games 300`, seeds 1 and 7) and `mtg-sim --random-decks --games 1000`: no HANG.

## Acceptance

The regression tests pass in under a second each; the repro plays to the end; no solver
hang in 300 corpus-biased games of seeds 1 and 7; `cargo test --workspace` passes; a
`--names` re-sweep of the cards whose payments the change affects ("Spend only ... mana on
X" and the other `XOf` users) shows no tier loss. Then `scripts/replace_compare.sh` no
longer needs to stop that source early (see its comment).

## Done (Dec 11)

Root cause as described, plus two overestimates that kept `enough_units` from pruning:
`best_in_group` counted a conflict group of more than 12 abilities as the sum of all of
them (Manascape Refractor's twenty copies of "{T}: Add {W}" counted 20, not 1), and the
planner didn't count Gauntlet of Power's extra mana at all (its trigger is a
`TriggerCond::Where` around `TappedForMana`, which `triggered_mana_units` skipped), so the
true capacity was 21 where the bound said 40: every X from 22 to 40 searched every ordering.

Fix (`mana_abilities.rs`, all in the planner):
- `Planner::pay_x`: X's units are taken in one order fixed as the first unit of X is paid
  (`x_order`, each source's units together), each after the one before (combinations, not
  permutations); alike units of a source (or of the pool) are taken earliest first (R1);
  interchangeable sources (`Planner::twins`: same life, damage, use, units, one-type state,
  not in the sacrifice matching or a chain of repeated activations, lone or same-permanent
  clique with the same other conflicts) pay non-increasing numbers of units of X in order
  (R2). The doc comment proves it complete (reordering lemma + canonical representative).
  One type is tried per unit unless the unit is one-type or X's colors must differ.
- `enough_for_x`: X counted against the units that may pay generic mana and make an
  allowed color (not yet used, for distinct colors); with distinct colors, also against the
  number of such colors.
- `best_in_group`: a group whose abilities all conflict pairwise counts its best one.
- `triggered_mana_units`: a tapped-for-mana trigger with a condition on the mana produced
  (Gauntlet of Power) is planned when each unit is of one type (otherwise left out, as
  before).

Tests: `tests/cr/r107_003a_x_of_colors_payment_search.rs` (8 tests, each decision under 1 s).
Repro: plays to the end (1 game in 0.78 s; before: HANG after 60 s). Corpus-biased 300 games,
seeds 1 and 7, and 1000 random-deck games: no HANG. Re-sweep of 32 payment cards: 0 failures,
no tier lost. `scripts/replace_compare.sh` and docs/CI.md no longer describe the hang (the
guard stays for any future one).

Left: Gauntlet-like conditional triggered mana from a source whose units could be made as
several types (a basic land with an "any color" ability) is still not planned.

## Review (Dec 11)

The planner's search was checked against a brute force (every set of mana abilities, every
choice of their mana, `find_payment` on each pool) on 8,000 random boards with a
color-restricted X (lands, duals, snow lands, mana creatures, Gilded Lotus, City of Brass,
Ancient Tomb, Mana Confluence, Gauntlet of Power, Chromatic Lantern, Prismatic Omen,
Manascape Refractor, Mana Reflection; X of white, black, black and/or red, red, blue, or one
of each color; with {W}, {2/B}, {W/P}, {B/R}, {S}, {C} and others beside it): no difference,
and the old planner hung on some of those boards. A seeded 150-board version is kept
(`the_planned_payment_of_an_x_of_colors_is_found_whenever_one_exists`). The review fixed:

- The payment from the mana pool (`mana::PoolSolver`, run before each land is tapped and
  after the planner's activations) had the same explosion for mana its symmetry breaking left
  out: snow mana (and restricted mana). Atalya with Snow-Covered Plains: X = 10 took 0.5 s,
  X = 11 5.6 s (debug), X = 13 and up hung. Now X's units are taken from the pool as combinations of
  kinds of mana (`x_order`, each after the one before, the first free unit of a kind), with a
  count bound, and alike mana (same type, snow, restriction, no trigger) is interchangeable
  for every symbol. X = 30: 50 ms.
- The first version took X's units in the sources' order alone, so Soul Burn's X ("Spend
  only black and/or red mana on X", life for the {B} spent on X) was paid with red mana where
  black was there (1 life instead of 2 with three Mountains and three Swamps): both searches
  try mana of the first of X's colors first again, as before the item (register
  `x-of-colors-paid-with-the-first-color-first`, provisional).
- `enough_for_x` counts only the units X's next unit may still be taken from (at or after
  `x_next`); a search over lands with two abilities each (Chromatic Lantern) that a later
  symbol fails went from ~3^n to ~2^n (n = 14: 228 s to 16 s, debug).
- Tests: the R1/R2 pruning is pinned by a planner-level test (each fails, hanging, with R1 or
  R2 disabled; activating such an ability is refused before X when the later symbol can't be
  paid with X = 0, so the activation tests alone didn't reach it); a two-color unit that must
  pay a distinct-colors X as its second color (fails with one color tried per unit); Regal
  Behemoth's `Where` condition (monarch or not).

Runs with the review's engine: the repro plays to the end (1 game, 0.66 s); 300
corpus-biased games at seeds 1 and 7 and 1,000 random-deck games: all played, no hang;
`mtg-sim --properties --games 100 --jobs 2`: seat, snapshot, rollback and determinism held
on all 100, replay on 99 (game 83 of seed 1, four players, slow: every sampled stack is in
layer recomputation while the API lists legal options, `priority_options` → `can_take` →
`recompute`, none in the payment); 35 cards re-swept (the implementer's 32, Regal Behemoth
and two snow basics; 70 games, 0 failures) and merged into the tier file with the review's
structure log: tiers unchanged (against origin, 733 cards round-trip to verified by
verified-gap-2's tests, none lower); `cargo test --workspace` 35,882 passed.

Left (not reachable with the cost of any printed card with a color-restricted X): a symbol
after X that can be paid with life (Phyrexian, {2/B}, mana of any type) and fails whichever
units pay X, over sources that aren't interchangeable (each land with two abilities that can
pay X, under Chromatic Lantern or Soul Burn with Badlands): still exponential (2^n), as the
interchangeable sources are only those of one permanent or lone ones. Pre-existing, outside
X: a triggered mana ability that adds "one mana of any type that land produced" (Heartbeat of
Spring, Mana Flare, Zhur-Taa Ancient) is planned as a unit of every type a multi-type land
could make, independent of the type it makes (City of Brass tapped for {W} planned with
another {R}), so the plan can fail when made (0 to 5 of each 2,000 random boards with
Heartbeat of Spring; the base code fails the same boards); `triggered_mana_units` ignores
intervening-if conditions (Barbflare Gremlin, Rikala) and "tapped for {C}" triggers
(`TappedForManaOfType`: Forsaken Monument).

# nversion-costs-2 — differential testing of costs against the clean-room reference

The engine's determination and payment of the total cost of spells and activated abilities
(`casting.rs`, `activation_costs.rs`, `cost_rules.rs`, `mana_abilities.rs` and the modules
they call) was compared with the clean-room reference `crates/mtg-costs-ref`
(nversion-costs-1) on (a) every spell cast and ability activated in the engine's test suite,
(b) the reference's own test inputs rebuilt with real cards, and (c) random games of
cost-heavy decks. Every disagreement was triaged; the table below lists each with its class
and evidence. One engine bug was found (by checking the reference's reading 1 against the
engine) and fixed; no reference bug was found.

## Harness

- **Export** (`crates/mtg-engine/src/costs_export.rs`, a new engine module; no dependency on
  the reference). Recording is off unless a thread asks for it (`costs_export::start`) or
  `MTG_COSTS_SNAPSHOT=<dir>` is set for `TestGame`s (written when the `TestGame` is dropped,
  as combat's). Hooks, all inert otherwise:
  - `cast_inner` (casting.rs): `begin_total`/`end_total` around the final
    `total_cost_and_x` (only that call's cost changes are captured, not the X search's);
    `x_bound` and `x_offered` (the greatest X the mana allows, before targets and
    prohibitions narrow it, and the values offered); `cast_determined` once the total is
    locked in and the Phyrexian ways applied (`choose_payment_ways_for`), before convoke and
    the like; `paid` after `pay_total_cost` (or after a failure of `pay_mana_otherwise` or a
    refusal to activate mana abilities);
  - `activate_inner` (casting.rs): the same for non-mana abilities (`ability_determined`,
    `paid`), and in the mana-ability branch `mana_activated` (source, ability, mana made)
    while a payment is recorded;
  - `CostChanges::add` (activation_costs.rs), the spell's own additional costs
    (`total_cost_and_x`), affinity (`keyword_impls.rs`) and undaunted (`kw/undaunted.rs`):
    each change with the amount the engine evaluated;
  - visibility only: `mana_abilities::{production_units, one_type_units, effect_restriction,
    replaced_units}` and `cost_rules::announced_phyrexian` are `pub(crate)` (the parallel
    mana-solver item's code is otherwise untouched).

  A record holds: the payer; the spell (mana cost, types, subtypes, colors, convoke, delve,
  improvise, "spend only [colors] mana on X") or the ability's source and activation cost;
  the alternative cost paid (or "free"), the additional costs announced, the spell's own
  additional costs, X, the announced way of each Phyrexian symbol; the cost changes (generic
  and symbol increases and reductions, the one-mana floor, "reduces only colored mana", the
  minimum of Trinisphere, the generic changes the way it's cast brings); the engine's total
  (symbols, any-type, unpayable, life, loyalty, other parts), mana value on the stack,
  payability verdict (`can_pay_cost_optimistic` after `kw::payable_otherwise`, as
  `can_begin_cast_checking` judges a spell) and payment (mana abilities activated with their
  mana, what convoke/improvise tapped, permanents gone and newly tapped, cards gone from hand
  and graveyard, life lost, mana spent and left); the payer's resources (life, pool, hand,
  graveyard; permanents with types, subtypes, colors, snow, token, mana value, power, tapped,
  summoning sickness, haste, counters, and their mana abilities in the reference's terms:
  `{T}`, "sacrifice this", life, outputs, with replacement effects on the mana they make
  applied). Objects a cost part may take get a tag (a synthetic subtype) the part names, so
  the engine's filters are evaluated by the engine and the reference reads fixed sets: no
  addition to the reference's input vocabulary was needed.
- **Resources left out, soundly**: mana abilities the reference can't model (other costs or
  effects, restricted mana, mana costs), restricted mana in the pool, another player's mana
  abilities the payer may activate (Piracy), mana from special actions (Channel). They are
  listed in the record (`omitted`); what the reference can pay the engine can then pay too,
  so "paid, but unpayable by the reference" isn't compared on those records (counted apart).
- **Comparison** (`crates/mtg-tools/src/costs_diff/`, `mtg-tools costs-diff`): `model.rs`
  translates a record into the reference's `Game`, `Card`/`ActivatedAbility`, effects and
  announcement; `mod.rs` checks
  - *total cost*: every concrete total the engine's total stands for (each hybrid symbol
    either half; each Phyrexian symbol whose way wasn't announced, mana or 2 life) is one the
    reference reaches (`all_spell_total_costs`/`all_ability_total_costs`) over the hybrid
    halves and the unannounced Phyrexian ways (at most 256 announcements) and every order of
    reductions; mana, life, loyalty, unpayable and the kinds of the other parts compared;
  - *mana value* on the stack;
  - *payability*: the engine's verdict is optimistic by design (decided
    `castability-is-optimistic`), so only "unpayable" for a cost the reference can pay
    disagrees; "paid" against `can_pay` both ways (but for omitted resources), and a failed
    payment the reference could make is checked again with the engine's convoke, improvise
    and delve choices kept (the player's choices may leave the rest unpayable, CR 733.1);
  - *greatest X offered*, where no cost change applies, the text doesn't bound X and nothing
    but mana bounded it: X + 1 must be unpayable;
  - *payment replay*: the engine's payment replayed through the reference's decisions (`pay`
    with a callback answering each asked decision as the engine paid — the mana abilities
    activated and their output, convoke/improvise/delve, the objects taken, the mana spent —
    backtracking, up to 400 runs, over what the record doesn't pin down, such as which unit
    of mana paid which symbol), then the answers found replayed again as `Policy::Scripted`;
    the result must be the engine's payment (mana abilities, mana spent and left, objects,
    life).
  `known.rs` counts apart the disagreements a registered reading explains, re-running the
  reference with the reading applied (unit tests on doctored records). `games.rs`: (c).
  `scenarios.rs`: (b), also a `cargo test` (`costs_diff::scenarios::tests::scenarios_agree`,
  about 2 s after card loading, asserting no error, skip or unexplained disagreement and
  exactly the two explained readings).

```sh
cargo run --release -p mtg-tools -- costs-diff --scenarios
cargo run --release -p mtg-tools -- costs-diff --games 1000 --seed 1000 --jobs 2
MTG_COSTS_SNAPSHOT=$PWD/target/costsnap cargo test --workspace
cargo run --release -p mtg-tools -- costs-diff --snapshots target/costsnap   # then rm -rf target/costsnap
# --show N, --dump DIR, --state FILE (re-run a dumped record), --show-known, --quiet
```

**Cost of the hooks**: when not recording, `CostChanges::add` reads one thread-local `Cell`,
and each casting, activation and mana ability checks one thread-local `RefCell` and a
`OnceLock` for the variable; nothing is computed. Recording: (c) 1000 games record, translate
and compare 17,363 records in 69 s with 2 jobs; the snapshot run of the whole test suite
took SNAPTIME (compile excluded), the comparison of its records COMPARETIME.

## Records compared and skipped

RECORDS_TABLE

## Disagreements

Classes: (i) engine bug, (ii) reference bug, (iii) a reading where the two differ, (iv)
harness or translation limitation.

DISAGREEMENTS

## The reference README's readings

Each of the 28 numbered readings of `crates/mtg-costs-ref/README.md`, against the engine.
"Agree" names the engine's code path and the test (or the harness records) that show it.

1. **Order of reductions** — differed, engine bug (#1), now fixed. The engine applied reductions in the order found (timestamps) without asking, so the player couldn't reach the cheaper total when the effects had come in the other order: Morophon (colored only) and Aang, Master of Elements (spilling) on Hydroid Krasis, X = 6, cost {3} with Aang first instead of {1}; Heartstone (one-mana floor) and Sam, Loyal Attendant on Tough Cookie's {2} cost {1} with Sam first instead of {0}. Now `CostChanges::apply` takes the order that leaves the least to pay (provisional `cost-reductions-in-the-cheapest-order`; the reference asks instead, `ReductionOrder`). Tests `tests/cr/r601_002f_reduction_order.rs`; scenario "Morophon and Aang, Master of Elements on Hydroid Krasis". The harness alone couldn't find it: the engine's {3} is one of the totals the reference reaches (its order is legal, just not the player's choice).
2. **The one-mana floor** — agree. `activation_costs::reduce_keeping_one_mana` caps the reduction at the cost's whole mana (colored and snow included) minus one and reduces generic mana only; Training Grounds', Heartstone's and Suppression Field's tests (`tests/rulings` on their rulings of 2025-10-02) and the scenario "Training Grounds and Crimson Hellkite" agree.
3. **Restricted generic first** — agree. `payment_rules::x_left` applies a reduction to the part of the generic mana X stands for first ("Spend only black mana on X" keeps only what's left of X restricted); scenario "Consume Spirit with Helm of Awakening".
4. **Convoke, improvise and delve aren't mana** — agree. `cast_inner` lowers `x_left` by what `kw::pay_mana_otherwise` paid, so the X restriction limits only mana; `payment_rules::no_mana` (Hogaak) lets convoke and delve pay.
5. **Snow** — agree. Convoke, improvise and delve pay `generic_amount()`, which leaves `{S}` out; a `{S}` is paid only by mana from a snow source (`Mana::snow`); `cost_rules::reduce_by` reduces generic mana for a `{S}` reduction (118.7g). Icehide Troll's tests and the scenario "Icehide Troll's {S}{G} ability with snow lands".
6. **Payment order** — agree. Convoke and improvise tap before `pay_total_cost` (601.2g–h), whose parts sacrifice and discard before exiling from the graveyard (`cost_order::order_parts`); scenario "Inspiring Statuary: improvise, then sacrifice the same artifact" and Inspiring Statuary's tests.
7. **The emerge creature taps for mana first** — agree. `tests/keywords/k702_119_emerge.rs::the_chosen_creature_can_be_tapped_for_mana_before_it_is_sacrificed` (Elder Deep-Fiend's ruling of 2025-01-24). (The harness skips emerge records: the reference's `AltBase::Emerge` would need the chosen creature, which the export doesn't name.)
8. **Mana abilities** — agree: decided `repeatable-mana-abilities-planned-per-activation` (a life-only mana ability activated again while its cost can be paid); scenario "Treasonous Ogre pays life for mana".
9. **Trinisphere** — differs for Phyrexian symbols paid with life (and {2/C}-style symbols paid with a color): the engine's provisional `minimum-total-cost-counts-symbols-before-the-ways-are-applied` counts them as one (two) mana whatever way they're paid; the reference counts only the mana in the total. Otherwise agree (alternative costs, "without paying its mana cost" costs {3}, unpayable stays unpayable: `cast_rules::raise_to_minimum`, scenario "Force of Will's alternative cost under Trinisphere"). The difference is counted apart by `known.rs` (it re-runs the reference with the minimum lowered by one for each Phyrexian symbol announced as life and by n − 1 for each {n/C}-style symbol announced as its color); scenario "Trinisphere and Gitaxian Probe" and the engine's own tests (`tests/cr/r601_audit_symbols.rs::trinispheres_floor_counts_a_phyrexian_symbol_as_one_mana`, `tests/cards/m_trinisphere.rs`) are the records it explains. The register entry already lists the reference's reading as its alternative; the user decides.
10. **X under an alternative cost** — agree. `cast_inner`'s `x_must_be_zero` (107.3b); X still chosen for additional costs (Toxic Deluge's tests); scenario "Omniscience casts Fireball for free".
11. **"Pay any amount of mana"** — agree. `tests/cr/r118_008_offered_additional_costs.rs` (Chorus of the Conclave: the amount announced whatever the mana, reduced by Etherium Sculptor, counters equal to the amount announced).
12. **Hybrid reductions** — agree in structure (`cost_rules::choose_reduction_halves` asks for the half of each hybrid symbol of a reduction, 118.7e); no Oracle card reduces by a hybrid symbol, so neither side has a card test.
13. **Phyrexian symbols in costs** — differs: decided `phyrexian-symbol-colored-reduction` (a colored reduction reduces a Phyrexian symbol of its color, the player taken to announce mana for it); the reference leaves a symbol announced as life alone. differed, engine bug (#1), now fixed. The engine applied reductions in the order found (timestamps) without asking, so the player couldn't reach the cheaper total when the effects had come in the other order: Morophon (colored only) and Aang, Master of Elements (spilling) on Hydroid Krasis, X = 6, cost {3} with Aang first instead of {1}; Heartstone (one-mana floor) and Sam, Loyal Attendant on Tough Cookie's {2} cost {1} with Sam first instead of {0}. Now `CostChanges::apply` takes the order that leaves the least to pay (provisional `cost-reductions-in-the-cheapest-order`; the reference asks instead, `ReductionOrder`). Tests `tests/cr/r601_002f_reduction_order.rs`; scenario "Morophon and Aang, Master of Elements on Hydroid Krasis". The harness alone couldn't find it: the engine's {3} is one of the totals the reference reaches (its order is legal, just not the player's choice).3
14. **Colored increases** — agree. `CostChanges::add` adds every increase at once and applies the reductions after; Lodestone Golem's and Sapphire Medallion's tests.
15. **Counts** — agree. Each cost change's value is evaluated as the total is determined (`CostChanges::add`, `.max(0)`), after the card moved to the stack and before any mana ability (`cast_inner`); Ghalta's, Blasphemous Act's and Khalni Hydra's tests; scenarios "Ghalta, Primal Hunger", "Blasphemous Act", "Khalni Hydra with green creatures".
16. **A targeted change applies once** — agree. A cost modifier applies or not (`spell_costs::spells_change_applies`); "for each creature it targets" counts each once (decided `thaumaturge-counts-each-targeted-creature-once`); scenarios "Kopala taxes a spell targeting a Merfolk", "Terror of the Peaks taxes life", "Spellwild Ouphe reduces a spell targeting it".
17. **Caps** — agree. A cap is part of the effect's own value (`Value` with its minimum); scenario "Valiant Changeling's capped reduction".
18. **Emerge's reduction** — agree. `kw::emerge::cost_reduction` reduces generic mana only, after the increases, by the chosen creature's mana value on the battlefield (`mana_value_of`); `tests/keywords/k702_119_emerge.rs` (`only_generic_mana_is_reduced`).
19. **Two-Headed Giant** — agree. `tests/rulings/r_p083_counters.rs::defense_grid_in_two_headed_giant`.
20. **Opponents for undaunted** — agree. `kw::undaunted::opponent_count` counts opponents still in the game (the engine also leaves teammates out, which the reference doesn't model); scenario "Curtains' Call with undaunted".
21. **Spend restrictions** — agree where testable: the engine checks a restriction against the spell on the stack with X counted (`SpendContext::has_x`, Ashling, Rimebound's tests in `tests/rulings/r_s17_transform_*.rs`). The harness leaves restricted mana out of the reference's resources (it compares only the side that stays sound).
22. **Summoning sickness** — agree. `mana_abilities::sources_inner` refuses `{T}` mana abilities of summoning-sick creatures without haste; convoke taps them (`kw/convoke.rs`); scenarios "Llanowar Elves summoning sick" and "Stoke the Flames with convoke" (a sick Grizzly Bears convoked).
23. **"Activate only once each turn"** — agree. `record_activation` counts on the object by ability uid (`GameObject::activations_this_turn`), so the count stays with the object when its controller changes.
24. **Loyalty** — agree. `ability_total_cost_and_x` combines loyalty parts into one (606.5) and the activation checks the combined number (606.6); Carth the Lion's and Eidolon of Obstruction's tests.
25. **Unpayable** — agree. No mana cost is `{∞}` (`cost_rules::unpayable`), which no increase or minimum makes payable; Snapcaster Mage's and Ancestral Vision's tests.
26. **Policy defaults** — the reference's own (which option a `First` policy takes); nothing in the engine to compare. The harness's replay answers every asked decision itself.
27. **Overflow** — agree in effect: the engine refuses any X or amount over a million (decided `x-announced-beyond-a-million-is-unpayable`) where the reference refuses one over 2^64 − 1; both treat it as unpayable (Chorus's and Fireball's tests).
28. **Offered costs** — agree in effect: the engine offers granted alternative and additional costs by the card's characteristics as it's about to be cast and checks a permission again as the spell is proposed (`permissions::still_allows`, CR 601.3e); its 601.4 look-ahead covers modes depending on additional costs (`tests/cr/r600_casting_proposal.rs::modes_may_depend_on_additional_costs_chosen_later_in_the_announcement`), which the reference leaves out.

## Register entries

New:

- `cost-reductions-in-the-cheapest-order` (policy, provisional, `docs/interpretations/stack-casting-costs.md`):
  cost reductions are applied in the order that leaves the least to pay — one-mana floors
  first, colored-only symbol reductions before spilling ones. Rules quoted: 601.2f, 602.2b,
  118.7b, 118.7c; the Oracle texts of Morophon, Aang, Master of Elements, Heartstone and
  Sam, Loyal Attendant; rulings quoted (all, verbatim, with dates): Morophon, the Boundless
  (2019-06-14, five), Avatar Aang // Aang, Master of Elements (2025-10-02, eleven), Hydroid
  Krasis (2019-01-25, one), Heartstone (2004-10-04 three, 2006-07-15, 2016-06-08), Sam, Loyal
  Attendant (2023-06-16 nine, 2024-11-08 four), Tough Cookie (2023-09-01, 2024-11-08 three).
  Alternatives: (A) ask the player when the order can matter (the reference's
  `ReductionOrder` decision; a costlier order is legal and a player could want it only to
  spend more mana), (B) the order found (the engine's earlier behavior). Pinned by
  `tests/cr/r601_002f_reduction_order.rs` (two tests). Index regenerated.

Cited (unchanged): `minimum-total-cost-counts-symbols-before-the-ways-are-applied`
(provisional; the harness counts its records apart), `phyrexian-symbol-colored-reduction`
(decided; counted apart), `castability-is-optimistic` (decided; the harness compares
payability one way), `automatic-mana-payment` and
`repeatable-mana-abilities-planned-per-activation` (decided), `hybrid-half-for-a-reduction`
(decided), `x-announced-beyond-a-million-is-unpayable` (decided),
`thaumaturge-counts-each-targeted-creature-once` (decided).

## Engine changes

- `activation_costs.rs`: `CostChanges::apply` applies the one-mana floors first and, among
  reductions by symbols, the colored-only ones before the others (#1); hook in
  `CostChanges::add`.
- `casting.rs`: the hooks listed under Harness (a few lines each; the own-additional-cost arm
  of `total_cost_and_x` binds the expanded cost to a variable for its hook; `pay_mana_otherwise`'s
  result is matched before `?` so a failure is recorded).
- New module `costs_export.rs`; `Drop for TestGame` calls `costs_export::snapshot_test_game`;
  hooks in `keyword_impls.rs` (affinity) and `kw/undaunted.rs`; visibility of five helpers.
- Tests: `tests/cr/r601_002f_reduction_order.rs` (2: Hydroid Krasis with Morophon and Aang,
  Tough Cookie with Heartstone and Sam, each in both orders on the battlefield; each fails
  with its half of the fix reverted).
- Re-sweep of the cards the fix touches (`target/resweep-names.txt`: Morophon, Avatar Aang //
  Aang, Master of Elements, Hydroid Krasis, Heartstone, Sam, Loyal Attendant, Tough Cookie,
  Training Grounds, Zirda, the Dawnwaker, Biomancer's Familiar, Power Artifact, Forensic
  Gadgeteer, Agatha of the Vile Cauldron, Ragemonger, Bard Class, Edgewalker, Convergence of
  Dominion, Khalni Hydra; Nekrataal Avatar, Vorthos, Steward of Myth and Head of the Class
  aren't in the pool): `mtg-sim --every-card --threads 2 --names target/resweep-names.txt`:
  17 cards, 34 games, all cast, 15 of 16 abilities used (Avatar Aang's back face's beginning
  of combat trigger never triggered), 0 failures. Tier files not regenerated.

## Reference changes

None. No disagreement was a reference bug, so no clean-room fix was needed (and no
subagent was launched); the README gained a "Differential harness" section (docs only; the
reference's readings and semantics are unchanged). No harness-only addition to the
reference's input vocabulary was needed: the export's tags (synthetic subtypes) stand for
the engine's filters.

## Nightly CI recommendation

Run (b) and (c) nightly, (a) weekly or before milestones.
- (b) is in `cargo test` (a couple of seconds after card loading) and asserts zero
  unexplained disagreements and exactly the two explained readings.
- (c) `costs-diff --games 1000 --seed <date-derived> --jobs 2 --quiet --dump target/costs-diff`
  takes about 70 s here (17,000 records, 80,000 checks), deterministic per seed; it found
  most of the harness's translation gaps and nothing on the engine side after them, so its
  value is regression detection for the cost and payment code (the mana solver especially:
  every payment is replayed).
- (a) costs a `cargo test --workspace` with `MTG_COSTS_SNAPSHOT` set (the records take about
  130 MB: delete the directory afterwards) plus about COMPARETIME to compare.
`costs-diff` exits with status 1 on an unexplained disagreement or an error.

## Remaining gaps

GAPS

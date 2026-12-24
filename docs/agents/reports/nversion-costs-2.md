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
    `x_offered` (the values offered, keyed by the spell since the review) and, while
    recording, `x_next_spell` (X one more: its cost changes and whether the targets,
    prohibitions or text rule it out; the review replaced `x_bound` with it); `total_open`
    (the total before the payment ways are announced, review); `cast_determined` once the
    total is locked in and the Phyrexian ways applied (`choose_payment_ways_for`), before
    convoke and the like; `paid` after `pay_total_cost` (or after a failure of `pay_mana_otherwise` or a
    refusal to activate mana abilities);
  - `activate_inner` (casting.rs): the same for non-mana abilities (`x_offered`,
    `x_next_ability`, `total_open`, `ability_determined`, `paid`), and in the mana-ability
    branch `mana_activated` (source, ability, mana made)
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
  - *order of reductions* (added by the review): the engine's total before the ways of
    paying its hybrid and Phyrexian symbols are announced (`engine.total_open`), paid the
    cheapest way, leaves no more mana than the cheapest total the reference reaches over
    every announcement and order (`cost-reductions-in-the-cheapest-order`);
  - *mana value* on the stack;
  - *payability*: the engine's verdict is optimistic by design (decided
    `castability-is-optimistic`), so only "unpayable" for a cost the reference can pay
    disagrees; "paid" against `can_pay` both ways (but for omitted resources), and a failed
    payment the reference could make is checked again with the engine's convoke, improvise
    and delve choices kept (the player's choices may leave the rest unpayable, CR 733.1);
  - *greatest X offered* (replaced by the review): X one more than the greatest offered,
    exported with the cost changes the engine applies at that X and whether its own checks
    of the targets, prohibitions and the text's bounds rule it out (`x_next_spell`,
    `x_next_ability`), must be unpayable by the reference unless those rule it out;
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
took 9 minutes (incremental build included), as a normal run does, and comparing its 51,699 records 9 minutes.

## Records compared and skipped

Final runs, with the review's code ("agree" counts records whose only differences a
registered reading explains):

| Source | Records compared (cast / activate) | Checks | Agree | Explained by a registered reading | Unexplained | Skipped |
|---|---:|---:|---:|---:|---:|---:|
| (a) engine tests (`MTG_COSTS_SNAPSHOT` set for `cargo test --workspace`: 36,066 tests passing with recording on, 7 m 57 s; 134 MB of records; compared in 8 m 39 s) | 49,545 (37,054 / 12,491) | 284,630 | 49,545 | 2 (`minimum-total-cost-counts-symbols-before-the-ways-are-applied`) | 0 | 2,902 |
| (b) scenarios (69 boards, 71 records) | 71 (65 / 6) | 418 | 71 | 2 (`minimum-total-cost-counts-symbols-before-the-ways-are-applied` 1, `phyrexian-symbol-colored-reduction` 1) | 0 | 0 |
| (c) 1000 random games (seeds 1000–1999, 2 jobs, 68 s) | 17,795 (12,334 / 5,461) | 99,543 | 17,795 | 0 | 0 | 779 |

Checks by kind: (a) total cost 49,545, order of reductions 49,543, mana value 37,054,
payable 49,299, paid 49,299, payment replay 47,889, greatest X offered 2,001; (b) 71, 69, 65,
69, 69, 65, 10; (c) 17,795, 17,795, 12,334, 17,379, 17,379, 15,735, 1,126. (The implementer's
final runs: (a) 48,605 records, 229,857 checks, 3,094 skipped; (b) 65 records of 64 boards; (c)
17,361 records, 79,894 checks, 1,203 skipped. The review's records include the payment-only
skips and the merged tests.)

Skip reasons (a record is counted under the first construct that stops it), (a), 2,902:
abilities of cards not on the battlefield (cycling, channel, ninjutsu, ...) 799, cost parts
that are effects 303, crew-style "tap creatures with total power N" 295, face-down spells 269,
double-faced back faces and fused split spells 137, cost terms of a permission to cast 129,
exile-this costs (ExileSelf) 104, player counters (energy and the like) 74, "return to hand"
costs 68, emerge 67, another player's permanent's ability 54, removing counters from among
permanents 51, assist/offering/harmonize 50, cost parts choosing objects together 49,
commander tax 44, "mana of any type" left in a cost 38, collect evidence 38, reveal costs 37,
exile costs 29, loyalty −X 26, "return this to hand" 24, K'rrik's life for mana 20, and fewer
than 20 each for the rest (the tool lists them all). (c), 779: cost parts that are effects
247, crew-style 153, abilities of cards not on the battlefield 91, mill costs 64, Imperiosaur's
"spend only mana produced by basic lands" 41, and fewer for the rest. Records whose payment
alone isn't modeled are compared without it ("payment not compared"): (a) 244 (triggered mana
abilities 82, as-though spending 107, paying life forbidden 51, a replacement of paying life
2, casting if able 2), (c) 416 (triggered mana abilities 414, paying life forbidden 2). No
record of any source hit an error; no record's export panicked.

Checks not made inside compared records: the greatest X where X + 1 is ruled out by the
targets, a prohibition or the text ((a) 47, (c) 25) or a cost part other than mana uses X
((a) 145, (c) 79); "paid, but unpayable by the reference" where resources were left out ((a)
350, (c) 297); payability where the engine's optimistic check says yes and the cost isn't
payable ((a) 27, (c) 21: decided `castability-is-optimistic`); payments the player's convoke,
improvise or delve choices left unpayable ((c) 59); the replay where a mana ability the export
didn't list was activated ((a) 9, (c) 47), restricted mana was in the pool ((a) 37, (c) 8) or
the backtracking budget ran out ((a) 26); Wild Evocation's declined mana abilities ((a) 2).

Earlier rounds: the first 60 random games had 34 disagreeing records (#4–#9), the first 100
then 2 (#8, #10); the first snapshot of the test suite 109 of 18,137 compared, the second 49
of 48,709 (#10–#23); the implementer's final runs none unexplained. The review's rounds are in
its section.

## Disagreements

Classes: (i) engine bug, (ii) reference bug, (iii) a reading where the two differ, (iv)
harness or translation limitation.

| # | Board (first seen) | Field | Class | Evidence and resolution |
|---|---|---|---|---|
| 1 | Morophon naming Hydra and Aang, Master of Elements, Hydroid Krasis with X = 6 (from reading 1; then scenario "Morophon and Aang, Master of Elements on Hydroid Krasis"); Heartstone and Sam, Loyal Attendant with Tough Cookie's {2} ability | total cost (cheaper order unreachable) | i (policy registered provisional) | CR 601.2f: "If multiple cost reductions apply, the player may apply them in any order." `CostChanges::apply` applied them in the order found (timestamps) without asking: with Aang first, Krasis cost {3} (Morophon then had nothing colored to take); with Sam first, Tough Cookie's ability cost {1} (Heartstone's floor then kept the last mana). Fixed: one-mana floors first, colored-only symbol reductions before spilling ones (never worse than any other order); provisional `cost-reductions-in-the-cheapest-order` (the alternative is to ask, as the reference does). Tests `tests/cr/r601_002f_reduction_order.rs` (each fails with its half of the fix reverted). The harness's total check can't see it (the engine's order is a legal one); found by checking reading 1. |
| 2 | Trinisphere and Gitaxian Probe, {U/P} announced as 2 life (scenario; a: `r601_audit_symbols::trinispheres_floor_counts_a_phyrexian_symbol_as_one_mana`, `m_trinisphere::a_phyrexian_symbol_announced_as_2_life_still_counts_as_one_mana`) | total cost | iii | Engine {2} and 2 life, reference {3} and 2 life (its reading 9: only the mana counts). Provisional `minimum-total-cost-counts-symbols-before-the-ways-are-applied`, which already names the reference's reading as its alternative. Counted by `known.rs` (re-run with the minimum lowered per symbol paid otherwise). |
| 3 | Morophon naming Imp and Vault Skirge, {B/P} announced as 2 life (scenario) | total cost | iii | Engine {1} (the reduction took the Phyrexian symbol, no life), reference {1} and 2 life (its reading 13). Decided `phyrexian-symbol-colored-reduction`. Counted by `known.rs` (re-run with the symbol's way open). In (a) the engine's Vault Skirge tests announce "either way", which the comparison already enumerates, so none of (a)'s records needs the reading. |
| 4 | Strike It Rich cast with flashback (c, first runs) | total cost | iv | The harness gave the reference the alternative cost but didn't announce it. Fixed. |
| 5 | Treasure Cruise, Stoke the Flames, Reverse Engineer (scenarios, first run) | payable | iv | The harness asked the engine's payability of the total without convoke, delve and improvise; it now asks as `can_begin_cast_checking` does (after `kw::payable_otherwise`). |
| 6 | Maverick Thopterist with two Treasures and tapped lands (c) | payable | iii (decided) | The engine's check counts a Treasure both for improvise and for mana (decided `castability-is-optimistic`); the casting is then reversed. Compared one way only: "unpayable" for a payable cost would disagree, none did. Counted as a check not made (a 51, c 11). |
| 7 | Maverick Thopterist, Hooting Mandrills (c): the payment failed | paid | iv | The random agent improvised or delved too little, leaving the rest unpayable (the casting is reversed, CR 733.1). The harness now checks again with the engine's convoke, improvise and delve choices kept; none of these was payable that way (c 54 records). |
| 8 | Lightning Bolt and Food activations with Molten Tide's "whenever you tap a Mountain for mana, add an additional {R}", and Mana Flare-like permanents of the opponent (c) | payment replay | iv | Triggered mana abilities (CR 605.4a) aren't the reference's (README: left out). Now skipped, delayed ones too. |
| 9 | Word of Binding, Wake the Dead, Aether Tide (c): X | greatest X offered | iv | X narrowed by the number of targets or by the other costs (601.2c, 601.2e), which the reference doesn't model. The export now records the bound the mana alone gives; the check is made only where X wasn't narrowed. Likewise Open the Way ("X can't be greater than the number of players") and Elite Arcanist (X defined by the exiled card): text bounds, not compared. |
| 10 | Blazing Shoal; Flash of Insight, Conflagrate, Firecat Blitz, Summons of Saruman with flashback or their X costs (a) | mana value | iv | An X in an object filter or a non-mana part of the alternative cost ("exile X blue cards"): the engine's X (and mana value) is right (107.3a, 202.3e); the reference can't express it. Skipped. |
| 11 | Spells cast transformed (disturb, Sieges, more than meets the eye: Hook-Haunt Drifter, Dorothea's Retribution, Awakened Skyclave, Starscream) (a) | mana value | iv | The back face's mana value is the front face's (202.3b; the review corrected the citation from 202.3c, melded permanents), which the engine gives; the export passed the back face's characteristics (no mana cost). Skipped (the reference models back faces only through `ManaValueOf`). |
| 12 | Celestial Dawn, Sunglasses of Urza, Chromatic Orrery, Mycosynth Lattice, False Dawn, Oath of Nissa, Drana and Linvala, Quicksilver Elemental, Grell Philosopher, Scheming Fence (a) | paid, payable | iv | Mana spent as though it were another color or type (609.4b), not the reference's. Skipped. |
| 13 | Ritual of Subdual, Naked Singularity, Mana Reflection (a) | paid, payable | iv | Replacement effects on the mana a permanent makes; the export now gives the outputs as the engine's `replaced_units` computes them. |
| 14 | Katabatic Winds, "activated abilities of artifacts can't be activated", Word of Command (a) | payable | iv | Mana abilities the engine may not activate were exported; now left out exactly as the engine's `sources_inner` leaves them out. |
| 15 | Piracy, "tap permanents you don't control" (Giant Growth's test), Channel (a) | paid | iv | Another player's mana abilities and special-action mana aren't modeled: now listed as omitted resources (sound one way). |
| 16 | Platinum Emperion, Angel of Jubilation, Sylex, Teferi's Protection, Courageous Resolve, Steady Heart with Toxic Deluge or Gitaxian Probe (a) | paid, payable | iv | Paying life or sacrificing forbidden: not modeled. Skipped. |
| 17 | Ashiok, Wicked Manipulator (a) | payment replay | iv | A replacement of paying life (118.11's kind; README: left out). Skipped. |
| 18 | Land Leech (a drilled "tap an untapped land an opponent controls"), Night Soil, Thelon of Havenwood (a); Baron Helmut Zemo (a) | paid, payable | iv | Cost parts taking another player's permanents or cards, and parts choosing objects together ("with fifteen black mana symbols among them"): not modeled. Skipped. |
| 19 | Power-up abilities (Serpent Specialist, Extremis Elite) (a) | total cost | iv | `kw::activation_cost` changes the cost after the other changes; not captured. Skipped. (Compared since diff-triage-3: the reduction is one of the others now, `KeywordRules::activation_cost_changes`.) |
| 20 | Village Rites and Thrill of Possibility escaped with Underworld Breach (a) | paid | iv | The card discarded or creature sacrificed for the spell was then exiled by its escape cost (the reference's reading 6 agrees); the export's tags were fixed before the payment. The graveyard-exile tags now also cover the discard and sacrifice candidates, and payability is then compared one way. |
| 21 | Wild Evocation's "cast if able" (a) | paid | iv | The player declined to activate mana abilities (allowed by its ruling); counted apart. |
| 22 | Offering (Blast-Furnace Hellkite, Patron of the Kitsune), assist (Bring Down, Huddle Up, Fan Favorite), harmonize (Unending Whisper, Wild Ride) (a) | paid, payment replay | iv | A permanent sacrificed to reduce the cost, another player paying, a creature tapped to reduce it: not modeled. Skipped. |
| 23 | Activations whose cost was tapped for "rather than pay that mana" (a: the 602.1e test, Blue Payer) | paid | iv | Not modeled; counted apart. |
| 24 | Khalni Hydra with eight green creatures, Sphere of Resistance and Morophon naming Hydra (review: from the claim that #1's order is never worse; then scenario "Morophon, Sphere of Resistance and Khalni Hydra") | total cost: order of reductions | i | #1's fix ordered Morophon's colored-only reduction before the spilling reductions by symbols, but applied the "{G} less for each ..." kind (`Reduction::Colored`: Khalni Hydra's, Demilich's own) with the generic ones, before every reduction by symbols: {1}{G}x8 cost {1} (Khalni's eight {G} first) instead of {0} (Morophon's {G} first, then seven {G} and the Sphere's {1}; Khalni Hydra's ruling of 2010-06-15: "the Hydra's ability will reduce it too. It'll reduce the amount of green mana you need to spend first, though."). Fixed in `CostChanges::apply`; test `a_reduction_by_one_color_for_each_spills_after_a_colored_only_one`; the register entry updated. The new order check sees it. |
| 25 | Chord of Calling (three Forests, four green creatures), Whir of Invention (four Islands, four artifacts), Logic Knot (two Islands, five cards in the graveyard) (review: the new X + 1 check, scenarios) | greatest X offered | i | The X search counted mana only: offered X up to 0, 1 and 0 where 4, 5 and 5 can be paid (702.51b, 702.126b, 702.66b: those keywords apply after the total cost with X is determined; Chord of Calling's ruling (2024-01-12): "first choose the value for X. That choice, plus any cost increases or decreases, will determine the spell's total cost. Then you can tap creatures you control to help pay that cost."); the decided `default-numbers` offers every value the spell could be cast with. Fixed: `default_x::spell_x_cost_payable` (and the search's bound) apply `kw::payable_otherwise` as the castability check does; test `the_greatest_x_counts_what_convoke_improvise_and_delve_could_pay`. |
| 26 | Crimson Hellkite under Training Grounds with three Mountains (review: scenario "Training Grounds and Crimson Hellkite", X + 1 check) | greatest X offered | i | An activated ability's mana X was offered up to the mana available (3) though X = 5 costs {3} (Training Grounds' ruling of 2025-10-02 on Drana's {X}{B}{B} and Crimson Hellkite). Fixed in `activate_inner` (the greatest X whose total, reductions and "rather than pay that mana" applied, the mana could cover, looked for up to 64 more); test `an_abilitys_x_offered_counts_its_cost_reductions`. |
| 27 | Doctored records (review) | total cost (explained) | iv | `known.rs`'s `phyrexian-symbol-colored-reduction` re-ran the reference with every Phyrexian symbol's way open: an engine charging a symbol announced as 2 life with mana ({U/P}{B/P} both life, "costs {U} less", engine {B}) passed as the reading. Now exactly the symbols the reductions take are announced as mana, and a cost with another symbol of that color isn't explained; three doctored-record tests (each fails with the old rule). |
| 28 | A casting reversed after X was offered (review, reading the export) | greatest X offered | iv | The values of X offered stayed in the recorder and were attached to the next record; now keyed by the spell (or source and ability) they were offered for. |

#9 reclassified by the review: its "narrowed by targets, other costs or prohibitions" skip was mostly the mana bound itself (the bound counted all the mana available as X, though the spell's colored symbols need some), so the check was made almost only for spells costing just {X} (the scenario "Fireball with five Mountains" itself wasn't checked); the X + 1 check that replaced it found #25 and #26. No disagreement was a reference bug. After the fixes, the scenarios and the random games agree
completely, and so do the engine tests' 48,605 records (two explained by a registered reading).

## The reference README's readings

Each of the 28 numbered readings of `crates/mtg-costs-ref/README.md`, against the engine.
"Agree" names the engine's code path and the test (or the harness records) that show it.

1. **Order of reductions** — differed, engine bug (#1), now fixed. The engine applied reductions in the order found (timestamps) without asking, so the player couldn't reach the cheaper total when the effects had come in the other order: Morophon (colored only) and Aang, Master of Elements (spilling) on Hydroid Krasis, X = 6, cost {3} with Aang first instead of {1}; Heartstone (one-mana floor) and Sam, Loyal Attendant on Tough Cookie's {2} cost {1} with Sam first instead of {0}. Now `CostChanges::apply` takes the order that leaves the least to pay (provisional `cost-reductions-in-the-cheapest-order`; the reference asks instead, `ReductionOrder`). Tests `tests/cr/r601_002f_reduction_order.rs`; scenario "Morophon and Aang, Master of Elements on Hydroid Krasis". The harness alone couldn't find it: the engine's {3} is one of the totals the reference reaches (its order is legal, just not the player's choice). Review: the fix left the "{G} less for each ..." kind (Khalni Hydra's and Demilich's own, `Reduction::Colored`) with the generic reductions, before Morophon's: Khalni Hydra with eight green creatures under Sphere of Resistance and Morophon naming Hydra cost {1}, not {0}; fixed (`a_reduction_by_one_color_for_each_spills_after_a_colored_only_one`, scenario "Morophon, Sphere of Resistance and Khalni Hydra"), and the harness now checks the order on every record ("total cost: order of reductions").
2. **The one-mana floor** — agree. `activation_costs::reduce_keeping_one_mana` caps the reduction at the cost's whole mana (colored and snow included) minus one and reduces generic mana only; Training Grounds', Heartstone's and Suppression Field's tests (`tests/rulings` on their rulings of 2025-10-02) and the scenario "Training Grounds and Crimson Hellkite" agree.
3. **Restricted generic first** — agree. `payment_rules::x_left` applies a reduction to the part of the generic mana X stands for first ("Spend only black mana on X" keeps only what's left of X restricted); scenario "Consume Spirit with Helm of Awakening".
4. **Convoke, improvise and delve aren't mana** — agree. `cast_inner` lowers `x_left` by what `kw::pay_mana_otherwise` paid, so the X restriction limits only mana; `payment_rules::no_mana` (Hogaak) lets convoke and delve pay.
5. **Snow** — agree. Convoke, improvise and delve pay `generic_amount()`, which leaves `{S}` out; a `{S}` is paid only by mana from a snow source (`Mana::snow`); `cost_rules::reduce_by` reduces generic mana for a `{S}` reduction (118.7g). Icehide Troll's tests and the scenario "Icehide Troll's {S}{G} ability with snow lands".
6. **Payment order** — agree. Convoke and improvise tap before `pay_total_cost` (601.2g–h), whose parts sacrifice and discard before exiling from the graveyard (`cost_order::order_parts`); scenario "Inspiring Statuary: improvise, then sacrifice the same artifact" and Inspiring Statuary's tests. Review: the engine delves (with convoke and improvise, `pay_mana_otherwise`) before `pay_total_cost` discards and sacrifices, so a card discarded, or a creature card sacrificed, for the spell can't then be delved, which the reference allows (601.2h orders nothing among these); no delve card has an additional discard or sacrifice cost and no card grants one to other spells (an Oracle search: the only effects granting additional costs are the Defilers' life and Chorus of the Conclave's mana), so it agrees in effect.
7. **The emerge creature taps for mana first** — agree. `tests/keywords/k702_119_emerge.rs::the_chosen_creature_can_be_tapped_for_mana_before_it_is_sacrificed` (Elder Deep-Fiend's ruling of 2025-01-24). (The harness skips emerge records: the reference's `AltBase::Emerge` would need the chosen creature, which the export doesn't name.)
8. **Mana abilities** — agree: decided `repeatable-mana-abilities-planned-per-activation` (a life-only mana ability activated again while its cost can be paid); scenario "Treasonous Ogre pays life for mana".
9. **Trinisphere** — differs for Phyrexian symbols paid with life (and {2/C}-style symbols paid with a color): the engine's provisional `minimum-total-cost-counts-symbols-before-the-ways-are-applied` counts them as one (two) mana whatever way they're paid; the reference counts only the mana in the total. Otherwise agree (alternative costs, "without paying its mana cost" costs {3}, unpayable stays unpayable: `cast_rules::raise_to_minimum`, scenario "Force of Will's alternative cost under Trinisphere"). The difference is counted apart by `known.rs` (it re-runs the reference with the minimum lowered by one for each Phyrexian symbol announced as life and by n − 1 for each {n/C}-style symbol announced as its color); scenario "Trinisphere and Gitaxian Probe" and the engine's own tests (`tests/cr/r601_audit_symbols.rs::trinispheres_floor_counts_a_phyrexian_symbol_as_one_mana`, `tests/cards/m_trinisphere.rs`) are the records it explains. The register entry already lists the reference's reading as its alternative; the user decides.
10. **X under an alternative cost** — agree. `cast_inner`'s `x_must_be_zero` (107.3b); X still chosen for additional costs (Toxic Deluge's tests); scenario "Omniscience casts Fireball for free".
11. **"Pay any amount of mana"** — agree. `tests/cr/r118_008_offered_additional_costs.rs` (Chorus of the Conclave: the amount announced whatever the mana, reduced by Etherium Sculptor, counters equal to the amount announced).
12. **Hybrid reductions** — agree in structure (`cost_rules::choose_reduction_halves` asks for the half of each hybrid symbol of a reduction, 118.7e); no Oracle card reduces by a hybrid symbol, so neither side has a card test.
13. **Phyrexian symbols in costs** — differs: decided `phyrexian-symbol-colored-reduction` (a colored reduction reduces a Phyrexian symbol of its color, the player taken to announce mana for it); the reference leaves a symbol announced as life alone. The engine's Vault Skirge tests announce "either way"; the scenario "Morophon and Vault Skirge's Phyrexian symbol announced as life" is the record `known.rs` explains (#3).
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

Changed by the review: `cost-reductions-in-the-cheapest-order` (the "{G} less for each" kind,
Khalni Hydra's three rulings and Sphere of Resistance's one quoted, the claim qualified to
leaving no more mana to pay with the colored mana the same in every order, a player's reason
to want more (converge, sunburst, adamant, mana spent), the hybrid caveat, the harness's order
check, the new test); `default-numbers` (decided; extended as a plain consequence: the
values of X offered count convoke, improvise and delve, and an ability's reductions, with the
two new tests); `castability-is-optimistic` (decided; the double count of a permanent for
convoke or improvise and for mana noted as an instance, which is why payability is compared
one way).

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
- Review: `CostChanges::apply` orders the "{G} less for each ..." reductions
  (`Reduction::Colored`) with the spilling reductions by symbols, after the colored-only
  ones (#24); `default_x::spell_x_cost_payable` and the X search's bound count what convoke,
  improvise and delve could pay (#25; `spell_x_feasible` split into `spell_x_cost_payable`
  and `spell_x_targets_possible`); `activate_inner` offers an ability's mana X up to the
  greatest its reductions let the mana cover (#26); `cast_rules::minimum_spell_cost`
  (the minimum's own amount, which the export reads instead of `raise_to_minimum`'s
  result); export hooks `x_next_spell`, `x_next_ability`, `total_open` (recording only),
  `x_bound` removed; `Game::with_spell_x` and `proposed_cast_prohibited` `pub(crate)`.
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

None to the code (the review's runs found no reference bug either). The review updated the
README's "Differential harness" section for the order check and the X + 1 check. No disagreement was a reference bug, so no clean-room fix was needed (and no
subagent was launched); the README gained a "Differential harness" section (docs only; the
reference's readings and semantics are unchanged). No harness-only addition to the
reference's input vocabulary was needed: the export's tags (synthetic subtypes) stand for
the engine's filters.

## Nightly CI recommendation

Run (b) and (c) nightly, (a) weekly or before milestones.
- (b) is in `cargo test` (a couple of seconds after card loading) and asserts zero
  unexplained disagreements and exactly the two explained readings.
- (c) `costs-diff --games 1000 --seed <date-derived> --jobs 2 --quiet --dump target/costs-diff`
  takes about 70 s here (17,000 records, about 100,000 checks), deterministic per seed; it
  found most of the harness's translation gaps and nothing on the engine side after them, so
  its value is regression detection for the cost and payment code (the mana solver
  especially: every payment is replayed). In the review's mutant runs, 200 games caught 7 of
  13 engine mutants and (b) 11; together all 13: run both.
- (a) costs a `cargo test --workspace` with `MTG_COSTS_SNAPSHOT` set (the records take about
  130 MB: delete the directory afterwards) plus about 9 minutes to compare.
`costs-diff` exits with status 1 on an unexplained disagreement or an error.

## Remaining gaps

- Constructs skipped (counted by reason in the tool's output; the largest in (a)): abilities
  of cards not on the battlefield (cycling, channel, ninjutsu: 790), crew-style "tap creatures
  with total power N" (295), face-down spells (266), costs whose parts are effects (291),
  double-faced back faces (137), cost terms of a permission to cast (129), emerge (67): the
  reference has no vocabulary for them, or the export would need the engine to name the
  chosen object (emerge).
- Triggered mana abilities and as-though spending (609.4b), paying life or sacrificing
  forbidden, a replacement of paying life, casting if able: the reference leaves them out;
  since the review only the payment of those records is left uncompared (their total cost,
  mana value and order of reductions are compared: "payment not compared: ..." in the tool's
  output). K'rrik's life for mana stays a skip of the whole record: the life is announced
  with the ways of paying the symbols, so the locked-in total has it (the review's first run
  compared it and disagreed on Rakdos Shred-Freak).
- Omitted resources make "paid, but unpayable by the reference" uncomparable on 350 records
  of (a) and 297 of (c); a fuller translation of mana abilities (filters, "Sacrifice a
  creature: Add ...", Signets) would need the reference to model mana abilities with mana
  costs or other costs (README: left out).
- The greatest-X check (X + 1, since the review) isn't made where a cost part other than
  mana uses X (its amount is recorded at the X announced) or where the engine's checks of the
  targets, prohibitions or the text rule X + 1 out; it compares the engine's optimistic
  bound, so a value offered that can't be paid isn't a disagreement (`default-numbers`: the
  check is optimistic), and a permanent that could pay both with a mana ability and by being
  tapped for convoke or improvise is counted for both (`castability-is-optimistic`).
- Which cost changes apply, and their amounts, are the engine's (the comparison is about
  the arithmetic, order, floors, minimums and payment, not about filters; the export
  evaluates the amounts itself, and since the review reads a minimum's amount from its
  effect, so mistakes in applying them are caught, but not mistakes in which apply or in
  their values: affinity's and undaunted's counts come from the engine's own computation);
  the reference's readings 15–17 (counts, targeted changes, caps) are checked by the engine's
  own tests instead.
- The order check doesn't cover the choice of hybrid symbols a colored reduction takes
  (`hybrid-half-for-a-reduction`, the first it can): with a colored-only reduction and a
  spilling one of fewer colors on a cost with hybrid symbols the engine can leave more than
  another announcement would (no card in scope combines them; see the Review).
- Replay: 26 records of (a) exceeded the backtracking budget (boards with many equivalent
  units of mana).
- (c) is two-player only; Two-Headed Giant (reading 19) is covered by the engine's test.
- `costs-diff --games` has no per-game wall-clock guard yet (harness-robustness-1's
  `game_guard`, adopted by the other three harnesses); its per-record panic guard and the
  recorder's whole-line writes were adopted by the review.
- Tier files weren't regenerated (no fresh structure log).

## Review

Reviewer (Dec 11). Merged origin first (mana-solver-x-color-hang had landed: its solver
changes and its register entry; the conflicts were the two entries appended to
`stack-casting-costs.md` and the generated indexes: both kept, indexes regenerated).
Re-derived every disagreement class from the CR text (the repository's, effective
2026-09-25) and every ruling of every card involved, checked the register quotes against
`data/` (a script compares each quoted ruling, its date and the "all N" counts), read the
export's hooks, the harness's checks, `known.rs` and the skip reasons, and ran 13 engine
mutants.

**#1, the order of reductions (i, provisional).** 601.2f: "If multiple cost reductions
apply, the player may apply them in any order." A fixed order is a policy for that choice,
so provisional is right, with asking (the reference's `ReductionOrder`) as alternative (A).
Re-derived the claim that the order taken is never worse: for a cost without hybrid symbols
each color's symbols are reduced by all the reductions of that color together, so the
colored mana left is the same in every order and only the generic mana differs; a one-mana
floor takes the most while the cost is largest; a colored-only reduction finds the most
before a spilling one, which reduces as much either way. The cheapest total, having the same
colored mana and less generic, is then never harder to pay under a minimum applied after
(Trinisphere raises with generic mana), with restricted generic (`x_left` takes reductions
from X's part first), with snow ({S} isn't generic) or with Phyrexian symbols (a colored
reduction takes one of its color whatever the order, `phyrexian-symbol-colored-reduction`).
It isn't always what a player wants (spending more mana for converge, sunburst, adamant,
"the amount of mana spent"): now in the entry. Counterexamples:
- (#24) the fix ordered `Reduction::Mana` but left `Reduction::Colored` ("{G} less for each
  ...": Khalni Hydra's and Demilich's own) with the generic reductions, before every
  reduction by symbols: Khalni Hydra with eight green creatures under Sphere of Resistance and
  Morophon naming Hydra cost {1} instead of {0} (Khalni Hydra's ruling, 2010-06-15: "the
  Hydra's ability will reduce it too. It'll reduce the amount of green mana you need to spend
  first, though."; Demilich's of 2021-07-23 gives the same {0} under Sphere of Resistance).
  The entry's Affects named Khalni Hydra as handled. Fixed, test, scenario, entry updated
  (Khalni Hydra's three rulings and Sphere of Resistance's one quoted).
- With hybrid symbols in the cost the claim fails in principle: which hybrid symbol a colored
  reduction takes is `hybrid-half-for-a-reduction`'s (the first it can), so a colored-only
  reduction taken first can leave more ({W/U}{W/B} under a colored-only {W} and a spilling
  {U}: {W/B} left; {U}{W} announced: nothing). No card in scope combines them: the spilling
  reductions that apply to other spells (Aang's) name every color, and the spells' own
  (Khalni Hydra, Demilich, Stormwing Entity, Ertai's Scorn, Even the Score, Discontinuity,
  Brush Off) are on costs without hybrid symbols (Goblin Influx Array is Alchemy). In the
  entry.
The harness couldn't see #1 (the total check accepts any total some order reaches). It now
checks the order on every record ("total cost: order of reductions"), on the engine's total
before the payment ways are announced (a first version on the locked-in total flagged Flame
Javelin, whose hybrid halves the player had announced: 9 false records of (c)). It catches the
implementer's fix reverted and #24 reverted (mutants 7 and 8, scenarios).

**(iii) readings.** #2: `minimum-total-cost-counts-symbols-before-the-ways-are-applied` is on
point (provisional; its alternative is the reference's reading 9). #3:
`phyrexian-symbol-colored-reduction` (decided) is on point: its decision has the player taken
to announce mana for a symbol a colored reduction takes ("Vault Skirge costs {1} under
Morophon naming Imp, and no life is paid"), and symbols announced as mana go first. #6:
`castability-is-optimistic` (decided) covers the double count in principle; the instance is
now named in its decision. The only new provisional entry is #1's: every ruling of its cards
quoted verbatim with dates (Morophon 5, Avatar Aang 11, Hydroid Krasis 1, Heartstone 5, Sam,
Loyal Attendant 13, Tough Cookie 4, Khalni Hydra 3, Sphere of Resistance 1; Grizzly Bears has
none), alternatives listed.

**(iv) harness limits.** #9 hid engine bugs. Its "X narrowed by targets, other costs or
prohibitions" was mostly the mana bound: the bound took all the mana available as X even when
the spell's colored symbols need some, so Fireball with five Mountains (bound 5, X offered 4)
counted as narrowed, and the check was made almost only for spells costing just {X}. Replaced
by a check of X + 1: the export records, at the X decision, the cost changes the engine
applies at X + 1 and whether its own checks of the targets, prohibitions and the text's
bounds rule it out; the reference must find X + 1 unpayable unless those do. It found:
- (#25) convoke, improvise and delve X spells offered X counting mana only (Chord of Calling
  with three Forests and four green creatures: up to 0, payable 4; Whir of Invention with four
  Islands and four artifacts: 1, payable 5; Logic Knot with two Islands and five cards in the
  graveyard: 0, payable 5): 702.51b, 702.126b and 702.66b apply them only after the total cost
  with X is determined, their rulings choose X first, and the decided `default-numbers` offers
  values up to the greatest the spell could be cast with. Fixed (the search's bound and
  `default_x::spell_x_cost_payable` take out what `kw::payable_otherwise` could pay, as the
  castability check does; a permanent that could pay both ways is counted for both, as there:
  `default-numbers` and `castability-is-optimistic` say so). Test.
- (#26) an activated ability's mana X was offered up to the mana available only: Crimson
  Hellkite under Training Grounds with three Mountains was offered 3 though X = 5 costs {3}
  (Training Grounds' ruling, 2025-10-02). Fixed. Test.
- (#28) the values offered of a casting reversed before its record stayed for the next
  record; now keyed by the spell or ability.
The other (iv) rows hide nothing comparable as far as I can see: they skip constructs the
reference can't express (#10, #11, #12, #16-#19, #22), compare one way where the reference has
fewer resources (#14, #15, #20), or are the player's own choices (#7, #21, #23). Triggered
mana abilities (#8, 82 records of (a), 414 of (c) in the final runs) and the other payment-only skips
(paying life forbidden, as-though spending, a replacement of paying life, casting if able)
now have their total cost, mana value and order compared, the payment left out (K'rrik's
life for mana stays a skip: the locked-in total has the life it announces).

**`known.rs`.** `phyrexian-symbol-colored-reduction`'s re-run opened every Phyrexian
symbol's way, so an engine that charged a symbol announced as 2 life with mana passed as the
reading ({U/P}{B/P} both announced as life, "costs {U} less", engine {B}; or Thundering
Tanadon's {4}{G/P}{G/P} with one {G} and one life, engine {4}{G}). Now only as many symbols
of each color as the reductions take are announced as mana, and only where the cost has no
other symbol of that color (exact; otherwise unexplained). Three doctored-record tests, each
failing under the old rule. `minimum_counts_symbols` lowers the minimum per announcement by
exactly what the reading counts; checked, unchanged.

**Other harness checks.** The total cost check takes the cost changes and their amounts from
the engine, so it checks arithmetic, order, floors, minimums and payment, not which effects
apply: the amounts are evaluated again by the export (`eval_value`), not taken from
`CostChanges::add`'s own arithmetic (mutant 1 caught), but the minimum was
`raise_to_minimum`'s own result, so its arithmetic was mirrored (mutant 5 would agree): the
export now reads the effects' amount (`cast_rules::minimum_spell_cost`), and a scenario puts
Trinisphere with a reduction (mutant 4, minimum applied before the reductions, caught only
by it). Payability one way: sound (omitted resources only shrink the reference's; "the
engine says unpayable, the reference can pay" is still checked on those records). The
re-check of a failed payment with the player's convoke/improvise/delve choices: sound (the
reference offers only feasible options, so the default answers can't fail it). The replay
compares mana abilities, mana spent and left, objects and life; the Scripted re-run checks
the reference's own determinism. Checks are now counted by kind.

**Mutants** (gated by an environment variable in one build each, reverted): (b), 200 games
of (c), and the records of the `cr` test binary (3,502 tests) as a subset of (a), with
whether those tests fail.

| Mutant | (b) disagreeing records | (c) 200 games | (a) `cr` records | `cr` tests failing |
|---|---|---|---|---:|
| 1. a generic reduction takes one more (`CostChanges::add`) | 9 total cost | 48 total cost | 7 total cost | 14 |
| 2. convoke: any creature pays any colored symbol | 0 | 4 (3 paid, 1 replay) | 0 | 3 |
| 3. delve: each card exiled pays two | 1 replay | 4 replay | 0 | 0 (delve's tests are in `keywords`) |
| 4. Trinisphere's minimum before the reductions | 1 total cost (the review's scenario "Trinisphere and Goblin Electromancer on Divination") | 0 | 0 | 2 |
| 5. the minimum's amount one more | 3 total cost (and a scenario's own `go()` panicking) | 0 | 0 | 6 |
| 6. the one-mana floor lets the last mana go | 1 total cost | 0 | 0 | 2 |
| 7. #24's fix reverted | 1 order of reductions | 0 | 1 order of reductions | 1 (the review's test) |
| 8. #1's fix reverted (the order found) | 1 order of reductions | 0 | 2 (order of reductions; one also greatest X) | 3 (the implementer's 2, the review's) |
| 9. #25's fix reverted (X counts mana only) | 3 greatest X | 2 greatest X | 1 greatest X | 1 (the review's test) |
| 10. #26's fix reverted (an ability's X stops at the mana) | 1 greatest X | 0 | 0 | 1 (the review's test) |
| 11. a spell's mana value on the stack counts X twice | 9 mana value | 90 mana value | 71 mana value | 11 |
| 12. summoning-sick creatures' {T} mana abilities planned | 0 (1 check not made: the optimistic payability) | 15 paid | 0 | 1 |
| 13. a spell's payment taps one more land | 11 replay | 998 replay | 109 replay | 110 |

Every mutant is caught by (b) or (c): (b) misses 2 and 12, 200 games of (c) miss 4–8 and 10
(they need boards random games rarely build), so both should run. The test-suite records
miss most mutants that break tests, because a failing test writes no records; they agree
with the tests elsewhere. Mutant 5 would have agreed everywhere in the harness before the
review (the export read the minimum from `raise_to_minimum` itself).

**Tests.** The implementer's two tests cite rules and rulings they exercise (Heartstone's "It
will not add a {1} ..." is pinned by the {0} total; it's also cited where it's tested
directly, `gap_activation.rs`) and fail with the fix reverted (mutant 8). The review's three
fail with their fixes reverted (mutants 7, 9, 10).

**Hooks.** All inert unless recording (one thread-local check per casting, activation, X
decision and mana ability; `CostChanges::add` one `Cell`); the review's hooks compute only
while recording (`x_next_*` evaluate X + 1's total and checks through `Game::with_spell_x`,
which restores X). Recording changes no game outcome (the whole suite passes with it on).

**Final runs**: the table under "Records compared and skipped" (no unexplained disagreement
in any source; the 2 + 2 explained records are the implementer's and still explained under
the exact rules). The review's rounds: 9 false "order of reductions" records of (c) (the first
version on the locked-in total), then none; 1 of (a) once K'rrik's records were compared
(their total has the life it announces: skipped again), then none. `cargo test --workspace`
passes (36,066 tests with recording on). Re-sweep of the 37 cards the review's fixes touch
(`target/review-resweep-names.txt`: the convoke, improvise and delve X spells, Khalni Hydra,
Demilich, the colored-only and spilling reductions, the one-mana floors, Crimson Hellkite,
Drana): `mtg-sim --every-card --threads 2 --names`: 74 games, all 37 cast, 19 of 20
abilities used (Avatar Aang's back face's beginning-of-combat trigger never triggered), 0
failures. Tier files not regenerated.

**After merging harness-robustness-1** (landed while this review ran): the costs recorder now
writes each record with one `write_all` (`record_file::write_record`), and `costs-diff
--snapshots` catches a panic per record as the other three harnesses do (`snapshots_with`,
`record_guard`; an unreadable line is now an error, not a skip; the guard's test covers
costs-diff too). Not adopted: the per-game wall-clock guard of `--games`
(`game_guard`), which needs the agents wrapped and the games run on threads of their own;
until a follow-up does it, a hang in a costs-diff game (a mana-solver hang, as
mana-solver-x-color-hang's) would hold the job until its timeout.

**CI**: as recommended above; the review's mutants show (b) and (c) are complementary, and
(a) adds little a failing test doesn't already show, so weekly is enough for it. Add the
game guard to `costs-diff --games` before scheduling (c) nightly.

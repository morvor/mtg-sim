# compile-manual-rule-statics: compile the 22 hand-written rule-modifying statics (G2) through `StaticEffect::Rule(GameRule)`

Written Dec 2, 2026 from `docs/agents/compile-manual-plan.md` (section 5, item 2; section 3 row G2; section 4 hook
inventory; section 6 card table). Wave 1, parallel with `compile-manual-grammar` (patterns; disjoint, but both edit
`src/cards/` and MANUAL texts: pull often). **Wave 2 (`compile-manual-casting-costs`, `compile-manual-combat`,
`compile-manual-triggers-memory`) adds `GameRule` variants on top of this design**, so keep it general and documented.

## SCOPE

The 22 G2 cards (file in `crates/mtg-engine/src/cards/`, hook it implements today):

| Card | File | Hook(s) |
|---|---|---|
| The Aetherspark | the_aetherspark.rs | `cant_be_attacked` |
| Johan | johan.rs | `attacks_without_tapping` |
| Zilortha, Strength Incarnate | zilortha_strength_incarnate.rs | `lethal_damage_basis` |
| Ogre Enforcer | ogre_enforcer.rs | `survives_lethal_damage` |
| Phyrexian Unlife | phyrexian_unlife.rs | `damage_as_though_infect` |
| Ghostly Flame | ghostly_flame.rs | `damage_source_colors` |
| Fear of Sleep Paralysis | fear_of_sleep_paralysis.rs | `counters_cant_be_removed` |
| Sanctum Lurker | sanctum_lurker.rs | `keeps_zero_loyalty_planeswalker` |
| Autumn's Veil | autumns_veil.rs | `cant_be_countered_by` (+ targeting) |
| Twinning Staff | twinning_staff.rs | `additional_spell_copies` |
| Liesa, Shroud of Dusk | liesa_shroud_of_dusk.rs | `commander_tax_paid_with_life` |
| River Song | river_song.rs | `draws_from_bottom` |
| Deification | deification.rs | `loyalty_removed_by_damage` |
| Keen-Eared Sentry | keen_eared_sentry.rs | `venture_prohibited` |
| Biomancer's Familiar | biomancers_familiar.rs | `adapts_ignoring_counters` |
| The Chain Veil | the_chain_veil.rs | `extra_loyalty_activations` |
| Loot, the Anomaly | loot_the_anomaly.rs | `combat_damage_amount` |
| Gilded Drake | gilded_drake.rs | `resolves_despite_illegal_targets` |
| Wall of Shadows | wall_of_shadows.rs | `target_forbidden` |
| Silhouette | silhouette.rs | `damage_prevention` |
| Vedalken Squirrel-Whacker | vedalken_squirrel_whacker.rs | `dice_rolled` |
| Guile | guile.rs | `replace_counter` |

Exact hand-written blocks: plan section 6 (and `mtg-tools unsupported --card "Name" --raw`).

## GOAL

1. Engine construct: `StaticEffect::Rule(GameRule)` in `ability.rs`, one `GameRule` variant per rule, each with
   the scope it needs (a `Sel`/`Filter` for affected objects, a `PlayerRef` for affected players) and an optional
   `Condition` where the wording has one ("as long as ...", "if ~ is untapped"). `layers.rs` collects the active
   ones (from permanents' statics, and from effects created by resolving spells/abilities with a duration, e.g.
   Autumn's Veil "this turn", Biomancer's Familiar "the next time ... this turn", The Chain Veil "this turn",
   Johan "this combat") into `g.statics.rules` (with the source and controller, so scopes like "you",
   "opponents", "creatures you control" evaluate). Document `GameRule` and how to add a variant in its doc comment
   (wave 2 adds variants).
2. Each engine call site that today asks the `KeywordRules` hook reads the active `GameRule`s instead (the generic
   hook may stay as the engine-side entry if other non-card modules implement it, e.g. `combat_damage_amount`,
   `damage_prevention`, `target_forbidden`, `dice_rolled`, `extra_loyalty_activations` (game_rules_4) — check
   who implements each hook; a hook only the card used may be removed). Delete the 22 card-specific
   `KeywordRules` impls, the `ManualAbility` registrations and files, and any hard-coded doc comments naming
   the cards in engine code.
3. Grammar: a `StaticPattern` (or effect/trigger pattern for the activated/triggered/one-shot ones: Johan,
   Biomancer's Familiar, The Chain Veil, Autumn's Veil, Silhouette, Gilded Drake's rider) per wording, in new
   files under `oracle/patterns/` (e.g. `game_rules.rs`). Generalise each phrase over its natural parameters
   (player scope, counter kind, colors, filters) but don't accept wordings the engine doesn't implement.
   Gilded Drake's "This ability still resolves if its target becomes illegal" is a body flag on the ability
   rather than a static; Guile is a replacement of the counter event (`ReplacementEvent::Countered` exists, plan
   section 4); Twinning Staff and Vedalken Squirrel-Whacker are replacements of copy / die-roll events. Use the
   construct that fits; `GameRule` is for "rule-modifying" statics, not a dumping ground.
4. Renderer: the Oracle round-trip renderer renders each new construct so the cards round-trip (they are no
   longer "manual").
5. Tests: keep `tests/cards/m_<card>.rs` for every card (they cite CR rules and rulings; another session,
   judge-audit-2, audits them as of today: keep their assertions unless they were wrong, and list every
   assertion you change and why). Strengthen where the compiled form adds behaviour (scopes, conditions,
   durations). Add grammar unit tests for the patterns on neutral wordings.

## PER-CARD RECIPE (plan "Waves" paragraph)

Probe each text first (`cargo run --release -q -p mtg-tools -- unsupported --card "Name" --raw`): the compiler may
already take parts. Compile it, delete the card file, keep the `m_<card>.rs` test, `mtg-tools manual-check`
reports nothing, the round trip renders it, then an incremental every-card refresh for the compiled cards
(CLAUDE.md "Incremental refresh", names file = these 22 cards) and `verified --write` merges their tiers.

If a card genuinely can't be compiled faithfully in this item, leave it manual with the reason in the report
(and say which wave-2 item should take it).

## RULES NOTES

CR 120.3, 120.6, 704.5g, 704.5i (lethal damage, loyalty); 702.90 (infect); 120.3c; 122 (counters); 701.6
(counter); 707.10 (copies of spells); 903.8 (commander tax); 121.1 (draw); 701.49 (venture); 701.46 (adapt);
606.3 (loyalty activations once per turn); 510.1a (negative power); 608.2b (illegal targets); 115 (targets);
615 (prevention); 706 (dice); 614 (replacements); 508.1f (tapping attackers); 506.3 / 508.1 (what can be
attacked). Read the actual text (`grep -n "^704.5g" data/comprehensive-rules.txt`).

Judgment calls go in the interpretation register (`docs/interpretations/`), cited with `interp!`; regenerate
with `mtg-tools interpretations --write`. Before calling anything provisional because no ruling covers it,
check every ruling of the cards involved in `data/rulings.jsonl.gz`.

## FILES THIS ITEM OWNS

`ability.rs` (the variant), `layers.rs` (collection), `kw/mod.rs` (hook removals), call sites in `sba.rs`,
`combat.rs`, `stack.rs`, `actions.rs`, `draw_rules.rs`, `counter_rules.rs`, `commander_rules.rs`, `dungeons.rs`,
`dice.rs`, `prevention.rs`, `casting.rs` (loyalty), `copy*.rs`; new `oracle/patterns/game_rules*.rs`; the 22
files in `src/cards/` (deleted) and their `tests/cards/m_*.rs`.

## DONE

All 22 compile with faithful tested behaviour (or are listed with reasons), `manual-check` clean,
`cargo test --workspace` green, round trip renders them, tiers refreshed, yield row written.

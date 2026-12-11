# nversion-layers-3 — comparing the states the layer comparison still skipped

nversion-layers-2 compared the engine's layer system with the reference `crates/mtg-layers-ref`
but skipped 89,587 of 200,824 random-game states (45%) and 940 test boards, because the export
(`crates/mtg-engine/src/layers_export.rs`) couldn't translate some constructs. This round widened
the reference's input vocabulary and the export, largest skip reason first, re-ran the three
sources and triaged what came out.

## Summary

| Source | Compared (before → after) | Skipped (before → after) | Unexplained | Explained |
|---|---:|---:|---:|---:|
| (a) final boards of `cargo test --workspace` (layer-relevant ones; the harness's own excluded) | 17,417 → 18,419 | 940 → 261 | 0 | 2 |
| (b) 1000 random games, seeds 1000–1999, 2 jobs (5 min 27 s, was 2 min 41 s) | 111,237 → 197,375 | 89,587 → 3,449 | 0 | 0 |
| (c) stress boards | 45 → 47 (two added) | 0 → 0 | 0 | 2 (unchanged) |

(a)'s total grew from 18,357 to 18,680 boards with the tests that landed meanwhile; (b) has the
same 200,824 states (1000 games, the same seeds and decks).

No engine bug was found: every state the export now translates agrees with the reference,
apart from three translation gaps of this round's own (#1–#3 below), all fixed, and the
readings and harness limitations nversion-layers-2 registered.

## Harness changes

### Reference (`crates/mtg-layers-ref`)

The crate is no longer clean-room (README, Purpose): this round read the export to know what
to express. Each new construct is implemented from the rules and rulings it cites, with a test
in the new `tests/vocabulary.rs` (25 tests; every earlier reference test still passes). New
readings 23–29 in the README.

| Construct | Meaning | Test (`tests/vocabulary.rs`) | Cites |
|---|---|---|---|
| object references `"source"`, `"affected"`, `"attached"`, `{"id"}`; filter `{"is": R}` | the object a value or filter is about, including the object the effect is being applied to | `a_value_can_refer_to_the_object_it_is_applied_to` (Mirror Box) | CR 201.2a, 613.4c; Mirror Box rulings 2022-02-18 ("A face-down creature has no name, so it doesn't have the same name as anything else.", "tokens that are copies of nontoken creatures improve the bonus those creatures get") |
| `{"same_name_as": R}` | 201.2a | same | same |
| `{"shares_creature_type_with": R}` | a creature type in common, every creature type counting | `sharing_a_creature_type_counts_each_creature_once` (Alpha Status) | CR 205.3m, 702.73a; Alpha Status 2004-10-04 ("counts each creature once if that creature shares at least one creature type") |
| `{"shares_color_with": R}`, `{"shares_card_type_with": R}`, `{"mana_value_of": R}` | | `sharing_a_color_or_a_card_type_and_a_mana_value_of_another_object` | CR 105.2, 205.2a, 202.3 |
| `{"among": {"what": "names"}}` | differently named objects | `differently_named_objects_are_counted_once_per_name` (Awakened Amalgam) | CR 201.2b; Awakened Amalgam 2018-01-19 ("if you control four lands named Plains, two named Island, and one named Drowned Catacomb, Awakened Amalgam is a 3/3 creature") |
| `{"among": {"what": "basic_land_types"}}` (domain) | | `domain_counts_basic_land_types_as_layers_leave_them` (Matca Rioters, Urborg) | CR 205.3i, 613.1d, 613.4a; Matca Rioters 2021-06-18 (×2: Desert doesn't count; types, not lands) |
| `{"among": colors / creature_types / mana_values}`, `{"min": ..}` | | `colors_creature_types_and_mana_values_among_objects` (Faeburrow Elder, Diligent Zookeeper) | CR 105.2, 105.2c, 202.3, 205.3m, 702.73a; Faeburrow Elder 2019-10-04 (×2) |
| `add_abilities_of` + `Ability.kinds` | "has all activated abilities of" | `abilities_of_other_objects_are_those_of_the_selected_kinds` (Necrotic Ooze), `abilities_of_other_objects_wait_for_abilities_granted_to_them`, `abilities_of_other_objects_of_a_class_only_or_except` | CR 113.10, 613.1f, 613.8a–b, 605.1a; Necrotic Ooze 2011-01-01 ("Necrotic Ooze gains only activated abilities. ...", "Some keywords are activated abilities") |
| `add_keywords_of` + `Ability.keyword` | "has flying as long as ... The same is true for ..." | `keywords_of_other_objects_include_each_variant_once` (Cairn Wanderer) | CR 702.1c; Cairn Wanderer 2007-10-01 ("It gains any landwalk abilities and any protection abilities.") |
| `"all_creature_names"` (+ output flag) | Spy Kit | `all_names_of_creature_cards_is_kept_beside_the_name_until_a_name_is_set` | CR 612.7, 612.8, 613.1c |
| `"base_power"`, `"base_toughness"`, `{"compare": ..}` | 208.4b | `base_power_and_toughness_ignore_modifications` (Sword of the Squeak) | CR 208.4b, 613.4b–c; Sword of the Squeak 2024-07-26 (×2) |
| `{"compare": {left, cmp, right}}`, `"power"`, `"toughness"` | numbers of the tested object | `a_comparison_is_made_for_each_object_tested` | CR 611.3a, 613.4c |
| `"modified"` | 700.9 | `modified_permanents_have_a_counter_an_equipment_or_their_controllers_aura` (Red XIII) | CR 700.9; Red XIII 2025-06-06 (×3) |
| `{"attached_by": F}`, `{"attached_to": F}` | | `objects_attached_to_an_object_and_what_it_is_attached_to` (Golem-Skin Gauntlets) | CR 301.5, 613.4c; Golem-Skin Gauntlets 2020-08-07 (×2) |
| `{"named": n}` | | `a_name_as_layers_leave_it` (Seven Dwarves) | CR 201.2, 612.8 |
| `{"remove_all_abilities_except": ["mana"]}` | Blood Sun | `losing_all_abilities_except_mana_abilities` | CR 605.1a, 613.1d, 613.1f; Blood Sun 2018-01-19 (Urborg applies first; abilities gained later are kept) |
| `{"party_size": ..}` | 700.8 | `a_party_counts_each_creature_for_one_role_to_get_the_highest_result` (Archpriest of Iona) | CR 700.8, 700.8a–b; Archpriest of Iona 2020-09-25 (×2) |
| `"has_abilities"` | | `an_animated_basic_land_has_an_ability` (Muraganda Petroglyphs) | CR 305.6, 613.4c; Muraganda Petroglyphs 2021-03-19 (intrinsic mana ability) |
| `"lose_all_land_types"` | | `losing_all_land_types_keeps_other_types` (Lithoform Blight) | CR 205.3i, 305.6; Lithoform Blight 2020-09-25 |
| `difference`, `product`, `max`, `min`, `divide`, `by_object` | | `numbers_combine_and_a_caller_number_per_object` | CR 107.1a–b, 613.4c |
| `aggregate` (max/min/sum of power, toughness, mana value, counters), `counters_on` | | `aggregates_and_counters_of_other_objects` | CR 122.1, 202.3, 613.4c |
| `{"last_of": {ids, filter}}`, `{"creature_types_of": R}`, `power_of`/`toughness_of` | Duplicant | `the_last_matching_object_of_a_list_as_layers_stand` | CR 613.1d, 613.4b, 604.3; Duplicant 2020-08-07 (×3) |
| `{"keyword_amount": ..}` + `Ability.amount` | "for each point of bushido it has" | `the_numbers_of_an_objects_keyword_instances` | CR 702.45a–b, 613.1f, 613.4c |
| aggregate stat `{"mana_symbols": color}` | chroma | `chroma_counts_each_creatures_own_mana_symbols_hybrid_included` (Light from Within) | CR 107.4e, 202.1; Light from Within 2008-08-01 (×2) |

### Export (`crates/mtg-engine/src/layers_export.rs`)

Translations into the constructs above (values, filters, modifications), and:

- **Engine-evaluated data, and why each is faithful** (also in the reference README,
  "Differential harness"): constants for numbers that don't depend on characteristics (history
  — events this turn or during a window, spells cast, permanents entered, as the turn began —,
  players' life totals and hand sizes and their extremes over players, players' counters,
  unspent mana, die results, noted numbers, commander casts, players who lost; counters on
  objects picked without characteristics; the commander's mana value while nothing can change a
  mana cost; values over objects that are gone, whose last known information is fixed);
  per-object constants (`by_object`) for such numbers about the affected or tested object;
  fixed id lists for filters about pairing, attachment to the host, saddled, transformed,
  foretold, ring-bearer, exiled with (delve, craft), counters put on this turn, attacking the
  enchanted player, history filters, and selections of linked, noted or targeted objects
  (ordered, for Duplicant's "last"); draft notes as literals while nothing changes names or
  text; a static copy effect's locked copiable values (`static_copy::values_for`, as resolved
  copy effects already were, 707.2c). None of these depends on a characteristic the layers
  change, so the value now is the value at every point of the computation. One residual risk:
  history values are counted by this engine's trigger matching over the turn's recorded
  events; a trigger condition that read an object's *current* characteristics would make such
  a constant unfaithful (those seen in the runs — life lost, attacks by the object itself,
  entering under your control — don't).
- Characteristic-dependent constructs became real reference constructs instead (P/T-dependent
  filters and values, max/min/difference over filters, domain, distinct names, sharing a
  creature type, keywords and abilities of other objects, names, base P/T — the last only for
  effects that apply in layer 7c or later, as this engine reads the previous computation's base
  P/T before that).
- Copy exceptions: "has no mana cost" and "is [color] in addition" applied to the locked values
  as the engine applies them; "isn't a [creature type]" and "is a [type]" give the resulting
  card types/subtypes as `set` values (707.9b), so the reference applies 707.9d.
- Narrowed guards: "constant condition under a text-changing effect" now only when a
  text-changing effect can reach the object with the condition (1,019 → 661 states);
  "has all activated abilities of" is skipped only when a candidate object has a keyword whose
  abilities would be gained one by one (`split_keyword`: a keyword of several kinds, or one
  printed with its abilities expanded — not the expansion every keyword gets after layer 6).
- Emblems, dungeons and conspiracies are exported (their abilities function in the command
  zone, `Game::command_object_functions`, now `pub(crate)`); planes, phenomena, schemes and
  vanguards stay skipped.
- "As enters" copiable keywords and types are baked into the printed values like "as enters"
  P/T — except for a double-faced token created as a copy with exceptions (CR 707.8a), whose
  exceptions are exported as a copy effect of its own values, so the reference applies 707.9d
  (#3).
- A changeling keyword carries its characteristic-defining effect in the export (#2).
- `MTG_LAYERS_DETAIL=1`: skip reasons in full with the object's name (diagnostics only).
- Small engine additions for the export: `draft::noted_names_and_types`,
  `static_copy::values_for`.

### Comparison (`crates/mtg-tools/src/layers_diff/`)

Compares the new `all_creature_names` flag. CLI flags and exit status unchanged; `known.rs`
unchanged (no new explained shape); the stress test's set of explained readings unchanged.
Two stress boards added as regression guards for this round's translations (both agree):
Hashaton's token copy of Changeling Outcast (707.9d with changeling, #2) and Necrotic Ooze
with Mirror Box (abilities of graveyard cards; "the same name as that creature").

## Skip counts before and after

(b) 1000 random games (a state counts under the first construct that stops it):

| Reason (nversion-layers-2) | Before | After | Remaining because |
|---|---:|---:|---|
| named custom filters | 18,042 | 6 | `granted_by:source` (Ms. Marvel) |
| "max" values | 7,376 | 0 | |
| "has all activated abilities of" | 6,824 | 1,001 | the top card of a library isn't exported (Conspicuous Snoop, Skill Borrower, 770); "except loyalty abilities" with activation terms (Scheming Fence, 231) |
| custom values | 6,597 | 0 | |
| domain | 5,662 | 0 | |
| aggregates | 4,391 | 0 | |
| difference | 4,254 | 0 | |
| counters on another object | 3,750 | 0 | |
| distinct names | 2,742 | 0 | |
| custom modifications | 2,731 | 681 | draft-removed keywords (Animus of Predation, 674; adds only keywords the object lacks), licids' "end this effect" (7) |
| shares a creature type | 2,179 | 0 | |
| "has the keywords of" | 1,922 | 0 | |
| per-affected-object atoms | 1,780 | 0 | |
| "modified" | 1,755 | 0 | |
| cards in some graveyards | 1,610 | 0 | |
| division | 1,456 | 0 | |
| products other than 1–10 | 1,415 | 484 | Snowblind's "if it's attacking ... defending player ... otherwise its controller" per object (now skipped as `value If`) |
| has all creature names (Spy Kit) | 1,278 | 0 | |
| count of a selection | 1,217 | 0 | |
| distinct among | 1,188 | 0 | |
| has no abilities | 1,122 | 0 | |
| power of a selection | 1,049 | 0 | |
| constant condition under a text change | 1,019 | 661 | a text-changing effect can reach the object with the condition |
| colors among | 927 | 0 | |
| shares a color | 858 | 0 | |
| mana value of a selection | 818 | 0 | |
| keyword X | 786 | 122 | Graywater's Fixer's encore {X} (its name includes the cost) |
| static copy effects (`CopyOf`) | 673 | 0 | |
| color words to the chosen color | 531 | 0 | |
| command-zone cards | 510 | 0 | |
| min | 413 | 0 | |
| loses [keyword with a quality] | 333 | 0 | |
| over players | 319 | 0 | |
| events this turn | 308 | 0 | |
| chosen name | 304 | 0 | |
| own-cost keywords | 253 | 472 | Dream Devourer's foretell, granted to every card in hand: the keyword is computed per object |
| control by the monarch | 207 | 0 | |
| as-enters copiable keywords | 138 | 0 | |
| emblems | 132 | 0 | |
| keyword text change on a spell | 22 | 22 | bestow/overload text changes on spells aren't modelled |
| **total** | **89,587** | **3,449** | |

(a) test boards:

| Reason | Before | After |
|---|---:|---:|
| named custom filters | 105 | 5 ("has a mana ability" 4, `granted_by:source` 1) |
| "has all activated abilities of" | 100 | 44 (activation terms 22, loyalty/keyword class 11, the top card of a library 11) |
| max values | 63 | 0 |
| stickers | 43 | 43 |
| custom values | 40 | 4 (`value If` 3, a per-object "if"; `value Custom` 1) |
| Rooms | 37 | 38 |
| copy exceptions: no mana cost / loses all creature types / set types / add colors / custom / every creature type | 35 / 34 / 29 / 15 / 5 / 2 | 0 / 0 / 0 / 0 / 5 / 2 |
| emblems | 31 | 0 |
| aggregate values | 31 | 0 |
| "has the keywords of" | 22 | 0 |
| "modified" | 20 | 0 |
| custom modifications | 20 | 10 (licids 5, draft-removed keywords 3, "loses swampwalk" 2) |
| planechase | 20 | 20 |
| own-cost keywords | 17 | 13 (granted to several objects) |
| command-zone cards | 16 | 8 (planes, schemes, vanguards) |
| keyword X | 16 | 11 (granted to several objects 8, encore's cost 3) |
| limited range of influence | 15 | 15 |
| static copy effects (`CopyOf`) | 15 | 0 |
| counters on another object | 15 | 0 |
| flip cards | 13 | 14 |
| others (each under 13 before) | 194 | 37: prototype 7, "controller matches" 6, all creature names with a name comparison 3, "shares a color with" a selection 2, deploy 2, exchange of text 2, and one each: as-enters P/T after a copy, constant condition under a text change, blocking the source, keyword text change on a spell, add text, set text, zone |
| **total** | **940** | **261** |

(c) stress boards: 45 compared before, 47 after (two boards added), none skipped.

## Disagreements

Classes as in nversion-layers-2: (i) engine bug, (ii) reference bug, (iii) a reading where the
two differ, (iv) harness or translation limitation.

| # | Board (first seen) | Field | Class | Evidence and resolution |
|---|---|---|---|---|
| 1 | Henzie "Toolbox" Torre giving Gigantosaurus blitz (a, `spell_keyword_grants::henzie_blitz_costs_cost_less_for_each_commander_cast_after_the_increases` and `henzie_big_creature_spells_have_blitz_for_their_mana_cost`, Craw Wurm) | abilities (engine: blitz, haste, "When this permanent is put into a graveyard from the battlefield, draw a card."; reference: blitz) | iv (fixed) | This round's own translation: keywords granted with a computed cost ("Blitz ... equal to its mana cost", `AddKeywordOwnCost`) were built from empty characteristics, so the keyword had no cost and its derived "as long as its blitz cost was paid" condition (`CostPaid` of that keyword's tag) evaluated false. `known.rs` counted it under "condition given as a constant evaluated at the end" (abilities of a constant-false effect) — the limitation's shape, not its cause. Fixed: such keywords are computed for the one object that gets them (its mana cost, X bound to it) and skipped when an effect grants them to several objects; both boards then agree. The engine is right: the test pins haste on the blitzed Gigantosaurus (CR 702.152a). |
| 2 | Hashaton, Scarab's Fist's token copy of Changeling Outcast (a, `tokens_copies_copy::a_copy_with_new_creature_types_doesnt_copy_changeling`) | abilities, copiable abilities (engine without "Changeling"; reference with it) | iv (fixed) | The exception "except it's a 4/4 black Zombie" sets subtypes, so changeling, a characteristic-defining ability (CR 702.73a), isn't copied (CR 707.9d: "any characteristic-defining ability of the object being copied that defines that characteristic is not copied"). The engine compiles a printed changeling as the keyword plus a separate CDA static ability (`oracle::keywords::compile_keyword`) and drops both; the export gave the keyword no effect, so the reference didn't know it was the CDA and kept it. Fixed: the export gives the changeling keyword its CDA effect (granted keywords stay non-CDA in the reference, 604.3a). Neither card has rulings. Stress board added. |
| 3 | Soul Separator's Spirit copy of Sage of Ancient Lore (a, `r_residue_copy_creature_4::soul_separator_zombie_uses_a_cda_in_the_graveyard_and_the_spirit_is_1_1`) | abilities, P/T, base P/T (engine 1/1 without the P/T CDA; reference 4/4 with it) | iv (fixed) | A double-faced token created as a copy "except it's 1/1, it's a Spirit in addition to its other types, and it has flying" (CR 707.8a): the engine applies the exceptions to the token's copiable values with 707.9d (`Layer1::Copiable`, `copy::drop_overridden_cdas`). This round started baking "as enters" types and keywords into `printed`, which skipped 707.9d. Fixed: such a token's exceptions are exported as a copy effect of its own values with those exceptions, so the reference applies 707.9d itself. Soul Separator (2025-01-24): "If the copied creature card has an ability that defines its power and toughness, such as that of Sage of Ancient Lore, the Spirit token will still have base power and toughness 1/1." — the engine's result. |

No other disagreement: (b) and (c) agree on every compared state, and (a) on every state apart
from the explained ones below.

Explained (`known.rs` untouched): (a) `subtype-gained-only-if-it-corresponds-as-the-effect-begins`
1 (the Heliod / Amorphous Axe / Opalescence test) and "text shared by abilities compiled from
one sentence" 1 (Naked Singularity under a text change, harness limit #20); (c)
`full-text-undefined-mana-cost` 1 and the subtype reading 1. The previous round's explained
"condition given as a constant evaluated at the end" (#24, Conditional Aerialist) is gone: its
condition ("a creature with power 4 or greater") now translates (`count_at_least` with a
`compare`), so the board is compared for real, and it agrees — both implementations take the
reading `started-effect-continues-after-its-condition-stops`.

## Engine and reference bugs

None found in the engine. None found in the reference (all of this round's reference work is
new vocabulary, each construct with its test). Engine behaviour for cards didn't change (the
engine-side changes are the export, `Game::command_object_functions` made `pub(crate)`, and two
read-only helpers), so no every-card re-sweep was run.

## Register

No new entry: no new reading. Changed: `started-effect-continues-after-its-condition-stops`
(provisional, status unchanged) records in its Why that the harness now compares its board and
the two implementations agree. Cited by the harness's explained disagreements (counted by
`known.rs`): `subtype-gained-only-if-it-corresponds-as-the-effect-begins` ((a) and (c)),
`full-text-undefined-mana-cost` ((c)).

## Test status

`cargo build --workspace --all-targets` without warnings; `cargo test --workspace` 35,688 passed,
0 failed (after the last merge of `origin/claude/mtg-rules-engine-lkr27h`); `cargo test -p
mtg-layers-ref` (all files, `vocabulary.rs` 25) and `cargo test -p mtg-data` (register) pass.

## Running it

Unchanged commands (README, "Differential harness"); `layers-diff`'s flags and exit status are
as before, so ci-2's nightly `layers-diff --stress --games 1000 --seed "$SEED" --jobs 2 --quiet
--dump target/layers-diff` works as is. (b) now takes about 5.5 minutes at 2 jobs (it compares
78% more states, with costlier constructs), (c) a second. `MTG_LAYERS_DETAIL=1` names the
cards behind each skip reason.

## Remaining gaps

- Skipped constructs, each a reason in the output (tables above): stickers, Rooms, planechase,
  flip cards, prototype, limited range of influence, the deploy option, keyword text changes on
  spells (features the reference doesn't model); the top card of a library (not exported: the
  engine doesn't recompute library cards); keywords computed per object granted to several
  objects (foretell's cost); "abilities of" with activation terms or a loyalty/keyword class;
  draft-removed keywords; Snowblind's per-object "if"; constant conditions on an object a
  text-changing effect can reach; a few custom behaviors.
- Static copy effects are compared on the affected objects' characteristics, not on their
  copiable values (`copy_objects` lists only resolved copy effects' objects).
- The keyword-number and keyword-cost of granted keywords named by their text ("soulshift x",
  "foretell") aren't compared: the reference compares names only.
- Base power and toughness filters are compared only for effects applying in layer 7c or later.
- Engine-evaluated constants (above) are faithful only while what they read isn't changed by
  layers; history and player values aren't, and fixed lists are restricted to relations that
  aren't characteristics.
- Player effects (613.10) still aren't compared.

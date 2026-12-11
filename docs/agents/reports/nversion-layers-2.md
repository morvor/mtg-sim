# nversion-layers-2 — differential testing of the layer system against the clean-room reference

The engine's layer system (`crates/mtg-engine/src/layers.rs` and the modules it calls) was
compared with the clean-room reference `crates/mtg-layers-ref` (nversion-layers-1) on 
(a) the final boards of the engine's tests, (b) random games of layer-heavy decks at every
priority pass and (c) hand-built stress boards recreating the reference's test boards with real
cards. Every disagreement was triaged; the table below lists each with its class and evidence.

## Harness

- **Export** (`crates/mtg-engine/src/layers_export.rs`, a new engine module; no dependency on
  the reference): `export(&Game)` writes the reference's `GameState` JSON plus what the engine
  computed for each exported object (`observe`). Objects: every object the engine computes
  (`Game::live_objects`) in a zone the reference models, with id `o<n>`, owner, *base*
  controller (`base_controller`), zone, timestamp, token flag, `printed` = the engine's copiable
  base (`GameObject::base`, with "as enters" P/T, `Layer1::Copiable`, baked in), counters with
  their timestamps (`counter_timestamps`), `attached_to`, face-down status with the engine's
  face-down values (its copiable values) as `face_down_characteristics`, phasing, and choices
  (own and linked ones, the latter under `<key>#<link>` so a text change can't rewrite them;
  `type` is the subtype a "chosen type" means). Static abilities: a `Continuous` static becomes
  an `EffectSpec` (affected filter and zones, condition, `functions_in`, CDA flag, mods);
  keywords whose derived statics generate continuous effects (changeling, devoid, dash) carry
  those effects. Filter atoms that don't depend on characteristics (tapped, attacking, counters,
  attachments, "entered this turn", mana value or names while nothing changes them after layer
  1, ...) become the fixed `ids` list of exported objects matching them now; an atom about the
  affected object ("each other creature with the same name as that creature") is skipped.
  Conditions about what exists are translated (`count_at_least`, `object_matches`); others
  become `{"const": bool}` evaluated by the engine. Numbers that don't depend on
  characteristics become constants; counts, card types among, sums and "for each" products are
  translated. Granted abilities are translated as their holder's (its "this" and conditions);
  keyword grants are taken from `layers::apply_mod` (bound chosen qualities, nothing for an
  undefined choice). Resolved effects: their locked object sets, `Affected::Filter` effects as
  sourceless `static` listed effects; copy effects with the engine's locked `values` (abilities
  relinked as the engine relinks them) and their exceptions, which the engine has already decided
  (707.9f), so `decided` is implicit. Abilities are named by keyword name (protection by its
  quality), Oracle text, or structural fingerprint; the observed side drops the abilities
  keywords stand for and a Siege's intrinsic ability, which the reference doesn't model.
  Untranslatable states return a skip reason and are never compared.
- **Snapshots** (source a): `impl Drop for TestGame` calls `layers_export::snapshot_test_game`,
  which does nothing unless `MTG_LAYERS_SNAPSHOT=<dir>` is set (one `OnceLock` read); then a
  layer-relevant final board (a resolved continuous effect other than P/T modification, a static
  continuous ability on the battlefield, or a face-down permanent) is exported to
  `<dir>/layers-<pid>.jsonl` with the test's name. The Drop impl made three subgame tests that
  moved `s.g` out of a `TestGame` clone it instead (`tests/cr/r729_*.rs`).
- **Comparison** (`crates/mtg-tools/src/layers_diff/`, subcommand `mtg-tools layers-diff`):
  `mod.rs` runs `mtg_layers_ref::compute` and compares name, colors, card types, subtypes (with
  the every-creature-type flag; creature types implied by it are not compared), supertypes,
  ability name multisets, P/T, base P/T (creatures on the battlefield), controller (battlefield
  and stack), and copiable values of objects a copy effect affects or that are face down;
  phased-out permanents are not compared (CR 702.26b: they're treated as though they don't
  exist). Each disagreement prints the reference's per-layer trace of the object. `known.rs`
  counts disagreements a registered reading explains (or a named harness limitation) apart from
  unexplained ones. `games.rs`: (b). `stress.rs`: (c), also a `cargo test` test (seconds).

How to run (also in `crates/mtg-layers-ref/README.md`, "Differential harness"; CLAUDE.md has the
command line):

```sh
cargo run --release -p mtg-tools -- layers-diff --stress
cargo run --release -p mtg-tools -- layers-diff --games 1000 --seed 1000 --jobs 2
MTG_LAYERS_SNAPSHOT=$PWD/target/snap cargo test -p mtg-engine
cargo run --release -p mtg-tools -- layers-diff --snapshots target/snap
# --show N, --dump DIR (--dump-all), --state FILE (re-run a dumped state), --quiet
```

## States compared and skipped

| Source | Compared | Agree | Explained by a registered reading or named harness limit | Unexplained | Skipped |
|---|---:|---:|---:|---:|---:|
| (a) test boards (final run: `MTG_LAYERS_SNAPSHOT` set for `cargo test --workspace`, 16,187 layer-relevant final boards) | 15,463 | 15,463 | 4 | 0 | 724 |
| (b) 1000 random games (seeds 1000–1999, 2 jobs, 2 min 25 s) | 98,716 | 98,716 | 0 | 0 | 80,586 |
| (c) stress boards | 45 | 45 | 2 | 0 | 0 |

(The "agree" column counts states whose only differences are explained ones. The explained
states of (a): `subtype-gained-only-if-it-corresponds-as-the-effect-begins` 2 (the Amorphous Axe
board, as an engine test and as a stress board, which `cargo test` also snapshots), harness
limits #20 and #24 one each; of (c): `full-text-undefined-mana-cost` and
`subtype-gained-only-if-it-corresponds-as-the-effect-begins`.)

Skip reasons (the tool prints them all), (a), 724: "has all activated abilities of"
(`AddAbilitiesOf`) 100, stickers 43, named custom filters 39, copy exceptions the translation
lacks (no mana cost 35, loses all creature types 34, set types 29, add colors 15, custom 5),
emblems 30, max values 29, Rooms 28, aggregate values 27, custom values 23, "has the keywords
of" 22, custom modifications 20, planechase 20, "modified" 19, own-cost keywords 17,
command-zone cards 16, keyword X 16, static copy effects (`CopyOf`) 15, as-enters copiable
keywords 13, flip cards 13, counters on another object 12, and 70 more in small numbers.
(b), 80,586 (a state is counted under the first construct that stops it): named custom filters
16,263, max 6,836, `AddAbilitiesOf` 6,109, custom values 5,801, domain 5,177, aggregates 4,031,
difference 3,661, counters on another object 3,563, custom modifications 2,681, distinct names
2,467, "has the keywords of" 1,696, shares a creature type 1,673, "modified" 1,637, products
other than 1–10 1,367, division 1,306, atoms about the affected object 1,203, and smaller ones
(constant condition under a text change 1,019, "has all creature names" 1,108, ...). The big ones are constructs outside the
reference's vocabulary (named custom filters, values and modifications; "has all activated
abilities of"; max/min/difference/division values; domain, colors among, distinct names;
P/T-dependent filters and values; per-affected-object atoms), whole features it doesn't model
(stickers, Rooms, emblems, planar and other command-zone cards, flip cards, prototype, the
deploy option, keyword text changes on spells), and two guards: a constant condition under a
text-changing effect, and "loses/has protection with a quality" forms.

Earlier rounds (before the fixes below): (a) 15,273 then 15,309 states compared (97, then 6
disagreeing); (b) 40 → 200 → 1000 games.

## Disagreements

Classes: (i) engine bug, (ii) reference bug, (iii) a reading where the two differ, (iv) harness
or translation limitation.

| # | Board (first seen) | Field | Class | Evidence and resolution |
|---|---|---|---|---|
| 1 | Demonic Ruckus on Goblin Skycutter (b, seed 1) | abilities | ii | "has menace and trample" exported as two `add_abilities` parts of one effect; the reference keyed granted abilities by effect and position within one part, so the second part's ability had the first's key and was dropped. Fixed (keys include the part's position); test `rules.rs::each_ability_adding_part_of_one_effect_adds_its_abilities`. |
| 2 | Ichormoon Gauntlet / keyword counters (a) | abilities | ii | The reference gave one keyword for several counters of a kind. CR 122.1b; ruling Emissary of Soulfire (2024-06-07): "A creature with multiple exalted counters will have that many instances of exalted." Fixed; test `rules.rs::each_keyword_counter_is_an_instance_of_its_keyword` (cites the ruling). |
| 3 | Pendelhaven + Nylea's Presence (a) | abilities | ii | The reference didn't add the Forest's intrinsic "{T}: Add {G}." to a land with its own ability of those words (its reading 9 deduplicated). CR 305.6 gives the land type's ability regardless. Fixed, README reading 9 updated; test `rules.rs::a_land_gaining_a_basic_type_gets_its_intrinsic_ability_beside_an_identical_own_one`. |
| 4 | Quicksilver Gargantuan copying an animated Inkmoth Nexus (a) | copiable P/T | ii | The reference's copiable values were 7/7 for a noncreature copy. Rulings: Quicksilver Gargantuan (2011-01-01) "it will not have the characteristics of power or toughness at all, so it won't be 7/7"; Mindlink Mech (2022-02-18) "a copy effect can't set the power and toughness of a permanent if being a creature isn't part of that permanent's copiable characteristics". Fixed; test `rulings.rs::a_pt_copy_exception_gives_nothing_to_a_noncreature_copy` (a later crew-style effect makes it 0/0, as Mindlink Mech's ruling says). |
| 5 | Glasspool Mimic / Wall of Stolen Identity copying an animated land (a) | subtypes | ii | The reference's "in addition" subtype exception gave creature types to a noncreature copy. CR 205.3d; ruling Glasspool Mimic (2020-09-25): "it won't be a Shapeshifter Rogue, even if it becomes a creature later." Fixed; test `rulings.rs::a_subtype_copy_exception_gives_nothing_to_a_copy_without_the_card_type`. |
| 6 | Volrath's Shapeshifter with Dryad Arbor on top (c) | colors | iii | Engine keeps its own mana cost (blue and green); the reference takes 612.6's full text (green). Engine reading registered and decided: `full-text-undefined-mana-cost` (user, Nov 5), following the 2004 ruling. Cited by `tests/rulings/r_p024_misc.rs`; counted under that id by `known.rs`. |
| 7 | Life and Limb, Blood Moon, Prismatic Omen (c, reading 5b) | subtypes, abilities | i (and iii) | The engine let a loop member (Blood Moon) apply before the effect outside the loop that another member (Life and Limb) waits for, so the loop's effects applied out of timestamp order, against 613.8b's last sentence. Fixed in `Game::pick_next_effect` (the loop waits as a whole, then applies in timestamp order: Omen, Life and Limb, Blood Moon); confirmed by reverting the fix (the harness then disagrees on Tropical Island and Gavony Township). Which reading of "this rule is ignored" is a judgment call: registered provisional `dependency-loop-waits-as-a-whole`, alternatives (A) the old behavior and (B) pure timestamp order. Test `tests/cr/r613_008_nversion_readings.rs::a_dependency_loop_waits_for_an_effect_outside_it_as_a_whole`. |
| 8 | Heliod (not a creature) with Amorphous Axe, then Opalescence (c, reading 11) | all_creature_types | iii | The engine checks a static ability's subtypes against the card types at the end of layer 4 (205.3d applied continuously), so Heliod is every creature type once Opalescence makes it a creature; the reference never gives a subtype to an object lacking the card type as the effect applies. Engine reading registered and decided as part of `subtype-gained-only-if-it-corresponds-as-the-effect-begins` ("Static abilities and characteristic-defining abilities aren't affected (205.3d is applied to them continuously, as before)"). Test `r613_008_nversion_readings.rs::every_creature_type_given_to_a_noncreature_counts_once_it_becomes_a_creature`; counted by `known.rs`. |
| 9 | Pledge of Loyalty, Black Ward, Red Ward (a) | abilities | iv | Protection was named by its text, which is the bound "doesn't remove" rider. Protection is now named by its quality. |
| 10 | Sieges (Invasion of …, Odd Siege) (a) | abilities | iv | A Siege's intrinsic ability (310.12b) isn't modelled by the reference; left out of the observed abilities. |
| 11 | Deploy creatures option (a) | abilities | iv | The deploy ability every creature has (804.2): states with the option are skipped. |
| 12 | Voice of All with no color chosen (a) | abilities | iv | "Protection from the chosen color" with no choice grants nothing (607.5a); grants now come from `apply_mod`. |
| 13 | Clone copying Tyrannical Pitlord; Adaptive Automaton token copy (a) | abilities, P/T, subtypes | iv | Copied abilities are relinked by the engine (`copied_ability`), so a linked choice is the copy's own; the export now relinks them the same way. |
| 14 | Mirror Box, Hivestone + Sliver Legion, Heroes' Podium (a) | P/T | iv | "Other"/"same name as that creature" atoms about the affected object were evaluated as fixed lists; such atoms are now skipped. |
| 15 | Ramses, Assassin Lord; Lich's Mirror / Immortal Coil (a) | controller, P/T | iv | Control given to a player who has left the game doesn't apply (800.4a); such modifications are now dropped. |
| 16 | Zirilan of the Claw's phased-out Dragon (a) | abilities | iv | The engine keeps a resolved effect on a phased-out permanent, the reference applies nothing to it (its reading 18); not observable (702.26b), so phased-out permanents aren't compared. |
| 17 | Animate Artifact on Mind Stone / Sol Ring (a) | card types, P/T | iv | "As long as enchanted artifact isn't a creature" was a constant evaluated on the final state; now `object_matches`. |
| 18 | Glamerdye changing Erebos's devotion color (a) | card types, P/T | iv | A constant condition evaluated on the changed text, which the reference rewrites around; such states are now skipped. |
| 19 | Glamerdye and Painter's Servant (a) | colors | iv | A linked chosen color exported as a literal word, which the reference's text swap rewrote; choices are now exported (Glamerdye's ruling: the chosen color isn't changed). |
| 20 | Stillmoon Cavalier, Naked Singularity under Glamerdye (a) | abilities | iv | One sentence compiled into several abilities sharing its text; a text change rewrites the words of the one whose compiled form has the word. Protection now named by quality; the rest counted by `known.rs` as a harness limitation (display text only). |
| 21 | Mardu Scout regaining dash (a) | abilities | iv | A granted ability's condition was evaluated for the effect's source instead of the ability's holder; now evaluated for the holder (skipped when an effect grants to several objects). |
| 22 | Deification, Shimmer (a) | abilities | iv | "The chosen type" is a planeswalker or any land type kept outside `creature_type`; exported as `type`. |
| 23 | Glyph Elemental cast bestowed; face-down Attractions (b) | types, abilities | iv | Keyword text changes on spells (bestow, overload) skipped; face-down cards outside the battlefield and stack exported with no characteristics, as the engine has them. |
| 24 | Conditional Aerialist (reading 2 test, a) | abilities, P/T | iv | Its condition (a creature with power 4 or greater) isn't in the reference's vocabulary; the constant evaluated at the end is false though the condition held as the effect started. The engine's behavior is pinned by the engine test; counted by `known.rs` as a harness limitation. |

No engine bug other than #7 was found: on 98,716 random-game states and 15,000+ test boards
the engine and the reference agree once the reference fixes (#1–#5) and harness fixes (#9–#24)
are in.

## The reference README's debatable readings

- **#2 (613.6 continuation after a condition stops holding).** The engine does the same: an
  effect in `LayerState::started` continues in later layers without its condition being
  re-checked. Registered provisional `started-effect-continues-after-its-condition-stops`, with
  the narrow reading as alternative; pinned by
  `r613_008_nversion_readings.rs::an_effect_that_started_applying_continues_after_its_condition_stops_holding`
  (a compiled custom creature, "As long as you control a creature with power 4 or greater, this
  creature gets +1/+1 and has flying.", beside a Craw Wurm Diminish makes 1/1: flying and +1/+1).
  No printed card reaching it was found; the harness can't compare it (#24).
- **#5 (dependency order).** (a) "just after" read as "not before": the engine does the same
  (`pick_next_effect` picks the earliest effect free to apply). Registered provisional
  `dependent-effect-waits-without-jumping-ahead`; board Dryad Arbor, Prismatic Omen, Lignify,
  Plains, Life and Limb (a Treefolk Saproling), test
  `a_dependent_effect_waits_but_doesnt_jump_ahead_of_an_earlier_independent_one`; the harness
  agrees. (b) loops waiting for outside effects: the engine differed (#7), fixed and registered
  provisional `dependency-loop-waits-as-a-whole`.
- **#11 (subtypes and a card type removed then restored).** The README's example (a God that
  isn't a creature, made one by Opalescence) agrees: no God type, the engine's registered
  decided reading `subtypes-removed-with-a-card-type-stay-removed-once-it-returns`, now also
  pinned by `a_god_that_stopped_being_a_creature_is_no_god_once_opalescence_animates_it`. The
  part of reading 11 where the two differ is a static ability's subtype given while the card
  type is missing (#8), registered decided in `subtype-gained-only-if-it-corresponds-as-the-effect-begins`.

## Register entries

New, all provisional (characteristics-layers.md): `dependency-loop-waits-as-a-whole`,
`dependent-effect-waits-without-jumping-ahead`, `started-effect-continues-after-its-condition-stops`.
Cited (decided, unchanged): `full-text-undefined-mana-cost`,
`subtypes-removed-with-a-card-type-stay-removed-once-it-returns`,
`subtype-gained-only-if-it-corresponds-as-the-effect-begins`. Index regenerated.

## Engine changes

- `layers.rs` `Game::pick_next_effect`: a dependency loop waits as a whole for the outside effects
  its members depend on (#7). All engine tests pass with it.
- New module `layers_export.rs`; `Drop for TestGame` (env-gated snapshot); two subgame tests clone
  `s.g` instead of moving it out of a `TestGame`.
- Tests: `tests/cr/r613_008_nversion_readings.rs` (5 tests).

## Reference changes

Fixes #1–#5 in `src/engine.rs`, each with a test (`tests/rules.rs` ×3, `tests/rulings.rs` ×2);
README: reading 9, "Rulings not cited" (Volrath's Shapeshifter, Lignify), and a "Differential
harness (how to run)" section. The crate still depends only on `serde`/`serde_json`.

## The two possible ruling discrepancies

- **Lignify (2007-10-01), "such as the one on Verduran Enchantress"**: holds. Verduran
  Enchantress has only a triggered ability; the ruling's point (static abilities of the creature
  itself are overwritten) is right. Logged in `docs/RULING_DISCREPANCIES.md` under Misleading
  rulings (status open for review), noting Dauntless Dourbark (the same day's other Lignify
  ruling) and Verdeloth the Ancient as likely intended examples (inference; the 2007 release
  notes aren't on magic.wizards.com any more). The ruling stays cited
  (`tests/rulings/r_p209_layers.rs::lignify_turns_off_the_creatures_own_static_abilities`), no
  exemption; rulings-coverage shows it CITED.
- **Volrath's Shapeshifter (2004-10-04), "undefined characteristics ... uses the characteristic
  from its own card"**: not logged. 612.6 says the full text changes "the text that represents
  its name, mana cost, color indicator, power, and toughness" and is silent on a card with no
  mana cost; the ruling fills that gap rather than contradicting it, the engine follows it, and
  the user decided that reading on Nov 5 (`full-text-undefined-mana-cost`). All six of the
  card's rulings are CITED. Dating a rules change wasn't possible: the archived CR repository's
  file listing (GitHub API) answered 403, so its 2004 files couldn't be found; nothing suggests
  the ruling is outdated. The reference keeps its own reading (README), and the harness counts
  the difference under the register id.

## Nightly CI recommendation

Run (b) and (c) nightly; (a) weekly or before milestones.
- (c) is already in `cargo test` (seconds) and asserts zero unexplained disagreements and the
  exact set of explained readings.
- (b) `layers-diff --games 1000 --seed <date-derived> --jobs 2` takes about 2.5 minutes, is
  deterministic per seed (the agents and decks are seeded; no flakiness seen in 1,260 games), and
  exercises ~100,000 states per run. Signal: a non-zero "disagree" count or a new skip reason. It
  found reference bug #1 and harness gaps; on the engine side it now agrees completely, so its
  value is regression detection for layer changes.
- (a) needs the engine's whole test suite run with `MTG_LAYERS_SNAPSHOT` (a full test build,
  about 50 minutes here); its signal was the richest (most findings above), but it changes only
  when tests are added.
`layers-diff` exits with status 1 on an unexplained disagreement or a reference error, so a job
in ci-1's `.github/workflows/nightly.yml` (not added here; the workflows landed while this item
ran) can be: `cargo run --release -p mtg-tools -- layers-diff --stress --games 1000 --seed "$SEED"
--jobs 2 --quiet --dump target/layers-diff` with the dump directory uploaded as an artifact.
Remaining value is bounded by the skip rate (45% of (b) states); widening the reference's
vocabulary (P/T filters, max/min, domain) would raise coverage.

## Remaining gaps

- Skipped constructs (above), each a reason in the tool's output; notably named custom
  behaviors, "has all activated abilities of", P/T-dependent filters/values and per-affected-object
  atoms, which the reference's vocabulary can't express.
- Conditions given as constants are evaluated on the final characteristics; a condition whose
  truth changes during the computation is compared only approximately (#24).
- Static copy effects (`CopyOf`), as-enters copiable keyword/type changes, and copy exceptions
  other than P/T, name, colors, card types/subtypes/supertypes added, abilities and retained
  color are skipped.
- Player effects (613.10) aren't compared.
- `known.rs` recognizes the explained readings by heuristics on the state (documented in the
  file); a new disagreement of the same shape on the same object would be counted as explained.

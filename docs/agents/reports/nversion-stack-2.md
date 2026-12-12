# nversion-stack-2 — differential testing of targets and resolution against the clean-room reference

The engine's choice of targets, its resolution of spells and abilities with targets, its
changes of targets and its copies of spells (CR 115, 601.2c–d, 603.3d, 608.2b, 700.2a–b,
115.7, 707.10c, 707.10e; `stack.rs`, `target_rules.rs`, `copy.rs`, `copy_rules.rs` and the
modules they call) were compared with the clean-room reference `crates/mtg-stack-ref`
(nversion-stack-1) on (a) every announcement, resolution with targets, change of targets and
copy in the engine's test suite, (b) the reference's own test inputs rebuilt with real cards
(and the readings' cases), and (c) random games of target-heavy decks. Every disagreement was
triaged; the table below lists each with its class and evidence. Five engine bugs were found
and fixed (two by the harness, three while checking the reference's readings and the
harness's own disagreements), three reference bugs were written up for the clean-room agent
(`docs/agents/reports/nversion-stack-2-refbugs.md`), one difference is a decided reading, and
one provisional entry was registered for a reading both sides share.

## Harness

- **Export** (`crates/mtg-engine/src/stack_export.rs`, a new engine module; no dependency on
  the reference). Recording is off unless a thread asks for it (`stack_export::start`) or
  `MTG_STACK_SNAPSHOT=<dir>` is set for `TestGame`s (written when the `TestGame` is dropped,
  as the other exports; each record with one `record_file::write_record`). Hooks, all inert
  otherwise:
  - `Game::choose_modes_and_targets` (stack.rs; the old body is now
    `choose_modes_and_targets_inner`): `announced` once the modes and targets of a spell,
    activated or triggered ability are chosen, or couldn't be. Untargeted, non-modal
    announcements aren't recorded (nothing to compare);
  - `resolve_top` (stack.rs): `resolve_begin` / `resolve_end` around the resolution, and
    `rechecked` in `resolve_spell` and `resolve_ability` right after `recheck_targets`
    (608.2b): which targets the engine kept, whether it resolved (its `SpellResolved` /
    `AbilityResolved` event), and the resolution's events (damage, zone changes, counters);
  - `target_rules::change_targets_among` (the old body is now `change_targets_among_inner`):
    `change_begin` (whether each target was legal before, and the new targets offered for
    each position: `legal_target_candidates` without the original and the object itself,
    narrowed to the forced ones), `change_attempt` (the final set the player chose, before
    115.7e's check) and `change_end` (whether it changed, the targets now); `copy::copy_spell`
    marks the change of a copy's new targets (707.10c) with `CopyScope`;
  - `copy_rules::copy_with_target` (707.10e): the engine's verdict for each object or player
    offered as the copy's target, and whether the copy was made.
  - Visibility and one refactor without behaviour change: `Game::is_legal_target`'s
    description part is now `target_description_matches` (pub(crate)), which the export
    uses to tag the objects a slot describes; `target_zones`, `filter_allows_permanent` and
    `mentions_target` are `pub(crate)`.

  A record holds the board in the reference's vocabulary: players (life, in the game,
  hexproof, shroud, protection), the objects on the battlefield, on the stack and in
  graveyards plus every object the record names (as last known when it has left: `exists`
  false), each with its types, subtypes, colors, power, toughness, mana value, shroud,
  hexproof, "hexproof from", protection, "can't be the target of" bans, ward, and, on the
  stack, its kind and controller; the item (spell, activated or triggered ability) with its
  controller, source, copy flag, modes (count, minimum, maximum) and target slots (one per
  instance of "target", flattened over the modes: filter, count, mode, "only if" condition,
  "another target", "for each opponent", relation, divided amount). **Filters are tags**: the
  engine evaluates each slot's description (kind, zone and filter) and the objects it
  describes get a tag (`s<slot>`), which the reference's slot names as a subtype; "any
  target" and the player kinds ("player", "opponent") are the reference's own. Qualities
  (protection, "hexproof from", bans) are translated to the reference's (a color,
  monocolored, a card type, everything); one the vocabulary can't express, and the
  restrictions that depend on who controls the spell or what kind of ability it is, are
  evaluated by the export against the record's spell or ability and given as "everything"
  when they apply (`pre`). A "for each opponent ... that player controls" slot's tag is
  evaluated for each player, and the reference's filter adds "controlled by the instance's
  player" (the export checks the description implies it).
- **Comparison** (`crates/mtg-tools/src/stack_diff/`, `mtg-tools stack-diff`): `model.rs`
  builds the reference's `Game` from a record (objects, stack items, tags as subtypes, the
  item's `SpellDef` with its slots and no instructions); `mod.rs` checks, per record kind:
  - *announce*: **candidates** (each instance's legal targets, the engine's
    `legal_target_candidates` against the reference's `candidates` on a temporary item);
    **modes** (the modes with a legal choice, mode by mode, CR 700.2a: the engine's
    `targets_possible` per mode against the reference's `has_legal_choice` with that mode);
    **targets possible** (non-modal, without slots required only if a cost is paid: the
    engine's `targets_possible`, which casting and activating ask first, against
    `has_legal_choice`); **announcement** (the engine's modes, targets and division,
    replayed as the reference's `Announcement` through `cast`, `activate` or `trigger`, must
    be legal); **no legal choice** (an announcement the engine found impossible, with no
    legal choice by its own check either: the reference must have none — `has_legal_choice`,
    or `has_any_legal_choice` for a modal one);
  - *resolve*: **legal on resolution** (the engine's kept targets against `legal_now`, per
    instance and position) and **resolved** (against the reference's `resolve`: resolved
    or `DidNotResolve`);
  - *change*: **legal before the change**, **new targets offered** (per position, against
    `candidates` without the original target, narrowed to the forced ones), and the
    **change outcome**: a change the engine made is one of the reference's options
    (`new_target_options`, with "change the target(s)" every position changed — 115.7a —,
    "change a target" one position, forced targets only); a final set the engine refused
    isn't one; with nothing offered, the reference has no option either;
  - *copy_target*: each target's verdict against `copy_with_target`, and whether the copy
    was made.
  `known.rs` counts apart the disagreements a registered reading or a written-up reference
  bug explains, re-deriving what the explanation predicts (doctored-record tests show each is
  matched narrowly). `games.rs`: (c), each game on a thread of its own under `game_guard`
  (per-game wall-clock timeout, HANG reporting). `scenarios.rs`: (b), also a `cargo test`
  (`stack_diff::scenarios::tests::scenarios_agree`, about 1 s after card loading, asserting no
  error or unexplained disagreement, no skip but untargeted announcements, and exactly the
  explained ones). `--snapshots` compares each record under `record_guard` (a panic is an
  error of the run; `record_guard`'s test now covers stack-diff too).

```sh
cargo run --release -p mtg-tools -- stack-diff --scenarios
cargo run --release -p mtg-tools -- stack-diff --games 1000 --seed 1000 --jobs 2
MTG_STACK_SNAPSHOT=$PWD/target/stacksnap cargo test --workspace
cargo run --release -p mtg-tools -- stack-diff --snapshots target/stacksnap   # then rm -rf target/stacksnap
# --show N, --dump DIR, --record FILE (re-run a dumped record), --show-known, --quiet,
# --write-records FILE (scenarios: every record), --game-timeout SECS
```

**Cost of the export.** Off, each announcement, resolution and change of targets reads one
thread-local `RefCell` (`try_borrow`) and a `OnceLock` for the variable, and nothing is
computed (`resolve_begin` returns `None`, the other hooks return at once); the refactor of
`is_legal_target` is a function split. The whole test suite (36,290 tests, no compilation)
took 6 m 15 s with recording off and 6 m 30 s with `MTG_STACK_SNAPSHOT` set (+4%; 76,636
records, 404 MB: delete them afterwards). Comparing those records takes 4.4 s; the 1,000
random games of (c), recording and comparing 12,888 records, 55 s with 2 jobs; the scenarios
0.7 s. (No second checkout was built to time the engine without the hooks; the per-hook
cost when off is the two reads above.)

## Records compared and skipped

Final runs (with every fix; "agree" counts records whose only differences a registered
reading or a written-up reference bug explains):

| Source | Records (announce / resolve / change / copy target) | Compared | Checks | Agree | Explained | Unexplained | Skipped |
|---|---:|---:|---:|---:|---:|---:|---:|
| (a) engine tests (`MTG_STACK_SNAPSHOT` set for `cargo test --workspace`: 36,290 tests passing with recording on, 6 m 30 s; 404 MB; compared in 4.4 s) | 76,636 (40,797 / 35,221 / 543 / 75) | 73,919 | 191,016 | 73,919 | 10 (`dependent-target-checked-against-an-illegal-target` 2, reference bug 1: 4, reference bug 2: 2, reference bug 3: 2) | 0 | 2,717 |
| (b) scenarios (77 boards, 228 records) | 228 (112 / 100 / 15 / 1) | 227 | 609 | 227 | 5 (the entry 1, reference bug 1: 2, bug 2: 1, bug 3: 1) | 0 | 1 |
| (c) 1,000 random games (seeds 1000–1999, 2 jobs, 55 s; target-heavy pool of 2,127 cards) | 12,888 (8,209 / 4,590 / 82 / 7) | 11,096 | 34,360 | 11,096 | 7 (reference bug 1) | 0 | 1,792 |

Checks by kind, (a) / (b) / (c): candidates 42,690 / 139 / 12,185; announcement 38,193 / 104
/ 6,072; targets possible 37,220 / 98 / 2,967; legal on resolution 34,382 / 100 / 4,246;
resolved 34,379 / 100 / 4,246; modes 1,619 / 10 / 3,724; no legal choice 755 / 7 / 694;
change outcome and legal before the change 518 / 15 / 77; new targets offered 599 / 19 / 58;
copy target legal 74 / 1 / 7; copy made 69 / 1 / 7.

Skip reasons (a record is counted under the first construct that stops it), (a), 2,717:
targets chosen at random 509 (announce 450, resolve 59), modes chosen by another player, at
random or by history 234, a relation among targets other than "controlled by different
players" and "share a card type" 427 (SameOwner 241, SameController 49, TotalAtMost 41,
ShareCreatureType 27, DifferentManaValues 18, OnePerCardType 17, SharePermanentType 14,
ShareNoCreatureType 10, EqualToughness 8, DifferentNames 2), modal spells with no target slot
298, targets chosen by another player 195, mutate 185, team games 151, the same mode chosen
more than once 143, bestow 137, targets in exile 104, range of influence 83, "for each
player" of another kind than opponents 64, player filters outside the vocabulary 59, targets
related to another slot's 36, "each mode must target a different player" 28, "distribute up
to N" 14, "must be chosen as a target" effects 11, "change any targets" (115.7c) 10, an
ability activated by another player than its source's controller 9, the same mode chosen more
than once in a change 6, a target described by another target (change) 4, and fewer than 4
each for the rest (the tool lists them all). (c), 1,792: modal spells with no target slot
687, SameOwner relations 576, modes chosen at random or by history 299, and fewer for the
rest. Checks not made inside compared records: "division announced after the costs" (a 18,
b 3, c 4: the division of an amount the costs set isn't announced yet when the targets are
recorded), "still resolves if its target becomes illegal" (a 3, Gilded Drake).
No record of any source hit an error; no record's export panicked. (These runs are from
before the merge of cr-update-2026-11; after it, the scenarios and 300 random games (seeds
1000–1299) were run again: no unexplained disagreement, the scenarios' explained records the same.)

Earlier rounds: the first snapshot of the test suite had 37 disagreeing records of 73,999
compared (#1, #2, #6–#14), the first 1,000 random games 5 (#5), the final test-suite run 3
(#15); the first 60 random games 1 (#6).

## Disagreements

Classes: (i) engine bug, (ii) reference bug, (iii) a reading where the two differ, (iv)
harness or translation limit.

| # | Board (first seen) | Check | Class | Evidence and resolution |
|---|---|---|---|---|
| 1 | Endless Detour (a: `c4_zone_phrases::endless_detour_*`, `r_p084_misc::*`) | candidates | i | The engine offered Endless Detour as its own target ("target spell, nonland permanent, or card in a graveyard": an object filter whose zones include the stack; `legal_target_candidates` excluded the spell itself only for the spell target kinds). CR 115.5: "A spell or ability on the stack is an illegal target for itself." Fixed in `Game::is_legal_target` (an object on the stack is never a legal target for itself, also on resolution and when targets change); test `tests/cr/r115_005_spell_not_its_own_target.rs` (fails without the fix). |
| 2 | Bumi, King of Three Trials with no Lesson, the answer "mode 0" (a: `iteration_modal_turn_order::bumi_chooses_up_to_x_modes_where_x_counts_lessons`) | announcement | i | "Choose up to X" with X = 0: the answer was invalid and the fallback took `min.max(1)` modes, ignoring the maximum, so Bumi got three counters with no Lesson. CR 700.2b: "If no mode is chosen, the ability is removed from the stack." (Bumi's rulings, 2025-10-02, don't address X = 0.) Fixed: the fallback takes at least one mode only up to the maximum; test `tests/cr/r700_002b_up_to_zero_modes.rs` (fails without the fix). The engine's own test asked only the maximum offered. |
| 3 | Fork on Giant Growth with Paladin en-Vec (found checking reading 11; scenario "Fork's red copy can't target a creature with protection from red") | (none: the export showed the engine's state) | i | The copy's exceptions ("except that the copy is red", `Effect::CopySpellExcept`) were added after `copy_spell` had asked for the copy's new targets, so the copy chose them as a green spell and Paladin en-Vec (protection from black and from red) was offered. CR 707.9b: "Some copy effects modify a characteristic as part of the copying process. The final set of values for that characteristic becomes part of the copiable values of the copy."; 707.10c: "Once the player has decided what the copy’s targets will be, the copy is put onto the stack with those targets."; CR 707.10's Fork example. Fixed: `copy::copy_spell_except` makes the exceptions as the copy is created, before its new targets (copies an effect adds, Twinning Staff's, still get them afterwards); test `tests/cr/r707_010c_copy_exceptions_before_new_targets.rs` (fails without the fix). The harness agreed with the engine here, since both saw the copy's characteristics as the engine had them: a timing bug of this kind is outside what it can see. |
| 4 | Meteor Swarm with X = 9 and nine creatures (a: `r_p009_divide::division_is_chosen_as_the_spell_is_cast`, `roundtrip_tail_3::never_more_targets_than_the_damage_divided`) | no legal choice, then targets possible | ii (and i) | The reference's `has_legal_choice` returned the nine creatures although no division of 8 gives each at least 1 (601.2d; Meteor Swarm's ruling of 2021-07-23: "Each target must be assigned at least 1 damage. Because there is a maximum of eight targets, X can't be greater than 8."): reference bug 2. The new "targets possible" check then showed the engine's `targets_possible` had the same gap (it said yes, and the casting was reversed later; the X values offered went up to the number of creatures): fixed in `each_slot_possible` for a fixed divided amount; test `roundtrip_tail_3::x_greater_than_the_damage_divided_isnt_offered` (cites the ruling; fails without the fix). Reference bug 2 stays counted apart. |
| 5 | Band Together and Tandem Takedown with one creature that could be both targets (c: seeds 1091, 1324, 1845) | no legal choice | i | "Up to two target creatures you control ... another target creature": the engine offered the only creature for the first instance, the random agent took it, and the second instance had no legal target, so the casting was reversed though a legal choice existed (none for the first, the creature as the other). `choose_targets_for` dropped such candidates only for single-target instances; a candidate whose choice alone leaves a later "another target" instance too few choices is never part of a legal set (more targets only exclude more), so the narrowing now applies to every instance (CR 115.3, 601.2c). Test `tests/cr/r115_003_another_target_after_up_to_two.rs` (fails without the fix). The harness now compares the engine's own `targets_possible` check instead and leaves "no legal announcement after the player's choices" uncompared (734.1: the player redoes it). |
| 6 | Sawblade Slinger and Ravager Wurm: "choose up to one" triggers with no mode chosen (a: `planeswalkers_modal_headers::choose_up_to_one_allows_choosing_no_mode`, `r_p135_fights::ravager_wurm_may_choose_neither_mode`; c: 7 records; Bumi after #2) | no legal choice | ii | The engine removes the trigger (700.2b: "If no mode is chosen, the ability is removed from the stack."; 603.3c the same; Ravager Wurm's ruling, 2019-01-25: "You may choose neither mode for Ravager Wurm's triggered ability. In this case, the ability is removed from the stack with no effect."); the reference's `has_any_legal_choice` counts the combination of no mode as a legal choice and `trigger` keeps the ability with no mode. Reference bug 1. |
| 7 | Dennick, Pious Apprentice and Raise Dead / Rotten Reunion (a: `statics_players::cards_in_graveyards_cant_be_the_targets_of_spells_or_abilities`, `r_p128_from_graveyard::dennick_stops_only_targeting_cards_in_graveyards`) | candidates, no legal choice | ii | Oracle text: "Cards in graveyards can't be the targets of spells or abilities."; ruling (2021-09-24): "The second ability of Dennick, Pious Apprentice affects only spells and abilities that actually target cards in graveyards. ..." The engine applies it; the reference's `can_be_targeted_by` ignores bans on objects off the battlefield (its reading 10). 113.6 is about where an object's own abilities function, not about what a permanent's ability affects. Reference bug 3. |
| 8 | Run Away Together (a: `illegal_anchor_targets::run_away_together_compares_the_other_creature_with_an_illegal_one`); Chaos Mutation (scenario, test added) | legal on resolution, resolved | iii (decided) | "Controlled by different players" with one target gone and the other now controlled by its last controller: the engine compares the gone target by its last known information (both illegal, the spell doesn't resolve); the reference ignores a target that left its zone (its reading 1). Decided `dependent-target-checked-against-an-illegal-target` (Run Away Together's ruling, 2022-06-10: "If the illegal target has left the battlefield, use its last known information."). Counted apart by `known.rs` (re-derives the reference's legality with the gone target's last known controller or types); test `tests/rulings/chaos_mutation_relation_lki.rs` cites the entry. |
| 9 | Tolarian Contempt (a, first run) | candidates | iv | "For each opponent ... that player controls": the tag was the same for every opponent; the reference's filter now also asks that the object be controlled by the instance's player. |
| 10 | Captain's Maneuver, Lava Axe, Extractor Demon, Blood Artist, Instant Diminish, Time Warp in range-of-influence and Grand Melee games (a) | candidates | iv | Limited range of influence (CR 801) isn't modelled: the export now skips a record when a player or object is outside the controller's range. |
| 11 | Nyxborn Rollicker, Leafcrown Dryad, Gnarled Scarhide bestowed with an illegal target (a) | resolved | iv | Bestow (702.103e: resolves as a creature) isn't modelled (README); skipped, as mutate (the 90 "targets without a slot" of the first run). |
| 12 | Gilded Drake (a: `m_gilded_drake::still_resolves_and_is_sacrificed_if_its_target_becomes_illegal`, `r_p196_exchanges::gilded_drake_is_sacrificed_if_the_creature_is_gone`) | resolved | iv | Oracle text: "This ability still resolves if its target becomes illegal." (an exception to 608.2b the reference has no vocabulary for). "Resolved" isn't compared for such abilities (`resolves_despite`); their targets' legality is. |
| 13 | Mizzium Meddler on Mutiny; Daring Thief's exchange changed (a: `r_p016_change_target::meddler_wont_change_a_target_if_that_makes_another_target_illegal`, `r_p196_exchanges::changing_the_targets_of_daring_thiefs_ability_keeps_the_set_legal`) | change refused, change made | iv | A slot described by another slot's target ("another target creature that player controls", "that shares a card type with it"): its tag is evaluated for the targets chosen, so a change that moves the other target can't be judged. Change and copy records with such a slot are skipped; their announcements and resolutions, where the tags fit the chosen targets, are compared. |
| 14 | Beamsplitter Mage copying Brute Force made green by Blind Seer (a: `r_p029_triggers::beamsplitter_mage_s_copy_isnt_created_if_it_cant_target_the_chosen_creature`) | copy made | iv | The copy has the copiable values (red), not the effect on the original (green), so it can't target Paladin en-Vec (decided `copy-target-legality-original-or-copy`, Beamsplitter Mage's ruling); the reference copies the original's current characteristics (no layers). Skipped when the original's colors or types differ from its copiable values. |
| 15 | Brave the Wilds and Urborg Repossession (a, final run) | targets possible | iv | The engine's `targets_possible` treats a slot required only if a cost is paid (bargain, kicker) as optional, since it runs before that is announced; not compared for such spells (their candidates and announcements are). |

## The reference README's readings

Each of the 22 numbered readings of `crates/mtg-stack-ref/README.md`, against the engine.

1. **Requirements among targets checked again on resolution** — differs where a target of
   a relation has left its zone: decided `dependent-target-checked-against-an-illegal-target`
   (the engine compares it by its last known information; #8; test
   `tests/rulings/chaos_mutation_relation_lki.rs`, scenario "Chaos Mutation: one target
   gone"). Otherwise agree: "share a card type" and "controlled by different players"
   failing make every target of the instance illegal (`target_groups::holds_on_resolution`,
   `recheck_targets` clears them); the same target twice for one instance and "another
   target" can't be broken between announcement and resolution in the engine (a change's
   final set is checked by `legal_at`, 115.7e; a 707.10e copy, reading 6, never has two
   targets in one instance), so `recheck_targets` not checking them again agrees in effect.
   Harness: 34,382 resolution records' legality compared.
2. **"Any number" of targets for a divided amount may be zero** — agree: Fiery Justice with
   no damage targets and Fire Covenant with X = 3 and no targets are announced and compared
   (scenarios); with targets, each gets at least 1 (`choose_divisions`; the engine's
   `targets_possible` now applies it to a fixed amount too, #4).
3. **A copy's new targets follow 115.7d** — agree: `copy::copy_spell` changes the copy's
   targets with `TargetChange::ChooseNew`, whose final check keeps every unchanged legal
   target legal (`change_targets_among_inner`); scenarios "Twincast an Electrolyze",
   "Redirect Arc Trail's first target onto its second" (the illegal final set refused on
   both sides) and the copy records of (a).
4. **A copy's targets "become the target" as it's put on the stack** — agree:
   `copy::announce_unchanged_targets`; test
   `tests/cr/r707_audit_review.rs::a_ward_creature_becomes_the_target_of_a_copy_once_whether_or_not_the_target_changed`.
5. **"Becomes the target" triggers once per spell or ability per object; after a change,
   only the changed targets** — agree: `choose_modes_and_targets` emits `BecameTarget` once
   per entity, `change_targets_among_inner` only for the changed ones; tests
   `r_p144_triggers` (Tectonic Giant's ruling) and
   `r_p016_change_target::the_new_target_becomes_targeted_and_triggers_becomes_the_target_abilities`.
6. **707.10e sets every target to the one object** — agree in effect:
   `copy_rules::copy_with_target` checks the object for each instance of "target"
   (`legal_for_each_target`) and sets every target to it; 74 copy-target verdicts compared in
   (a). The reading's repeated positions within one instance can't arise with real cards:
   every 707.10e card (Beamsplitter Mage, Ivy, Gleeful Spellthief, Frontline Heroism,
   Exterminator Magmarch, Zevlor, Feather) copies a spell that "targets only" a single
   object, so no instance has two targets.
7. **"Change the target(s)" (115.7a): every target to another legal one, or nothing** —
   agree: `TargetChange::All` (no position may keep its target; a permutation is allowed;
   115.7e's final check); change records (Deflection, Willbender, Bolt Bend, Misdirection)
   compared, test `tests/cr/r115_targets.rs::change_the_target_moves_each_target_to_another_legal_target_or_none`.
8. **Spellskite's change is mandatory when possible** — agree: `TargetChange::One` with the
   forced target isn't optional (`ask_new`), a target that already is Spellskite has no
   alternative; scenario "Spellskite changes a target to itself", test
   `r115_targets::change_a_target_changes_only_one_of_them`.
9. **Decision defaults** — the reference's own (which option `Policy::First` takes); nothing
   in the engine to compare: the harness compares option sets and replays the engine's
   choices.
10. **Hexproof, shroud, protection and bans only on permanents and players** — differs for
    "can't be the target" abilities that apply to cards in graveyards (Dennick): reference
    bug 3 (#7). Otherwise agree: `object_untargetable` reads hexproof, shroud and protection
    only on the battlefield; on resolution they're checked against the spell's controller
    as it is then (resolution records; scenario "Hexproof gained ... after targeting").
11. **Qualities are the spell's own or the ability's source's (last known)** — agree in
    rule (`object_untargetable`, `protected_from` and `quality_stops` read
    `ability_source_of`); checking Fork's recolored copy found engine bug #3 (fixed).
12. **"Opponent" is any other player** — agree without teams (two-player and Free-for-All
    records); team games are skipped (the engine's opponents exclude teammates, CR 805).
13. **Information about an illegal target fails** — agree by the engine's tests (effects
    aren't compared by the harness): `r_p153_targets::orims_thunder_with_an_illegal_target`
    (Orim's Thunder's ruling), `r608_002h_audit_lki` (Swords to Plowshares' last known
    power).
14. **"Destroy target A and target B" destroys each legal target once** — agree:
    `r608_examples::plague_spores_still_destroys_a_creature_land_turned_black_as_its_target_land`.
15. **An exchange needs both targets legal; same controller, nothing** — agree:
    `r_p196_exchanges::two_target_exchange_spells_dont_exchange_with_an_illegal_target`,
    `role_reversal_between_one_players_permanents_does_nothing`.
16. **Fireball's even division per legal target** — agree: `tests/cards/fireball.rs` (its
    three rulings: rounding down, "only targets that are still legal", none dealt with more
    targets than X).
17. **A trigger with no legal choice is removed; a modal one when no mode could be chosen**
    — the engine follows 700.2b (removed whenever no mode is chosen); the reference keeps a
    "choose up to" trigger with no mode: reference bug 1 (#6). Engine bug #2 (Bumi's
    fallback) was found on the same check.
18. **"Targets only" needs the single target there now** — agree
    (`target_rules::stack_targets_match`, `TargetsFilter::Only` with `still_there`); engine
    untested for a target that left: test added,
    `tests/cr/r115_009c_only_target_left_its_zone.rs`.
19. **A spell copy is its own source; an ability copy keeps its source; copies cease to
    exist** — agree: `tests/cr/r707_copying_spells.rs` (707.10a, 707.10b).
20. **Mode legality mode by mode** — agree: the harness's "modes" check (1,619 records in
    (a), 3,700 in (c)).
21. **Losing 0 life is no event** — agree (`Game::lose_life` returns at 0), but no rule says
    it and the engine had it unregistered: provisional `losing-zero-life-is-no-event`; test
    `tests/cr/r119_003_losing_zero_life.rs` (Exsanguinate with X = 0).
22. **A copy keeps the players its "for each opponent" instances were bound to** — agree: the
    engine copies `target_players` and checks a changed target against that player
    (`ctx_at`); scenario "Twincast a Blatant Thievery" (the copy's controller is the bound
    player; its new target, a creature of that player, offered and compared).

## Register entries

New:

- `losing-zero-life-is-no-event` (interpretation, provisional,
  `docs/interpretations/players-multiplayer.md`): losing 0 life is no life-loss event, as
  gaining 0 life (119.9, 119.10) and dealing 0 damage (120.8) aren't. Rules quoted: 119.3,
  119.9, 119.10, 120.8; Exsanguinate's only ruling (2011-01-01) quoted. Alternative: an event
  of 0 (119.3). Pinned by `tests/cr/r119_003_losing_zero_life.rs`. Index regenerated.

Cited (unchanged): `dependent-target-checked-against-an-illegal-target` (decided; #8,
reading 1; `known.rs` counts its records apart; new test on Chaos Mutation),
`copy-target-legality-original-or-copy` (decided; #14).

## Engine changes

- `stack.rs`: `is_legal_target` refuses the spell or ability on the stack itself as its own
  target (#1, CR 115.5); the modal fallback takes at least one mode only up to the maximum
  (#2, 700.2b); `each_slot_possible` refuses more targets than a fixed divided amount (#4,
  601.2d); `choose_targets_for` drops a candidate that leaves a later "another target"
  instance too few choices for every instance, not only single-target ones (#5, 115.3,
  601.2c). Export hooks: `choose_modes_and_targets` (the body moved to
  `choose_modes_and_targets_inner`), `resolve_top`, `resolve_spell`, `resolve_ability`;
  `target_description_matches` split out of `is_legal_target` (no behaviour change);
  `target_zones`, `filter_allows_permanent`, `mentions_target` `pub(crate)`.
- `copy.rs`, `resolve.rs`: `copy::copy_spell_except` makes a copy's exceptions before its
  new targets are chosen; `Effect::CopySpellExcept` uses it (#3, 707.9b, 707.10c).
  `copy_spell` marks the change of a copy's targets for the export (`CopyScope`).
- `target_rules.rs`: export hooks around `change_targets_among` (body moved to
  `change_targets_among_inner`; `export_change_begin` computes the offered targets with the
  module's own helpers) and before 115.7e's final check.
- `copy_rules.rs`: export hooks in `copy_with_target`.
- New module `stack_export.rs`; `Drop for TestGame` calls `stack_export::snapshot_test_game`.
- Tests: `tests/cr/r115_005_spell_not_its_own_target.rs`, `tests/cr/r700_002b_up_to_zero_modes.rs`,
  `tests/cr/r707_010c_copy_exceptions_before_new_targets.rs`,
  `tests/cr/r115_003_another_target_after_up_to_two.rs`,
  `tests/cards/roundtrip_tail_3.rs::x_greater_than_the_damage_divided_isnt_offered` (each
  fails with its fix reverted); `tests/rulings/chaos_mutation_relation_lki.rs` (reading 1,
  cites the decided entry), `tests/cr/r115_009c_only_target_left_its_zone.rs` (reading 18),
  `tests/cr/r119_003_losing_zero_life.rs` (reading 21, the new provisional entry).
- Re-sweep of the cards the fixes touch (`target/stack2-resweep-names.txt`: Endless Detour,
  Bumi, King of Three Trials, Sawblade Slinger, Ravager Wurm, Fork, Double Major, Storm of
  Saruman, Donal, Herald of Wings, Tawnos, the Toymaker, The Sixth Doctor, Jackal, Genius
  Geneticist, Iron Man, Bleeding Edge, The Clone Saga, Meteor Swarm, Band Together, Tandem
  Takedown, Arc Trail, Decimate, Fiery Justice, Electrolyze; Seasonal Sequels isn't in the
  pool): `mtg-sim --every-card --threads 2 --names`: 20 cards, 40 games, all cast, 12 of 13
  abilities used (Storm of Saruman's "becomes the target" trigger never triggered), 0
  failures. Tier files not regenerated.
- Tools: `crates/mtg-tools/src/stack_diff/` (`mod.rs`, `model.rs`, `known.rs`, `games.rs`,
  `scenarios.rs`), `stack-diff` in `main.rs`, `mtg-stack-ref` a dependency of mtg-tools,
  stack-diff in `record_guard`'s test.

## Reference bugs

Three, written up for the clean-room agent in
`docs/agents/reports/nversion-stack-2-refbugs.md` (CR, rulings and Oracle text only, with
the reference's observed output): (1) a modal triggered ability with no mode chosen stays on
the stack (700.2b, 603.3c; Ravager Wurm's ruling); (2) `has_legal_choice` ignores 601.2d's
"at least one each" (Meteor Swarm's ruling); (3) "can't be the target" abilities on cards
in graveyards are ignored (Dennick, Pious Apprentice). No reference code was changed; the
harness counts each apart (`known.rs`) until the fix lands, after which its `known.rs`
entry and the scenario test's expected counts should be removed.

## CI recommendation

Run (b) and (c) nightly, (a) weekly or before milestones (as for the other diffs; nothing in
the workflows was changed).
- (b) is in `cargo test` (`stack_diff::scenarios::tests::scenarios_agree`, under a second)
  and asserts zero unexplained disagreements and exactly the explained ones.
- (c) `stack-diff --scenarios --games 1000 --seed <run number × 1,000,000> --jobs 2
  --game-timeout 300 --quiet --dump target/stack-diff`: about 1 minute after the build here
  (12,888 records, 34,000 checks), deterministic per seed, each game under the game guard;
  exits 1 on an unexplained disagreement or an error (a panic of the engine, the export or
  the comparison, or a HANG). It found #5 and #6; the summary prints `--games 1 --seed N`
  and `--record FILE` reproductions.
- (a) costs a `cargo test --workspace` with `MTG_STACK_SNAPSHOT` set (+4%, about 400 MB of
  records: delete them afterwards) and 5 s to compare.
When the clean-room fixes of the three reference bugs land, remove their `known.rs` entries
and the scenario test's expected counts, so a reappearance fails.

## Remaining gaps

- **Effects aren't compared.** Resolution records carry the engine's events (damage, zone
  changes, countering), but the reference's instructions (`Instr`) aren't derived from the
  engine's effects, so "which instructions acted on what" (readings 13–16) is checked by the
  engine's own tests, not by the harness. A translation of the simple effects of the
  reference's own cards (damage, destroy, exile, bounce, counter, pump) would be the next
  step.
- **State the export reads as the engine has it.** Tags and characteristics come from the
  engine's state at the hook, so a bug in what that state is (#3, Fork's copy still green
  when its targets were chosen) agrees on both sides; #3 was found by checking reading 11 by
  hand.
- **Filters are the engine's.** Which objects a slot describes is the engine's own
  evaluation (tags), so the comparison is about hexproof, shroud, protection, bans, "any
  target", players, counts, relations, divisions, changes and copies, not about filter
  matching (which the engine's card tests cover).
- **Ward and "becomes the target" triggers** aren't compared (the records don't name the
  triggers that fired); readings 4–5 rest on the engine's tests.
- Constructs skipped (largest in (a)): random targets, modes chosen by another player or at
  random, relations other than "different controllers" and "share a card type" (427), targets
  chosen by another player, mutate, bestow, team games, repeated modes, targets in exile,
  range of influence; "change any targets" (115.7c); changes and copies of spells whose
  slots are described by another target.
- The engine's `targets_possible` isn't compared for slots required only if a cost is paid
  (#15): it treats them as optional by design.
- (c) is two-player only; multiplayer free-for-all appears only in (a).
- A triggered ability whose controller's choice for one instance leaves a later "another
  target" instance without a legal target is removed (603.3d) though a legal choice existed;
  #5's narrowing removes every single target that causes it, but a set of several targets
  each fine alone can still do it (no card found where it matters).
- Tier files weren't regenerated (no fresh structure log).

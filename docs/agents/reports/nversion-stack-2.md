# nversion-stack-2 — differential testing of targets and resolution against the clean-room reference

The engine's choice of targets, its resolution of spells and abilities with targets, its
changes of targets and its copies of spells (CR 115, 601.2c–d, 603.3d, 608.2b, 700.2a–b,
115.7, 707.10c, 707.10e; `stack.rs`, `target_rules.rs`, `copy.rs`, `copy_rules.rs` and the
modules they call) were compared with the clean-room reference `crates/mtg-stack-ref`
(nversion-stack-1) on (a) every announcement, resolution with targets, change of targets and
copy in the engine's test suite, (b) the reference's own test inputs rebuilt with real cards
(and the readings' cases), and (c) random games of target-heavy decks. Every disagreement was
triaged; the table below lists each with its class and evidence. Seven engine bugs were found
and fixed: five by the implementer (two by the harness, three while checking the reference's
readings and the harness's own disagreements) and two by the review (#16: "can't be the
target" abilities about permanents reached cards in graveyards, which the harness's
explanation of a reference bug would have hidden; #17: Twinning Staff's added copies of a
Fork still chose their new targets before the copy's exceptions). Three reference bugs were
written up for the clean-room agent (`docs/agents/reports/nversion-stack-2-refbugs.md`) and
fixed there (commit 1f21c7a0, reviewed below: correct); the harness now expresses their
constructs and they agree. One difference is a decided reading, and one provisional entry
was registered for a reading both sides share. The review's section is at the end.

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
  `known.rs` counts apart the disagreements a registered reading explains (the decided
  `dependent-target-checked-against-an-illegal-target`; until the clean-room fixes landed,
  the three written-up reference bugs too), re-deriving what the explanation predicts
  (doctored-record tests show it's matched narrowly). `games.rs`: (c), each game on a thread of its own under `game_guard`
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

**Review changes to the harness** (Dec 12):
- The export records the modes the engine chose for a modal spell or ability
  (`stack_export::modes_picked`, called by `choose_modes_and_targets` once they're chosen,
  before the targets; `picked_modes` in the record). A modal triggered ability whose
  controller chose no mode is compared as such, **no mode chosen**: the reference's `trigger`
  with no mode must remove it from the stack (CR 700.2b). Any other failed announcement must
  have no legal choice in the reference, as before. (The explanation of reference bug 1
  counted every "no legal choice" disagreement of a "choose up to" trigger apart, which would
  also have hidden an engine removing such a trigger after a mode with legal targets was
  chosen.)
- A permanent's "can't be the target" ability about the objects in another zone (Dennick,
  Ground Seal) is the reference's `ZoneBan` on that permanent (`zone_bans`), as its fix
  models it; one restricting only some of the zone's objects (Tomik's land cards), or coming
  from an object off the battlefield or from an effect, is skipped with a named reason. (The
  explanation of reference bug 3 counted apart every difference made of a card off the
  battlefield carrying a ban, the bans the export computed with the engine's zone-blind
  match, so it would have hidden engine bug #16.)
- A relation among one instance's targets on a slot of a single target ("target card from
  an opponent's graveyard" is one opponent's, `SameOwner`) says nothing; such slots are
  compared without it instead of skipped.
- The announcement of an ability activated by another player than its source's controller
  was skipped after its candidates, modes and possible targets had been compared, which
  dropped their results; now only the replay of its announcement is left out (counted
  among the checks not made).
- An amount to divide that a cost sets (Captain America, First Avenger's "that Equipment's
  mana value") was exported as 0 at announcement, before the costs are paid; with the
  reference's fix 2 its "targets possible" disagreed (5 records of (a), all Captain
  America's tests). It isn't known then (decided `division-after-cost-amount`: divided once
  the costs are paid), so the slot is exported with no amount (`divided_after_costs`), as
  the engine's own check treats it.
- `known.rs` keeps only the decided reading; new unit tests:
  `known::tests::graveyard_bans_are_zone_bans_of_the_permanent` (the Dennick record carries
  the zone ban and agrees; without it, it doesn't) and `known::doctored::no_mode_chosen_is_checked`
  (Ravager Wurm's record agrees; the same record for a "choose one" trigger doesn't).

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

Final runs, with the review's binaries (every fix, the reference's clean-room fixes of
1f21c7a0, the review's harness changes; "agree" counts records whose only differences a
registered reading explains):

| Source | Records (announce / resolve / change / copy target) | Compared | Checks | Agree | Explained | Unexplained | Skipped |
|---|---:|---:|---:|---:|---:|---:|---:|
| (a) engine tests (`MTG_STACK_SNAPSHOT` set for `cargo test --workspace --no-fail-fast`: 36,326 tests passing with recording on, about 7 minutes; 422 MB, deleted after; compared in 5.2 s) | 76,682 (40,825 / 35,238 / 544 / 75) | 74,094 | 191,465 | 74,094 | 2 (`dependent-target-checked-against-an-illegal-target`) | 0 | 2,588 |
| (b) scenarios (77 boards; 0.6 s) | 228 (112 / 100 / 15 / 1) | 227 | 609 | 227 | 1 (the same entry) | 0 | 1 |
| (c) 1,000 random games (seeds 1000–1999, 2 jobs, 55 s; target-heavy pool of 2,127 cards) | 12,893 (8,213 / 4,591 / 82 / 7) | 11,363 | 35,073 | 11,363 | 0 | 0 | 1,530 |

Checks by kind, (a) / (b) / (c): candidates 42,797 / 139 / 12,374; announcement 38,274 / 104
/ 6,201; targets possible 37,312 / 98 / 3,135; legal on resolution 34,459 / 100 / 4,344;
resolved 34,456 / 100 / 4,344; modes 1,624 / 10 / 3,725; no legal choice 758 / 5 / 717; no
mode chosen 4 / 2 / 7; change outcome and legal before the change 519 / 15 / 77; new targets
offered 600 / 19 / 58; copy target legal 74 / 1 / 7; copy made 69 / 1 / 7.

Skip reasons (a record is counted under the first construct that stops it), (a), 2,588:
targets chosen at random 509 (announce 450, resolve 59), modal spells with no target slot
299, modes chosen by another player, at random or by history 237, targets chosen by another
player 195, mutate 191, team games 151, the same mode chosen more than once 150, bestow 137,
a relation among several targets other than "controlled by different players" and "share a
card type" 296 (SameOwner 110, SameController 49, TotalAtMost 41, ShareCreatureType 27,
DifferentManaValues 18, OnePerCardType 17, SharePermanentType 14, ShareNoCreatureType 10,
EqualToughness 8, DifferentNames 2), targets in exile 104, range of influence 83, "for each
player" of another kind than opponents 64, player filters outside the vocabulary 59, targets
related to another slot's 36, "each mode must target a different player" 28, "distribute up
to N" 14, "must be chosen as a target" effects 11, "change any targets" (115.7c) 10, a
target described by another target (change) 4, a spell copied as it last existed 3, mutate's
targets without a slot 2, a rule outside the vocabulary (Wall of Shadows) 2, targets in the
ante zone 2, an original whose characteristics differ from its copiable values 1. (c),
1,530: modal spells with no target slot 688, SameOwner among several targets 322, modes
chosen at random or by history 302, targets in exile 62, repeated modes 51, and fewer than 25
each for the rest. (The review's single-target relation change compares 131 records of (a)
and 254 of (c) that were skipped as SameOwner; the late activator skip, 9 of (a) and 10 of
(c), is now a check not made.) Checks not made inside compared records: "division announced
after the costs" (a 18, b 3, c 4: the division of an amount the costs set isn't announced
yet when the targets are recorded), "still resolves if its target becomes illegal" (a 3,
Gilded Drake), the replay of an ability activated by another player than its source's
controller (a 9, c 10). No record of any source hit an error; no record's export panicked.

Earlier rounds: the first snapshot of the test suite had 37 disagreeing records of 73,999
compared (#1, #2, #6–#14), the first 1,000 random games 5 (#5), the final test-suite run 3
(#15); the first 60 random games 1 (#6). The implementer's final runs (before the merge of
cr-update-2026-11 and the reference's fixes): (a) 76,636 records, 73,919 compared, 10
explained (the decided entry 2, reference bug 1: 4, bug 2: 2, bug 3: 2), 2,717 skipped; (b)
228 records, 227 compared, 5 explained; (c) 12,888 records, 11,096 compared, 7 explained
(reference bug 1); none unexplained. The review's first comparison with the reference's
fixes and its integration had 5 unexplained records in (a), all Captain America, First
Avenger's tests (an amount a cost sets, exported as 0: the export was fixed, see the
Review).

## Disagreements

Classes: (i) engine bug, (ii) reference bug, (iii) a reading where the two differ, (iv)
harness or translation limit.

| # | Board (first seen) | Check | Class | Evidence and resolution |
|---|---|---|---|---|
| 1 | Endless Detour (a: `c4_zone_phrases::endless_detour_*`, `r_p084_misc::*`) | candidates | i | The engine offered Endless Detour as its own target ("target spell, nonland permanent, or card in a graveyard": an object filter whose zones include the stack; `legal_target_candidates` excluded the spell itself only for the spell target kinds). CR 115.5: "A spell or ability on the stack is an illegal target for itself." Fixed in `Game::is_legal_target` (an object on the stack is never a legal target for itself, also on resolution and when targets change); test `tests/cr/r115_005_spell_not_its_own_target.rs` (fails without the fix). |
| 2 | Bumi, King of Three Trials with no Lesson, the answer "mode 0" (a: `iteration_modal_turn_order::bumi_chooses_up_to_x_modes_where_x_counts_lessons`) | announcement | i | "Choose up to X" with X = 0: the answer was invalid and the fallback took `min.max(1)` modes, ignoring the maximum, so Bumi got three counters with no Lesson. CR 700.2b: "If no mode is chosen, the ability is removed from the stack." (Bumi's rulings, 2025-10-02, don't address X = 0.) Fixed: the fallback takes at least one mode only up to the maximum; test `tests/cr/r700_002b_up_to_zero_modes.rs` (fails without the fix). The engine's own test asked only the maximum offered. |
| 3 | Fork on Giant Growth with Paladin en-Vec (found checking reading 11; scenario "Fork's red copy can't target a creature with protection from red") | (none: the export showed the engine's state) | i | The copy's exceptions ("except that the copy is red", `Effect::CopySpellExcept`) were added after `copy_spell` had asked for the copy's new targets, so the copy chose them as a green spell and Paladin en-Vec (protection from black and from red) was offered. CR 707.9b: "Some copy effects modify a characteristic as part of the copying process. The final set of values for that characteristic becomes part of the copiable values of the copy."; 707.10c: "Once the player has decided what the copy’s targets will be, the copy is put onto the stack with those targets."; CR 707.10's Fork example. Fixed: `copy::copy_spell_except` makes the exceptions as the copy is created, before its new targets (copies an effect adds, Twinning Staff's, still get them afterwards); test `tests/cr/r707_010c_copy_exceptions_before_new_targets.rs` (fails without the fix). The harness agreed with the engine here, since both saw the copy's characteristics as the engine had them: a timing bug of this kind is outside what it can see. The fix left Twinning Staff's added copies behind: #17. |
| 4 | Meteor Swarm with X = 9 and nine creatures (a: `r_p009_divide::division_is_chosen_as_the_spell_is_cast`, `roundtrip_tail_3::never_more_targets_than_the_damage_divided`) | no legal choice, then targets possible | ii (and i) | The reference's `has_legal_choice` returned the nine creatures although no division of 8 gives each at least 1 (601.2d; Meteor Swarm's ruling of 2021-07-23: "Each target must be assigned at least 1 damage. Because there is a maximum of eight targets, X can't be greater than 8."): reference bug 2. The new "targets possible" check then showed the engine's `targets_possible` had the same gap (it said yes, and the casting was reversed later; the X values offered went up to the number of creatures): fixed in `each_slot_possible` for a fixed divided amount; test `roundtrip_tail_3::x_greater_than_the_damage_divided_isnt_offered` (cites the ruling; fails without the fix). Reference bug 2 was fixed in the reference (1f21c7a0: an instance dividing N takes at most N targets); the record now agrees (scenario "Meteor Swarm with X greater than 8": no legal choice on both sides). |
| 5 | Band Together and Tandem Takedown with one creature that could be both targets (c: seeds 1091, 1324, 1845) | no legal choice | i | "Up to two target creatures you control ... another target creature": the engine offered the only creature for the first instance, the random agent took it, and the second instance had no legal target, so the casting was reversed though a legal choice existed (none for the first, the creature as the other). `choose_targets_for` dropped such candidates only for single-target instances; a candidate whose choice alone leaves a later "another target" instance too few choices is never part of a legal set (more targets only exclude more), so the narrowing now applies to every instance (CR 115.3, 601.2c). Test `tests/cr/r115_003_another_target_after_up_to_two.rs` (fails without the fix). The harness now compares the engine's own `targets_possible` check instead and leaves "no legal announcement after the player's choices" uncompared (734.1: the player redoes it). |
| 6 | Sawblade Slinger and Ravager Wurm: "choose up to one" triggers with no mode chosen (a: `planeswalkers_modal_headers::choose_up_to_one_allows_choosing_no_mode`, `r_p135_fights::ravager_wurm_may_choose_neither_mode`; c: 7 records; Bumi after #2) | no legal choice | ii | The engine removes the trigger (700.2b: "If no mode is chosen, the ability is removed from the stack."; 603.3c the same; Ravager Wurm's ruling, 2019-01-25: "You may choose neither mode for Ravager Wurm's triggered ability. In this case, the ability is removed from the stack with no effect."); the reference's `has_any_legal_choice` counts the combination of no mode as a legal choice and `trigger` keeps the ability with no mode. Reference bug 1, fixed in the reference (1f21c7a0). The review made the export record the modes the engine chose, so such a trigger is compared as "no mode chosen" (the reference's `trigger` with no mode must remove it); the records agree (a 4, b 2, c 7). |
| 7 | Dennick, Pious Apprentice and Raise Dead / Rotten Reunion (a: `statics_players::cards_in_graveyards_cant_be_the_targets_of_spells_or_abilities`, `r_p128_from_graveyard::dennick_stops_only_targeting_cards_in_graveyards`) | candidates, no legal choice | ii | Oracle text: "Cards in graveyards can't be the targets of spells or abilities."; ruling (2021-09-24): "The second ability of Dennick, Pious Apprentice affects only spells and abilities that actually target cards in graveyards. ..." The engine applies it; the reference's `can_be_targeted_by` ignores bans on objects off the battlefield (its reading 10). 113.6 is about where an object's own abilities function, not about what a permanent's ability affects. Reference bug 3, fixed in the reference (1f21c7a0: a permanent's `ZoneBan`). The review exports such an ability as a zone ban on its permanent; the records agree. |
| 8 | Run Away Together (a: `illegal_anchor_targets::run_away_together_compares_the_other_creature_with_an_illegal_one`); Chaos Mutation (scenario, test added) | legal on resolution, resolved | iii (decided) | "Controlled by different players" with one target gone and the other now controlled by its last controller: the engine compares the gone target by its last known information (both illegal, the spell doesn't resolve); the reference ignores a target that left its zone (its reading 1). Decided `dependent-target-checked-against-an-illegal-target` (Run Away Together's ruling, 2022-06-10: "If the illegal target has left the battlefield, use its last known information."). Counted apart by `known.rs` (re-derives the reference's legality with the gone target's last known controller or types); test `tests/rulings/chaos_mutation_relation_lki.rs` cites the entry. |
| 9 | Tolarian Contempt (a, first run) | candidates | iv | "For each opponent ... that player controls": the tag was the same for every opponent; the reference's filter now also asks that the object be controlled by the instance's player. |
| 10 | Captain's Maneuver, Lava Axe, Extractor Demon, Blood Artist, Instant Diminish, Time Warp in range-of-influence and Grand Melee games (a) | candidates | iv | Limited range of influence (CR 801) isn't modelled: the export now skips a record when a player or object is outside the controller's range. |
| 11 | Nyxborn Rollicker, Leafcrown Dryad, Gnarled Scarhide bestowed with an illegal target (a) | resolved | iv | Bestow (702.103e: resolves as a creature) isn't modelled (README); skipped, as mutate (the 90 "targets without a slot" of the first run). |
| 12 | Gilded Drake (a: `m_gilded_drake::still_resolves_and_is_sacrificed_if_its_target_becomes_illegal`, `r_p196_exchanges::gilded_drake_is_sacrificed_if_the_creature_is_gone`) | resolved | iv | Oracle text: "This ability still resolves if its target becomes illegal." (an exception to 608.2b the reference has no vocabulary for). "Resolved" isn't compared for such abilities (`resolves_despite`); their targets' legality is. |
| 13 | Mizzium Meddler on Mutiny; Daring Thief's exchange changed (a: `r_p016_change_target::meddler_wont_change_a_target_if_that_makes_another_target_illegal`, `r_p196_exchanges::changing_the_targets_of_daring_thiefs_ability_keeps_the_set_legal`) | change refused, change made | iv | A slot described by another slot's target ("another target creature that player controls", "that shares a card type with it"): its tag is evaluated for the targets chosen, so a change that moves the other target can't be judged. Change and copy records with such a slot are skipped; their announcements and resolutions, where the tags fit the chosen targets, are compared. |
| 14 | Beamsplitter Mage copying Brute Force made green by Blind Seer (a: `r_p029_triggers::beamsplitter_mage_s_copy_isnt_created_if_it_cant_target_the_chosen_creature`) | copy made | iv | The copy has the copiable values (red), not the effect on the original (green), so it can't target Paladin en-Vec (decided `copy-target-legality-original-or-copy`, Beamsplitter Mage's ruling); the reference copies the original's current characteristics (no layers). Skipped when the original's colors or types differ from its copiable values. |
| 15 | Brave the Wilds and Urborg Repossession (a, final run) | targets possible | iv | The engine's `targets_possible` treats a slot required only if a cost is paid (bargain, kicker) as optional, since it runs before that is announced; not compared for such spells (their candidates and announcements are). |
| 16 | (review) Dense Foliage ("Creatures can't be the targets of spells") and Raise Dead; Spellbane Centaur ("Creatures you control can't be the targets of blue spells or abilities from blue sources") and Memory's Journey (found reading `known.rs`, confirmed by a test) | candidates, no legal choice | i | CR 109.2: "If a spell or ability uses a description of an object that includes a card type or subtype, but doesn’t refer to a specific zone or include the word “card,” “spell,” “source,” or “scheme,” it means a permanent of that card type or subtype on the battlefield." `Game::object_untargetable` applied every "can't be the target" restriction with the zone-blind filter match, so these stopped Raise Dead and Memory's Journey from targeting creature cards in graveyards (only the stack was exempted). The harness couldn't show it: the export computed each object's bans the same way, and the explanation of reference bug 3 counted apart every difference made of a card off the battlefield carrying a ban. Fixed: an object off the battlefield is restricted only by a description naming its zone (109.2a: Ground Seal, Dennick, Tomik's "land cards in graveyards" still apply). Test `tests/cr/r109_002_target_restrictions_about_permanents.rs` (fails without the fix: Raise Dead refused, Memory's Journey's card dropped). No card has a ruling on it (Dense Foliage and Spellbane Centaur have none; Ground Seal's and Dennick's say only targeting spells and abilities are affected). |
| 17 | (review) Twinning Staff and Fork on Giant Growth with Paladin en-Vec (checking #3's fix) | (none: the engine's state) | i | Twinning Staff: "If you would copy a spell one or more times, instead copy it that many times plus an additional time. You may choose new targets for the additional copy." The added copy is Fork's effect's copy too (614.1a modifies its copy event), so it's red as it's created (707.9b) and chooses its new targets as a red spell (707.10c); #3's fix applied the exceptions to Fork's own copies only, and the added ones still got them after their new targets (Paladin en-Vec offered, the copy then red and its target illegal). Fixed: `copy::additional_copies_except` (the copy event keeps the exceptions too); test `r707_010c_copy_exceptions_before_new_targets::an_added_copy_of_forks_has_its_exceptions_before_its_new_targets` (fails without the fix). |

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
2. **"Any number" of targets for a divided amount may be zero** — agree (decided by 115.6,
   601.2d and Fire Covenant's ruling): Fiery Justice with no damage targets and Fire Covenant
   with X = 3 and no targets are announced and compared (scenarios); with targets, each gets
   at least 1 (`choose_divisions`; the engine's `targets_possible` now applies it to a fixed
   amount too, #4; the reference's search for a legal choice too since its fix, reading 2's
   new sentences).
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
10. **Hexproof, shroud, protection and bans only on permanents and players** — agree since the
    reference's fix (#7: a permanent's ban on the objects in another zone, Dennick, now applies
    there; the harness exports it as that permanent's zone ban) and engine bug #16's fix (a
    ban about permanents no longer reaches cards in graveyards, 109.2): `object_untargetable`
    reads hexproof, shroud and protection only on the battlefield, and other zones' objects
    only through a description naming their zone; on resolution they're checked against the
    spell's controller as it is then (resolution records; scenario "Hexproof gained ... after
    targeting").
11. **Qualities are the spell's own or the ability's source's (last known)** — agree in
    rule (`object_untargetable`, `protected_from` and `quality_stops` read
    `ability_source_of`); checking Fork's recolored copy found engine bug #3, and the review's
    check of that fix #17 (Twinning Staff's added copies; both fixed).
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
17. **A trigger with no legal choice is removed; a modal one when no mode is chosen** —
    agree since the reference's fix (#6: the reading now says it's removed whenever no mode is
    chosen, 700.2b, 603.3c, Ravager Wurm's ruling); the harness compares a trigger whose
    controller chose no mode as such ("no mode chosen"). Engine bug #2 (Bumi's fallback) was
    found on the same check.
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
  gaining 0 life (119.9, 119.10) and dealing 0 damage (120.8) aren't; paying 0 life (119.4b)
  loses none, and a life total set to the number it is (119.5) changes nothing. Rules quoted
  (the CR effective November 6, 2026): 119.3, 119.4, 119.4b, 119.5, 119.8, 119.9, 119.10,
  120.8; every ruling of the cards its tests use, with dates: Exsanguinate (2011-01-01; the
  same text on Stensian Sanguinist // Exsanguinate, 2026-03-20), Exquisite Blood (2012-05-01,
  two), Toxic Deluge (2020-08-07, two); and the only rulings found that speak of losing an
  amount of 0 ("no life": Parting Thoughts 2016-11-08, Netherborn Altar 2020-04-17,
  Disemvowel 2022-10-07). Alternative: an event of 0 (119.3, 119.4). Pinned by
  `tests/cr/r119_003_losing_zero_life.rs` (Exquisite Blood doesn't trigger for Exsanguinate
  with X = 0 or for paying 0 life to Toxic Deluge, and does for 1). The review extended the
  entry (paying life, the rules and rulings) and the test (see the Review). Index and
  decisions log regenerated.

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
- Review: `stack.rs` `object_untargetable` (#16, 109.2: an object off the battlefield is
  restricted only by a "can't be the target" description naming its zone; it exempted only
  the stack); `copy.rs` `additional_copies_except`, `resolve.rs` (`Effect::CopySpellExcept`)
  and `kw/keyword_state.rs` (the copy event keeps each copy effect's exceptions) (#17,
  707.9b, 707.10c); export: `stack_export::modes_picked` (called by
  `choose_modes_and_targets` once the modes are chosen), zone bans (`collect_zone_bans`;
  `bans` split into `ban_of` and `restricts`, mirroring #16), a single target's relation
  exported as none. Tests: `tests/cr/r109_002_target_restrictions_about_permanents.rs`
  (new), `r707_010c_copy_exceptions_before_new_targets.rs` (Twinning Staff's test added),
  `r119_003_losing_zero_life.rs` (rewritten). Re-sweep: see the Review.

## Reference bugs and the clean-room fixes

Three, written up for the clean-room agent in
`docs/agents/reports/nversion-stack-2-refbugs.md` (CR, rulings and Oracle text only, with
the reference's observed output): (1) a modal triggered ability with no mode chosen stays on
the stack (700.2b, 603.3c; Ravager Wurm's ruling); (2) `has_legal_choice` ignores 601.2d's
"at least one each" (Meteor Swarm's ruling); (3) "can't be the target" abilities on cards
in graveyards are ignored (Dennick, Pious Apprentice). The harness counted each apart
(`known.rs`) until the fixes landed.

The clean-room agent fixed them in commit 1f21c7a0 (`crates/mtg-stack-ref`, 88 tests,
README readings 2, 10 and 17), from the CR, rulings and Oracle text alone: (1) `trigger`
removes a modal triggered ability announced with no mode when it may choose none, and
`has_any_legal_choice` doesn't count choosing no mode for a triggered ability (700.2b,
603.3c, Ravager Wurm's ruling, tested on Sawblade Slinger's trigger of the same shape; a
modal spell may still be cast with no mode, 700.2a having no such sentence); (2) the search
for a legal choice applies 601.2d's "at least one each" (an instance dividing N takes at most
N targets; `first_legal_choice` returns a legal division; Meteor Swarm's ruling); (3) a
permanent's ban on the objects in another zone (`ZoneBan`, Dennick's "Cards in graveyards
can't be the targets of spells or abilities") applies to them while the permanent is on the
battlefield (115.2, 113.6, Dennick's ruling), also on resolution (608.2b). The review read
each against the CR and every ruling of the cards involved: correct and complete for what
the reference models (verdicts in the Review). Integration (review, mtg-tools and the
export): the explanations are gone from `known.rs`; zone bans are exported on their
permanent; the modes the engine chose are recorded, so a trigger whose controller chose no
mode is compared as such; the scenario test asserts the one remaining explanation (the
decided reading) and two "no mode chosen" checks, so a reappearance of any of the three
fails it (its scenarios still exercise each: Meteor Swarm with X = 9, Dennick with Raise
Dead, Ravager Wurm and Sawblade Slinger).

## CI recommendation

Run (b) and (c) nightly, (a) weekly or before milestones (as for the other diffs; nothing in
the workflows was changed).
- (b) is in `cargo test` (`stack_diff::scenarios::tests::scenarios_agree`, under a second)
  and asserts zero unexplained disagreements, exactly one explained record (the decided
  reading) and the two "no mode chosen" checks; with the reference bugs fixed, it fails if
  one comes back.
- (c) `stack-diff --scenarios --games 1000 --seed <run number × 1,000,000> --jobs 2
  --game-timeout 300 --quiet --dump target/stack-diff`: about 1 minute after the build here
  (12,893 records, 35,073 checks in the review's run), deterministic per seed, each game
  under the game guard;
  exits 1 on an unexplained disagreement or an error (a panic of the engine, the export or
  the comparison, or a HANG). It found #5 and #6; the summary prints `--games 1 --seed N`
  and `--record FILE` reproductions.
- (a) costs a `cargo test --workspace` with `MTG_STACK_SNAPSHOT` set (+4%, about 420 MB of
  records: delete them afterwards) and 5 s to compare; it can share the weekly suite run of
  the other recorders (`MTG_SETTLE_SNAPSHOT`, `MTG_LAYERS_SNAPSHOT`, ...), as ci-5 did for
  costs-diff.
(The clean-room fixes have landed and their explanations are removed, as recommended above
before the fixes; nothing in the workflows was changed.)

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
  random, relations other than "different controllers" and "share a card type" among
  several targets, targets chosen by another player, mutate, bestow, team games, repeated
  modes, targets in exile, range of influence; "change any targets" (115.7c); changes and
  copies of spells whose slots are described by another target; a ban on only some of the
  objects of a zone off the battlefield (Tomik's land cards in graveyards), or on such a zone
  from an object off the battlefield or from an effect (none seen).
- The engine's `targets_possible` isn't compared for slots required only if a cost is paid
  (#15): it treats them as optional by design.
- (c) is two-player only; multiplayer free-for-all appears only in (a).
- A triggered ability whose controller's choice for one instance leaves a later "another
  target" instance without a legal target is removed (603.3d) though a legal choice existed;
  #5's narrowing removes every single target that causes it, but a set of several targets
  each fine alone can still do it (no card found where it matters).
- Tier files weren't regenerated (no fresh structure log).
- The announcement of an ability activated by another player than its source's controller
  isn't replayed (the reference activates as the source's controller); its candidates,
  modes and possible targets are compared (the review turned the record's late skip, which
  dropped those checks' results, into this).

## Review (Dec 12)

Adversarial review and integration, at maximum rigour: every classification re-derived from
the CR (the CR effective November 6, 2026) and every ruling of every card involved (all
dates); each engine fix's regression test run with its fix reverted; the clean-room fixes of
the reference (1f21c7a0) read against the CR, rulings and Oracle text; the harness's
explanations and skip reasons read; the three runs repeated with the review's final
binaries.

**Engine bugs** (seven; the five of the implementer confirmed, two found by the review):
- #1 Endless Detour (115.5): confirmed; its four rulings (2024-04-12) don't speak to it and
  115.5 decides. The fix is general (`is_legal_target` refuses the object itself on the stack
  for every target kind, as targets are chosen, changed and checked again). Its test fails
  with the fix reverted (Endless Detour offered as its own target).
- #2 Bumi, King of Three Trials (700.2b, 603.3c): confirmed; its seven rulings (2025-10-02)
  don't speak to X = 0. General (the invalid-answer fallback never takes more than the
  maximum). Test fails reverted (three counters with no Lesson).
- #3 Fork (707.9b, 707.10c, 707.10's Fork example): confirmed; Fork's fifteen rulings
  (2004-10-04 to 2009-10-01) agree ("it uses its own color definition", "will be red rather
  than whatever color that mana cost would have made it"). Test fails reverted (Paladin
  en-Vec offered). Incomplete: #17.
- #4 Meteor Swarm (601.2d; its ruling of 2021-07-23, "Because there is a maximum of eight
  targets, X can't be greater than 8."): the engine part confirmed; general (any fixed
  divided amount). Test fails reverted (X offered up to 10).
- #5 Band Together, Tandem Takedown (115.3, 601.2c): confirmed (their rulings, 2019-05-03
  and 2023-04-14, are about resolution); general (every instance, by monotonicity). Test
  fails reverted (the cast refused).
- #16 (review) Battlefield "can't be the target" restrictions reached cards in graveyards
  (109.2; Dense Foliage and Spellbane Centaur, which have no rulings): see the table. Found
  by reading `known.rs`: the explanation of reference bug 3 would have counted it apart.
  Test fails reverted (Raise Dead refused under Dense Foliage; Memory's Journey's card
  dropped under Spellbane Centaur); Ground Seal and Tomik still apply (109.2a).
- #17 (review) Twinning Staff's added copies of a Fork chose their new targets before the
  copy's exceptions (707.9b, 707.10c, 614.1a; Twinning Staff's eleven rulings of 2020-04-17
  don't speak to exceptions): see the table. Test fails reverted.

**Reference bugs** (#4's reference part, #6, #7): confirmed from the CR and rulings alone
(700.2b and 603.3c with Ravager Wurm's ruling of 2019-01-25; 601.2d with Meteor Swarm's
ruling; 115.2, 113.6 and 109.2a with Dennick's ruling of 2021-09-24, as Ground Seal's
2012-07-01 and Silent Gravestone's 2018-01-19 rulings say: "Only spells and abilities that
target cards in graveyards will be affected"). **The clean-room fixes are correct**: `trigger`
removes a modal trigger with no mode announced when its minimum is 0, and a trigger with no
legal choice of at least one mode (700.2b; Bumi's X = 0 too); a modal spell may still be
cast with none (700.2a has no such sentence: right); the legal-choice search gives an
instance dividing N at most N targets and returns a legal division (601.2d); a
`ZoneBan` applies to objects in its zone while its permanent exists on the battlefield, for
spells and abilities by its qualities, and also on resolution (608.2b), and the permanent's
card elsewhere has no effect (113.6). The new tests assert what the rules say. No change is
requested. (Under the clean-room rule the review didn't edit `crates/mtg-stack-ref`.)

**Reading** #8: confirmed covered by the decided `dependent-target-checked-against-an-illegal-target`
(its Decision: "Run Away Together still compares the other creature with the illegal one's
controller"; its Code: "controlled by different players" is compared "among every target
chosen, an illegal one included, by its last known information if it has left"; Run Away
Together's ruling of 2022-06-10, again 2024-07-26 and 2025-11-17: "If the illegal target
has left the battlefield, use its last known information."). Chaos Mutation's only ruling
(2022-10-07) gives the phrase the same meaning for any number of targets.

**Harness limits** #9–#15: confirmed as limits of the reference's vocabulary or of the
export, none hiding an engine bug: #9 a translation fixed (now compared); #10 the reference
has no range of influence (801); #11 bestow and mutate (its README); #12 Gilded Drake's Oracle
exception to 608.2b (its rulings of 2004-10-04 agree: "you sacrifice this card on
resolution"); #13 slots described by another target (Mizzium Meddler's ruling of 2015-06-22
on that point is pinned by the engine's test); #14 the decided
`copy-target-legality-original-or-copy` (Beamsplitter Mage's ruling of 2018-10-05); #15 a
slot required only if a cost is paid (601.2c; Brave the Wilds' ruling of 2023-09-01, "you
can't bargain those spells unless you can choose the appropriate targets", and Urborg
Repossession's of 2022-09-09: the engine reverses such a kicked or bargained cast).

**Problems found and fixed** (besides #16 and #17):
1. Two of the three reference-bug explanations in `known.rs` were broader than the bugs:
   bug 1's counted apart every "no legal choice" disagreement of a "choose up to" trigger
   (it would have hidden an engine that removed such a trigger after a mode with legal
   targets was chosen); bug 3's counted apart every difference made of a card off the
   battlefield carrying a ban, which would have hidden #16. Both removed with the fixes;
   the harness now records the modes chosen and compares "no mode chosen", and exports zone
   bans on their permanent.
2. After the reference's fix 2, a divided amount a cost sets (Captain America) exported as
   0 at announcement disagreed (5 records of (a)); exported as unknown now (decided
   `division-after-cost-amount`).
3. Two skips that hid comparisons: a single-target slot with a relation among targets
   (`SameOwner` for "target card from an opponent's graveyard"), now compared; the late skip
   of an ability activated by another player, which dropped the results of the checks made
   before it, now only leaves out the replay.
4. Test error: `r119_003_losing_zero_life` cited Exsanguinate's ruling ("Players can lose
   more life than they have.", cited properly in `r_s23_misc`) without exercising it, and
   pinned its entry only through the engine's events, not through a "loses life" trigger.
   Rewritten: Exquisite Blood doesn't trigger for Exsanguinate with X = 0 and does for 1;
   paying 0 life to Toxic Deluge doesn't trigger it, paying 1 does (citing Exquisite Blood's
   "An opponent paying life also causes loss of life.").
5. Register: `losing-zero-life-is-no-event` quoted 119.3, 119.9, 119.10, 120.8 and
   Exsanguinate's ruling only; now also 119.4, 119.4b, 119.5, 119.8, every ruling of
   Exquisite Blood and Toxic Deluge, the Stensian Sanguinist copy of Exsanguinate's ruling,
   and the three "loses no life" rulings found by searching every ruling; it covers paying
   0 life and a life total set to what it is (the engine's `pay_life` and `SetLife`). Its
   status is provisional, its Decision says so ("the user decides"), and its lead was
   shortened so `docs/DECISIONS.md` shows the reading. Its Rules line was malformed for the
   register's parser after the first edit (caught by `cargo test -p mtg-data`).
No other judgment call is in the diff: the fixes follow 115.5, 700.2b, 707.9b, 601.2d,
115.3 and 109.2; the fallback's cap is 700.2b's; Twinning Staff's added copies having
Fork's exceptions was the engine's behavior before (they're the copy effect's copies,
614.1a), now made in 707.9b's order.

**The 22 readings**, final: 1 differs only where the decided entry rules (#8), otherwise
agrees; 2–9 agree; 10 agrees since the reference's fix and #16; 11 agrees (#3, #17 fixed);
12–16 agree; 17 agrees since the reference's fix; 18–20 agree; 21 agrees (provisional
`losing-zero-life-is-no-event`); 22 agrees.

**Runs** (the review's final binaries): (a) 76,682 records of the test suite, 74,094 compared, all agreeing
(2 explained by the decided reading), 2,588 skipped, 191,465 checks; (b) 228 records of 77
scenarios, 227 compared, all agreeing (1 explained), 609 checks; (c) 12,893 records of 1,000
random games (seeds 1000–1999, 2 jobs, 55 s), 11,363 compared, all agreeing, 35,073 checks.
No error, no panic, no HANG; the details are under "Records compared and skipped". After
merging the PR branch (library-reveal-fixes), (b) and (c) were run again: the same
records, all agreeing.

**Checks**: `interpretations --check`, `rulings-coverage --check`, `manual-check`: pass;
`cargo test --workspace`: 36,326 tests passing (with `MTG_STACK_SNAPSHOT` set); `cargo build --workspace
--all-targets`: no warnings; `scripts/fmt.sh --check`: clean.

**Re-sweep** (`target/stack2-review-resweep-names.txt`, the cards #16, #17 and the new tests
touch, and the implementer's list): `mtg-sim --every-card --threads 2 --names`:
32 cards (Dennick by its full name), 64 games, all cast, 18 of 20 abilities used (Storm of
Saruman's "becomes the target" and Underworld Cerberus's "dies" triggers never triggered), 0
failures. Tier files not regenerated (no fresh structure log).

Left: everything under Remaining gaps; the doctored-record tests cover each explanation and
check, but (c) is still two-player only.

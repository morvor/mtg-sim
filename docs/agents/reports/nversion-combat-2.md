# nversion-combat-2 — differential testing of combat against the clean-room reference

The engine's combat (`crates/mtg-engine/src/combat.rs` and the modules it calls) was compared
with the clean-room reference `crates/mtg-combat-ref` (nversion-combat-1) on (a) every combat
decision point of the engine's test suite, (b) the reference's own test inputs rebuilt with
real cards and played through combat with `TestGame`, and (c) random games of combat-heavy
decks. Every disagreement was triaged; the table below lists each with its class and evidence.

## Harness

- **Export** (`crates/mtg-engine/src/combat_export.rs`, a new engine module; no dependency on
  the reference). While recording is on (`combat_export::start` in a thread, or
  `MTG_COMBAT_SNAPSHOT=<dir>` for `TestGame`s), hooks in `combat.rs` append one record per
  decision point to a thread-local list:
  - `attack` (`declare_attackers_step`): the state as attackers are about to be declared, the
    declaration the engine made (after its fallback to a legal one, with the bands announced),
    and six random declarations (half from the engine's options, half from any of the attacking
    player's creatures and any player or permanent) with the engine's verdict
    (`attack_declaration_legal_with`: legal or not, not counting whether costs can be paid);
  - `block` (`declare_blockers_step`, per defending player or team): the same with the combat and
    `block_declaration_legal_with` (new, `pub(crate)`);
  - `damage` (`combat_damage_step`): the state and combat as the step begins (after the
    state-based actions of the step before: each step is re-exported, `run_combat_damage`'s
    callback isn't used), the step (`only`, `first_strike`, `second` with the creatures that had
    first strike), the creatures the engine has assign damage, every damage assignment decision
    it offered (`assign_trample_damage`, `divide_freely`: creature, chooser, amount, recipients and
    every answer it accepts, enumerated when there are at most 400 compositions), the damage it
    assigned (before `deal_damage_batch`), the damage events it dealt, prevention events, whether
    a replacement or prevention effect or a results-changing rule could apply
    (`results_replaceable`: replacement candidates for the damage and the results it can have
    there, i.e. a damaged player's life loss, poison counters from an infect or toxic source,
    -1/-1 counters from an infect or wither source and a lifelink source's gain; "life total
    can't change" for a damaged player, "can't gain life" for a lifelink source's controller,
    "can't get poison counters" against an infect or toxic source, Deification's floor, damage
    as though infect; narrowed by the review to the results the damage can have), the
    Two-Headed Giant shared life flag, and the results before and after (life, poison, marked
    damage, deathtouch damage, loyalty, defense, -1/-1 counters).

  The state: players in seat order (team, life, poison); every permanent with its computed
  characteristics, tapped status, "controlled since the turn began" (`!summoning_sick`),
  protector, marked and deathtouch damage, and abilities: combat keywords by name (protection,
  landwalk and "bands with other" with their qualities evaluated by the engine as `{"ids": [...]}`,
  a filter added to the reference for the harness), and every rule-modifying effect (CR 613.11)
  that applies to the permanent now as one of its abilities (`cant_attack`,
  `attacks_each_combat_if_able` per instance, `cant_be_blocked_by` ids, `can_block_only` ids,
  `must_block_if_able`, `all_able_must_block`, menace-like minimums, `max_blockers` and the
  number of blocks from the engine's own `max_blocked_by`/`max_blocks`, ...) or a
  declaration-wide `effect` (`max_attackers`, `max_blockers`, `max_attackers_against`); The Ring's
  Ring-bearer evasion; costs to attack and block decomposed from the engine's costs into the
  reference's per-creature costs and per-player taxes; what each creature can attack read from
  the engine's attack options (a creature that can attack nothing gets `cant_attack`, a creature
  with defender that can attack everything gets `can_attack_as_though_no_defender`); goad and
  "attacks [player] if able" as `attacks_each_combat_if_able` when the creature can obey them
  only by attacking. The combat: attackers with target, original target, attacked planeswalker,
  defending player, the target's controller and the attacker's controller as recorded when it
  attacked, blocked status; blockers with what they block; bands. A state the reference can't
  express is skipped with the first construct that stops it (list below), never compared; an
  export panic is an error of the run.
- **Comparison** (`crates/mtg-tools/src/combat_diff/`, subcommand `mtg-tools combat-diff`):
  `mod.rs` runs the reference: `check_attackers`/`check_blockers` on the engine's declaration
  (with no `max_payable`; it must be legal, i.e. obey `max_obeyable`; the reference's violations
  and witness are printed when it isn't) and on each random declaration (the engine's verdict
  against `legal`); for damage, `has_first_strike_step` (first and only steps), `participants`,
  the engine's assignment replayed with `Policy::Scripted` (the requests are first probed with a
  falling-back `Scripted`, then one answer per request — per player, or per team under shared
  team turns, in APNAP order — is built from the engine's per-creature damage; an
  `IllegalAnswer` is a disagreement), the damage each source deals to each recipient, the
  results (unless prevention, a replacement or such a rule could change them; Two-Headed Giant
  shared life compared by team), and, for a creature whose damage depends on no other source's
  (no other source assigns to a permanent among its recipients; the review stopped counting
  damage to a player, which changes no other source's options), the engine's accepted answers
  against `legal_assignments`; where nothing could change the
  damage (review), the damage dealt against the damage assigned. `known.rs` counts apart the
  disagreements a registered reading explains, only once the reading accounts for the whole
  difference (review: the zero-tax reading by re-running the reference with the reading
  applied, the banding trample reading only when the damage beyond the blockers follows lethal
  damage to each of them; unit tests on doctored records). `games.rs`: (c). `scenarios.rs`: (b), also a `cargo test`
  (`combat_diff::scenarios::tests::scenarios_agree`, about 25 seconds with card loading, asserting
  no unexplained disagreement and exactly one explained one).

How to run (also in `crates/mtg-combat-ref/README.md`, "Differential harness"; CLAUDE.md has the
command line):

```sh
cargo run --release -p mtg-tools -- combat-diff --scenarios
cargo run --release -p mtg-tools -- combat-diff --games 1000 --seed 1000 --jobs 2
MTG_COMBAT_SNAPSHOT=$PWD/target/csnap cargo test --workspace
cargo run --release -p mtg-tools -- combat-diff --snapshots target/csnap
# --show N, --dump DIR, --state FILE (re-run a dumped record), --show-known, --quiet
```

## States compared and skipped

Final runs (after the review's fixes; "agree" counts records whose only differences a
registered reading explains):

| Source | Records compared (attack / block / damage) | Checks | Agree | Explained by a registered reading | Unexplained | Skipped |
|---|---:|---:|---:|---:|---:|---:|
| (a) engine tests (`MTG_COMBAT_SNAPSHOT` set for `cargo test --workspace`) | 22,609 (13,806 / 2,581 / 6,222) | 167,733 | 22,609 | 16 (`banding-assigner-may-trample-over` 12, `combat-tax-of-zero-is-a-cost` 4) | 0 | 411 |
| (b) scenarios (48 boards, 136 records) | 136 (48 / 41 / 47) | 1,183 | 136 | 1 (`banding-assigner-may-trample-over`) | 0 | 0 |
| (c) 1000 random games (seeds 1000–1999, 2 jobs, 75–85 s) | 15,783 (8,881 / 2,275 / 4,627) | 116,729 | 15,783 | 0 | 0 | 176 |

The implementer's final runs, before the review: (a) 22,520 records, 161,229 checks, 497
skipped; (b) 136 records, 1,137 checks; (c) 15,777 records, 112,041 checks, 182 skipped; the
same 16 + 1 explained, none unexplained. The review compares the records of "you choose which
creatures attack/how creatures block" effects (44 of (a), 6 of (c)) and of range of influence
(49 of (a); Grand Melee's 6 now skipped as a seating variant), and adds the dealt-equals-assigned
check (see Review).

Skip reasons (a record is counted under the first construct that stops it), (a), 411:
requirement to attack a specific player or permanent the creature could also not obey by
attacking something else 124, "assigns combat damage among defending player's creatures"
(Cunning Giant) 39, can attack only some players or permanents 34, another player assigns its
damage (Defensive Formation) 24, non-mana costs to attack or block 23, a cost to block some
attackers (Nessian Boar's kind) 20, "must be blocked by N creatures if able" 15, "attacks if
another attacks" 13, "must be blocked by [filter] if able" 11, custom statics (landwalk/shadow
exceptions) 11, lethal damage changed 10, colored or X costs 9, "attacks a player other than" 9,
"a player must attack with a creature" 9, negative power as positive 9, "creatures assign combat
damage as though unblocked" (player) 9, a seating variant (Grand Melee) 6, blockers by random
piles 6, sectors 5, permanents can't be attacked 5, assigns as though unblocked with no choice 5,
"blocks as though the attacker lacked evasion" 4, a creature listed twice in combat (a test that
jumped steps) 3, players can't be attacked 3, blocks as though untapped 2, and three single
restrictions ("can't attack unless N others attack", "unless [a creature] also attacks", "no more
than N can attack a permanent"). (c), 176: "blocks as though the attacker lacked evasion" 63,
"attacks if another attacks" 45, non-mana costs 32, "must be blocked by [filter] if able" 15,
players can't be attacked 9, "must be blocked by N creatures if able" 6, a cost to block some
attackers 3, "attacks a player other than" 3. No record of any source hit an error.

Checks not made inside compared records: the requirement search over the reference's
`SEARCH_CAP` (2^22) 16 attack and 16 block checks of (a) (boards of the engine's large-board
tests, `r508_audit_large_boards.rs`, `r506_audit_review.rs`, where the engine's budgeted search
is the decided `requirement-search-budget`); results not compared, (a) 405 (prevented 175, a
replacement or results-changing rule could apply 221, the damage events not recorded 9), (c) 32
(21, 10, 1), (b) 1 (prevented); offered options not compared because another source assigns to
the same permanents, (a) 1,038, (b) 4, (c) none.

Earlier rounds: the first snapshot run compared 21,912 records with 90 disagreeing, the second
11, the third 0; the first 200 random games had one disagreement (#11), the first 1000 two (#13).

## Disagreements

Classes: (i) engine bug, (ii) reference bug, (iii) a reading where the two differ, (iv) harness or
translation limitation.

| # | Board (first seen) | Field | Class | Evidence and resolution |
|---|---|---|---|---|
| 1 | Archangel of Tithes attacking enchanted with Lure, Hill Giant; Giant Spider pays {1} to block the Giant (scenario "Lure and a paid block tax", from the reference's `lure` test and reading 1) | declared block | i (reading registered provisional) | The engine counted only free blocks in the requirement maximum whatever the declaration (`best_blocks`), so a creature whose cost to block was paid could ignore Lure. 509.1c only exempts the player from paying; Lure's ruling (2017-11-17) "so it doesn’t block if that cost isn’t paid", Breaker of Armies' (2015-08-25) "If they don’t, the creature doesn’t have to block", Archangel of Tithes' (2015-06-22). Fixed as the attack side already was (decided `attack-requirements-once-a-cost-is-paid`): `best_blocks_paying` and `block_declaration_legal_with` (a paid blocker is free to block whatever needs no cost beyond what it pays). Registered provisional `block-requirements-once-a-cost-is-paid`. Tests `tests/cr/r509_001c_paid_blocks_obey_requirements.rs` (2; 3 after the review, which checks the legality of each declaration directly). Found by reading the reference's reading 1 against `best_blocks`; reverting the fix makes the engine test fail and the scenario disagree (shown with the reference's witness). |
| 2 | Cowed by Wisdom with an empty hand; War Tax's scaled tax at 0 (a: `r118_005_zero_combat_taxes`, `interp_engine_policies`) | attack legality | iii | The engine treats a tax that comes to {0} as a cost (no requirement obliges paying it); the reference leaves costs of zero out. Decided `combat-tax-of-zero-is-a-cost` (War Tax and War Cadence rulings). Counted by `known.rs` (4 records). |
| 3 | Two-Headed Giant boards (a: `r810_two_headed_giant`, `interp_multiplayer::norns_decree…`, `r_p060_modes`, `r_p048_control`, `r506_combat_phase`) | result: life change | iv | The engine applies 810.9's shared life total; the reference is per player (its README: out of scope). The damage record carries `shared_life` and the harness compares a member's change with the team's total. |
| 4 | A creature attacking a player who left the game (a: `r509_audit_multiplayer::combat_damage_isnt_assigned_to_a_player_who_left_the_game`, `r800_multiplayer_general`) | damage dealt | ii | 800.4e: "If combat damage would be assigned to a player who has left the game, that damage isn’t assigned." The reference assigned it to a player not among its players. Fixed: `NoDamageReason::PlayerLeftTheGame`, and such a player is no trample or "as though unblocked" recipient. Test `damage.rs::no_combat_damage_to_a_player_who_left_the_game`. |
| 5 | Thorn Elemental attacking a planeswalker that left, blocked (a: `r510_001b_as_though_unblocked_attacking_nothing`) | damage dealt | ii | The reference offered "as though it weren't blocked" only with a target; as an unblocked creature attacking nothing it assigns no combat damage (510.1b, 506.4c), so choosing it means assigning none, which the engine allows. Fixed: `SourceOptions::as_though_unblocked_assigns_nothing` (an answer with `as_though_unblocked` and no damage). Test `damage.rs::as_though_unblocked_while_attacking_nothing_assigns_no_damage`. |
| 6 | Thorn Elemental blocked, its blocker gone (a: `sweep_long_tail_combat::thorn_elemental_still_blocked_with_no_blockers_left_may_hit_the_player`) | damage assignment | ii and iv | The reference made "as though unblocked" mandatory once no blocker remained; the ability says "may", and declining leaves a blocked creature with no blockers, which assigns none (510.1c). Fixed in `validate`/`legal_assignments`; test `damage.rs::as_though_unblocked_with_no_blockers_left_is_still_a_choice` (cites Thorn Elemental's ruling, 2018-04-27). The harness also built the replay's flag wrong when no blocker remained (fixed). |
| 7 | A creature planeswalker blocking the trampler-over-planeswalkers attacking it (a: `r_p046_trample_over_planeswalkers`, 5 records) | damage recipients offered | ii | The reference listed the planeswalker twice among the recipients (as blocker and as attacked planeswalker); the engine merges them. Fixed (recipients deduplicated); test `damage.rs::an_attacked_planeswalker_blocking_its_attacker_is_one_recipient`. (Validation already required the greater of lethal damage and loyalty, as the engine does.) |
| 8 | A trampler blocked by a creature with banding (a: the engine's damage property test `properties::damage`, 12 records; scenario "reading 7") | damage assignment, damage recipients offered | iii | Reference reading 7: under 702.22j the defending player divides the damage "among any creatures blocking it", so none tramples over; the engine lets that player assign the excess to what the attacker attacks (Defensive Formation ruling 2004-10-04; CR 502.10h of the CRs effective 2003-10-01 through 2009-05-01). Not registered before: registered provisional `banding-assigner-may-trample-over` with both readings; test `tests/keywords/k702_022j_nversion_readings.rs`; counted by `known.rs`. |
| 9 | Results changed by effects that aren't damage replacement (a: Courageous Resolve, Flare of Fortitude, Archon of Coronation, commander damage with an unchanging life total, Worship with lifelink, toxic counters replaced, Melira, Deification) | result: life, poison, loyalty | iv | Results compared only when nothing could change them: the guard now asks the engine's replacement pipeline for candidates (`Game::has_replacement_for`, new `pub(crate)`) and checks "life total can't change", "can't get poison counters" and the results-changing game rules (narrowed by the review to the results the damage can have: see Review). |
| 10 | Combat Celebrant / Frodo tests (a: `history_filters_4::combat_celebrant_can_be_exerted_once_each_turn`, `history_turn_start_game::frodo…`) | reference error ("assigned twice") | iv | The tests call `TestGame::set_step(BeginningOfCombat)` during a combat, which skips `begin_combat`, so the earlier combat's attacker is declared again and listed twice (no game reaches this: `end_combat` clears the combat at the end of combat). Skipped with that reason (3 records). |
| 11 | The Ring's Ring-bearer (c: seed 115, Beastbreaker of Bala Ged as Ring-bearer, Witch-king of Angmar) | random block legality | iv | "Your Ring-bearer ... can't be blocked by creatures with greater power" is a keyword-action hook (`kwa/ring.rs`), not a restriction the export read. Now exported as `cant_be_blocked_by` (new `kwa::ring::has_ring_evasion`). |
| 12 | A creature goaded by several opponents, one a planeswalker's controller (a: `r_p216_goad`, `r_s09_goad`) | random attack legality | iv | The export wrote goad as one requirement against all the goaders together; the engine counts, as 701.15b–c say, two requirements per goader. Now one pair per goader, skipped when not expressible. |
| 13 | Weathered Sentinels (c: seed 1145) | random attack legality | iv | "can attack players who attacked you during their last turn as though it didn't have defender" is per player; when it covers every target the export now gives `can_attack_as_though_no_defender` (via the engine's attack options), otherwise the state is skipped. |
| 14 | "Creatures can't attack you" and like restrictions (c, first runs) | skip | iv | Restrictions on what a creature attacks are now read from the engine's attack options (`cant_attack` when it can attack nothing), instead of skipping every board with them. |

No other disagreement: after the fixes the engine and the reference agree on 22,609 records of the
test suite, 136 scenario records and 15,783 random-game records (review's runs), but for the 17
explained by registered readings.

## The reference README's debatable readings

- **1 (costs and requirements).** Attacks: the engine's decided `attack-requirements-once-a-cost-is-paid`
  takes the same view (a paid cost doesn't excuse requirements); no disagreement in any source
  (the engine's Furygale Flocking, goad and Brainwash tests are among (a)'s records where
  expressible). Blocks: the engine differed (#1), now fixed and registered provisional
  `block-requirements-once-a-cost-is-paid`; tests `r509_001c_paid_blocks_obey_requirements.rs`.
- **4 (bands: requirements on the declared pairs).** The engine does the same (`block_options`
  and `BlockRequirement::obeyed` work on the declared pairs; the band's blocks spread in
  `perform_block_declaration`). Registered provisional `band-requirements-on-declared-pairs`
  (no ruling speaks of requirements in a band; Benalish Hero 2008-10-01 and Banding Sliver
  2019-11-12 quoted); test `tests/cr/r509_nversion_combat_readings.rs::a_lured_flyer_in_a_band_puts_no_requirement_on_a_creature_that_cant_block_it`;
  scenarios "reading 4" (two) agree.
- **5 (another source's deathtouch is lethal for trample).** The engine does the same
  (`kw::trample::lethal_damage`, `later_capacity`), and the decided `marked-deathtouch-damage-isnt-lethal-for-trample`
  already says "Deathtouch damage another attacker assigns to it in the same step still counts as
  lethal"; cited by the new test `another_attackers_deathtouch_damage_is_lethal_damage_for_trample`
  (Typhoid Rats and Ghor-Clan Rampager both blocked by Palace Guard); the scenario agrees.
- **7 (trample against banding).** The two differ (#8); registered provisional
  `banding-assigner-may-trample-over`; tests; explained in 13 records.

## Register entries

New, all provisional, in `docs/interpretations/combat.md` (index regenerated; full text there):

- `block-requirements-once-a-cost-is-paid` — A declaration that pays costs to block obeys as many
  requirements as it could paying only those costs. Rules quoted: 509.1c, 509.1d. Rulings
  quoted: Lure (2017-11-17), Breaker of Armies (2015-08-25, two), Nessian Boar (2020-01-24;
  Treeshaker Chimera's the same), Roar of Challenge (2014-09-20), Avalanche Tusker (2014-09-20,
  two), Qal Sisma Behemoth (2015-02-25), Archangel of Tithes (2015-06-22), Mark for Death
  (2013-01-24), Gaea's Protector (2018-04-27), Monstrous Step (2020-04-17; the text a judge could
  read for (A)). Alternatives: (A) the engine's earlier behavior (only free blocks counted), (B)
  the reference's reading 1 (agrees on every board). Code `best_blocks_paying`,
  `block_declaration_legal_with`.
- `banding-assigner-may-trample-over` — When banding makes the defending player assign a
  trampler's damage, they may assign the excess to what it attacks. Rules quoted: 702.22j,
  702.19b, 510.1c, 502.10h of the CRs effective 2003-10-01 through 2009-05-01 (archived; M10's
  702.19j of 2009-07-08 named). Rulings and texts quoted: banding's
  reminder text, Benalish Hero (2009-10-01), Defensive Formation (2004-10-04), Thorn Elemental
  (2018-04-27). Alternative: the reference's reading 7 (all to the blockers).
- `band-requirements-on-declared-pairs` — Blocking requirements are judged on the blocks
  declared, not on the blocks a band spreads. Rules quoted: 509.1a, 509.1c, 509.1h, 702.22h.
  Rulings quoted: Benalish Hero (2008-10-01), Banding Sliver (2019-11-12), Lure (2017-11-17,
  "already able to block"). Alternative: count the spread blocks.

Cited (decided, unchanged): `combat-tax-of-zero-is-a-cost`, `marked-deathtouch-damage-isnt-lethal-for-trample`,
`attack-requirements-once-a-cost-is-paid`, `requirement-search-budget` (the boards over the
reference's cap).

## Engine changes

- `combat.rs`: hooks to `combat_export` (attack, block, damage, offers; inert unless recording,
  one thread-local check); `block_declaration_legal_with` (now also used by
  `declare_blockers_step` and `block_declaration_legal`) and `best_blocks_paying` (#1);
  `declare_attackers_step`'s cost-failure rollback restructured to reach the final hook (same
  behavior).
- New module `combat_export.rs`; `Drop for TestGame` calls `combat_export::snapshot_test_game`
  (inert without the variable); `Game::has_replacement_for` (`replacement.rs`) and
  `kwa::ring::has_ring_evasion` (factored out of the Ring's `block_allowed`).
- Tests: `tests/cr/r509_001c_paid_blocks_obey_requirements.rs` (2; 3 after the review),
  `tests/cr/r509_nversion_combat_readings.rs` (2), `tests/keywords/k702_022j_nversion_readings.rs`
  (1), `tests/rulings/banding_sliver.rs` (1).
- Re-sweep of the cards the block fix touches (`target/resweep-names.txt`: Lure, Gaea's Protector,
  Archangel of Tithes, War Cadence, Elephant Grass, Nessian Boar, Crashing Boars, Breaker of
  Armies, Roar of Challenge, Avalanche Tusker, Prized Unicorn, Treeshaker Chimera, Qal Sisma
  Behemoth, Mark for Death, Banding Sliver, Benalish Hero, Thorn Elemental): `mtg-sim --every-card
  --threads 2 --names target/resweep-names.txt`: 17 cards, 34 games, all cast, every ability
  used, 0 failures. Tier files not regenerated (no fresh structlog).

## Reference changes

`crates/mtg-combat-ref` (still `serde`/`serde_json` only): `Filter::Ids` (harness filters);
800.4e (`NoDamageReason::PlayerLeftTheGame`, #4); "as though unblocked" while attacking nothing
(`SourceOptions::as_though_unblocked_assigns_nothing`, #5) and declining it with no blockers
left (#6); recipients deduplicated (#7). Four tests in `tests/combat/damage.rs` (115 tests in
all). README: the `ids` filter, readings 1, 4, 5 and 7 point to the engine's register entries, a
"Differential harness" section, the test count.

## Banding Sliver's outdated ruling

Logged in `docs/RULING_DISCREPANCIES.md` (Outdated rulings, "Banding Sliver: "must choose a combat
damage assignment order"", open for review): the ruling (2019-11-12) was written under the CR
effective 2019-10-04, whose 509.2 announced damage assignment orders and whose 510.1c–d assigned
"according to the damage assignment order announced for it", unchanged through the CR effective
2024-09-20; the CR effective 2024-11-08 (Magic Foundations) removed them (509.2 became "Second,
the active player gets priority."; 510.1c–d divide as the controller chooses). Dated by comparing
the archived CR texts (github.com/pit142857/mtg-cr, cloned for this item). Exemption
`docs/rulings-exemptions/nversion-combat-2.tsv` for the order; the rest of the ruling and its third
ruling ("While blocking, a creature with banding can block along with any number of creatures")
are cited by `tests/rulings/banding_sliver.rs` (Craw Wurm blocked by Banding Sliver and Grizzly
Bears: the defending player divides 2 to the Sliver, 4 to the Bears). `rulings-coverage --card
"Banding Sliver"`: 3 of 3 CITED.

## Nightly CI recommendation

Run (b) and (c) nightly, (a) weekly or before milestones.
- (b) is in `cargo test` (about 25 s) and asserts zero unexplained disagreements and exactly the
  one explained reading.
- (c) `combat-diff --games 1000 --seed <date-derived> --jobs 2` takes 72–85 s here (about 1.3
  minutes per 1,000 games, 15,800 records and 117,000 checks), deterministic per seed. It found
  two harness gaps; on the engine side it agrees completely, so its value is regression detection
  for `combat.rs` changes.
- (a) costs a `cargo test --workspace` with `MTG_COMBAT_SNAPSHOT` set (7 minutes here with a warm
  build; recording adds little) plus a minute to compare; it found most of this item's findings.
`combat-diff` exits with status 1 on an unexplained disagreement or an error, so a nightly job can be
`cargo run --release -p mtg-tools -- combat-diff --scenarios --games 1000 --seed "$SEED" --jobs 2
--quiet --dump target/combat-diff` with the dump directory uploaded.

## Remaining gaps

- Skipped constructs (above), each a reason in the tool's output: requirements about specific
  players or permanents a creature could disobey by attacking something else (Furygale's tokens,
  goad with planeswalkers around), "can attack only some players", conditional "attack together"
  requirements, "must be blocked by [filter]/N creatures", costs keyed to attackers and non-mana or
  colored costs, damage assigned by another player (Defensive Formation, Cunning Giant), Grand
  Melee, and others in small numbers: the reference's vocabulary lacks them.
- The requirement search over the reference's cap is not compared (32 checks of (a)).
- Results are compared only when no replacement, prevention or results-changing rule could apply
  (438 damage records); offered options only for creatures whose damage depends on no other's.
- Triggered abilities and state-based actions aren't the reference's: each damage step is
  re-exported from the engine instead.
- The engine's agents in (c) rarely block with several creatures or face big requirement boards;
  (a) and (b) carry those.
- Item 5's resweep checked the cards the engine fix touches; tier files weren't regenerated.

## Review

Reviewer (Dec 11). Checked every disagreement's class against the CR text (the repository's,
effective 2026-09-25) and every ruling of every card on the boards involved, the register
entries' quotes against `data/` and the archived CR texts (github.com/pit142857/mtg-cr, cloned
again), the engine fix, the reference fixes, `known.rs`, the skip reasons and the results guard,
and ran mutants.

**Classes.** All fourteen confirmed as the implementer classified them.
- #1 (i): 509.1c's cost sentence ("If a creature can’t block unless a player pays a cost, that
  player is not required to pay that cost, even if blocking with that creature would increase the
  number of requirements being obeyed.") exempts an unpaid creature; the maximum of the sentence
  before it is over declarations "without disobeying any restrictions", which a paid block
  doesn't disobey. Every ruling of the four cards (Lure 2017-11-17 ×2, Archangel of Tithes
  2015-06-22, Giant Spider 2008-04-01 on reach, Hill Giant none) and of every card the entry
  quotes agrees; the one text a judge could read the other way is Monstrous Step's (2020-04-17,
  "That creature is free to block another creature or to not block at all", not telling a cost
  to block at all from one to block that creature), now in the entry's Alternatives. Provisional
  is right (the attack side is decided; the block side follows it, the user decides).
- #2 (iii) decided `combat-tax-of-zero-is-a-cost` (War Tax and War Cadence rulings, 2004-10-04;
  Cowed by Wisdom has none). #3, #9–#14 (iv): none hides a comparable engine result (the shared
  life of #3 is compared per team, and the damage per recipient is compared player by player).
  #4–#7 (ii): each reference fix follows the rule it cites (800.4e; 510.1b and 506.4c; Thorn
  Elemental's "may" and 510.1c; one recipient per permanent).
- #8 (iii): the only rulings on banding and the attacker's assignment are Benalish Hero's two
  (2008-10-01 on 34 cards, 2009-10-01 on 35), Thorn Elemental's (2018-04-27, on 7 cards: "the defending
  player decides whether or not the damage is assigned “as though it weren’t blocked”") and
  Banding Sliver's three; none speaks of trample. Defensive Formation's (2004-10-04) hands trample's
  choices to the player who assigns under the same "divide ... among any of the creatures blocking
  it" words. The archive shows the rule's history: 502.10h ("chooses how combat damage is
  assigned") in the CRs effective 2003-10-01 through 2009-05-01; M10's 702.19j (2009-07-08) "can
  divide that creature's combat damage as he or she chooses among any number of creatures
  blocking it. This is an exception to the procedure described in rule 510.1c", whose 510.1c then
  had the damage assignment order; "among any creatures blocking it" since 2019-07-12. A judge
  could read it either way: provisional is right.
- Reading 4's entry: Lure's second ruling (2017-11-17: "It just forces those creatures that are
  already able to block the creature to do so.") supports the declared-pairs reading; added.

**Problems found and fixed.**
1. Register quotes not verbatim: Avalanche Tusker's ruling was quoted as Roar of Challenge's
   words ("a creature" for its "the target creature"); Gaea's Protector's was paraphrased in
   quotation marks ("so it doesn’t have to block"; it says "so it doesn’t have to be blocked");
   the 502.10h rule was dated "2004–2008" (it is in the CRs effective 2003-10-01 through
   2009-05-01) and the "among any creatures blocking it" wording attributed to M10 (M10 had "among
   any number of creatures blocking it"). Fixed; Avalanche Tusker's second ruling, Gaea's
   Protector's, Monstrous Step's and Lure's second ruling added. Two statements made accurate:
   reading 7's "would never want to assign damage to themselves" (blockers that survive lethal
   damage, or effects that care about being dealt damage) and the keyed-cost sentence of the
   block entry (a paid keyed cost obliges the blocks that need no cost beyond it).
2. Tests: `declining_to_pay_leaves_the_creature_free` passed with the engine wrong either way (the
   engine's fallback for an illegal declaration is also no block): it and
   `a_creature_blocking_for_a_cost_must_block_the_lured_attacker` now check each declaration's
   legality directly; new `a_paid_tax_doesnt_oblige_paying_another_cost_to_obey` pins the entry's
   "unless that needs another cost too" (Archangel of Tithes's tax paid, Awesome Presence on the
   lured Archangel: the Spider may block Hill Giant); the Lure ruling's citation moved to the test
   that asserts the unpaid case. `a_lured_flyer_in_a_band_...` cited 702.22k without asserting
   it: now asserts that P0 divides the Bears' damage and the Hero survives. The older test that
   already pinned reading 7's behavior (`tests/rulings/r_p079_blocking.rs`,
   `banding_defender_may_assign_a_tramplers_excess_damage_to_themselves`, beside Defensive
   Formation's ruling) now cites `banding-assigner-may-trample-over`, and the entry lists it. (A
   variable named `hawk` for Typhoid Rats renamed.)
3. `known.rs` could explain away real disagreements (doctored records, now unit tests):
   - the zero-tax shape counted any tax of {0} anywhere in the state: with a {0} tax on attacking
     P2 and a planeswalker the creature could attack for free, an engine that let a creature
     that must attack stay home passed as the reading. Now the reading is applied to the state
     (each creature the declaration leaves out whose own cost is {0} can't attack or block; no
     creature can attack a player whose {0} tax nobody pays) and the reference must then accept
     the declaration;
   - the banding trample shape accepted any damage the defending player sent to the attacked
     player, also without lethal damage to the blockers first (702.19b holds under either
     reading). Now required.
4. The results guard was too broad: a life gain replacement counted with no lifelink source, "you
   can't get poison counters" with no infect or toxic source, any player's custom modification
   whose name contained "life" (Platinum Angel's "don't lose the game for having 0 or less life"),
   -1/-1 counter replacements with no infect or wither source. Narrowed to the results the damage
   can have; (c) 54 → 32 records with results not compared, (a) 408 → 405 (most of (a)'s are
   real: prevention 175, replacement candidates 221). Where nothing could change the damage, the damage dealt must now equal the damage assigned (a new check, no
   disagreement). The reasons are counted apart (prevented, replaceable, assignment changed,
   events not recorded).
5. Offers: damage another source assigns to a player counted as interplay, so most trample offers
   were never compared ((c) 28 → 0, (a) 1,059 → 1,038, (b) 4 → 4); only shared permanents count
   now.
6. Skips that hid comparable states: "you choose which creatures attack" and the three "choose how
   creatures block" effects don't change which declarations are legal (`attack_choice`,
   `block_choice`): now exported (44 records of (a), 6 of (c)). Range of influence: exported
   (the reference has it, 801.3) when the players the engine counts within each range, measured
   as the turn began (801.2c), are those the reference measures over the players in the game;
   otherwise skipped with that reason (none in (a); of its 49 range records, 43 are now
   compared, and Grand Melee's 6, a variant with several turns at once, are skipped as a seating
   variant).

**Engine fix (#1)**: correct per 509.1c–d; general (costs compared by value, no card names);
cheap: `best_blocks_paying` runs only when a declaration pays a cost to block and requirements
exist, with the same budgeted search as `best_blocks` (the 1,000 games of (c) take 75–85 s at 2 jobs
with recording; 72 s before the review's harness changes). Reverted (paid blocks unchecked): the engine test fails at its
legality assertion, and (b) disagrees on "Lure and a paid block tax" (declared block, with the
reference's witness, Giant Spider blocking the Archangel). Reference fixes, each reverted alone:
800.4e, "as though unblocked" while attacking nothing, declining it with no blockers left,
deduplicated recipients: each fails its test (114 of 115 pass).

**Mutants of the engine** ((b) and 200 games of (c) run on each build; the reach and trample
mutants were built together and are told apart by the field that disagrees):
- reach ignored against flying (`Game::can_block`): (b) 1 disagreeing record (Giant Spider can't
  block the lured Archangel, so its paid block on Hill Giant looks legal to the engine), (c) 4
  (random block legality);
- trample's lethal-first check removed (`TrampleShape::valid`): (b) 4 (3 offers, 1 assignment),
  (c) 17 (11 offers, 6 assignments);
- the paid-block fix reverted: (b) 1 disagreeing record (above) and the engine test fails; (c)
  not run on this build.

**Final runs**: the table under "States compared and skipped" (no unexplained disagreement in
any source; the 16 + 1 explained records are the same as the implementer's and still explained
under the stricter checks: the 12 banding records of (a) all assign lethal damage to the blockers
first). `cargo test --workspace` passes (with the snapshot variable set too).

**Banding Sliver**: the entry and exemption follow the outdated-ruling policy (the change named
and dated, the outdated part exempt, the rest cited by a test of the card); the archive was
cloned again and confirms the dates (CR-2019-10-04.txt and CR-2024-09-20.txt have the order in
509.2 and 510.1c–d; CR-2024-11-08.txt's 509.2 is "Second, the active player gets priority.").
Noted in the entry: Banding Sliver is a playtest card legal in no format (docs/DEFERRED.md), its
rulings counted anyway.

**Remaining** (besides the gaps above): the requirement search over the reference's cap (32
checks of (a)); "requirement to attack a specific player or permanent" (124 of (a)), the largest
skip, needs the reference to model "attacks [player] if able"; triggers and SBAs are re-exported,
not compared; (c) is two-player only.

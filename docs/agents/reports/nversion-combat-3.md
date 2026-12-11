# nversion-combat-3 — closing the combat comparison's skips

nversion-combat-2 compared the engine's combat with the clean-room reference
(`crates/mtg-combat-ref`) but skipped every state with a construct the reference couldn't
express (411 records of the engine's test suite, 176 of 1000 random games), compared
damage results only where nothing could change them, compared offered damage options only
where no other source shared a permanent, and played only two-player games. This item
extended the reference (a separate clean-room agent, from the CR, Oracle text and rulings
alone: 22 commits merged in f84f872) and the harness, in two phases:

- **Phase 1** (harness only, before the reference's new vocabulary): a baseline, the
  cards behind each skip reason, offers where sources share a permanent (item step 2b),
  random games with more than two players and a combat-heavy requirement mix (step 3).
- **Phase 2**: the harness translated into the reference's new vocabulary (step 1),
  results compared under the prevention and replacement effects the reference now models
  (step 2a), all sources re-run (step 4).

Classes as before: (i) engine bug, (ii) reference bug, (iii) a reading where the two
differ, (iv) harness or translation limitation.

## Records compared and skipped

"Explained" counts records whose only differences a registered reading accounts for
(`known.rs`). All runs: seeds 1000–1999 for (c).

| Source | Before (nversion-combat-2 harness, this branch's start) | After (phase 2) |
|---|---|---|
| (a) engine tests (`MTG_COMBAT_SNAPSHOT` + `cargo test --workspace`) | 22,730 compared (13,907 / 2,586 / 6,237), 168,666 checks, 0 unexplained, explained 16 (banding 12, zero tax 4), **411 skipped** | 23,098 compared (14,185 / 2,627 / 6,286), 172,994 checks, 0 unexplained, explained 22 (banding 21, banded-attackers 1), **49 skipped** |
| (b) scenarios | 136 (48 / 41 / 47), 1,183 checks, explained 1 (banding), 0 skipped | 136 (48 / 41 / 47), 1,189 checks, explained 1 (banding), 0 skipped |
| (c) 1000 games, two players (the default) | 15,783 (8,881 / 2,275 / 4,627), 116,729 checks, 0 unexplained, **176 skipped** | 15,959 (8,968 / 2,304 / 4,687), 118,058 checks, 0 unexplained, **0 skipped** (71 s) |
| (c) 3-player free-for-all (attack multiple players) | phase 1: 24,247, 179,550 checks, banding 1, 456 skipped | 24,703 (13,564 / 4,003 / 7,136), 183,053 checks, 0 unexplained, banding 1, 0 skipped |
| (c) 4-player free-for-all | phase 1: 31,698, 234,676 checks, banding 1, 905 skipped | 32,583 (17,880 / 5,260 / 9,443), 241,360 checks, 0 unexplained, banding 1, 20 skipped |
| (c) Two-Headed Giant | phase 1 (after the landwalk fix): 22,032, 162,057 checks, banding 4, 733 skipped | 22,744 (10,843 / 4,665 / 7,236), 167,418 checks, 0 unexplained, banding 4, 21 skipped |
| (c) two players, requirement mix, brawling agents | phase 1: 16,748, 122,824 checks, banding 7, 610 skipped | 17,358 (8,744 / 2,729 / 5,885), 127,211 checks, 0 unexplained, banding 7, 0 skipped |
| (c) 4-player free-for-all, requirement mix, brawling | phase 1: 32,487, 238,616 checks, banding 16, zero tax 1, 3,534 skipped | 36,021 (17,594 / 6,498 / 11,929), 264,843 checks, 0 unexplained, banding 17, 0 skipped |
| (c) Two-Headed Giant, requirement mix, brawling | phase 1 (after the reading was registered): 21,785, 160,349 checks, banding 20, zero tax 3, banded-attackers 1, 2,470 skipped | 24,255 (10,805 / 5,228 / 8,222), 178,690 checks, 0 unexplained, banding 23, banded-attackers 1, 0 skipped |

**Skips before** (a), 411: requirement to attack a specific player or permanent 124,
assigns combat damage among defending player's creatures 39, can attack only some players
or permanents 34, another player assigns damage 24, non-mana costs 23, a cost to block
some attackers 20, must be blocked by N 15, attacks if another attacks 13, must be blocked
by [filter] 11, custom statics (landwalk/shadow exceptions) 11, lethal damage changed 10,
colored or X costs 9, attacks a player other than 9, a player must attack with a creature
9, negative power as positive 9, creatures assign as though unblocked (player) 9, seating
variants 6, random piles 6, sectors 5, permanents can't be attacked 5, assigns as though
unblocked with no choice 5, blocks as though the attacker lacked evasion 4, a creature
listed twice 3, players can't be attacked 3, blocks as though untapped 2, three single
restrictions. (c), 176: blocks as though the attacker lacked evasion 63, attacks if another
attacks 45, non-mana costs 32, must be blocked by [filter] 15, players can't be attacked 9,
must be blocked by N 6, a cost to block some attackers 3, attacks a player other than 3.
The cards behind each reason, per source and configuration, are listed in the phase-1
notes outside the repository (`/home/user/wt/n3-notes/skip-cards.md`, generated from
`combat-diff --skip-cards` output); the same command lists them for any run.

**Skips after**: (a), 49: Butcher Orgg's "divided among defending player and/or their
creatures" 27 (9 attack, 9 block, 9 damage), lethal damage changed 10 (Ogre Enforcer 7,
Zilortha 3), negative power assigns as positive 9 (Loot, the Anomaly 7, a test's Inverted
Brute 2), a creature listed twice in combat (tests that jump steps) 3. (c): none in the
two-player, three-player and requirement-mix runs; Zilortha's lethal damage by power 20 in
the four-player and 21 in the Two-Headed Giant games.

**Checks not made, before**: (a) requirement search over the reference's cap 16 + 16;
offers with interplay 1,038; results not compared: replacement could apply 221, damage
prevented 177, events not recorded 9. (c) results: prevented 21, replaceable 10, not
recorded 1.

**Checks not made, after**: (a): requirement search over the reference's cap 56 attack + 32
block checks (more requirement boards are compared now; the engine's search there is the
decided `requirement-search-budget`); offers: none skipped (772 compared with prior damage,
267 also with later sources; in 78 the engine provisionally takes answers that need later
damage, checked as a whole); damage dealt compared under prevention or replacement in 237
records; results not compared: a replacement or rule on results 52, a prevention's
additional instruction 22 (its damage compared), effects the reference doesn't model 122
(redirection 41, "the next time" 22, Cover of Winter's per-source prevention 19, a
conditional replacement 8, shield counters and other "instead" 12, prevent-and-then with a
counted amount 13, "prevent half" 4, "plus X" 2, "minus N" 1), events not recorded 0. (c)
default: damage dealt compared under prevention or replacement 41; results not compared:
additional instruction 6, effects not modeled 3. The other configurations: 53–120 damage
records compared under prevention or replacement each, offers over the enumeration cap
1–5.

## Harness changes

`crates/mtg-engine/src/combat_export.rs` (export), `crates/mtg-tools/src/combat_diff/`
(comparison, games, readings).

Phase 1:
- **Skip attribution**: a skipped record names the cards behind its reason (the source of
  the restriction, rule, cost or ability; a goaded creature or a creature in a sector where
  the effect's source isn't kept). `combat-diff --skip-cards` lists them per reason.
- **Counts** printed with every run: declarations attacking several players or
  permanents, with bands, with a creature blocking several attackers, with an attacker
  blocked by several creatures; records with requirements in effect; offers compared.
- **Offers where sources share a permanent (step 2b)**. The engine asks for each
  attacker's damage in turn (creatures without trample first, then tramplers), each
  trampler's lethal damage counting the damage already assigned in the step, and takes
  answers that count on the attackers still to assign, checking the total afterwards
  (510.1e; `trample-reassignment-counts-only-assigned-damage` for the second pass). The
  export records each offer's context (`combat_export::assigning`: the damage already
  assigned, the attackers assigning after, whether it's the second pass) and the answers
  taken without counting on later damage. The harness asks the reference the same question
  with its `AssignmentRequest.prior` (`offer_request`): the damage of earlier announcements
  and of this announcement's earlier sources as `prior`, the later sources of the same
  announcement that share a permanent (transitively) as sources of the request; the
  creature's legal answers are those some legal answer of the whole request contains.
  Every such answer must be offered, and every answer taken without counting on later
  damage must be among them. The reference's API sufficed.
- **Multiplayer and requirement games (step 3)**: `--players N` (free-for-all with attack
  multiple players, 806.2b), `--2hg`, `--mix requirements` (4 of each deck's 12 distinct
  cards with requirements or multi-block constructs, 3 creatures with menace, banding,
  trample or deathtouch), `--brawl` (a harness-side agent: most creatures attack, spread
  over every target; blocks gang up on one attacker, use creatures that can block several,
  or are random). The two-player default is unchanged seed for seed; the engine's
  `RandomAgent` isn't touched.

Phase 2:
- **Build** against the reference's new API (`Decision::ApplyDamageEffects`, `Cost`,
  `DamageEvent.assigned`; the damage assigned is now read from the validated answers).
- **Translations** (from what the engine evaluated, as before):
  - requirements from the engine's own list (`combat::attack_requirements`): "attacks if
    able" → `attacks_each_combat_if_able`, "attacks [player] / [permanent] if able" and
    goad's "attacks a player other than" → `attacks_if_able` with the target set (goad's
    pair since the review: the creature's `goaded_by`, the reference deriving the
    requirements; see Review), "if
    [others] attack, this attacks" → `attacks_if_another_attacks` with their ids, "[player]
    must attack [targets] with at least one creature" → `player_must_attack`;
  - what each creature may attack from the engine's attack options: one that can attack
    only some targets gets `cant_attack_targets: {"not": {"any_of": [...]}}` (also covers
    "can't be attacked" rules, "attacks some players as though it had haste", defender
    exceptions per player); the seating options `attack_left`/`attack_right`,
    `attack_adjacent_only` (Emperor, Alternating Teams), Grand Melee as attack left with its
    ranges of influence;
  - evasion exceptions: `BlockIgnoringEvasion` → `can_block_as_though_had` reach (flying,
    Dragon Hunter) or `can_block_as_though_lacking` (shadow, landwalk); Wall of Diffusion's
    and Aetherflame Wall's custom statics; "blockable as though no landwalk" (already
    dropped from the exported landwalk) no longer skips; "can block as though untapped";
  - "can't attack/block unless N others" / "unless [a creature] also attacks/blocks" →
    `cant_attack_unless_others_attack` / `cant_block_unless_others_block`;
  - "must be blocked by [filter] / N / exactly one" → `must_be_blocked_by`;
  - costs: each restriction's cost a cost of its own, as `attack_cost` effects naming
    exactly the creatures and targets the engine has pay it (`combat::attack_costs`, now
    `pub(crate)`) and `block_cost` effects (keyed costs with their attackers; a blocker's
    own keyed cost, Hipparion's, as its `block_cost_against` ability). Mana as generic,
    colored and Phyrexian, life as life, everything else as an opaque `other` part (the
    harness checks no payability, so only which costs are paid matters);
  - damage assigned by another player: Defensive Formation → `assigns_attackers_damage`
    (checked to cover exactly the creatures attacking that player); Cunning Giant →
    `may_assign_to_defending_players_creature`; Outmaneuver/"assigns as though unblocked"
    and Predatory Focus once chosen → `assigns_as_though_unblocked`;
  - sectors (`sector`) and Space Beleren's "blocked only within sector";
  - "no more than N creatures can attack [each planeswalker]" → `max_attackers_at`;
  - Camouflage's random piles: no block record exists for them, so the attack and damage
    records around them are compared.
- **Results under prevention and replacement (step 2a)**: as the damage is about to be
  dealt, the export asks the replacement pipeline for every effect that could apply to
  each assigned (source, recipient) pair (`Game::damage_effects_for`, new: the candidates
  `replace` would consider, filtered by range of influence as `replace` filters them) and
  writes them as the reference's effects only when every one is modeled: protection
  (permanents' as before, now also on planeswalkers and battles; players' as `protection`),
  "prevent all damage" → `prevent_damage`, a prevention shield with what it has left →
  `prevention_shield`, "prevent N" → `prevent_some_damage`, "double/triple" →
  `multiply_damage`, "plus N" → `add_damage`, "can't be prevented" →
  `damage_cant_be_prevented`, and a prevention with an additional instruction (615.5) as
  its prevention (results then not compared). Each effect names the sources and recipients
  it applies to, which must be all their pairs. The harness adds them to the state and
  replays with `Scripted.dealt` (the engine's choices of how the effects apply); the damage
  the engine dealt must be a legal outcome, then equal the reference's, then the results
  are compared unless an effect on results applies. The damage dealt is now recorded by
  `deal_damage_batch` itself (`combat_export::combat_damage_dealt`): the event list was
  flushed by effects performed during the batch (#P2-2).
- `known.rs`: the zero-tax shape is retired (the reference's reading 26 agrees with the
  decided `combat-tax-of-zero-is-a-cost`; its unit tests now expect agreement; no run
  produced a record it would have explained after phase 2's first runs);
  `banded-attackers-damage-counts-for-trample` added (phase 1).

**Sensitivity of the translations** (phase 2): the final (a) records doctored one
construct at a time (`/home/user/wt/n3-notes/mutate.py`, outside the repository), with the engine's verdicts unchanged:


| Mutant | Records changed | Disagreeing |
|---|---:|---:|
| `attacks_if_able` with any target (requirement targets dropped) | 205 | 94 |
| no `cant_attack_targets` | 39 | 19 |
| no `must_be_blocked_by` | 26 | 2 |
| no evasion exceptions | 11 | 2 |
| no `attacks_if_another_attacks` | 3 | 2 |
| no `player_must_attack` | 9 | 7 |
| no cost effects | 322 | 128 |
| no damage effects (step 2a) | 228 | 213 |
| no damage assigners (Defensive Formation, Cunning Giant, as though unblocked) | 50 | 9 |
| no "can't attack/block unless others" | 2 | 0 (the random declarations on those two boards don't separate it) |

## Disagreements

| # | Board (first seen) | Field | Class | Evidence and resolution |
|---|---|---|---|---|
| P1-1 | Marsh Threader (swampwalk) attacking P2 in Two-Headed Giant; P2 controls no Swamp, P2's teammate P3 controls Swamps and blocks with Jamuraan Lion (seed 1011 record 3 and 44 others, (c) Two-Headed Giant) | random/declared block legality | i | 702.14c "can't be blocked as long as the defending player controls ..."; 805.10e and 508.5: the defending player is the player the creature attacks; 805.10d lets a teammate's creature block. The engine read the blocker's controller's lands. Rulings: Marsh Threader, Jamuraan Lion, Grizzly Bears, Swamp have none; the landwalk reminder rulings (Sheoldred, Whispering One 2017-11-17; Livonya Silone 2009-10-01; Dryad Sophisticate 2006-02-01) all say "defending player". Fixed in `Game::can_block` (`defending_player_of`); outside shared team turns the two are the same player (509.1a, 802.4). Tests `tests/cr/r805_010e_landwalk_defending_player.rs` (2; the review added a third, for a creature attacking a planeswalker or battle). After: 0 in Two-Headed Giant. |
| P1-2 | Eater of Days (trample) and Rhonas the Indomitable (deathtouch) attacking; Camel (banding) and Ironheart, Clever Champion block Rhonas, Ironheart also Eater (seed 1584 record 19, Two-Headed Giant requirement mix) | damage assignment | iii | The defending player assigns Rhonas's damage (702.22j); the engine counts its deathtouch damage to Ironheart for Eater's trample (702.19b "damage from other creatures that's being assigned during the same combat damage step"), the reference doesn't (its reading 6: the defending team announces after the active team, 510.1, 805.10f). Registered provisional `banded-attackers-damage-counts-for-trample` with both readings, rules 510.1, 702.22j, 702.19b, 510.1e, 805.10f and every ruling of the cards on both boards quoted with dates; test `tests/keywords/k702_022j_banded_damage_counts_for_trample.rs` (Colossal Dreadmaw, Typhoid Rats, Palace Guard, Benalish Hero; cites the Benalish Hero 2009-10-01 ruling); counted apart by `known.rs` (unit test on doctored records). |
| P2-1 | Range-of-influence tests (`r801_examples::alexs_creature_damage_prevention_doesnt_stop_carissas_creature`, `alexs_fog_...`, `r801_range_of_influence::prevention_depends_on_what_the_effect_specifies`) and Geyadrone Dihada's protection (`r_p049_misc`) | damage dealt | iv | The export listed prevention effects that `replace` drops for range of influence (801.13), and didn't export a planeswalker's protection (keywords were exported for creatures only). `damage_effects_for` filters with `replacement_in_range` as `replace` does; protection is exported for planeswalkers and battles. 0 after. |
| P2-2 | Oathsworn Knight, Khârn the Betrayer and the like (prevention with an additional instruction) in (c) | damage dealt | iv | The engine's dealt damage was read from the game's event list, which the additional instructions performed during the batch flushed: the record said nothing was dealt. Now recorded by `deal_damage_batch` itself. 0 after. |

No reference bug was found. No engine bug in phase 2.

## Engine changes

- `combat.rs`: landwalk against the attacked player (P1-1); offer context hooks
  (`combat_export::assigning`, a strict-answer closure for `offer`); `attack_costs`
  `pub(crate)`.
- `replacement.rs`: `Game::damage_effects_for` (export only).
- `actions.rs`: `combat_export::combat_damage_dealt` after a combat damage batch (inert
  unless recording).
- `combat_export.rs`: everything above.
- Tests: `tests/cr/r805_010e_landwalk_defending_player.rs` (2, and 1 by the review),
  `tests/keywords/k702_022j_banded_damage_counts_for_trample.rs` (1).

## Register entries

New (phase 1), provisional: `banded-attackers-damage-counts-for-trample` (combat.md; completed
by the review). New (review), provisional: `battle-attackers-blockable-by-the-protectors-team`
(players-multiplayer.md).
Unchanged and cited: `banding-assigner-may-trample-over` (explained records above),
`trample-reassignment-counts-only-assigned-damage` (the offers' second pass),
`combat-tax-of-zero-is-a-cost` (now shared by the reference, reading 26).

## Reference changes (from its README and commit log)

New vocabulary (Readings 20–35): `Targets`; requirements naming targets (`goaded_by`,
`attacks_if_able`, `attack_requirement`, `player_must_attack`); evasion exceptions
(`can_block_as_though_lacking`/`_had`, `can_block_as_though_untapped`,
`blockable_as_though_lacking`); attacking and blocking together
(`attacks_if_another_attacks`, `attack_requirement_if`, `cant_attack/block_unless_others_*`);
full costs (generic, colored, Phyrexian, life, sacrifice, tap, discard, other; keyed block
costs, `blockers_pay`; payability against `resources`; a cost of {0} is a cost);
`must_be_blocked_by`; damage assigned by another player (`assigns_attackers_damage`,
Cunning Giant, `assigns_as_though_unblocked`); attack-target restrictions
(`cant_attack_targets`, `cant_attack_target`, `max_attackers_at`, attack history); seating
(attack left/right, adjacency, Grand Melee, sectors); prevention and replacement of combat
damage (`damage_choices`, `Decision::ApplyDamageEffects`); an exact requirement search
checked by brute force. 185 tests. This item changed only the README's "Differential
harness" section there.

## Remaining gaps (what the reference would need, in rules terms)

- **Butcher Orgg** ("You may assign this creature's combat damage divided as you choose
  among defending player and/or any number of creatures they control"): an alternative
  assignment dividing all of a creature's damage among the defending player and any of
  their creatures, whether or not it's blocked (an exception to 510.1b–c; its ruling: a
  blocked one whose blockers are gone assigns none). 27 records of (a).
- **Lethal damage determined otherwise** (702.19b's lethal damage): Zilortha ("Lethal
  damage dealt to creatures you control is determined by their power rather than their
  toughness") and Ogre Enforcer ("can't be destroyed by lethal damage unless lethal damage
  dealt by a single source is marked on it"). 10 records of (a), 20 and 21 of the
  four-player and Two-Headed Giant games.
- **Negative power** (Loot, the Anomaly: "If Loot's power is negative, he assigns combat
  damage as though his power were positive"; an exception to 510.1a). 9 records of (a).
- **Damage effects** the reference doesn't model (results not compared): redirection
  (614.9: "deals that damage to [another] instead", redirection shields), "the next time
  ... would deal damage" (615.8), prevention shared among one source's recipients (Cover
  of Winter: "prevent X of that damage" for all the damage a source deals at once),
  "prevent half that damage" (a portion of each event), conditional replacements whose
  condition reads the damage ("if a source would deal 3 or more damage"), "plus X" with X
  counted, "that much damage minus N", shield-counter replacements, and effects on the
  results (life loss, life gain, counters) — 122 records of (a).
- The requirement search over the reference's cap (`SEARCH_CAP`): 56 attack and 32 block checks of (a).
- Two (a) tests that jump steps (a creature listed twice in combat), as before.

## Cards to re-sweep

The landwalk fix (P1-1) touches every landwalk card: `/home/user/wt/n3-notes/resweep-names.txt` (34
names: the landwalk attackers of the Two-Headed Giant disagreements and the test's cards).
Phase 2 changed no engine behavior. Run by the review (see Review: 214 cards in the pool,
428 games, 0 failures).

## Review

Reviewer (Dec 11). Checked every disagreement's class against the CR text (the repository's,
effective 2026-09-25), every ruling of the cards on the boards and in the register entry
(quotes against `data/`), the archived CR texts for the entry's history
(github.com/pit142857/mtg-cr, cloned again), the engine fix (reverted against its tests and
the harness), every new harness translation (read against the engine's code it reads from),
`known.rs` (doctored records), and ran engine mutants against the comparison. Re-ran (a), (b),
(c) default and the requirement-mix brawls; re-swept the landwalk cards.

**Classes.** All four confirmed.
- P1-1 (i). 702.14c names "the defending player"; 508.5 and 805.10e make it, for each
  attacking creature, the player it attacks, the controller of the planeswalker it attacks
  or the protector of the battle it attacks; 805.10d lets every creature of the defending
  team block a creature attacking any of its players (or their planeswalkers and battles).
  Outside shared team turns the blocker's controller is always that player (509.1a, and
  802.4a with attack multiple players; attack left/right, Emperor and Alternating Teams
  have one defending player per creature too), so the fix changes nothing there; it matters
  under shared team turns (Two-Headed Giant, Archenemy's team, 805.1). `can_block` now reads
  `CombatState::defending_player_of`, the defending player recorded as the creature started
  attacking that player, planeswalker or battle (the planeswalker's controller, the
  battle's protector), the same function `could_block_pair` already used (its fallback to
  the blocker's controller is unreachable: `could_block_pair` fails first). Added a test for
  the planeswalker and battle cases (`a_swampwalker_attacking_a_planeswalker_or_battle_looks_at_its_controller_or_protector`:
  Jace Beleren of P3, or P0's Invasion of Azgol protected by P3, P2's Bears blocking; only
  P3's Swamp counts). Rulings: every ruling of the 389 distinct cards on the boards of the
  50 records the fix changes (found by reverting it, 1000 Two-Headed Giant games; 671
  rulings, 32 of them mentioning "walk", a defending player or teams) and of the 226 cards whose
  Oracle text or keywords have a landwalk ability. Those about landwalk all say "defending
  player": Sheoldred, Whispering One (2017-11-17), Livonya Silone (2009-10-01), Dryad
  Sophisticate (2006-02-01), Zombie Musher (2006-07-15: "Zombie Musher can’t be blocked as
  long as defending player controls a snow land."), Barbarian Guides (2014-02-01: "if the
  defending player controls any snow lands with that subtype, the targeted creature can’t
  be blocked"), and Chatterfang, Squirrel General (2021-06-18: "In a Commander game, the
  defending player is the player Chatterfang is attacking or the controller of the
  planeswalker Chatterfang is attacking.", the planeswalker case, already cited by
  `r_p112_triggers`); none names the blocker's controller. Of the test's cards, Marsh
  Threader, Grizzly Bears and Swamp have no rulings and Jace Beleren's one is about its
  ability; Invasion of Azgol's Siege ruling (2023-04-14: "Only creatures controlled by a
  battle’s protector can block creatures that are attacking that battle. ...") bears on
  whether the teammate may block the battle's attacker at all (item 5 below), not on whose
  lands count. Reverted (the defending player
  replaced by the blocker's controller): the three tests fail, and 1000 Two-Headed Giant
  games have 50 disagreeing block records again.
- P1-2 (iii), provisional, confirmed. 510.1 orders the announcements by kind of creature;
  702.22j changes who chooses an attacking creature's assignment "as an exception to the
  procedure described in rule 510.1c", saying nothing of when; 510.1e checks "each attacking
  or blocking creature they control" as a whole; 702.19b counts "damage from other creatures
  that’s being assigned during the same combat damage step"; 805.10f is 510.1 for teams.
  702.22k, the mirror case, raises no such question (a blocker's damage goes to attackers,
  which trample's check never counts). Every quote in the entry is verbatim and dated; the
  review added the pre-M10 history (310.1 of the CR effective 2004-10-01: one stack object
  for all assignments; 502.9b counting damage "that will be assigned at the same time",
  502.9e on assigning non-tramplers first; M10's 702.17b, CR effective 2009-07-08, with
  today's words), the rulings of the other cards the entry names (Mesa Pegasus, Banding
  Sliver, Defensive Formation; none is about the order), and Defensive Formation's same
  question (a creature attacking its controller sharing a blocker with a trampler attacking
  that player's planeswalker or teammate: the engine counts it, the reference's reading 30
  announces it with the player's blockers; not seen, not counted apart). A judge could take
  either reading: provisional is right. The test pins the reading (the Dreadmaw's lethal
  damage asked is 0 and P1 loses 6: both would differ under the other reading).
- P2-1 (iv). The engine drops a prevention effect outside its controller's range of
  influence as 801.13b and its examples require (`r801_examples`, with `cr_example!`), and
  prevents damage to a planeswalker with protection (702.16e, Geyadrone Dihada); the export
  had listed the dropped effects and left out the planeswalker's protection. No engine bug.
  Since the fix the export asks `replacement_in_range` itself, so range of influence on
  prevention is an engine verdict the reference takes as given (it doesn't model 801.13).
- P2-2 (iv). The additional instructions run in `run_post_replacement_effects` after every
  damage event of the batch was emitted, so the engine's triggers see the whole batch; only
  the export's reading of the event list was cut short. No engine bug.

**Problems found and fixed.**
1. Goad was compared against itself. Since phase 2 the export took every requirement from
   the engine's derived list (`combat::attack_requirements`), goad's two (701.15b-c)
   included, so a mistake in the engine's derivation would agree with the reference by
   construction. An engine mutant dropping goad's second requirement ("attacks a player
   other than the goading player if able") gave 0 disagreements in 300 three-player and
   300 four-player requirement-mix brawls. The export now writes the goading players as
   the creature's `goaded_by` (the reference derives the requirements, its reading 20) and
   takes the engine's pair out of its list; the mutant gives 56 and 103 disagreeing records
   (a goaded creature attacking its goader with another opponent attackable). The other
   requirements are filter evaluations the export would have to repeat anyway; the list
   also leaves out the requirements of creatures that can't attack at all
   (`requirements-of-creatures-unable-to-attack`), which under the reference's readings
   (24) changes no declaration's legality.
2. The player who assigns was never compared. Offers recorded the engine's chooser but the
   harness didn't look at it, so who makes a damage assignment (510.1c-d, banding's
   702.22j-k, Defensive Formation) was unchecked: a mutant having the attacking player assign
   the damage of creatures attacking Defensive Formation's controller gave 0 disagreements on
   the records of the engine's Defensive Formation tests (written with the failing tests'
   records kept). Each offer's chooser is now compared with the reference's source chooser
   (any player of that team under shared team turns, 805.10f): 3 disagreeing records under
   the mutant, none without it.
3. `known.rs` could explain away real errors. The reference rejects an announcement at its
   first error, and both banding recognizers looked only at that error: a second blocker of
   the trampler left without lethal damage (`banded-attackers-damage-counts-for-trample`), or
   another creature of the defending player's announcement assigning wrongly
   (`banding-assigner-may-trample-over`), was explained with it. Each recognizer now applies
   its reading to the reference's requests (the banded attackers' damage counted as `prior`
   for the attacking announcement; the attacked player, planeswalker and its controller
   added to a banded trampler's recipients) and re-checks every announcement of the step with
   the engine's answers (`step_legal_under`). Two doctored-record unit tests; both fail with
   the re-check removed. The 22 records of (a) and those of (c) explained before are still
   explained.
4. The register entry gained 702.22k, the history, the missing rulings and Defensive
   Formation's case (above); the landwalk fix gained its planeswalker and battle test.
5. An unregistered judgment call, which the battle case of that test pins: under shared team
   turns the engine lets the protector's teammate block a creature attacking the battle
   (805.10d: "... or a battle protected by one of those players"), where 310.9c says
   "Creatures controlled by other players can’t block those attackers" and the Siege ruling
   (2023-04-14, 35 cards) "Only creatures controlled by a battle’s protector can block
   creatures that are attacking that battle." Both rules came with battles in the CR
   effective 2023-04-14 (archive). Registered provisional
   `battle-attackers-blockable-by-the-protectors-team` (players-multiplayer.md; the
   reference's reading 9 takes the same reading), cited by the test; the ruling stays cited
   by the three-player test where it holds. A conflict between a ruling's words and a CR
   rule for the coordinator to take up.
6. Translations that read the engine's verdict, now stated in the reference README's
   "Differential harness" section: which targets each creature may attack
   (`cant_attack_targets` from the engine's attack options, so "can attack only some
   players", "players can't be attacked" and the like are compared for their interplay with
   requirements, costs and declaration-wide limits, not for which targets they allow), which
   cost to attack applies to which creature and target (`combat::attack_costs`), and which
   prevention or replacement effect applies to which damage (`Game::damage_effects_for`,
   including range of influence). The other new constructs (evasion exceptions, shadow
   customs, "unless others attack/block", "must be blocked by", block costs, Defensive
   Formation, Cunning Giant, "as though unblocked", sectors, `max_attackers_at`, seating,
   goad now) are translated from the restrictions and rules themselves.

**Engine mutants** (each behind an environment variable in one build, removed after; runs
with the review's harness unless marked "before"):

| Mutant | Caught |
|---|---|
| goad's second requirement dropped | before: 0 in 600 multiplayer requirement-mix brawls; after: 159 (attack legality) |
| "must be blocked by N" count raised by one (Gorm the Great) | 3 in 1000 two-player requirement-mix brawls (block legality); 0 in 300 four-player |
| a prevention shield prevents 1 more than it has left | 1 in 1000 default games (Benevolent Ancestor's shield: no legal outcome deals the engine's damage), before the review's changes |
| Defensive Formation's controller not asked | before: 0 on its tests' records; after: 3 (damage chooser); 4 engine tests fail |
| landwalk fix reverted | 50 in 1000 Two-Headed Giant games (block legality); the 3 landwalk tests fail |

**Re-sweep** (`mtg-sim --every-card --threads 2 --names`, the branch's engine): the
implementer's 34 names plus every card with a landwalk ability in its Oracle text or
keywords (226 by a scan of `data/oracle_cards.jsonl.gz`), 231 names: 214 in the pool (17 not
fully supported), 428 games, 0 failures (71 s). (The cards' games are standard, Commander and
Planechase games, none with shared team turns, where alone the fix changes anything; the Two-Headed
Giant comparison above is its real check.)

**Final runs** (the review's harness; seeds 1000–1999 for (c)):

| Source | Records compared (attack / block / damage) | Checks | Unexplained | Explained by a registered reading | Skipped |
|---|---:|---:|---:|---:|---:|
| (a) engine tests (`MTG_COMBAT_SNAPSHOT` set for `cargo test --workspace`) | 23,104 (14,189 / 2,629 / 6,286) | 174,674 | 0 | 22 (`banding-assigner-may-trample-over` 21, `banded-attackers-damage-counts-for-trample` 1) | 49 |
| (b) scenarios | 136 (48 / 41 / 47) | 1,209 | 0 | 1 (banding) | 0 |
| (c) 1000 games, two players (the default) | 15,959 (8,968 / 2,304 / 4,687) | 118,348 | 0 | 0 | 0 |
| (c) 1000 games, 4-player free-for-all, requirement mix, brawling | 36,021 (17,594 / 6,498 / 11,929) | 266,667 | 0 | 17 (banding) | 0 |
| (c) 1000 games, Two-Headed Giant, requirement mix, brawling | 24,255 (10,805 / 5,228 / 8,222) | 180,933 | 0 | 24 (banding 23, banded attackers 1) | 0 |

The same records as the implementer's (6 more in (a): the new landwalk test), more checks (each
offer's chooser), the same explained records, now explained only with the rest of their step
re-checked; checks not made unchanged. (a) was recorded and compared with the review's harness
on a build that still had the mutants' environment-variable gates, inert with no variable set,
removed afterwards with no other change; (b) and (c) ran on the final build. The other four
configurations of the table above weren't re-run.

`cargo test --workspace` passes (35,776 tests, with `MTG_COMBAT_SNAPSHOT` set);
`interpretations --check`, `rulings-coverage --check` and `cargo test -p mtg-data` pass.

**Reference.** No reference problem found that affects a classification: apart from the two
registered readings, the reference agrees with the engine on every compared record of every
run above, goad now included (its reading 20). Its reading 15 (landwalk against the attacker's
defending player, the protector for a battle) is the engine's since P1-1, and its reading 9
(805.10d over 310.9c) is the engine's, now registered (item 5).

**Remaining** (besides the gaps above): the three verdict-reading translations of item 6;
Defensive Formation's case of the P1-2 question (not seen, not recognized); the requirement
search over the reference's cap (56 + 32 checks of (a)); Butcher Orgg, lethal damage by
power or by a single source, negative power (49 records of (a), 20–21 in the four-player
and Two-Headed Giant games).

# nversion-replacement-3: widening the replacement comparison's corpus

Item: docs/agents/items/nversion-replacement-3.md. Branch `wip/nversion-replacement-3`
(worker, Dec 11; reviewed and landed Dec 11, see "Review" at the end).

**Review (Dec 11).** Classification #3 changed: the "destruction first" order is what CR
616.1g requires (a destruction contains the zone change it is, as creating a token contains
its entering), and the rulings make either order regenerate; the reference's reading 9 was
the defect (fixed), the register entry is now decided by the rules. The weekly job's own
configuration (default seed) had seven corpus-deck disagreements to triage that the
implementer's runs didn't: three at a registered reading the harness's label missed, two a
replay that stopped too early, and two **a bug of ours**, fixed: in a batch of zone changes,
a static replacement effect whose source a replacement's instructions moved (one Kalitas
exiling another) stopped applying to the batch's other events (CR 614.4). Also fixed: a
second reference defect, five test errors, the yield file's merge conflict markers, the
hang's handling in the comparison script (work item `mana-solver-x-color-hang`). Every
classification and count below the "Review" heading is the review's.

## What was built

- **Translation by shape** (`crates/mtg-replace-compare/src/ast.rs`, new): our replacement,
  prevention and "can't" effects are translated into the reference's from the shape of
  their definition (`ReplacementDef`, `Restriction`; the log already carried them as JSON),
  not card by card. Events: entering, zone changes, dying, draws, damage (combat only,
  noncombat), life gained, lost and lost to damage, counters (any, by an effect), tokens,
  destructions, losing the game, steps and turns beginning. Filters: card types (one, or
  "any of"), subtypes, colors, token/nontoken/card, controller and owner (you, an
  opponent), this/another, a permanent, tapped/untapped, a name, a counter, a zone, the
  object an Aura is attached to, an object a resolved effect was locked to. Actions:
  another destination, entering tapped/untapped/with counters/under your control/
  transformed/as a copy, "as this enters" choices (color, player, opponent, creature type,
  card type, basic land type, words), prevention (all, N, a shield's remaining amount),
  multiplied/increased/decreased amounts (damage, counters, tokens, life gained or lost),
  regeneration, life floors, instructions instead of the event or after it (draws, life
  gained or lost, "your life total becomes N", counters put on or removed from this,
  tokens, exiling the top of a library, "that player [does ...]", "that many", moving
  everything a player owns in some zones). The parts one printed ability was compiled
  into are one effect. Shield and finality counters (CR 122.1c, 122.1h) and Ashiok's
  custom effect on paying life are translated too. `corpus.rs` keeps the ~45 cards whose
  effects need more (entering costs and sacrifices, conditions).
- **Reference constructs** (`crates/mtg-replace-ref`, each with a test citing the CR or
  rulings, written from them alone): `Action::All` (one effect modifying the event in
  several ways, CR 614.1c, 616.1); `modify_count` on life gained and lost ("you gain twice
  that much life instead", CR 614.1a, Boon Reflection's and Rhox Faithmender's rulings);
  `Template::SetLife` (CR 119.5, Lich's Mirror's ruling); `Template::MoveAll` (Lich's
  Mirror's rulings: permanents you own, whoever controls them; not spells on the stack or
  exiled cards).
- **The log** (`crates/mtg-engine/src/replace_log.rs`, hook calls elsewhere): an entering
  permanent's own replacement abilities as it would exist on the battlefield, with the
  number an "enters with X counters" effect would put (computed by the pipeline's own
  helper, `Game::enter_counters_amount`, extracted from `replacement.rs`); whether a
  destruction can be regenerated; the kind and locked objects of each "can't" effect;
  objects that are copies of cards or spells; a static ability's condition (one on how its source was cast, flashback's, is translated; the others are skipped, since they may stop holding during the group: two Phials of Galadriel); toxic; a shared team life; a losing
  player's graveyard. Destructions (`destroy_by`, `destroy_all_by`, lethal damage in
  `sba.rs`) and losses of the game (`lose_game`) are batches whose zone changes and
  replacing instructions follow from them; instructions a replacement effect leaves for
  after its event (CR 121.7: "draw that many cards instead") follow from that event.
  Hook calls only; off, nothing changes (the engine's tests pass with the log on).
- **Comparison** (`compare.rs`): destructions with the zone changes they become, and with
  the moves and losses of the same check of state-based actions; every permanent there
  before and after that either side changed (tapped, damage marked, counters: so
  regeneration, shield counters' removals and damage marked); counters a permanent entered
  with taken from the game afterwards; life a "can't" stops; `logs --shapes` (the shapes
  of the definitions not translated, largest first); labels for the readings registered.
- **Corpus-biased random decks**: `mtg-replace-compare pool FILE` writes the fully
  supported cards with a replacement or prevention effect (2,316), `mtg-sim
  --random-decks --random-pool FILE` draws random decks' spells from them only
  (`random_deck_from`), and `scripts/replace_compare.sh` runs them as a source of its own.

- **Harness limits made explicit** (skipped with a reason of their own instead of being
  counted as untranslated): a shared team life (CR 810.9), toxic (702.164c), damage dealt
  as though its source had wither (a rule effect), a prevention effect following a
  permanent spell to its permanent (400.7c), a permanent entering transformed (614.12,
  712.14a), an object two simultaneous events would move (400.6, Lich's Mirror's ruling),
  an "as enters" choice of a type other effects look at (614.12; layers), entering as a
  copy of something that isn't a permanent (its copied abilities aren't logged).

## Counts

"Compared": groups (a batch of simultaneous events with what followed from it) where at
least one side applied an effect and both sides could be run; "trivial": no effect on
either side; "skipped": the group couldn't be put to the reference, by reason. Before:
the nversion-replacement-2 review's run. After: this item's final run (Dec 11, the code as
committed).

| Source | Before: compared / agree / disagree / trivial / skipped | After: compared / agree / disagree / trivial / skipped |
|---|---|---|
| Scenarios (`scenarios`) | 82 / 78 / 4 / 67 / 20 | 82 / 78 / 4 / 67 / 2 |
| Engine tests (`cargo test --workspace` with the log on; after: 35,687 tests passed, 0 failed) | 2,007 / 1,995 / 12 / 61,061 / 14,881 | 7,181 / 7,143 / 38 / 56,020 / 5,297 |
| Corpus decks (`mtg-sim --deck corpus.txt --deck corpus.txt --cards compiled --games 200 --seed 11`) | 4,233 / 4,039 / 194 / 13,423 / 1,092 | 4,233 / 4,039 / 194 / 13,423 / 14 |
| Random decks (`mtg-sim --random-decks --games 300 --seed 7`, `--min-applied 2`) | 0 / 0 / 0 / 0 / 34 | 13 / 12 / 1 / 0 / 21 |
| Corpus-biased random decks (new: `mtg-sim --random-decks --random-pool pool.txt --games 300 --seed 7`; the run stops at game 146, see "Found on the way") | — | 1,620 / 1,591 / 29 / 11,533 / 709 |

Every disagreement in every source is at a registered reading ("0 to triage").
The three `mtg-sim` sources were logged by the engine as of c5b74cc, before the log
carried a static ability's condition (so flashback's exile is skipped there, as an
untranslated effect, rather than compared); the harness that read them is the final one.
`scripts/replace_compare.sh` now runs all five sources (the corpus-biased one with
`mtg-replace-compare pool`) and exits 1 on a disagreement to triage.

Skipped, by reason, before → after:
- Scenarios: 18 destructions → 0 (compared with their zone change); 2 game over → 2.
- Engine tests: untranslated effects 8,593 (1,780 sources) → 3,997 (950 sources): Lich's
  Mirror 1,026 → 0 (4 groups now skipped for 400.6), Solitary Confinement 201 → 0, Copy
  Enchantment 193 → 12, Sculpting Steel 174 → 0; the largest left are Dynamic Cloner 80,
  Vesuva 68, Aven Riftwatcher 65, Kavu Titan 48, Meddling Mage 45, Wheel of Sun and Moon
  42, Grumgully 33, Fiery Temper 30; untranslated "can't" effects 830 (145 sources) → 409
  (96; Grafdigger's Cage 22, Sigarda, Host of Herons 21 the largest); entering as a copy
  from the start 2,419 → 116 (now only copies of an object that isn't a permanent); token
  copies 495 → 21 (the same); destructions 2,185 → 0; merged permanents 137 → 135;
  "an effect of a permanent that entered or became a copy during the event" 102 → 101;
  limited range of influence 78 → 73; keyword actions 28 → 30 (Mill 18, Explore 3, Learn
  3, Planeswalk 2, Scry 2, Connive 1, Proliferate 1); game over 14 → 14. New reasons
  (groups that were counted as untranslated before): a shared team life 331, 400.7c 42,
  toxic 8, as though wither 6, entering transformed 5, "as enters" type choices 5, 400.6
  4. (The totals differ from before because a destruction and the zone changes it
  becomes are now one group, and the suite has grown.)
- Corpus decks: 1,078 destructions → 0 (each now in its zone change's group, so the compared count is unchanged); 14 "an effect of a permanent that entered or
  became a copy during the event" → 14.
- Random decks: 33 untranslated effects (21 sources) and 1 token copy → 21 untranslated
  effects (11 sources: Battletide Alchemist 6, Copy Artifact 3, Machine God's Effigy 2,
  Sawhorn Nemesis 2, Warrior en-Kor 2, Estrid's Invocation, Sakashima of a Thousand
  Faces, The Sound of Drums, Thunderstaff, Undergrowth Champion 1 each).
- Corpus-biased random decks: 596 untranslated effects (232 sources; the largest
  Abundance 21, The Mindskinner 15, Dermotaxi 12, Pithing Needle 12), 10 untranslated
  "can't" effects (4 sources), 89 "as enters" type choices, 11 400.7c, 1 400.6, 1 Learn,
  1 token copies of a nonpermanent.

Disagreements by registered reading, after: scenarios `dig-chosen-then-rest-separate-moves`
2, `replacing-instructions-run-as-the-effect-applies` 2; engine tests `damage-life-loss-per-source` 9,
`dig-chosen-then-rest-separate-moves` 8, `replacing-instructions-run-as-the-effect-applies`
8, `destruction-replacements-before-zone-change-replacements` 7,
`life-floor-counts-life-gained-in-the-same-damage-event` 2,
`prevented-this-way-once-per-instance` 2, `entering-counter-modifiers-after-enters-with` 1,
`land-played-this-way-enters-tapped-is-ordered` 1;
corpus decks `damage-life-loss-per-source` 109, `dig-chosen-then-rest-separate-moves` 75,
`replacing-instructions-run-as-the-effect-applies` 10; random decks
`damage-life-loss-per-source` 1 (Heart-Shaped Herb); corpus-biased random decks
`damage-life-loss-per-source` 23, `replacing-instructions-run-as-the-effect-applies` 4
(Crumbling Sanctuary's exile of the top of a library as a sequence),
`destruction-replacements-before-zone-change-replacements` 2 (Duskworker or Drudge
Skeletons with Rest in Peace or Magus of the Will).

## Disagreements and triage

Every disagreement class this item's runs found, in the order found. "Ours" is our
engine; "ref" the reference. The evidence was checked against the CR text and every
ruling of the cards involved (`zcat data/rulings.jsonl.gz`, by oracle id).

| # | Where found | Cards | Ours | Reference | Class | Evidence | Fix / register |
|---|---|---|---|---|---|---|---|
| 1 | corpus-biased decks; engine tests (`r_p041_shields`, Phantom and Undergrowth tests) | Undergrowth Champion, Oathsworn Knight, Phantom Nantuko / Phantom Tiger, blocked by several creatures | one counter removed for all the damage prevented at once | one counter removed per damage event | **reference bug** | CR 615.5; Undergrowth Champion (2015-08-25): "If Undergrowth Champion is dealt damage from multiple sources at the same time (for example, if it's blocked by multiple creatures), its prevention effect will apply once to all that damage. You'll remove only one +1/+1 counter."; Oathsworn Knight (2019-10-04), Phantom Tiger (2022-12-08) the same | ref `engine.rs`: `prevent`'s additional effect once per (effect, recipient) per step (`PendingThen`); test `cr615::r615_5_a_prevention_effects_additional_effect_happens_once_for_damage_from_several_sources` (fails without the fix) |
| 2 | engine tests (Nine Lives), corpus-biased decks (Ironscale Hydra wording) | Nine Lives, Ironscale Hydra | a counter for each source's damage prevented | (after fix 1) one counter in all | reference vocabulary (the fix's other side): the source wording | Nine Lives (2020-06-23): "If more than one source deals damage to you at once, prevent the damage from each of them and put that many incarnation counters on Nine Lives"; Ironscale Hydra (2020-01-24): "You put only one +1/+1 counter on Ironscale Hydra per creature whose combat damage is prevented, no matter how much damage would have been dealt." | new `Action::PreventEach`, used by the harness for effects worded "if a source / a creature would deal damage"; test `cr615::r615_5_a_source_wording_prevention_puts_a_counter_for_each_source` |
| 3 | engine tests (`r_p047_die_exile::annihilating_fire_creature_can_still_regenerate`, `r614_audit_replacement::a_regenerated_creature_isnt_exiled_by_kalitas`, `r_p134_removal`), corpus-biased decks (Duskworker or Drudge Skeletons with Rest in Peace or Magus of the Will) | a regeneration shield with Rest in Peace, Magus of the Will, Annihilating Fire, Kalitas | the destruction's effects first (regenerates), no choice offered | the destruction and the zone change one event: the player chooses among regeneration and the zone-change effects (reading 9) | reading (a deviation of ours from 616.1) | 616.1, 616.1e, 616.1f and its example, 614.6, 614.8, 701.8a, 701.19a; Bane of Progress (2013-10-17), Annihilating Fire (2012-10-01, 3), Rest in Peace (2018-03-16, 3), Duskworker (2004-12-01), Magus of the Will (2020-08-07, 6), Kalitas (2016-01-22) | registered `destruction-replacements-before-zone-change-replacements` (provisional deviation); tests `tests/cr/r616_001_destruction_then_zone_change_replacements.rs` (2). With a destination change only, the outcome is the same either way (Bane of Progress's ruling); the order matters only for a replacement of the death (Kalitas), where the engine never lets the player give up the regeneration |
| 4 | engine tests (`r_p002_replacement::a_next_time_prevention_covers_all_of_a_source_s_simultaneous_damage`) | Awe Strike on a trampler blocked | one life gain of the whole amount prevented (6) | one life gain per damage event prevented (2 and 4) | reading | 615.5, 615.8, 119.9; Awe Strike has no rulings; Ajani's Pridemate (2024-11-08, 3: one lifelink creature's damage to several recipients is one life gain event); Glarecaster (2004-10-04) | registered `prevented-this-way-once-per-instance` (provisional); test `tests/rulings/r_prevented_this_way_once_per_instance.rs` (Ajani's Pridemate gets one counter) |
| 5 | engine tests (`r614_audit_counters::evil_reawakened_counters_and_spike_feeders_are_one_entry_for_hardened_scales`) | Hardened Scales, Spike Feeder | the "enters with" effect applied first, then Hardened Scales, no choice | offered both to be ordered | reading (decided) | existing entry | cited `entering-counter-modifiers-after-enters-with` (decided); the harness labels it |
| 6 | engine tests (`r616_001_land_played_this_way_enters_tapped`) | Heart of Yavimaya played with Lightstall Inquisitor's permission ("Each land played this way enters tapped"; Kaldring's the same) | with the tapped term applied first, Heart's own replacement puts it onto the battlefield as a new event: untapped | the modified event carries on: tapped | reading (existing, provisional) | existing entry | cited `land-played-this-way-enters-tapped-is-ordered` |
| 7 | engine tests (`entering_together_order::mox_diamond_and_golgari_grave_troll...`, `r_p176_return::darkness_crystal...`, `r400_examples::...last_duelist...`, `damage_removal::...exile_instead...`, Kalitas tests); corpus-biased decks (Crumbling Sanctuary: "If damage would be dealt to a player, that player exiles that many cards from the top of their library instead.") | Mox Diamond, The Darkness Crystal, Last Duelist, a custom "exile instead", Kalitas, Crumbling Sanctuary | the replacing instructions run as the effect applies, in our order | the replacing sequences after the step's other events (reading 3) | reading (decided by the rules) | 614.6 (the existing entry's evidence) | cited `replacing-instructions-run-as-the-effect-applies`; the harness's grouping label now also covers a sequence of one-zone moves (Crumbling Sanctuary's exiles) and a custom "Exile Instead" |
| 8 | engine tests (Protection of the Hekma, Valkmira, Benevolent Ancestor, Sphere of Law, Mirrorwood Treefolk, Impulsive Maneuvers, Jeska, Winter's Chill, Scholar's Cup), corpus-biased and random decks | prevention or amount effects on damage from several sources to a player | one life loss per source | one per player | reading (existing, provisional) | existing entry | cited `damage-life-loss-per-source` |
| 9 | engine tests (`r120_examples::prevention_that_gains_life_is_applied_before_a_life_floor_looks_at_the_event`) | Worship with Awe Strike | the floor counts the life gained in the same event | it doesn't | reading (existing, provisional) | existing entry | cited `life-floor-counts-life-gained-in-the-same-damage-event` |
| 10 | engine tests (Underrealm Lich with Vnwxt; with few cards in the library) | Underrealm Lich | two zone changes | one | reading (existing, provisional) | existing entry | cited `dig-chosen-then-rest-separate-moves` |

Harness limits found (skipped with a reason, documented in the harness README or the
reference's "What it doesn't cover"): a prevention effect following a permanent spell to
its permanent (CR 400.7c: Circle of Protection: Red's shield on Keldon Marauders, a test
spell; the reference's input can't relate the spell's object to the permanent); a
permanent entering transformed (Moonlight / Day Face, Warp Gate: 712.14a, its back face
isn't in the reference's input); Lich's Mirror's choice when a permanent the player owns
dies at the same time as they lose (400.6); an "as enters" creature type choice other
effects on the entering permanent look at (Rukarumel: 614.12 with layers, which the
reference doesn't have); damage dealt as though its source had wither (Everlasting
Torment: a rule effect); toxic; shared team life; Two-Headed Giant.

Harness artifacts found and fixed on the way (not disagreements of the engines):
regeneration's tap and damage removal events; resolved effects locked to objects named
only in the effect; the parts of one compiled ability counted as several effects; an ice
counter's destination (Draugr); Body Double's and Dynamic Cloner's copy candidates;
Lich's Mirror's events outside the record (now the lose-game batch); draws a replacement
leaves for after its event (now followups); an "enters with X" amount evaluated inside
the hypothetical permanent (now outside, by the pipeline's own helper); "can't be
regenerated"; Crafty Cutpurse's control change on tokens; a choose-an-option default;
color labels; counters that can't be put; spell copies taken for cards; life a "can't"
stops at the time it's performed; "can't enter" effects; a state-based loss (The Last
Duelist); Blightbeetle's "can't" as a restriction; Arlinn's changeling (all creature
types); ids reused by a token (Tomb of Aclazotz); conditional statics ("as long as",
"while"); Parallel Lives' attack-trigger choices; players who left the game.

## Bugs fixed

Ours: none. Every disagreement was a reading (two new, provisional) or the reference's.
(Review: one, found in the weekly configuration's corpus decks, and #3 is decided by the
rules, not a deviation; see "Review".)

Reference (`crates/mtg-replace-ref`): `prevent`'s additional effect happens once for all
the damage one prevention prevents to a recipient at the same time (#1). New constructs,
each with a test from the CR and rulings alone (not counted as bugs): `Action::All`,
`modify_count` on life gained and lost, `Template::SetLife`, `Template::MoveAll`,
`Action::PreventEach` (README, "Added by nversion-replacement-3"). Reference suite:
127 tests pass.

No every-card re-sweep: no engine behavior changed (the engine edits are the log's hook
calls and the extraction of `enter_counters_amount` from `replacement.rs`, a refactor
with the same result; the engine's tests pass with the log on and off).

## Register entries

New, in `docs/interpretations/replacement-prevention.md`, each pinned by a test, both
provisional (awaiting the user): `destruction-replacements-before-zone-change-replacements`
(a deviation: 616.1 gives the player the choice the engine doesn't offer),
`prevented-this-way-once-per-instance` (an interpretation). Cited:
`entering-counter-modifiers-after-enters-with` (decided),
`land-played-this-way-enters-tapped-is-ordered`, `replacing-instructions-run-as-the-effect-applies`,
`damage-life-loss-per-source`, `life-floor-counts-life-gained-in-the-same-damage-event`,
`dig-chosen-then-rest-separate-moves`, `next-time-damage-batch`. Index regenerated
(`docs/INTERPRETATIONS.md`, `docs/DECISIONS.md`).

## Found on the way (outside this item)

- **A hang in the mana payment solver** (`mana_abilities.rs`: `solve` → `pay_x` →
  `try_each`, recursing over X's units): the corpus-biased run's game 146 (seed 7) gets
  no decision for 60 s while activating an ability with X whose X has to be paid with
  mana of particular colors (deck 1 is Plains, Atalya, Samite Master — "Spend only white
  mana on X" — Jeweled Torque, Manascape Refractor, Sphere of Grace ...). Reproduce:
  `mtg-replace-compare pool target/pool.txt; mtg-sim --seed 7 --only 146 --players 2
  --random-decks --random-pool target/pool.txt --max-turns 100`. Not a replacement
  issue and not fixed here (the solver is shared core code); it needs an item of its own.
  `mtg-sim` exits on a hang, so the corpus-biased source's counts above come from games
  0–145 of seed 7.

## Remaining gaps

- Untranslated effects still skip the most groups: in the engine tests the largest are
  Dynamic Cloner (80) and Vesuva (68: copies of something not yet a permanent, whose
  copied abilities aren't logged), Aven Riftwatcher (65), Kavu Titan (48), Meddling Mage
  (45: "can't be cast" isn't a replacement), Wheel of Sun and Moon (42), Grumgully (33);
  `logs --shapes` lists them by shape. Most are conditional effects ("as long as", "if
  it was kicked"), costs paid as a permanent enters, or effects whose condition looks at
  layers.
- "Can't" effects outside life, losing and winning, entering and sacrifice (Grafdigger's
  Cage, Sigarda's "can't make you sacrifice") are skipped.
- The destruction reading (#3) can't be compared further without the engine making the
  destruction and its zone change one event (the entry's alternative A).
- What the harness can't show: a permanent entering transformed, 400.7c's spell to
  permanent, 400.6's choice, choices other effects look at through layers, a shared
  team life; non-batch single events have no game afterwards logged, so marked damage,
  tapping and counters removed are compared for batches only.
- The corpus-biased run stops at the mana-solver hang above until it's fixed.

## Review (Dec 11)

A max-effort review re-checked every classification against the CR text and every ruling
of the cards involved (all dates), mutated each new reference construct and fix against
its tests, re-ran the sources in the configuration the weekly job runs (`mtg-sim`'s
default seed, 300 games each; the implementer's runs used seeds 7 and 11), triaged the
corpus-deck disagreements ci-3's first run of that job had handed to this item (docs/CI.md:
eight "to triage"; the implementer's seed-11 run doesn't have them), and fixed what it
found. **One bug of ours** (the triage of those: a batch's static replacement effects
stopped applying once a replacement's instructions moved their source), two reference
defects besides the implementer's, five test errors.

### Each classification

| # | Class (implementer) | Review | Why |
|---|---|---|---|
| 1 | reference bug | confirmed | Undergrowth Champion (2015-08-25), Oathsworn Knight (2019-10-04) and the Phantoms (Tiger, Nantuko, Centaur, Flock, Nomad, Wurm, Nishoba: 2022-12-08): damage from several sources at once, "its prevention effect will apply once to all that damage", "only one +1/+1 counter is removed"; CR 615.5. The reference's test fails with its additional effect per damage event again (mutant M1). The test cited Undergrowth Champion's and Oathsworn Knight's rulings with only Phantom Tiger set up; their wording differs ("while it has a +1/+1 counter on it"): now each card's wording is a case (test errors). The fix keys the additional effect by effect and recipient; no ruling speaks of several recipients, which is #4. |
| 2 | reference vocabulary | confirmed | Nine Lives (2020-06-23): "If more than one source deals damage to you at once, prevent the damage from each of them and put that many incarnation counters on Nine Lives"; Ironscale Hydra (2020-01-24): "only one +1/+1 counter ... per creature whose combat damage is prevented". `PreventEach` made per recipient fails its test (M2). The test cited Ironscale Hydra's ruling without it: now a case of its own (test error). The harness picks the construct by wording ("if a source / a creature would deal damage"), the distinction those rulings draw. |
| 3 | reading: a provisional deviation of ours from 616.1 | **changed: decided by the rules; ours is right, the reference's reading 9 was the defect (fixed)** | 616.1g: "one replacement or prevention effect may apply to an event, and another may apply to an event contained within the first event. In this case, the second effect can't be chosen until after the first effect has been chosen", with the example "entering the battlefield is an event contained within the event of creating a token"; 701.7a defines creating a token as putting it onto the battlefield, 701.8a destroying a permanent as moving it to its owner's graveyard, in the same words: the zone change is contained in the destruction, so a regeneration shield (or shield counter, umbra armor) is chosen before "would die" / "would be put into a graveyard" effects, with no choice between the two kinds: what the engine does. Under the other reading (both offered, 616.1e) the outcome is the same: a destroyed permanent a replacement effect moves elsewhere is still destroyed (Bane of Progress 2013-10-17, Hellfire 2009-10-01 "won't affect whether a creature is destroyed or not", Saw in Half 2025-09-19, Kalitas, Bloodchief of Ghet 2013-07-01, Terastodon 2013-07-01), so the shield, which isn't optional, still replaces it (Annihilating Fire 2012-10-01: "The creature can still regenerate."). The implementer's premise that Kalitas applied first "would leave no destruction for the shield" is what those rulings rule out; the reference did that (its reading 3 makes Kalitas's exile and Zombie a sequence that ended the destruction), so a player could have had the creature exiled despite its shield. Reference: `on_destruction`, CR 616.1g (test `cr616::r616_1g_a_destruction_contains_the_zone_change_it_is`, fails without it); README reading 9 rewritten; the harness's label for it removed (the reference now agrees: no such disagreement in any run). Register entry rewritten: interpretation, decided (by the rules), every ruling quoted; the engine tests cite 616.1g. |
| 4 | reading (provisional) | confirmed, provisional | 615.8 ("the next instance of damage from that source, regardless of how much damage that is"), 615.5, the decided `next-time-damage-batch`: one prevention, one additional effect (6 life). Supporting, added to the entry: Ajani's Pridemate (2024-11-08) "If you gain an amount of life ... "equal to the number" of something, that life is gained as one event", and Unstable Footing (2009-10-01) / Leyline of Punishment (2010-08-15) "Such effects are applied only once per source of damage". The alternative's best argument, added: each recipient's damage is a damage event of its own that the effect prevents, and the once-only rulings all have one recipient. No ruling of a card with a one-use "prevented this way" effect decides it; Awe Strike has none. The test cited Ajani's Pridemate's lifelink ruling with no lifelink in it (test error; the ruling is cited by `k702_015_lifelink`). |
| 5 | reading (decided) | confirmed | `entering-counter-modifiers-after-enters-with`; the label needs exactly the order offered to differ. |
| 6 | reading (provisional) | confirmed | `land-played-this-way-enters-tapped-is-ordered`: ours untapped with the tapped term applied first, as the entry says (614.5); the reference carries the term into Heart's own move. |
| 7 | reading (decided by the rules) | confirmed, and see the bug below | `replacing-instructions-run-as-the-effect-applies`: the order of a batch's events only. But the entry's "accepted corner" (later events see what the instructions did, "no card is known where that changes the outcome") was wrong for an effect whose source the instructions moved: the bug below. |
| 8 | reading (provisional) | confirmed | `damage-life-loss-per-source`. |
| 9 | reading (provisional) | confirmed | `life-floor-counts-life-gained-in-the-same-damage-event`. |
| 10 | reading (provisional) | confirmed | `dig-chosen-then-rest-separate-moves`. |
| 11 | (not triaged: the weekly configuration's corpus decks, ci-3's "Worship ×3") | reading (existing) | Worship with a lifelink creature's damage in the same combat damage step (ThreadId 110, 34, 98): ours looks at the life total after the event's life gain and doesn't apply the floor (1 − 2 + 5 = 4), the reference applies it to the loss alone (1, then + 5 = 6): `life-floor-counts-life-gained-in-the-same-damage-event`. The harness's label needed the reference to have lost some life; its floor had reduced the loss to nothing (no event, 119.10). Label widened (only life lost, by a player who gains life in the event, ours more, a corpus floor applied). |
| 12 | (ci-3's "Essence of the Wild with Clone/Phyrexian Metamorph ×2") | harness artifact | A Clone (and a Metamorph) entering with 35 (85) copies of Essence of the Wild on the battlefield: the same events on both sides; the choices among the copy effects differed from the 24th on because the replay (reference decisions matched to our choices by value, positionally, rerun "until stable") stopped after 12 runs, each fixing a few more decisions. It now runs until stable, up to the number of decisions (at most 512); both agree. |
| 13 | (ci-3's "Kalitas with Leyline of the Void and Doubling Season"; ThreadId 34 and 300) | **our bug, fixed** | Two Kalitases (one each) dying together: the first offered was exiled by the other's effect as that effect applied (#7), so its own effect no longer applied to its opponent's creatures dying at the same time: they died (to the graveyard), and its controller got no Zombies; with the opponent's Leyline of the Void, the choice between Leyline and that Kalitas wasn't offered (616.1); two Anafenzas, the Foremost the same. CR 614.4 (the effects that exist as the simultaneous event is proposed apply to it) and Kalitas's ruling (2016-01-22: "If Kalitas dies at the same time as creatures your opponents control, those creature cards will be exiled and you'll get that many Zombies."). Fix: `move_objects` keeps the static replacement abilities that existed as a batch of two or more zone changes was proposed (`ZoneState::batch_statics`, inherited by the batches its replacements' instructions make), and `replacement_candidates` adds those whose source has since left. Tests `tests/cr/r614_004_batch_keeps_effects_of_moved_sources.rs` (both orders of the objects; the choice with Leyline offered and each answer's outcome), both failing without the fix. Register `replacing-instructions-run-as-the-effect-applies`: the corner corrected. |

### Problems found and fixed

- **The yield file carried merge conflict markers** (the merge of origin, 46bdd6f, had
  committed `docs/agents/yield.tsv` with `<<<<<<<`/`>>>>>>>` around this item's row and two
  others): resolved keeping all three rows.
- **Engine bug** (#13 above), with its tests and register correction.
- **Reference**: 616.1g for destructions (#3); `Action::All`'s 616.1b–d step was its first
  part's, so an effect entering a permanent tapped and under your control (its control
  part last) would have been offered among the 616.1e effects: now the first step any part
  falls under (test `cr616::r616_1b_one_effect_with_a_control_part_is_chosen_first`, fails
  with the old tier). Every construct the implementer added was mutated against its test:
  the additional effect per damage event (M1), `PreventEach` as `Prevent` (M2), life
  `ModifyCount` removed (M3), `SetLife` doing nothing (M4), `MoveAll` by controller (M5),
  `All` applying its first part only (M6): each fails its test. Each was written from the
  CR and the rulings it cites (119.5; Lich's Mirror's, Boon Reflection's, Rhox
  Faithmender's, Nine Lives's, Ironscale Hydra's rulings; 614.1c), not from our engine.
- **Test errors (5)**: ruling citations without their card set up: Rhox Faithmender's (the
  life-doubler test set up two Boon Reflections; now each card), Undergrowth Champion's and
  Oathsworn Knight's (#1), Ironscale Hydra's (#2); Ajani's Pridemate's lifelink ruling in
  the Awe Strike test (#4). Rulings coverage unchanged (31,886 texts cited; each is cited
  elsewhere or now exercised).
- **Harness**: the replay's run cap (#12); the life-floor label (#11); the destruction
  label and the replay's "destruction's effects first" preference removed (dead once the
  reference follows 616.1g); `logs` now counts log lines that aren't a record (a process
  stopped mid-write) instead of dropping them silently, prints skipped groups' reasons
  with `-v`, and `--agreements` prints what agreeing groups compared (used for the
  spot-checks below).
- **The mana-solver hang**: reproduced (seed 7, game 146: `HANG ... no decision for
  60s`); gdb shows `pay_x` → `try_each` → `solve` recursing once per unit of X, an
  exponential search, not an infinite one. Work item
  `docs/agents/items/mana-solver-x-color-hang.md` (why with the repro and stack, the work,
  acceptance). `scripts/replace_compare.sh` already survived it (`mtg-sim`'s hang check
  ends the run with status 2 and the games before it are compared), but silently: it now
  keeps each `mtg-sim` report (`target/replace-compare/NAME-games.txt`, uploaded by the
  weekly job), prints the HANG/PANIC/SLOW/RULES lines, and bounds each run with `timeout`
  (`REPLACE_COMPARE_SIM_TIMEOUT`, an hour); documented in the script, docs/CI.md and the
  item. The weekly job's reproduce hint named the script's game logs, which the script now
  deletes after comparing them: it names the `mtg-sim` lines to rerun instead (and
  docs/CI.md's copy). docs/CI.md records the triage of ci-3's eight.
- `replacement.rs`: the extraction of `enter_counters_amount` had taken
  `entering_controller`'s doc comment; restored. The extraction itself is the same code
  with the same arguments.

Checked and fine: the log's new hooks (`post_begin`, the destruction and lose-game
batches) are a flag check when the log is off; with it on, `begin`'s extra `recompute`
follows `with_hypothetical_entry`, which already recomputed, so it does nothing; the
engine has no card names and no new panics (two `expect`/`panic!` on file errors in the
CLIs); `mtg-sim --random-pool` only narrows the random decks' spells, and its reproduce
line carries the pool; skip reasons are each explicit (no group is dropped without one;
the new 400.7c, transformed, 400.6, layers, toxic, as-though-wither and team-life reasons
are named harness limits).

### Counts (the review's runs)

The configuration the weekly job runs (`scripts/replace_compare.sh 300`: `mtg-sim`'s default
seed), with the engine, the reference and the harness as they land; "before" is the same
configuration with the code as the implementer left it (a review run, Dec 11).

| Source | Before (implementer's code) | After (as landed) |
|---|---|---|
| Scenarios | 82 / 78 / 4 / 67 / 2 | 82 / 78 / 4 / 67 / 2 |
| Engine tests (`cargo test --workspace` with the log: 35,712 passed, 0 failed) | 7,181 / 7,143 / 38 / 56,020 / 5,297 (the implementer's run, its log format) | 7,191 / 7,158 / 33 / 56,476 / 5,301 |
| Corpus decks (`--deck corpus.txt` ×2, `--cards compiled`, 300 games) | 7,075 / 6,771 / 304 (297 at readings, **7 to triage**) / 19,439 / 43 | 7,075 / 6,773 / 302 (all at readings) / 19,439 / 43 |
| Corpus-biased random decks (`--random-pool`, 300 games; no hang at this seed) | 3,299 / 3,248 / 51 / 24,400 / 1,913 | 3,299 / 3,248 / 51 / 24,400 / 1,913 |
| Random decks (300 games, `--min-applied 2`) | — | 21 / 18 / 3 / 0 / 18 (21,768 groups with fewer than 2 effects applied) |

(compared / agree / disagree / trivial / skipped.) 17,668 groups compared in all. Every
disagreement left is at a registered reading, 0 to triage in every source. The
implementer's own configurations (seed 11 corpus decks, seed 7 random and corpus-biased
decks) are in "Counts" above.

Disagreements by reading, after: engine tests `replacing-instructions-run-as-the-effect-applies`
10 (8 + the two new Kalitas tests), `damage-life-loss-per-source` 9,
`dig-chosen-then-rest-separate-moves` 8, `life-floor-counts-life-gained-in-the-same-damage-event`
2, `prevented-this-way-once-per-instance` 2, `entering-counter-modifiers-after-enters-with` 1,
`land-played-this-way-enters-tapped-is-ordered` 1 (the seven
`destruction-replacements-before-zone-change-replacements` groups now agree: the
reference follows 616.1g); corpus decks `damage-life-loss-per-source` 165,
`dig-chosen-then-rest-separate-moves` 124, `replacing-instructions-run-as-the-effect-applies`
10, `life-floor-counts-life-gained-in-the-same-damage-event` 3; corpus-biased decks
`damage-life-loss-per-source` 46, `replacing-instructions-run-as-the-effect-applies` 5;
random decks `damage-life-loss-per-source` 2, `replacing-instructions-run-as-the-effect-applies` 1.

Skipped, by reason, after: engine tests: untranslated effects 3,998 (950 sources; Dynamic
Cloner 80, Vesuva 68, Aven Riftwatcher 65, Kavu Titan 48, Meddling Mage 45, Wheel of Sun and
Moon 42, Grumgully 33), untranslated restrictions 410 (96; Grafdigger's Cage 22, Sigarda 21),
shared team life 331, merged permanents 135, entering as a copy of a nonpermanent 116, an
effect of a permanent that entered or became a copy during the event 101 (spot-checked: a
Clone entering as a copy of a corpus card, whose copied "as enters" abilities have the
entering Clone as their source), limited range of influence 73, 400.7c 42, token copies of a
nonpermanent 23, keyword actions 30 (Mill 18, Explore 3, Learn 3, Planeswalk 2, Scry 2,
Connive 1, Proliferate 1), game over 14, toxic 8, as though wither 6, entering transformed 5,
"as enters" type choices 5, 400.6 4. Corpus decks: an effect of a permanent that entered
during the event 28, untranslated "(no source)" 15. Corpus-biased decks: untranslated effects
1,565 (360 sources; Zur's Weirding 71, Abundance 68, Parallel Thoughts 41, Ghosts of the
Innocent 40), "as enters" type choices 272, untranslated restrictions 35, 400.7c 34, keyword
actions 7. Random decks: untranslated effects 18 (10 sources).

Spot-checked agreements (`logs --card NAME --agreements`), each comparing real events:
Lich's Mirror (1,019 groups: everything its controller owns to the library, seven draws,
the life gain to 20), Solitary Confinement (201), Sculpting Steel (165) and Copy Enchantment
(182) entering as copies, Ashiok (5: a Breeding Pool's life payment exiling the top of the
library), shield counters (11) and finality counters (2), regeneration shields and Drudge
Skeletons (44; tapping and damage removal compared through the game afterwards).

### Register entries (the review)

In `docs/interpretations/replacement-prevention.md`; index regenerated.
- `destruction-replacements-before-zone-change-replacements`: changed from a provisional
  deviation to an interpretation **decided by the rules** (616.1g, with 701.7a and 701.8a;
  the outcome under 616.1e the same by the Bane of Progress, Hellfire, Saw in Half, Kalitas,
  Bloodchief of Ghet and Terastodon rulings); every ruling of the cards involved quoted with
  its date (Annihilating Fire 3, Rest in Peace 3, Magus of the Will 6, Kalitas, Traitor of
  Ghet 4, Duskworker 1; Drudge Skeletons, Regenerate, Murder, Grizzly Bears none); the
  alternatives (616.1e offering both; Kalitas's Zombie read apart from its exile) with why
  they don't change the outcome. Tests: the two engine tests (now citing 616.1g and
  701.8a), `r_p047_die_exile::annihilating_fire_creature_can_still_regenerate`, the
  reference's `cr616::r616_1g_a_destruction_contains_the_zone_change_it_is`.
- `prevented-this-way-once-per-instance`: still provisional; all five of Ajani's Pridemate's
  rulings (2024-11-08) quoted, the once-only rulings of Undergrowth Champion, Oathsworn
  Knight and Phantom Tiger, Unstable Footing's and Leyline of Punishment's "once per source
  of damage", the alternative's best argument named; the reference's reading described as it
  is (once per recipient, not per damage event).
- `replacing-instructions-run-as-the-effect-applies` (decided): its "accepted corner" was
  wrong where the instructions move the source of an effect on the batch's other events
  (the bug above); corrected, with the new tests and code.

### Re-sweep

The engine fix changes which replacement effects apply in batches of zone changes, so the
cards whose Oracle text has a zone-change replacement ("would die", "would be put into a
graveyard", "would leave the battlefield", "would be destroyed/exiled", "would be put into
a hand/library" with "instead"; 302 names, 289 in the fully supported pool) were re-swept:
`mtg-sim --every-card --threads 2 --names ...`: 578 games, **0 failures**; 287 of 288 cast
or played, 208 of 225 activated and triggered abilities used (the unused ones the usual
never-activatable or never-triggered abilities, not failures). No tier change is this
item's: `docs/verified-cards.tsv` is unchanged.

### Remaining gaps

- The mana-solver hang (work item `mana-solver-x-color-hang`): the corpus-biased source at
  seed 7 stops at game 146 until it's fixed (seed 1, the weekly job's, doesn't hit it).
- `prevented-this-way-once-per-instance` awaits the user; the reference keys a prevention's
  additional effect by effect and recipient, which no ruling decides (#4).
- A replacement's instructions still run before the later events of a damage batch or a
  destroy-all are offered (only zone-change batches keep the effects of moved sources); no
  card is known whose source such instructions move. The reverse, an effect of a permanent
  the instructions put onto the battlefield reaching the batch's later events (614.4 says
  it shouldn't), wasn't seen and isn't compared (the harness skips groups with an effect of
  a permanent that entered during the event: 101 in the tests, spot-checked as Clone copies).
- Untranslated effects are still the largest skip (`logs --shapes`).

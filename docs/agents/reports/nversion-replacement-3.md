# nversion-replacement-3: widening the replacement comparison's corpus

Item: docs/agents/items/nversion-replacement-3.md. Branch `wip/nversion-replacement-3`
(worker, Dec 11).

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

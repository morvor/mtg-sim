# nversion-replacement-2: our replacement pipeline against the clean-room reference

Item: docs/agents/items/nversion-replacement-2.md. Branch `wip/nversion-replacement-2`
(worker, Dec 11).

**Summary.** An opt-in log of our pipeline, a harness that translates each logged batch
into the clean-room reference's input, replays our choices into it and compares the
outcome, and a triage of every disagreement found. Three bugs of ours (all in how
"can't" effects and life floors take part in the choice among effects, CR 614.17c and
616.1), four of the reference's, five readings registered (provisional), one decided entry
cited. After the fixes every disagreement left in every source is at a registered reading;
`cargo test -p mtg-replace-compare` fails on a new one among the scenarios.

## What was built

- **Extraction** (`crates/mtg-engine/src/replace_log.rs`, opt-in): `MTG_REPLACE_LOG=<dir>` or
  `replace_log::capture` logs every event offered to the pipeline (`Game::replace` and its
  three variants) with the snapshot the reference needs (players: life, counters, library
  top first, cards drawn in their draw step, "can't win"; every permanent, the cards in
  hands, the top of each library and the objects the event and the effects name, with
  characteristics now and, for an entering permanent, as it would exist on the battlefield;
  the active player and step), the effects that exist (static replacement abilities with
  their source, controller, timestamp, text and AST; resolved replacement effects with uses
  and shields; "can't" effects), each step of the pipeline (the effects of the class chosen
  among, CR 616.1a–e, the chooser, the pick, whether the player was asked, an optional effect
  declined), the decisions made, and the events that came out. Batches of simultaneous
  events (`move_objects`, `deal_damage_batch`, `create_tokens`, `create_tokens_in_groups`)
  share an id; the events that follow from a batch in the same action are its followups —
  those before its own events are performed (payments and sacrifices of "as enters" costs)
  are marked `pre` — and an `after` record holds the game afterwards with every object the
  batch's events named and the objects they became (CR 400.7). Pipeline calls made while a
  replacement applies (its own instructions) are `nested`, with the simultaneous batch each
  belongs to.
  Core edits are hook calls only: `replacement.rs` (the four entry points, one call per
  pipeline step, one for a declined optional effect), `game.rs` (`ask`: the decision;
  `Game::new`: drop what a game that panicked left open), `actions.rs` (four batch sites),
  `lib.rs`. Off, each hook is a thread-local flag check plus a `OnceLock` read; nothing the
  engine does depends on the log (the whole engine test suite passes with it on).
- **Harness** (`crates/mtg-replace-compare`, README there; `scripts/replace_compare.sh` runs
  all sources): translation of a batch into the reference's `Input` (`translate.rs`), the
  effects translated per card (`corpus.rs`: the ~45 cards the reference's tests model — Rest
  in Peace, Leyline of the Void, Anafenza, Kalitas, Containment Priest, Doubling Season,
  Hardened Scales, Vizier of Remedies, Furnace of Rath, Torbran, Gisela, Worship, Fortune
  Thief, Pariah, Soul-Scar Mage, Spelunking, Essence of the Wild, Land Equilibrium,
  Laboratory Maniac, Notion Thief, Underrealm Lich, Thought Reflection, Progenitus,
  Solemnity, Melira, Clone, Phyrexian Metamorph, Heart of Yavimaya, Lotus Vale, Mox Diamond,
  Sheltered Valley, Breeding Pool, Stuffy Doll, Black Vise, Thunder-Thrash Elder — and the
  resolved effects of Fog, Circle of Protection: Red, Mending Hands and the five Words), plus
  a generic translation of an entering permanent's own "~ enters tapped"; replay of our
  choices by value (`compare.rs`: each reference decision takes the first compatible choice
  of ours — effect, yes/no with its chooser, objects, players, colors, targets, the order of
  damage a shield applies to — and the run is repeated until stable); comparison of the
  events (multisets of normalized events: zone changes with destination and enter status —
  tapped, counters, controller, copy, back face —, damage, life gained and lost, counters,
  draws, tokens entering, wins and losses), of the simultaneous groups in order, of the
  choices among effects (chooser and options), of the other decisions either side asked and
  the other didn't, and of life totals afterwards.
- **Sources**: `scenarios` (TestGame scenarios from real cards: the reference's own test
  inputs that can be built with real cards, and its debatable readings), `logs <dir>` over
  our engine's test suite run with the log on, and over `mtg-sim` games (random decks, with
  `--min-applied 2`; and a corpus deck, `crates/mtg-replace-compare/decks/corpus.txt`).

## Counts

Final run (Dec 11, after the fixes and the last merge). "Compared": groups (a batch of
simultaneous events with what followed from it) where at least one side applied an
effect and both sides could be run; "trivial": no effect on either side (not compared);
"skipped": the group couldn't be put to the reference, by reason.

| Source | Compared | Agree | Disagree (all at registered readings) | Trivial | Skipped |
|---|---|---|---|---|---|
| Scenarios (`scenarios`, 70 TestGame scenarios) | 82 | 78 | 4 | 67 | 20 |
| Engine tests (`cargo test --workspace` with the log on) | 2007 | 1995 | 12 | 60,783 | 14,880 |
| Corpus decks (`mtg-sim --deck corpus.txt --deck corpus.txt --cards compiled --games 200 --seed 11`) | 4233 | 4036 | 197 | 13423 | 1092 |
| Random decks (`mtg-sim --random-decks --games 300 --seed 7`, groups with ≥ 2 effects applied) | 0 | 0 | 0 | 0 | 34 |

Skipped, by reason:
- Scenarios: 18 destructions (compared as their zone change: our pipeline replaces a
  destruction apart from the zone change it becomes), 2 game over (CR 104.1: the
  reference stops; ours finishes the event).
- Engine tests (35,318 tests of the workspace passed with the log on): 8,592 for an
  effect outside the corpus (1,780 distinct sources; the largest Lich's Mirror 1,026,
  Solitary Confinement 201, Copy Enchantment 193, Sculpting Steel 174), 830 for a "can't"
  effect outside the corpus (145 sources), 2,419 permanents entering as a copy from the
  start and 495 token copies (their copied abilities aren't translated), 2,185
  destructions (as above), 137 merged permanents (CR 730), 102 effects of a permanent that
  entered or became a copy during the event, 78 limited range of influence (CR 801), 28
  keyword-action events our pipeline replaces as such (Mill 16, Explore 3, Learn 3,
  Planeswalk 2, Scry 2, Connive, Proliferate), 14 game over.
- Corpus decks: 1078 destructions (as above), 14 "an effect of a permanent that entered
  or became a copy during the event" (the reference's input can't express an effect
  source that wasn't there when the event was proposed).
- Random decks: 22,973 logged groups had fewer than two effects applied (the item's
  filter); the 34 with two or more were all skipped for an effect outside the corpus
  (Battletide Alchemist 6, Authority of the Consuls 3, Copy Artifact 3, Exalted Sunborn 2,
  Machine God's Effigy 2, Sawhorn Nemesis 2, Warrior en-Kor 2, Ebony Horse, Estrid's
  Invocation, Gideon of the Trials, Heart-Shaped Herb, Heroic Sacrifice, Noble's Purse,
  Rotating Fireplace, Sakashima of a Thousand Faces, Steel Dromedary, The Sound of Drums,
  Thunderstaff, Undergrowth Champion, Wall of Vapor 1 each; 1 token copies). Random decks
  rarely put two of the corpus's ~45 cards together, which is why the corpus deck
  (`crates/mtg-replace-compare/decks/corpus.txt`, 77 cards of the corpus and their
  enablers) was added as a fourth source; it is where most comparisons come from.

Disagreements of the final run by registered reading: corpus decks
`damage-life-loss-per-source` 109, `dig-chosen-then-rest-separate-moves` 75,
`replacing-instructions-run-as-the-effect-applies` 13; scenarios
`dig-chosen-then-rest-separate-moves` 2, `replacing-instructions-run-as-the-effect-applies`
2; engine tests `dig-chosen-then-rest-separate-moves` 8,
`replacing-instructions-run-as-the-effect-applies` 2,
`life-floor-counts-life-gained-in-the-same-damage-event` 1,
`damage-counters-put-by-different-players-are-separate-events` 1.

Before the fixes (the first full runs, Dec 11, an earlier log format):
engine tests 2002 compared, 22 disagreeing; corpus decks (seed 11) 4233 compared, 199
disagreeing plus the reference-side decisions the devour and counter fixes removed.

## Disagreements and triage

Every disagreement, by class. "Ours" is our engine; "ref" the reference. The evidence was
checked against the CR text and every ruling of the cards involved (`mtg-tools
rulings-coverage --card`, `zcat data/rulings.jsonl.gz`).

| # | Scenario / where found | Cards | Ours | Reference | Class | Evidence | Fix / register |
|---|---|---|---|---|---|---|---|
| 1 | `doubling_season_and_noncombat_wither`; engine test `doubling_season_and_noncombat_wither` | Doubling Season, a wither source (noncombat) | -1/-1 counters not doubled | doubled the counters of noncombat wither damage (reading 5) | reference bug | 614.16; Selesnya Loft Gardens (2012-06-01): "Any -1/-1 counters that are placed on a creature because of wither or infect are also not doubled." | ref `engine.rs`: damage-result counters are never "by an effect"; test `cards_counters::doubling_season_and_counters_from_wither_damage` |
| 2 | `two_devourers_entering_together` (corpus decks) | Thunder-Thrash Elder ×2 | the devoured creatures of both are sacrificed at once, then both enter | each devour's sacrifices in a step of its own (reading 3) | reference bug | Thunder-Thrash Elder: "All creatures devoured this way are sacrificed at the same time." | ref `Resolution::EntryMoves`; test `cr614::creatures_devoured_by_permanents_entering_together_are_sacrificed_at_the_same_time` |
| 3 | engine tests (lethal damage on a creature with a shield counter) | a creature with a shield counter | destroyed by the state-based action; the shield counter stays | the shield counter replaced the destruction | reference bug | 122.1c ("destroyed as the result of an effect"), 704.5g; Protection Magic: "A creature with a shield counter on it may still be destroyed by state-based actions if it has damage marked on it equal to its toughness ..." | ref `Cause::StateBasedDestroy`, `Pattern::destroyed_by_effect`; test `cr614::r122_1c_a_shield_counter_doesnt_stop_state_based_destruction` |
| 4 | corpus decks (devour / entering counters under Solemnity) | Solemnity, Hardened Scales, Doubling Season, a creature entering with counters | (after fix 5) no counters, nothing offered | offered and applied Hardened Scales / Doubling Season to the counters that can't be put | reference bug | 614.17c; Solemnity (2017-07-14): "Solemnity stops counters from being put on an artifact, creature, enchantment, or land as it enters the battlefield, as well as stopping counters from being put on them later." | ref entering `PutCounters` ignores counters a restriction blocks; test `cards_counters::counters_that_cant_be_put_as_it_enters_arent_modified` (fails without the fix) |
| 5 | scenarios `solemnity_*`, corpus decks | Solemnity with Hardened Scales / Doubling Season | Solemnity's "can't" was a mandatory prevention offered among the replacement effects (616.1e), and Hardened Scales applied first made 1+1 counters "that can't be put" | no choice; no counters | **our bug** | 614.17 "... effects that read "[something] can't happen" aren't replacement effects"; 614.17c; Solemnity's rulings | `replacement.rs`: such effects are a class of their own (`CANT_CLASS`) applied before every other, which then don't apply; tests `tests/cr/r614_017c_counters_that_cant_be_put.rs` (3) |
| 6 | corpus decks | Solemnity and Melira, Sylvok Outcast | asked the player to order the two "can't" effects | nothing asked | **our bug** | 614.17 (neither is a replacement effect, so 616.1 doesn't order them) | same fix; test `two_effects_that_say_counters_cant_be_put_arent_ordered` |
| 7 | corpus decks | Worship, Fortune Thief | offered to order them for any damage to their controller, also damage that wouldn't reduce the life total below 1 | offered only when they'd apply | **our bug** | 616.1 (only effects that would modify the event); Fortune Thief: "Fortune Thief's effect applies only if your life total is being reduced by damage." | `replacement.rs`: a life floor is a candidate only when it would change the loss (`life_floor_reduces`); test `r616_001_reference_comparison_readings::life_floors_that_wouldnt_change_a_life_loss_arent_offered_to_order` |
| 8 | `underrealm_lich_draw`, `underrealm_lich_and_rest_in_peace`, corpus decks (75) | Underrealm Lich (with Thought Reflection, Rest in Peace) | the kept card is put into the hand, then the rest into the graveyard (two zone changes) | one zone change | reading | 608.2c; no ruling decides | registered `dig-chosen-then-rest-separate-moves` (provisional); test `underrealm_lich_puts_the_chosen_card_into_the_hand_then_the_rest_into_the_graveyard` |
| 9 | `kalitas_dying_at_the_same_time`, `kalitas_and_soul_warden_dying_together`, corpus decks (13) | Kalitas, Traitor of Ghet (with Soul Warden, Grumgully) | exile and token as the effect applies, before the other creatures die | the unreplaced deaths first, then the exile, then the token (reading 3) | reading (both: Soul Warden doesn't see the token; only the order differs) | 614.1a, 603.10a; Kalitas, Soul Warden, Grumgully, Rhythm of the Wild, Thunder-Thrash rulings (quoted in the entry) | registered `replacing-instructions-run-as-the-effect-applies` (provisional); test `kalitas_token_isnt_seen_entering_by_a_creature_dying_at_the_same_time` |
| 10 | corpus decks (109); engine tests | Furnace of Rath, Torbran, Worship, Fortune Thief, any two attackers | one life loss event per damage source (and Worship/Fortune Thief ordered per event) | one life loss event per player (reading 6) | reading | 120.3a, 119.9, 702.15e, Sanguine Bond (2023-09-01) for life gain; Vizier of Remedies (2017-04-18) aggregates counters; no ruling on life loss | registered `damage-life-loss-per-source` (provisional); test `combat_damage_from_two_creatures_is_two_life_loss_events` |
| 11 | engine test `r614_001a_life_floor_counts_lifelink_gained_at_once`; corpus decks | Worship with a lifelink creature | the floor looks at the life total after the event's life gain (ends at 1) | the loss alone (ends at 3) | reading | 120.4c–d; Worship (2004-10-04), Fortune Thief (2018-03-16), Sustaining Spirit rulings | registered `life-floor-counts-life-gained-in-the-same-damage-event` (provisional); existing test now pins it |
| 12 | `notion_thief_first_draw_in_draw_step` (with an empty library) | Notion Thief, Platinum Angel | the first card drawn counts as "the first one they draw"; an attempt from an empty library doesn't | the attempt counts (reading 13) | reading | 121.1, 121.4; Notion Thief rulings | registered `first-draw-in-draw-step-is-a-card-drawn` (provisional); test `notion_thief_doesnt_count_a_draw_attempted_from_an_empty_library` |
| 13 | engine tests (Two-Headed Giant wither from both players) | Vizier of Remedies | one counter fewer for each player's counters | one counter fewer in all | reading (decided) | Vizier of Remedies (2017-04-18) | existing decided `damage-counters-put-by-different-players-are-separate-events` |

Harness artifacts found and fixed on the way (not disagreements of the engines): token
creation not logged as a batch; damage results and "as enters" payments not linked to
their batch; renamed objects (CR 400.7) compared under their new ids; `mtg-sim` worker
threads sharing batch ids; forced choices replayed as decisions; yes/no defaults not
recorded; Words of War's target not locked; an entering permanent's intrinsic counters
proposed after the move (register `entering-counters-one-event`) compared as missing;
Clone's copy choice keyed too loosely; Laboratory Maniac's win read from the event instead
of the game result; Ashiok's life payment (a custom outside the pipeline) left untranslated;
the library snapshot too shallow for Thought Reflection with Underrealm Lich; an object two
of a batch's objects became (Geralf's Messenger dying and returning with undying) named as
the older one; a test's deliberately invalid answer (a Clone told to copy the Colossal
Whale that's gone, `r_p004_returns`) replayed as given instead of as the engine's default;
a Clone entering under Humility translated with its copy ability (CR 614.12).

## Debatable readings of the reference

| Reading | Ours | Agree? | Test / register |
|---|---|---|---|
| 1 "The next time" over simultaneous events | damage: the effect applies to all damage dealt at the same time | yes for damage; non-damage "next time" effects weren't compared (no corpus card) | `next-time-damage-batch` (decided); scenarios `cr615 shields` |
| 3 Simultaneous events replaced by sequences | devour's sacrifices at once, then the permanents enter together (Thunder-Thrash ruling): agree after the reference fix; Kalitas's exile and token happen as the effect applies, before the other events | devour: yes; sequences: no (order only) | `two_devourers_entering_together`; `replacing-instructions-run-as-the-effect-applies` |
| 4 "If you do" after a replaced cost | Mox Diamond enters when Rest in Peace exiles the discarded land; Lotus Vale with one untapped land sacrifices it and doesn't enter | yes | `mox_diamond_enters_when_rest_in_peace_exiles_the_discarded_land`; `enter-sacrifice-instead-partial`; scenarios `lotus_vale_*` |
| 5 Counters from damage aren't put "by an effect" | not doubled by Doubling Season, combat or not | yes, after the reference fix (the Loft Gardens ruling) | ref `doubling_season_and_counters_from_wither_damage`; scenario `doubling_season_and_noncombat_wither`, harness test |
| 6 Damage results aggregated (not marked debatable) | -1/-1 counters per player putting them; life loss per source | counters yes (one player); life loss no | `damage-counters-put-by-different-players-are-separate-events`; `damage-life-loss-per-source` |
| 7 Who "you" is as a permanent enters | the player it will enter under the control of chooses and pays (Breeding Pool put onto the battlefield under another player's control) | yes | `entering-would-be-controller-chooses` (decided); scenario `breeding_pool_entering_under_another_players_control` |
| 12 A cost paid while a permanent enters comes first | Land Equilibrium applied after Heart of Yavimaya counts the lands after the sacrifice | yes | `land_equilibrium_applied_after_heart_of_yavimaya_counts_the_lands_after_the_sacrifice` |
| 13 "The first one they draw" | an attempted draw from an empty library isn't counted | no | `first-draw-in-draw-step-is-a-card-drawn`; `notion_thief_doesnt_count_a_draw_attempted_from_an_empty_library` |
| Shield counters | 122.1c: not against state-based destruction (Protection Magic's ruling) | yes, after the reference fix | ours `rulings/r_s28_shield.rs::a_shield_counter_doesnt_stop_state_based_destruction`; ref `r122_1c_a_shield_counter_doesnt_stop_state_based_destruction` |

## Bugs fixed

Ours (`crates/mtg-engine/src/replacement.rs`):
1. "Can't have counters" effects (Solemnity, Melira, Tatterkite, Blightbeetle, Suncleanser,
   Melira's Keepers ...) were mandatory preventions offered among the replacement effects;
   now a class applied before every other (CR 614.17, 614.17c), after which no effect
   modifies the event, and two of them are never offered to be ordered.
2. Life floors (Worship, Fortune Thief, Sustaining Spirit, Angel's Grace, Angel of Grace,
   Ali from Cairo, Elderscale Wurm, Serra the Benevolent's emblem) were offered for any
   life loss from damage; now only when they would change it.

Reference (`crates/mtg-replace-ref`): damage-result counters never "by an effect"
(reading 5); devour moves of entering permanents together (reading 3); state-based
destruction isn't a destruction "as the result of an effect" (shield counters); entering
counters a restriction blocks aren't modified or offered (614.17c). README readings 3 and 5
and the shield counter note updated. Reference suite: 122 tests pass.

Re-sweep of the cards the fixes affect (the 16 cards whose Oracle text has "counters
can't be put", "can't have ... counters put on" or "life total to less than": Ali from
Cairo, Angel of Grace, Angel's Grace, Blightbeetle, Blossombind, Darksteel Angel,
Elderscale Wurm, Fortune Thief, Melira's Keepers, Melira, Sylvok Outcast, Serra the
Benevolent, Solemnity, Suncleanser, Sustaining Spirit, Tatterkite, Worship): `mtg-sim
--every-card --threads 2 --names`: all 16 cast, 0 failures; then `mtg-tools verified
--logs target/structlog --fuzz-from docs/verified-cards.tsv --report
target/every-card-partial.tsv --write`, with the structure log of the final workspace test
run. No card lost a tier; 1,010 cards rose from round-trip to verified, because the
structure log now includes the tests merged from the base branch since the tier file was
last regenerated (not this item's doing).

## Register entries

New, provisional, all in `docs/interpretations/replacement-prevention.md`, each pinned by a
test: `dig-chosen-then-rest-separate-moves`, `replacing-instructions-run-as-the-effect-applies`,
`life-floor-counts-life-gained-in-the-same-damage-event`, `first-draw-in-draw-step-is-a-card-drawn`,
`damage-life-loss-per-source`. Cited: `damage-counters-put-by-different-players-are-separate-events`,
`entering-would-be-controller-chooses`, `next-time-damage-batch`, `enter-sacrifice-instead-partial`,
`entering-counters-one-event`.

## Nightly

Recommended: `cargo test -p mtg-replace-compare` runs with `cargo test --workspace` already
(every scenario; fails on a disagreement not at a registered reading). Run
`scripts/replace_compare.sh` nightly or weekly: it runs the engine tests with the log on
(as long as the engine test suite, about an hour on a 4-core machine), 300 random-deck
games and 300 corpus-deck games (a few minutes each), and exits 1 when a disagreement
isn't at a registered reading. The corpus-deck source is the productive one; random decks
add little until the corpus grows (every group with two effects was outside it).

## Remaining gaps

- The corpus translates ~45 cards; anything else is skipped by name. Growing it is
  per-card work in `corpus.rs`.
- Destructions are compared only as their zone change; regeneration against other
  destruction replacements is compared only when a regeneration shield exists.
- Non-damage "next time" effects (reading 1) and Ashiok's life payment (custom) aren't
  compared.
- The log costs disk (~600 MB for 300 random-deck games): the script deletes its outputs
  on each run.

# nversion-settle-3: close the settle comparison's gaps, and the Aboleth Spawn engine gap

Work item: `docs/agents/items/nversion-settle-3.md`. Before: nversion-settle-2
(`docs/agents/reports/nversion-settle-2.md`, "States compared and skipped").

The reference's new vocabulary is in `crates/mtg-settle-ref` (commits a5c684b..62f7cb4, written by
the clean-room agent from the CR, the rulings and Oracle text; README "The model", readings
22–36). This report covers the engine gap (step 1) and the harness side of steps 2–3.

## Engine gap: a trigger never put on the stack (step 1)

The engine dropped a leaving player's waiting triggered abilities without an event
(`multiplayer/mod.rs`, `remove_player_objects`: `g.pending_triggers.retain(...)`), so an
ability that triggers on an ability triggering never saw them. By CR 603.2 they did trigger;
800.4d only keeps them off the stack. Fix (`triggers.rs`):
- `Game::trigger_not_put_on_stack` keeps the dropped ability's last known information as an
  ability object out of every zone and reports `TRIGGERED_ABILITY_NOT_PUT_ON_STACK`.
- `ability_that_triggered` accepts that event, so Aboleth Spawn, Strict Proctor, Historian's
  Boon and Firebender Ascension see it.
- `put_triggers_on_stack` sends a left player's waiting abilities through the same hook. It
  puts abilities that trigger on another ability triggering, and were already waiting, into
  603.3b's second part.
- The entering cause is matched as the permanent entered (`Game::matched_as_entered`; the
  as-entered view is on the battlefield, `eval.rs` `View::zone`). Without this, a permanent
  that left the game with its owner no longer matched "permanent".
- `settle_export.rs` records second-part abilities that were already waiting only as waiting
  abilities, not again in `second`.

Tests: `tests/cr/r800_004d_trigger_of_a_player_who_left.rs`, 3 tests. In each, P1 at 2 or 3
life reanimates a creature with an enters ability and leaves the game in the next check.
- Aboleth Spawn copies Elvish Visionary's draw for P2.
- Strict Proctor triggers and counters nothing.
- Aboleth Spawn's copy of Man-o'-War's ability has no target.

All three fail without the fix. Register entry: `copy-of-a-trigger-never-put-on-the-stack`
(provisional, `docs/interpretations/copy.md`). `--names` re-sweep of the four cards: 8 games,
0 failures.

## Harness

What the export translates now (`crates/mtg-engine/src/settle_export.rs`), into the vocabulary the
reference gained:

- **Triggered abilities.**
  - **Trigger events:**
    - state triggers (603.8) with general conditions: `player` quantifiers with life, cards
      in hand or "controls" predicates, `battlefield` counts, `this` (counters, filters);
      `you_control_no` as before;
    - "one or more [filter] die / are put into a graveyard / leave the battlefield"
      (`TriggerCond::Batched` per batch → `one_or_more`);
    - abilities with several trigger conditions (`AnyOf`): the parts that can't happen in the
      settle loop are left out (cast, attack, block, damage, draw, ...).
  - **Intervening "if" clauses and trigger-event conditions** (`Where`) that don't read the
    event: the engine's evaluated value goes in `intervening_if`. A condition that reads the
    event, the ability's context or a named custom condition makes the ability untranslated.
  - **Timing and zones:** "triggers only once each turn" (`once_each_turn`,
    `triggered_this_turn`); "do this only once each turn" once done (603.2h, `intervening_if:
    false`); abilities functioning from a graveyard (`zones: ["graveyard"]`).
  - **Filters:** power and toughness ranges, `with_counter`, `counter_count`, `keywords` (every
    object's keyword abilities are exported), `attacking` / `blocking`, `dealt_damage_by`
    "this" / "attached" (every object's `damaged_by_this_turn`, from
    `history.damage_by_source`), `any_of` for mixed "or" filters, colorless, the chosen type
    or color (`with_choices`; "nothing chosen" matches nothing, 607.5a).
  - Every ability left untranslated records why (`state.untranslated`). The harness counts
    whole loops not compared by that reason, not by the ability's text.
- **Static abilities:**
  - static regeneration ("If ~ would be destroyed, regenerate it" → `regenerate { affects }`);
  - additional-trigger effects (`additional_trigger` with causes `any`, `dying`,
    `entering_or_leaving` (Gandalf), `inert` for causes outside the loop, and `abilities_of`
    `permanents` (filter less "you control"), `attached` (Wizard's Staff),
    `this_or_your_emblems` (The Masamune));
  - loss replacements: statics as `loss_replacement { instructions }` (shuffle hand /
    graveyard / permanents, draw, life becomes N or the starting total, exile this), and
    one-shot effects (Stunning Reversal, Nira) as the player's `loss_replacements` (labelled
    `effect <id>`), with `starting_life`.
- **Objects:**
  - bestowed Auras (`bestowed: true`);
  - Auras attached to a card in another zone (Animate Dead: `card_in_zone`, the engine's
    verdict).
- **Players:** limited range of influence (each player's `range`, as determined at the turn's
  start) and Emperor (`emperor`, `variant.emperor`).
- **Actions read from a check:**
  - regenerations from the turn history (`history.regenerated`; `by_static` when no shield
    was used) instead of a shield-count diff;
  - "ceased to be bestowed" (`unbestow`, compared with the reference's `ceased_to_be_bestowed`);
  - one-shot loss replacements used up (for replay only).
- **Decisions replayed** (`settle_diff/mod.rs`, `Replay`):
  - `regeneration_replacement`: yes if the engine regenerated by the static ability, no if by
    a shield;
  - `loss_replacement`: the option whose static source the engine's check moved, or the
    one-shot effect it used up.
- **Whole loop:** `keywords` joined the fields that must not change between checks;
  `triggered_this_turn` is left out of that comparison (the reference sets it itself).
- **Stress boards:** 9 new boards with real cards, 46 settle loops in all:
  - Lurking Jackals and Hidden Predators;
  - Vengeful Townsfolk ("one or more");
  - Sengir Vampire with a damage record;
  - Bridge from Below in a graveyard;
  - Clergy of the Holy Nimbus (static regeneration);
  - Drivnod with Blood Artist;
  - Exquisite Archangel;
  - Blood Artist with range of influence 1;
  - an Emperor losing.

The harness still builds against the new reference: `Event::Regenerated { by_static }`, the two
new decisions and the new events.

Not translated, by design or by vocabulary:
- **Grand Melee:** several stacks; the reference doesn't model them.
- **Vanguard.**
- **Delayed and reflexive triggers:** not on objects.
- **Conditions about the trigger event:** the reference takes a value.
- **State conditions on graveyards or values the vocabulary lacks** (Immortal Coil's "no cards
  in your graveyard").
- **"Enchanted / equipped creature dies"** (`AttachedToSource`).
- **"Dies or is put into exile"** (a zone change to exile only).
- **Additional-trigger effects on spells** (Echoes of Eternity) or on room abilities (Hama
  Pashar, Dungeon Delver).
- **Liliana's Other Contract and the "each player" loss replacement.**
- **Several older skip reasons:** lethal damage by power, protection that doesn't remove what's
  attached, an Equipment's own restriction, several names.

## States compared and skipped

| Corpus | Loops | Agree | Explained | Unexplained | Steps compared | Whole loops compared | Steps skipped | Whole loops not compared |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| (a) tests, before (settle-2 review) | 46,878 | 46,878 | 133 | 0 | 266,428 | 44,656 | 591 | 2,222 |
| (a) tests, after | 45,886 | 45,886 | 135 | 0 | 262,881 | 44,966 | 97 | 920 |
| (b) 300 two-player games, before | 1,278 | 1,278 | 12 | 0 | 7,119 | 1,140 | 23 | 138 |
| (b) after | 1,278 | 1,278 | 12 | 0 | 7,172 | 1,156 | 6 | 122 |
| (c) 100 Free-for-All, before / after | 165 / 165 | all | 4 / 4 | 0 / 0 | 926 / 933 | 141 / 143 | 2 / 0 | 24 / 22 |
| (c) 100 Two-Headed Giant | 172 / 172 | all | 3 / 3 | 0 / 0 | 967 / 974 | 148 / 150 | 2 / 0 | 24 / 22 |
| (c) 100 Commander | 510 / 510 | all | 2 / 2 | 0 / 0 | 2,898 / 2,927 | 462 / 467 | 11 / 0 | 48 / 43 |
| (c) 100 Archenemy | 2,165 / 2,165 | all | 17 / 17 | 0 / 0 | 11,580 / 11,803 | 2,014 / 2,057 | 87 / 0 | 151 / 108 |
| (c) 100 Planechase | 1,502 / 1,502 | all | 8 / 8 | 0 / 0 | 8,496 / 8,614 | 1,355 / 1,379 | 39 / 0 | 147 / 123 |
| (d) stress boards, before / after | 37 / 46 | all | 0 / 0 | 0 / 0 | 169 / 217 | 30 / 36 | 0 / 0 | 7 / 10 |

(a) has about 1,000 fewer loops than before. The Urza's-block enchantments used to retrigger
forever (engine bug 1 below), and each retrigger was a loop. Every run exits 0.

Skip reasons, (a), after (97 steps): additional-trigger effects on spells (Echoes of Eternity) 29,
on room abilities (Hama Pashar, Dungeon Delver) 19, Grand Melee 10, lethal damage by power 6,
protection that doesn't remove what's attached 6, Vanguard 4, planeswalker kept at 0 loyalty 4,
an Equipment's own restriction 7, legendary permanent with several names 3, lethal damage from one
source only 2, protection on a player with Auras attached 2, loss replacements the vocabulary
lacks (each player shuffles; Liliana's Other Contract's "return transformed"; Stunning Reversal
in Two-Headed Giant) 5. Gone since settle-2:
- limited range of influence 174, Emperor 14;
- additional-trigger effects 238 → 48;
- Auras on cards in graveyards 42;
- loss replacements 40 → 5;
- bestowed Auras 29;
- static regeneration 11.

Whole loops not compared, (a), after (920; before 2,222):
- an ability removed for lack of targets (603.3d) 376;
- characteristics changed between checks 230;
- players changed 42;
- an untranslated ability triggered 169:
  - delayed triggers 38;
  - intervening "if" about the event 36;
  - state conditions on values the vocabulary lacks (Immortal Coil) 31;
  - "enchanted creature dies" 13;
  - trigger conditions about the event 10;
  - others under 10 each;
- 603.3b's second part 27;
- abilities triggered during placement 18;
- skipped states 55;
- 104.4b loops 2;
- a player effect changed 1.

Before, 1,271 loops were stopped by untranslated abilities; the Urza's-block enchantments alone
were 1,005, and those now trigger once.

## Disagreements

| # | Board (first seen) | Field | Class | Evidence and resolution |
|---|---|---|---|---|
| 1 | Lurking Jackals, Hidden Predators, Veiled Crocodile, Opal Avenger (a: the 1,005 whole loops; confirmed on a board) | triggered | i | 603.4: "When the trigger event occurs, the ability checks whether the stated condition is true. The ability triggers only if it is". The engine's `check_state_triggers` ignored the intervening "if". Once the permanent was a creature, the ability triggered again each time it left the stack and was removed on resolution, forever. Fixed in `triggers.rs`, for both state-trigger paths. Test: `tests/cr/r603_004_state_trigger_intervening_if.rs`. It fails without the fix and cites every bearing ruling: Lurking Jackals ×2 (2004-10-04), and "When it turns into a creature, it is no longer an enchantment." for Hidden Predators, Veiled Crocodile and Opal Avenger (2004-10-04). The 2008-08-01 ruling on these cards about attacking doesn't bear on this. |
| 2 | Shinryu, Transcendent Rival (a, `c3_trigger_events::zenos_chosen_creature_and_chosen_player`) | triggered | iv | The export evaluated the named custom condition "the event's player is the chosen player" as a value: false in a state with no event. Conditions are now checked for event references without case, and named custom conditions count as reading the event: the ability is left untranslated. |
| 3 | Exquisite Archangel dealt lethal damage as its controller would lose (a, `r400_examples`, `r_p159_life`) | actions | iv | Its ruling (2017-02-09): "You choose whether Exquisite Archangel is moved to exile or to your graveyard." The engine asks (the tests choose exile). The reference always takes the graveyard (README "Not covered", reading 31). Named in `known.rs` (`EXILE_SOURCE_CHOICE`): 2 loops. |
| 4 | Lich's Mirror and a creature dying (a) | actions, triggered | iv | The already named limit (`LICHS_MIRROR_CHOICE`). Its detection now also reads the new `loss_replacement` form (2 loops). |
| 5 | Trickster's Elk bestowed on Horned Turtle, which dies (a, `r_p160_base_pt`) | actions | i | 702.103f: "If a bestowed Aura is attached to an illegal object or player, it becomes unattached and ceases to be bestowed. This is an exception to rule 704.5m." It is therefore a state-based action, judged on the state as the check begins (704.3). The engine unattached the Aura in the same check as its creature died; the reference does it in the next check (its reading 33). Fixed in `kw/bestow.rs`: the check finds the Auras (`state_based_actions`, into `ZoneState::sba_unbestow`) and performs after its moves. Test: `tests/keywords/k702_103f_bestowed_aura_unattached_by_the_next_check.rs`, which fails without the fix. It cites Boon Satyr (2018-07-13, "isn't put into its owner's graveyard if the enchanted creature leaves the battlefield ...") and Nyxborn Rollicker (2013-09-15). None of the bestow rulings sets the timing. Observable only check by check: the outcome after the loop is the same. **Reclassified by the review: a reference bug (701.3d with 702.103f's first sentence: the Aura ceases to be bestowed as its creature leaves); the engine change reverted, see "Review".** |

No reference bug was found. Every new class of the reference agrees with the engine on every
corpus, once the two engine bugs were fixed and the two harness gaps closed. The engine-gap
fix of step 1 has its own tests (above). (The review: row 5 is a reference bug, and the
reference's reading 26 exposed an engine bug no corpus reached; see "Review".)

## Register entries

- `copy-of-a-trigger-never-put-on-the-stack` (copy.md, provisional): the step 1 reading. A
  triggered ability never put on the stack because its controller left is copied from its last
  known information, with no modes or targets.

## Engine changes

- `triggers.rs`:
  - a trigger never put on the stack (800.4d) is still seen as having triggered (step 1);
  - already-waiting second-part abilities go in the second part;
  - the entering cause is matched as the permanent entered;
  - state triggers check their intervening "if" (603.4).
- `eval.rs`: `View::zone` (the as-entered view is on the battlefield).
- `multiplayer/mod.rs`: the leaving player's waiting abilities go through the hook.
- `kw/bestow.rs`, `zones.rs`: 702.103f as a state-based action (the review restored the
  timing the CR gives: the Aura ceases to be bestowed as its creature leaves; only an Aura
  attached to an illegal object that's still there is unattached as a state-based action).
- `settle_export.rs`: the export above.

## Re-sweeps

- Step 1, `--names` Aboleth Spawn, Strict Proctor, Historian's Boon, Firebender Ascension:
  8 games, 0 failures.
- 603.4 and bestow fixes, `--names` the four state-trigger cards and the 43 bestow cards:
  47 cards, 94 games, 0 failures (every card cast, every ability used).

## Remaining gaps

- **An ability removed for lack of targets** (603.3d; 376 whole loops in (a), 303 in (b, c)):
  the reference doesn't model targets, and what follows depends on the removal (a Saga's final
  chapter).
- **Characteristics that change between checks** (230 in (a)): lords and count-based P/T the
  reference doesn't recompute.
- **Delayed and reflexive triggers; conditions about the trigger event:** these need event data
  the reference takes as a value.
- **The step 1 fix finds abilities that trigger on an ability triggering only when the dropped
  ability is processed, not at the original trigger time.** An Aboleth Spawn owned by the
  leaving player but controlled by another player would have triggered by 603.2/603.3a, but it
  leaves with its owner before the engine looks. That case remains open.
- **Grand Melee's several stacks; Vanguard.**

## Tests

- `tests/cr/r800_004d_trigger_of_a_player_who_left.rs` (3)
- `tests/cr/r603_004_state_trigger_intervening_if.rs` (1)
- `tests/keywords/k702_103f_bestowed_aura_unattached_by_the_next_check.rs` (1; the review
  rewrote it as `k702_103f_bestowed_aura_ceases_as_its_creature_leaves.rs`, 3 tests)
- `settle_diff::stress::tests::stress_boards_agree` (46 loops)
- `cargo test --workspace` passes (run with `MTG_SETTLE_SNAPSHOT` for corpus (a)).

## Review

The adversarial review (Dec 11) re-derived every classification from the CR text and every
ruling of the cards involved (all dates), read the reference's readings 22–36 against the CR,
sampled the export's translations, mutation-checked every new engine test (each fix reverted,
the test fails) and re-ran the corpora with the final binaries. It reclassified one
disagreement (row 5: a reference bug, not an engine bug; the engine change that "fixed" it is
reverted), found one more engine bug by reading the reference's reading 26 against the engine,
and found three test errors.

### Reclassified

1. **Row 5, Trickster's Elk bestowed on Horned Turtle → reference bug (outstanding), the
   engine change reverted.** 702.103f has two sentences, and only the second is the
   state-based action: "If a bestowed Aura becomes unattached, it ceases to be bestowed. If a
   bestowed Aura is attached to an illegal object or player, it becomes unattached and ceases
   to be bestowed. This is an exception to rule 704.5m." What "becomes unattached" covers is
   701.3d: "If an Aura, Equipment, or Fortification that was attached to an object or player
   ceases to be attached to it, that counts as “becoming unattached [from that object or
   player]”; this includes if that Aura, Equipment, or Fortification leaves the battlefield,
   the object leaves the zone it was in, or that player leaves the game." So as the enchanted
   creature leaves the battlefield the Aura becomes unattached, and the first sentence makes
   it cease to be bestowed right then — not in a later check, and not as a state-based action
   at all (702.103g says the same for an Aura that phases in unattached: "If a bestowed Aura
   phases in unattached, it ceases to be bestowed."). The rulings agree and none puts it later:
   Nyxborn Rollicker and the other 2013-09-15/2014-04-26/2024-06-07 bestow cards: "Unlike
   other Auras, an Aura with bestow isn't put into its owner's graveyard if it becomes
   unattached. Rather, the effect making it an Aura ends, it loses enchant creature, and it
   remains on the battlefield as an enchantment creature. ..."; Gnarled Scarhide, Sightless
   Brawler, Crystalline Nautilus, Mogis's Warhound, Spirespine (2014-04-26): "If the enchanted
   creature leaves the battlefield, the Aura stops being an Aura and remains on the battlefield.
   Control of that permanent doesn't change; you'll control the resulting enchantment
   creature."; Boon Satyr and two others (2018-07-13): "Unlike other Auras, an Aura with bestow
   isn't put into its owner's graveyard if the enchanted creature leaves the battlefield or
   becomes an illegal creature for the Aura to enchant. Rather, the effect making it an Aura
   ends, ..."; and the reminder text (Trickster's Elk): "It becomes a creature again if it's not
   attached." Every other ruling of the 43 bestow cards (Indebted Spirit's afterlife, Trickster's
   Elk's damage, the untapped, control, casting and mana-value rulings, all dates) was read:
   none bears on the timing. The engine before this item did it after the moves of the check
   that put the creature into a graveyard (the same result as the CR at every check boundary);
   6b3f755 moved it to the next check to agree with the reference's reading 33, which reads the
   whole of 702.103f as the second sentence's state-based action. That's observable beyond the
   check count: between the two checks the Aura's controller controls neither the creature nor a
   creature Aura, so a state trigger like "when an opponent controls no creatures" triggers in the
   reference's model and never under the CR. The review restored the engine's timing and
   refined it (`kw/bestow.rs`): an Aura whose creature this check moved ceases to be bestowed
   after the check's moves (`state_based_actions_after_moves`); one whose creature left before
   the check (a spell, a cost) is caught up as the check begins, before its state-based actions
   are found (`static_state_checks`: the old engine left it an Aura for one more check); and an
   Aura attached to an object that's still there but illegal is found as the check begins (704.3)
   and unattached with the check's actions — the part of 6b3f755 that was right, kept. Tests
   (`tests/keywords/k702_103f_bestowed_aura_ceases_as_its_creature_leaves.rs`, rewritten): the
   check that kills the creature leaves the Aura a creature and nothing for the next check;
   Night of Souls' Betrayal makes the Aura a 0/0 creature that the first check after a spell
   destroyed its creature puts into the graveyard; Boon Satyr on Darksteel Relic animated by
   Ensoul Artifact: the check that removes Ensoul Artifact (protection from blue) leaves the
   Satyr attached, the next unattaches it. Each fails with its part reverted (three mutants).
   The reference bug is listed below ("Reference bugs").
2. **The reference's reading 26 against the engine → engine bug, fixed (review).** "This ability
   triggers only once each turn" (145 cards) didn't cap additional triggers: Vraan, Executioner
   Thane's ability triggered twice with Teysa Karlov, while "This ability triggers only once"
   and "only twice each turn" were capped (`trigger_limits.rs`, Acrobatic Cheerleader's ruling,
   2024-09-20: "If an effect would cause Acrobatic Cheerleader's ability to trigger again, that
   part of the effect won't do anything."). The reference took the cap (reading 26); no corpus
   had such a pair. Now `once_per_turn` allows one instance in both trigger paths
   (`triggers.rs`). No ruling covers this pair: register `once-each-turn-caps-additional-triggers`
   (provisional, below). Test `tests/cr/r603_002d_once_each_turn_caps_additional_triggers.rs`
   (fails on the old engine); stress board "603.2d with \"triggers only once each turn\"".

### Checked

- **Step 1 (800.4d).** 603.2 makes the ability trigger and 800.4d only keeps it off the stack;
  the hook (`trigger_not_put_on_stack`) keeps its last known information as an ability object
  out of every zone (`create_stack_ability` emits nothing; the object is taken off the stack and
  put nowhere). Reverting the `remove_player_objects` change fails all three tests; reverting the
  as-entered zone (`View::zone`) fails the Strict Proctor test (its "a permanent entering" is
  `Filter::Permanent`). The side effect of `View::zone`: "a permanent entered under your control
  this turn" (`Value::PermanentsEnteredThisTurn`, `matched_as_entered`) now counts a permanent
  that entered and then left the game with its owner. Right: the condition is about the event,
  and a permanent that entered and then died already counted (its old object keeps the
  battlefield as its zone, `create_incarnation`); leaving with its owner sets the zone to
  nowhere on the same object, which was the only case left out. The remaining gap the report
  names (an Aboleth Spawn owned by the leaver and controlled by another player) is real: the
  engine sees abilities triggering on an ability triggering when that ability is processed, by
  which time the Spawn has left with its owner.
- **603.4 state triggers.** Reverting the fix fails the test (the Jackals retrigger). The test
  cited Lurking Jackals' "will not change back into an enchantment if your opponent's life
  total goes back above 10" without asserting it (now it does). Veiled Crocodile's 2004-10-04
  "It can trigger even if a player's hand is empty momentarily during the middle of the
  resolution of a spell or ability" is about the timing of state triggers, not the clause; it's
  cited in `tests/rulings/r_p162_state.rs`.
- **Rows 2–4.** Shinryu (Zenos yae Galvus's back face, "When the chosen player loses the game,
  you win the game"): the export gave the named custom condition as a value, false with no
  event — a harness bug, its ten rulings (2025-06-06) are about double-faced cards and the
  front face's choice. Exquisite Archangel: its 2017-02-09 ruling says "You choose whether
  Exquisite Archangel is moved to exile or to your graveyard."; the reference documents that it
  doesn't model the choice ("Not covered"), so `EXILE_SOURCE_CHOICE` is a harness limit, and the
  engine's choice is the player's (asked; the tests answer exile). Its other seven rulings (any
  loss, starting life, concession, two Archangels, can't lose, an opponent winning, 2HG) match the
  reference's tests. Lich's Mirror: the existing limit (its 2008-10-01 ruling on the creature's
  controller choosing), detection extended to the `loss_replacement` form.
- **Translations** (sampled by category, each against the reference's semantics): filters
  (card types and subtypes any-of, two in one conjunction refused; supertypes all-of; colors
  any-of, `not_colors` none-of; keywords all-of; counters, power and toughness ranges; "the
  chosen type/color", nothing chosen matching nothing); state conditions (`PlayerMatches` is
  "any player" in the engine, `all: false`; counts only on the battlefield); additional-trigger
  causes and whose abilities; loss instructions (only "you", only "instead", every effect
  mapped or refused); intervening "if" values (the engine's evaluation before the check; a
  condition the check changes shows as a disagreement or, between checks, as "characteristics
  changed", never hidden); `about_the_event`'s word list over-excludes (e.g. `ChosenOpponent`),
  which is honest. No mapping found with different semantics.
- **known.rs.** `EXILE_SOURCE_CHOICE` explains a move only if the engine exiled a loss
  replacement source with "exile this" where the reference put it into a graveyard, nothing else
  differing, and trigger differences only when the engine's are a subset of the reference's and
  such a move was seen in the same loop (as Lich's Mirror's).
- **The reference's new constructs** (readings 22–36, the ten new test files): read against the
  CR (603.2c–d, 603.8, 603.10a, 113.6b/m, 701.19b–c, 616.1, 704.7, 801, 809.5) and the rulings
  they cite (Teysa Karlov, Drivnod, Gandalf the White, The Masamune, Annie Joins Up, Delney,
  Endrek Sahr, Nine Lives, Bridge from Below, Nether Traitor, Syrix, Furious Forebear, Sengir
  Vampire, Dread Slaver, Scythe of the Wretched, Unscythe, Mossbridge Troll, Knight of the Holy
  Nimbus, Exquisite Archangel, The Golden Throne, Stunning Reversal, Animate Dead, Dance of the
  Dead): each citation matches what its test asserts. Readings 22–32 and 34–36 are fair
  (reading 26 is the one the engine lacked). Reading 33 is the bug above.
- **Re-sweep** (`--names`, `--threads 2`) of the cards the review's two engine changes touch:
  the 43 bestow cards, the 145 "only once each turn" cards and ten additional-trigger cards
  (198 names, 180 in the pool): 360 games, 0 failures.

### Reference bugs (outstanding: not landed)

1. **Reading 33, bestow** (`crates/mtg-settle-ref/src/sba.rs`, `find_attachments`: a bestowed
   Aura that isn't legally attached is put in `plan.unattach` under "702.103f" — also when the
   object it was attached to has left; README reading 33; `tests/k702_103_bestow.rs`). Decided by
   701.3d and 702.103f's first sentence (quoted above): as the enchanted creature leaves the
   battlefield (or the player leaves the game), the Aura becomes unattached and ceases to be
   bestowed, in the check (or event) that moves the creature, not as a state-based action of the
   next check; only an Aura attached to an object or player that's still there but illegal is the
   704.5m exception, a state-based action. Failing inputs: (a) the reference's own
   `boon_satyr_enchanted_creature_dies_it_stays_as_a_creature`: expected one check — the Bear
   moved by 704.5g and the Satyr unattached and ceased to be bestowed in that check (the engine:
   `move 60 destroy -> graveyard`, `unattach 69`, `unbestow 69`, corpus (a)'s one disagreement,
   `r_p160_base_pt::damage_stays_marked_so_a_lower_base_toughness_can_be_lethal`); actual: the
   unattachment in a second check. (b) An outcome, not only a check count: P1's 2/2 with lethal
   damage enchanted by P1's bestowed Aura, and P0's state trigger "when an opponent controls no
   creatures" (`player`, `opponent`, `controls` creatures `at_most: 0`): the reference triggers it
   after the first check; expected: it doesn't (the Aura is a creature as the 2/2 leaves).
   (c) An input with a bestowed Aura attached to an id not in the state, or to nothing
   (`nighthowler_zero_toughness_creature_form_then_704_5f`; 702.103g): it has already ceased to be
   bestowed, so the first check sees the creature (Nighthowler's 0/0 is put into the graveyard by
   704.5f in that check; the engine catches up before the check's actions); actual: unbestowed
   in the first check, 704.5f in the second. Once fixed, add a stress board (a bestowed Nyxborn
   Rollicker on a creature dealt lethal damage) and re-run (a).

### Changed by the review

- Engine: `kw/bestow.rs` (the timing above; `zones.rs` doc), `triggers.rs` (once each turn).
- Tests: `tests/keywords/k702_103f_bestowed_aura_ceases_as_its_creature_leaves.rs` (rewritten,
  3 tests), `tests/cr/r603_002d_once_each_turn_caps_additional_triggers.rs` (new),
  `r603_004_state_trigger_intervening_if.rs` (asserts the ruling it cites),
  `r800_004d_trigger_of_a_player_who_left.rs` (the Strict Proctor test cites the register
  entry it pins and Strict Proctor's ruling).
- Register: `once-each-turn-caps-additional-triggers` (new, provisional);
  `copy-of-a-trigger-never-put-on-the-stack` quotes Strict Proctor's three rulings and
  Reanimate's multiplayer ruling, and lists the Strict Proctor test; index regenerated.
- Harness: stress board for "only once each turn" with Teysa Karlov (47 boards' loops agree).
- This report: row 5 reclassified, the bestow claims corrected.

### Test errors found

1. `r603_004_state_trigger_intervening_if.rs` cited Lurking Jackals' "will not change back into
   an enchantment if your opponent's life total goes back above 10" without asserting it.
2. `k702_103f_bestowed_aura_unattached_by_the_next_check.rs` pinned the wrong timing, and cited
   Boon Satyr's ruling in a test that never set Boon Satyr up.
3. `strict_proctor_triggers_on_an_enters_ability_its_leaving_controller_never_put_on_the_stack`
   pinned the provisional reading without citing it.

### Final numbers (review's binaries)

| Corpus | Loops | Agree | Explained | Unexplained | Steps compared | Whole loops compared | Steps skipped | Whole loops not compared |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| (a) tests, before (settle-2 review) | 46,878 | 46,878 | 133 | 0 | 266,428 | 44,656 | 591 | 2,222 |
| (a) tests, implementer | 45,886 | 45,886 | 135 | 0 | 262,881 | 44,966 | 97 | 920 |
| (a) tests, review | 45,880 | 45,879 | 135 | 1 (reference bug 1) | 262,867 | 44,968 | 97 | 912 |
| (b, c) `--games 300 --seed 1000` (every kind), implementer / review | 2,261 / 2,261 | all | 18 / 18 | 0 / 0 | 12,615 / 12,615 | 2,071 / 2,071 | 4 / 4 | 190 / 190 |
| (d) stress boards, implementer / review | 46 / 47 | all | 0 / 0 | 0 / 0 | 217 / 224 | 36 / 37 | 0 / 0 | 10 / 10 |

(a)'s explained loops: zone-change replacements 71, counters on a permanent leaving 55, Aura
Equipment 4, Lich's Mirror's choice 2, Exquisite Archangel's choice 2, a sector 1. `settle-diff
--snapshots` exits 1 on the one disagreement; the stress boards and (b) exit 0. `cargo test
--workspace` passes (with recording on); `rulings-coverage --check` and `interpretations
--check` pass.

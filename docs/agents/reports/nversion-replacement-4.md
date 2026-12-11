# nversion-replacement-4: closing the replacement comparison's remaining gaps

Item: docs/agents/items/nversion-replacement-4.md. Branch `wip/nversion-replacement-4`
(worker, Dec 11). Background: nversion-replacement-3's report ("Review", "Counts (the
review's runs)", "Remaining gaps").

**State.** Work items 1 (engine) and 3 (triage) are done; item 2 (widening) is done for
everything the clean-room reference can already express. The constructs the reference
lacks could not be added: this worker's session has no tool to spawn the clean-room agent
the clean-room rule requires (the worker has read the engine, so it must not edit
`crates/mtg-replace-ref`). They are specified below in rules terms only ("Reference
constructs needed"), for a clean-room agent to add and the harness then to translate.

## Engine (item 1)

### (a) Batches of damage and destructions lost the effects of moved sources (our bug, fixed)

nversion-replacement-3's review fixed this for batches of zone changes only: a
replacement's instructions run as the effect applies (register
`replacing-instructions-run-as-the-effect-applies`), so in a batch of simultaneous damage,
a destroy-all or a check of state-based actions, a static replacement effect whose source
those instructions moved stopped applying to the batch's later events. CR 614.4 (the
effects that exist as the simultaneous event is proposed apply to it), 614.6 (the modified
event occurs instead, at the same time), 510.2, 704.3.

Cards that reach it (each a regression test in
`crates/mtg-engine/tests/cr/r614_004_batch_keeps_effects_of_moved_sources.rs`, each failing
without the fix):
- **Kill-Suit Cultist + Torbran, Thane of Red Fell** (damage batch): the Cultist's "The
  next time damage would be dealt to target creature this turn, destroy that creature
  instead" on Torbran, blocked, while P0's Raging Goblin is unblocked: Torbran is destroyed
  instead of being dealt damage, at the same time as the rest of the combat damage, so its
  "+2" still applies to the Goblin's damage and to Torbran's own (P1 at 17, the Bears dead),
  whichever part is offered first. Before: with Torbran's part first, 19 and the Bears
  alive. Kill-Suit Cultist ruling (2006-05-01): "This ability causes a creature to be
  destroyed instead of being dealt damage." (`torbran_destroyed_instead_of_being_dealt_damage_still_adds_to_the_damage_dealt_with_it`)
- **Dralnu, Lich Lord + Furnace of Rath** (damage batch): damage to Dralnu ("sacrifice that
  many permanents instead") and to its controller at the same time; Furnace is sacrificed
  and still doubles the damage to the controller (14, not 17). Dralnu rulings (2021-03-19):
  "If any of the sacrificed permanents would deal or be dealt damage at the same time as
  Dralnu, they deal or are dealt damage at the same time that they're sacrificed. ...",
  "Dralnu may be one of the permanents you sacrifice while applying its replacement
  effect." (`furnace_sacrificed_for_dralnu_still_doubles_the_damage_dealt_with_it`)
- **Destroy-all and state-based destruction**: no printed card reaches them (the only
  destruction replacements whose instructions move a permanent are umbra armor's "destroy
  this Aura" and Harmonious/Crackling Emergence's "sacrifice this Aura", and none of those
  Auras has an effect on other permanents' destruction or death). Tested with a custom Aura
  (Hyena Umbra with Kalitas's effect): Day of Judgment, and lethal damage marked on both
  creatures, destroy the enchanted Bears and an opponent's Hill Giant: the Aura is destroyed
  instead of the Bears and its Kalitas effect still exiles the Giant (a Zombie).
  (`an_aura_destroyed_by_umbra_armor_still_applies_to_the_creatures_destroyed_with_it`,
  `an_aura_destroyed_by_umbra_armor_in_a_state_based_check_still_applies_to_its_other_events`;
  Hyena Umbra rulings 2024-06-07 cited.)

Fix: `Game::open_batch_statics` (zones.rs) keeps the static replacement abilities that
exist as any batch is proposed (`ZoneState::batch_statics`), now used by `move_objects`,
`deal_damage_batch` (through the damage's results, CR 120.3), `destroy_all_by` and the
destructions of `sba.rs`; `replacement_candidates` adds those whose source has since left.

### (b) The reverse: a permanent the instructions put onto the battlefield (decided by the rules, fixed)

CR 614.4: an effect that didn't exist as the simultaneous event was proposed doesn't apply
to it. Our engine let the effects of a permanent a replacement's instructions put onto the
battlefield apply to the batch's later events. `replacement_candidates` now offers, within
a batch, only the static abilities that existed as it was proposed (and the event object's
own, CR 614.12). No printed, fully supported card reaches it: Kalitas's Zombie, Oozeavite's
Ooze and the lands that "put this land onto the battlefield" have no replacement effects,
and the "When you do" tokens of Head of the Hunt, Nemata and Valentin come from reflexive
triggered abilities after the event (searched: every Oracle text with "would ... instead"
and "onto the battlefield" or "create"). Liliana's Other Contract (loses the game → returns
transformed with "You can't lose the game") isn't in the supported pool. Tested with a
custom Kalitas whose token has Rest in Peace's effect: the creatures dying with the exiled
one go to the graveyard (`a_permanent_the_instructions_put_onto_the_battlefield_doesnt_apply_to_the_batch`).

The harness's skip "an effect of a permanent that entered or became a copy during the
event" (101 groups before) was not this case: spot-checked, every one is a Clone or
Phyrexian Metamorph entering as a copy of a permanent whose own "as enters" ability (the
copied one) the harness didn't map to the copied permanent's effects. The harness now maps
them (see below); the reason is what's left of it.

### Register

`replacing-instructions-run-as-the-effect-applies` (decided by the rules) extended: its
"accepted corner" now says the effects applying to a batch's other events are those that
existed as it was proposed, for every kind of batch (zone changes, damage with its results,
destroy-all, a state-based actions' check), moved sources' effects kept and the effects of
permanents the instructions put onto the battlefield left out; the rules quoted (510.2,
704.3, 702.89a, 614.1c, 614.12b) and every ruling of Dralnu (the three on its effect; nine
others on flashback), Kill-Suit Cultist (its only one), Torbran (all three), Furnace of
Rath (none on leaving), Hyena Umbra (the two on what destroys the Aura); also a modified
event with an entering cost (Breeding Pool and Watery Grave entering together, see the
triage). Index regenerated.

### Re-sweep

The fix changes which replacement effects apply in batches, so every fully supported card
with a replacement or prevention effect (`mtg-replace-compare pool`, 2,316 cards) was
re-swept: `mtg-sim --every-card --threads 2 --names ...`: **4,632 games, 0 failures**;
2,314 of 2,316 cast or played (the two never legal to cast: Brace for Impact, Reality
Twist), 1,791 of 1,879 activated and triggered abilities used (the rest the usual
never-activatable or never-triggered ones). The compiler fix (#8 of the triage: "as this
enters, choose/note" no longer self-replacement effects) re-swept the 422 cards whose
Oracle text has "enters, choose" or "enters, note" (372 in the fully supported pool): 744
games, **0 failures**, all 372 cast or played. `docs/verified-cards.tsv` unchanged.

## Harness (item 2)

What the reference can already say, now translated (`crates/mtg-replace-compare`):
- **Conditional static abilities** ("as long as ..."): translated as effects without a
  condition when logged as each event of the group was proposed (our statics are those
  whose condition holds) and no event was replaced with instructions (Blood Scrivener's and
  Phial of Galadriel's draws show why: the instructions' draws aren't made with an empty
  hand; found as two disagreements of the first version, a harness error).
- **"As this enters, if [condition], ..."** (kicker, escape, impending, "unless you
  control ...": Kavu Titan, the check and fast lands): the log notes whether the condition
  holds (`ReplSnap::cond`, evaluated in the pipeline's own context: the spell's X; the first
  version used a plain context and got Slumbering Trudge's "If X is 2 or less" wrong, a
  harness error), and the branch is translated. The reference has no condition language
  for these: the condition is ours, not compared.
- **Entering costs**: "As ~ enters, you may pay N life. If you don't, it enters tapped"
  (the shock lands) as the reference's `EnterOptionalCost`.
- **Copy exceptions**: "enter as a copy ..., except [exceptions]" as one copy effect with
  the card types added (`add_types`); subtypes, supertypes, keywords and abilities added
  aren't in the reference's events.
- **Copies of permanents**: a Clone that became a copy as it entered, and a token copy
  entering after the event that created it, have the copied permanent's "this permanent
  ..." effects (CR 614.12, 707.2): the candidates our pipeline names after the copy are
  mapped to them, and so are the decisions they make.
- **"Can't" effects by kind**: those about attacking, blocking, casting, activating,
  targeting, untapping, countering, playing lands (`NOT_ABOUT_EVENTS`, by the
  restriction's kind instead of its words: "can't be countered" was taken for counters) are
  left out; Sigarda, Host of Herons ("can't cause you to sacrifice", applied by ours as the
  instruction is carried out) when no effect of the group makes a player sacrifice;
  Grafdigger's Cage (614.17d) when nothing in the group enters from the zones it names.
- **Others**: choices of odd or even, a card name (Meddling Mage), a number; ability grants
  on entering ("and with trample"); "you gain that much life plus N"; "sacrifice a ..."
  instructions; madness (702.35a); a permanent's own "as enters" effect our ability language
  marks as a self-replacement, translated as the static ability it is (no disagreement
  followed: the order 616.1a gives it never mattered in the corpus).
- **Game afterwards for single events**: a life gain, a life loss and counters put outside
  any batch are now logged as batches of their own (hook calls in `Game::gain_life`,
  `lose_life`, `add_counters`), so their life totals and permanents are compared afterwards.
  A draw isn't: the instructions a replacement leaves for after several draws run after
  all of them (CR 121.7), so one draw's "after" isn't the game after its replacement.
- **Grouping label**: permanents entering together, some with a cost paid as they enter,
  enter at the same time (614.1c, 614.6, 614.12b), where the reference's reading 3 has each
  that paid enter after the others: labelled with `replacing-instructions-run-as-the-effect-applies`
  (see the triage).

## Counts

"Compared": groups (a batch of simultaneous events with what followed from it) where at
least one side applied an effect and both sides could be run; "trivial": no effect on
either side; "skipped": the group couldn't be put to the reference, by reason. Both runs are
`scripts/replace_compare.sh 300` (the weekly job's configuration: `mtg-sim`'s default seed,
300 games per game source). Before: this item's run on the untouched branch (f6246577,
Dec 11; the same numbers as nversion-replacement-3's review within the suite's growth).
After: the code as committed, merged with the branch (70fbea1; the final run, Dec 11, the
same counts as the run before that merge; `cargo test --workspace` 36,071 passed, 0 failed;
`cargo build --workspace --all-targets` without warnings; the script exits 0). Outputs kept in `target/replace-compare/*.txt`
(after) and `target/before/*.txt` (before).

| Source | Before: compared / agree / disagree / trivial / skipped | After: compared / agree / disagree / trivial / skipped |
|---|---|---|
| Scenarios | 82 / 78 / 4 / 67 / 2 | 82 / 78 / 4 / 67 / 2 |
| Engine tests (`cargo test -p mtg-engine` with the log) | 7,175 / 7,142 / 33 / 54,643 / 5,291 | **8,612** / 8,564 / 48 / 55,392 / **3,719** |
| Random decks (300 games, `--min-applied 2`; 21,768 groups with fewer) | 21 / 18 / 3 / 0 / 18 | 25 / 22 / 3 / 0 / 14 |
| Corpus-biased random decks (`--random-pool`) | 3,299 / 3,248 / 51 / 24,400 / 1,913 | **3,710** / 3,655 / 55 / 24,400 / **1,470** |
| Corpus decks (`--deck corpus.txt` ×2, `--cards compiled`) | 7,075 / 6,773 / 302 / 19,439 / 43 | 7,075 / 6,773 / 302 / 19,439 / 43 |

18,504 groups compared in all (before: 17,652). Every disagreement left is at a registered
reading, 0 to triage in every source (before and after). (The trivial count of the engine
tests grew with the suite's merge and with life gains, losses and counters now logged as
batches.)

Disagreements by registered reading, after (before): engine tests
`damage-life-loss-per-source` 19 (9), `replacing-instructions-run-as-the-effect-applies` 15
(10; +2 Breeding Pool and Watery Grave, the rest newly translated groups of Kalitas-like
instructions), `dig-chosen-then-rest-separate-moves` 8 (8),
`life-floor-counts-life-gained-in-the-same-damage-event` 2 (2),
`prevented-this-way-once-per-instance` 2 (2), `entering-counter-modifiers-after-enters-with`
1 (1), `land-played-this-way-enters-tapped-is-ordered` 1 (1); corpus-biased decks
`damage-life-loss-per-source` 50 (46), `replacing-instructions-run-as-the-effect-applies` 5
(5); random decks `damage-life-loss-per-source` 2, `replacing-instructions-run-as-the-effect-applies`
1 (unchanged); corpus decks unchanged (165, 124, 10, 3); scenarios unchanged (2, 2).

Skipped, by reason, before → after:
- Engine tests: untranslated effects 3,987 (949 sources) → 2,761 (670 sources): Aven
  Riftwatcher 65, Kavu Titan 48, Meddling Mage 45, Fiery Temper 30 each below the 60 largest
  the summary prints (fewer than 10 each; the iteration's last log, of the same suite before
  the merge, had Aven Riftwatcher 5, Kavu Titan 2, Meddling Mage 0, Fiery Temper 0); the
  largest
  left: Dynamic Cloner 80, Vesuva 68, Wheel of Sun and Moon 42, Grumgully 39, Vorinclex 27,
  Harm's Way 24, Dauthi Voidwalker 23, Infinite Reflection 23, Cover of Winter 22, Divine
  Deflection 22, Parallel Thoughts 22, Master Biomancer 21; untranslated restrictions 410
  (96 sources) → 79 (18; Grafdigger's Cage 22 → 0, Sigarda 21 → 0, Rhythm of the Wild 16 →
  0, Vantress Gargoyle 15 → 0, Nils 14 → 0, Tamiyo 13 → 0; Grievous Wound 10 the largest
  left); "an effect of a permanent that entered or became a copy during the event" 101 → 69
  (copies of a permanent whose copied effect isn't translated, or has an amount evaluated
  for the original); a permanent entering transformed 5 → 18 and "as enters" type choices
  5 → 9 (groups that were skipped earlier as untranslated now reach these checks); the
  others unchanged (shared team life 331, merged permanents 136, entering as a copy of a
  nonpermanent 116, limited range 73, 400.7c 42, token copies of a nonpermanent 23,
  keyword actions 30, game over 14, toxic 8, as though wither 6, 400.6 4, "(no source)" 16).
- Corpus-biased decks: untranslated effects 1,565 (360 sources) → 1,142 (246); untranslated
  restrictions 35 (Phyrexian Marauder 24, Delif's Cube 7, ...) → 0; entering transformed
  0 → 15; the others unchanged ("as enters" type choices 272, 400.7c 34, keyword actions 7).
- Random decks: untranslated effects 18 (10 sources) → 14 (8; Copy Land and Phantasmal Image no longer among them).
- Corpus decks and scenarios: unchanged (28 copies, 15 "(no source)"; 2 game over).


## Disagreements and triage

Every disagreement this item's runs found, in the order found ("ours" our engine, "ref"
the reference). Evidence checked against the CR text and every ruling of the cards
involved (`zcat data/rulings.jsonl.gz`, by oracle id).

| # | Where found | Cards | Ours | Reference | Class | Evidence | Fix / register |
|---|---|---|---|---|---|---|---|
| 1 | item analysis (1a), not a comparison | Kill-Suit Cultist + Torbran; Dralnu, Lich Lord + Furnace of Rath; a custom umbra Aura (destroy-all, state-based check) | a static effect whose source a replacement's instructions moved stopped applying to the batch's later events | — | **our bug** | 614.4, 614.6, 510.2, 704.3; Kill-Suit Cultist (2006-05-01), Dralnu (2021-03-19, two), Hyena Umbra (2024-06-07) | `Game::open_batch_statics`; 5 tests in `tests/cr/r614_004_batch_keeps_effects_of_moved_sources.rs` (each fails without the fix); register `replacing-instructions-run-as-the-effect-applies` extended |
| 2 | item analysis (1b) | a custom Kalitas making a Rest in Peace token | the token's effect reached the batch's later zone changes | — | **our deviation from 614.4, no printed card reaches it** (fixed) | 614.4; searched every "would ... instead" text with "onto the battlefield"/"create" | `replacement_candidates` offers only the batch's statics; test `a_permanent_the_instructions_put_onto_the_battlefield_doesnt_apply_to_the_batch` (fails without) |
| 3 | engine tests (`r_p093_replacement::two_blood_scriveners...`, `r_p106_artifacts::two_phials_of_galadriel_draw_three`) | Blood Scrivener, Phial of Galadriel | 3 draws (the condition "while you have no cards in hand" stops holding for the replacing draws) | 4 | **harness error** (the first version of the conditional-statics translation) | the static was logged at the group's records, but the replacing draws are nested events no snapshot shows | translated only when no event of the group was replaced with instructions |
| 4 | engine tests (`r_s21_lands_entering::the_combined_life_payments_of_shock_lands...`) | Breeding Pool, Watery Grave entering together | both enter at the same time after both payments | the one that paid enters after the other | **reading** (the reference's reading 3, a linearization its README calls one) | 614.1c, 614.6 (the modified event occurs instead, one event), 614.12b ("would modify how multiple permanents enter the battlefield simultaneously"), Thunder-Thrash Elder (2008-10-01) "All creatures devoured this way are sacrificed at the same time."; Breeding Pool's and Watery Grave's rulings (2018-10-05, two each: their land types; "If an effect puts this land onto the battlefield tapped, you may pay 2 life, but it still enters tapped.") say nothing of it | labelled `replacing-instructions-run-as-the-effect-applies` (decided by the rules; its entry now says a modified event with an entering cost is one event too); harness `GroupingShape::EntriesSplit` |
| 5 | engine tests (`etb_choices_amounts::stun_counters_equal_to_three_minus_x`, `r_p043_counters::slumbering_trudge_x_is_0...`) | Slumbering Trudge ("If X is 2 or less, it enters tapped.") | untapped (X = 3) | tapped | **harness error** (the log evaluated the condition without the spell's X) | the pipeline runs "as enters" instructions with the spell's X (`replacement.rs`, `AsEnters`) | `replace_log::enter_if_holds` evaluates in that context |
| 6 | the run of the whole script (engine tests) | Flesh Duplicate copying Aven Riftwatcher | Aven's vanishing on the copy | nothing applied | **harness error** (an alias matched Flesh Duplicate's own text by the word "vanishing") | — | aliases match the copied card's name and the ability's whole text |
| 7 | the run of the whole script (engine tests: `r614_audit_entering::a_clone_copying_a_grave_troll...`, `r_p003_mana_spent::verazol...`) | Clone copying Golgari Grave-Troll, Verazol | the copy's counters counted for itself (2; 0) | the original's amount (3; 4) | **harness error** (an "enters with X" amount evaluated for the copied permanent given to the copy) | Golgari Grave-Troll's ruling counts "your" graveyard; the log's amount is the original's | effects with an evaluated amount aren't mapped to the copy (left untranslated) |
| 8 | corpus-biased random decks (ThreadId(60)) | Outpost Siege ("As ~ enters, choose Khans or Dragons.") under Orb of Dreams ("Permanents enter tapped.") | no choice offered: the choice applied first | P0 orders the two | **our bug** | 614.1c (an "As [this permanent] enters" effect is a replacement effect of the static ability), 614.15 (self-replacement effects are a resolving spell's or ability's), 616.1a, 616.1e; Outpost Siege's rulings (2014-11-24, six, on anchor words and the choice) say nothing of order; Orb of Dreams has none | the compiler marked anchor words, `as_enters_choose` ("choose odd or even", "a color", ...) and "As ~ enters, note your life total" as self-replacement effects; now static ones; tests `tests/cr/r616_001_as_enters_choices_are_ordered.rs` (Outpost Siege with Orb: fails without the fix; Metallic Mimic with Grumgully, ordering that can change the outcome, passes before and after: Mimic's choice comes from another pattern); re-sweep of the 422 cards with "enters, choose/note": 744 games, 0 failures |

Harness limits met (skipped with a reason, unchanged): the ones nversion-replacement-3
listed. The skip "an effect of a permanent that entered or became a copy during the event"
(101 → see Counts) was the Clone/Metamorph copy mapping (#6, #7), not 614.4's reverse case.


## Reference constructs needed (not added: no clean-room agent could be spawned)

This item's worker could not spawn the clean-room agent (no agent tool in its session), so
no reference code was added. Each construct below is described from the CR, Oracle text and
rulings alone, for a clean-room agent that edits only `crates/mtg-replace-ref` (and its
tests, citing the CR and rulings as the existing ones do), commits with the subject prefix
`nversion-replacement-4: ref: ` (or the successor item's), and never opens
`crates/mtg-engine/src`, other `*-ref` crates, `crates/mtg-replace-compare/src`,
`docs/interpretations` or the reports. After each lands, the harness (`ast.rs`,
`translate.rs`) is adapted to translate the shapes listed. Engine-test groups skipped for
each (the first untranslated effect of the group, this item's last run of the test log):

1. **Entering tapped as a copy, only if it copies** (Vesuva, 68 groups; "enter tapped as a
   copy" lands). Oracle: Vesuva, "You may have this land enter tapped as a copy of any land
   on the battlefield." CR 614.1c ("[This permanent] enters as ..." is a replacement
   effect), 616.1c (copy effects on entering are chosen before other kinds), 707.9.
   Vesuva rulings (2021-03-19): "If you don't choose a land on the battlefield, Vesuva
   enters the battlefield untapped as itself, and will not be able to tap for mana." and
   "If Vesuva somehow enters the battlefield at the same time as another land, Vesuva can't
   become a copy of that land. You may choose only a land that's already on the
   battlefield." What's needed: an optional "enter as a copy" action whose permanent also
   enters tapped when (and only when) a copy is chosen; declining leaves it untapped and as
   itself. (Today the reference's `all` of a copy and "enter tapped" would tap it either
   way.)

2. **Entering as a copy of a card that isn't on the battlefield** (Body Double, Dynamic
   Cloner of the engine's copy property tests: about 100 groups with "entering as a copy of
   an object that isn't a permanent" and 23 token copies of one). Oracle: Body Double, "You
   may have this creature enter as a copy of any creature card in a graveyard." CR 707.2
   (copiable values), 707.9, 614.1c, 614.12 (the permanent's "as enters"/"enters with"
   abilities as it would exist). Body Double rulings (2007-02-01): "You don't have to choose
   a card to copy. If you don't, Body Double enters as a 0/0 creature and is probably put
   into your graveyard immediately, unless something is increasing its toughness to keep it
   alive." and "Treat Body Double as though it were the chosen card entering. Any "As this
   card enters," "This card enters with," and "When this card enters" abilities of the
   chosen card will work." What's needed: copy candidates in a zone other than the
   battlefield (a filter with a zone: "creature card in a graveyard"), or one given object
   ("a card exiled with it", any zone); the copy takes that card's copiable values (its
   characteristics as given in the input) and its "this permanent ..." replacement effects
   apply to the entering copy, as for a copy of a permanent.

3. **"Can't enter the battlefield" (CR 614.17d)** (Grafdigger's Cage: after this item's
   relevance check, only groups where something enters from the zones it names; the
   remaining "untranslated restriction" skips). Oracle: Grafdigger's Cage, "Creature cards
   in graveyards and libraries can't enter the battlefield." CR 614.17 (a "can't" effect),
   614.17c (an event that can't happen can be replaced only by self-replacement effects),
   614.17d (quoted in full from the CR: some "can't" effects modify whether a permanent can
   enter; check the permanent as it would exist on the battlefield, taking into account
   replacement effects that have already modified how it enters). Grafdigger's Cage ruling
   (2019-07-12): "Look at the card as it exists in your graveyard to determine whether it can
   enter the battlefield. For example, Sculpting Steel can be put onto the battlefield as a
   copy of a creature, but Phyrexian Metamorph can't be put onto the battlefield, even if it
   would copy a noncreature artifact." What's needed: a restriction on zone changes to the
   battlefield, from given zones, by object filter, checked against the object as it is in
   the zone it's leaving (Grafdigger's Cage), or as it would exist on the battlefield (the
   general 614.17d wording); an object that can't enter stays where it is.

4. **Who puts counters** (Vorinclex, Monstrous Raider, 27 groups). Oracle: "If you would
   put one or more counters on a permanent or player, put twice that many of each of those
   kinds of counters on that permanent or player instead. If an opponent would put one or
   more counters on a permanent or player, they put half that many of each of those kinds
   of counters on that permanent or player instead, rounded down." CR 122.6 (counters a
   permanent enters with), 614.1a, 616.1. Rulings (2021-02-05): "Unlike many similar
   effects, Vorinclex cares deeply about who is putting the counters on the permanent or
   player to determine which of its two last abilities applies.", "If a permanent enters
   the battlefield with counters on it, the effect causing the permanent to be given
   counters may specify which player puts those counters on it. If the effect doesn't
   specify a player, the object's controller puts those counters on it.", "If two or more
   effects attempt to modify how many counters would be put onto a permanent you control,
   you choose the order to apply those effects, no matter who controls the sources of
   those effects." What's needed: the player putting counters in the counters event and a
   pattern filter on that player relative to the effect's controller; a count modification
   "half, rounded down".

5. **Redirecting part of the damage** (Harm's Way, 24 groups; "RedirectNext" shapes about
   60). Oracle: Harm's Way, "The next 2 damage that a source of your choice would deal to
   you and/or permanents you control this turn is dealt to any target instead." CR 614.9
   (redirection), 615.7 (a shield's remaining amount, by analogy), 616.1. Rulings
   (2009-10-01): "If the chosen source would simultaneously deal damage to multiple
   permanents you control (like Pyroclasm could) or to you and at least one permanent you
   control (like Earthquake could), Harm's Way will redirect just 2 of that damage. It
   won't redirect the next 2 damage that would be dealt to each recipient. You choose which
   2 damage is redirected. ...", "If the chosen source would deal just 1 damage to you or a
   permanent you control, Harm's Way's effect will redirect that damage and still have a
   "shield" left for another 1 damage from that source later in the turn.", "... if that
   permanent or player can't be dealt damage at the time the chosen source would deal
   damage ..., the damage can't be redirected." What's needed: a one-use redirection of up
   to N damage with a remaining amount, the controller choosing how much of simultaneous
   damage it takes.

6. **Exiled with a counter** (Dauthi Voidwalker, 23 groups). Oracle: "If a card would be
   put into an opponent's graveyard from anywhere, instead exile it with a void counter on
   it." CR 614.1a, 122.1 (counters on objects in any zone). Ruling (2021-06-18): "While
   Dauthi Voidwalker is on the battlefield, nontoken creatures your opponents control won't
   die. They'll be exiled instead. Abilities that would trigger when those creatures die
   won't trigger." and "Tokens still die while Dauthi Voidwalker is on the battlefield."
   What's needed: a change of destination that also puts counters on the moved card.

7. **Not a subtype** (Grumgully, the Generous, 36 groups). Oracle: "Each other non-Human
   creature you control enters with an additional +1/+1 counter on it." Rulings
   (2019-10-04): "If a non-Human creature enters the battlefield as a copy of a Human
   creature, it won't get a +1/+1 counter. Similarly, if a Human enters as a non-Human
   creature, it will get a +1/+1 counter.", "A non-Human creature you control that would
   enter the battlefield with no +1/+1 counters on it enters with one +1/+1 counter on
   it.", "Any other non-Human creatures that enter the battlefield at the same time as
   Grumgully won't get a +1/+1 counter." What's needed: an object filter excluding
   subtypes.

8. **Umbra armor** (CR 702.89a, 41 groups). "If enchanted permanent would be destroyed,
   instead remove all damage marked on it and destroy this Aura." Hyena Umbra rulings
   (2024-06-07), among them: "If a creature enchanted with an Aura that has umbra armor
   would be destroyed by multiple state-based actions at the same time ..., umbra armor's
   effect will replace all of them and save the creature.", "If a spell or ability would
   destroy both an Aura with umbra armor and the creature it's enchanting at the same time,
   umbra armor's effect will save the enchanted creature from being destroyed. Instead,
   the spell or ability will destroy the Aura in two different ways at the same time, but
   the result is the same as destroying it once.", "Umbra armor's effect is not
   regeneration. Specifically, if umbra armor's effect is applied, the enchanted creature
   does not become tapped and is not removed from combat as a result. Effects that say the
   enchanted creature can't be regenerated won't prevent umbra armor's effect from being
   applied.", "If a creature you control is enchanted with multiple Auras that have umbra
   armor, and the enchanted creature would be destroyed, one of those Auras is destroyed
   instead—but only one of them. You choose which one because you control the enchanted
   creature." What's needed: replacing instructions "remove all damage marked on the event's
   object" and "destroy the effect's source" (a destruction, so the source's own
   regeneration or umbra-like effects apply to it).

9. **An entering cost that reveals a card** (the "As this enters, you may reveal a [type]
   card from your hand. If you don't, it enters tapped." lands, 100 and more groups of the
   "AsEnters(Seq)" shape; "behold"). CR 614.1c, 614.12a. What's needed: an
   `EnterOptionalCost` instruction "reveal a card matching a filter from your hand" (possible
   only if such a card is in that hand; nothing moves).

## Remaining gaps

- **The reference constructs above** (Vesuva's tapped copy, copies of cards not on the
  battlefield, "can't enter", who puts counters, partial redirection, exile with counters,
  "non-[subtype]", umbra armor, reveal costs): need a clean-room agent; then
  `ast.rs`/`translate.rs` translate the shapes listed with each.
- **Untranslated effects** are still the largest skip; `logs --shapes` lists them. The long
  tail is mostly "as enters" procedures our ability language expresses as instructions
  (`AsEnters(Seq)` with reveals, behold, dice, "choose one of" modes with counters,
  `NoteLinked`, `EnterPrepared`, riot's "counter or haste", tribute) and amounts the
  reference can't say (`PowerOf`, custom amounts, "pay any amount of mana").
- **Draws have no game afterwards**: the instructions a replacement leaves for after
  several draws run after all of them (CR 121.7), so a draw can't be a batch of its own
  the way a life gain is.
- **Conditions on "as enters" choices are ours**: the log gives the branch our engine
  evaluates (kicker, "unless you control ..."); the reference has no condition language
  for them.
- **Copies with evaluated amounts** (a Clone copying Golgari Grave-Troll, Verazol): the
  amount our log evaluates is the original's; an amount evaluated for the copy would need
  the log to evaluate the copied abilities on the entering copy.
- `prevented-this-way-once-per-instance` still awaits the user (nversion-replacement-3).


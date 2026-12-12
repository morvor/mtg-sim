# nversion-replacement-4: closing the replacement comparison's remaining gaps

Item: docs/agents/items/nversion-replacement-4.md. Branch `wip/nversion-replacement-4`
(worker, Dec 11). Background: nversion-replacement-3's report ("Review", "Counts (the
review's runs)", "Remaining gaps").

**State.** All three work items are done. The worker's session could not spawn the
clean-room agent the clean-room rule requires, so it specified the nine constructs the
reference lacked in rules terms only; the coordinator ran a clean-room agent on that list
(commits 351f41716, 5fbac3aa0, d5360f9ee, Dec 12: "Reference constructs added"), and the
worker then translated the shapes they unlock and re-ran and triaged every source (Dec 12).
The worker never edited `crates/mtg-replace-ref`.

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
- **With the clean-room agent's constructs** (Dec 12): "enter tapped as a copy" (Vesuva,
  Echoing Deeps); copies of cards in a graveyard or in exile (Body Double, Dynamic Cloner:
  the log now gives the graveyards' and exile's cards with their replacement abilities when
  a permanent that may enter as a copy enters, and their "this permanent ..." effects are
  translated as the copy's); "can't enter the battlefield" (`Restriction::CantEnterFrom`,
  `CantEnter`, `CantEnterBattlefield`); `PutCountersBy` and `PutCountersMatching`'s `by`,
  the counters' putter on events and on a permanent's entering counters, "half that many,
  rounded down" (`Subtract(Div(that many, 2, rounded up))`); `RedirectNext` (with the
  replay of our division of the redirected N); destinations with counters; "non-[subtype]"
  filters and "enchanted permanent" (`AttachedToSource`); umbra armor's instructions;
  reveal and behold entering costs. The label for
  `damage-counters-put-by-different-players-are-separate-events` is removed (the reference
  reads it the same now), and two labels are added (triage #12, #16).

## Counts

"Compared": groups (a batch of simultaneous events with what followed from it) where at
least one side applied an effect and both sides could be run; "trivial": no effect on
either side; "skipped": the group couldn't be put to the reference, by reason. Every run is
`scripts/replace_compare.sh 300` (the weekly job's configuration: `mtg-sim`'s default seed,
300 games per game source). Before: this item's run on the untouched branch (f6246577,
Dec 11; the same numbers as nversion-replacement-3's review within the suite's growth).
Dec 11: the worker's harness without the new reference constructs (merged at 70fbea1).
After: the final run, Dec 12, the code as committed with the clean-room agent's constructs,
merged with the branch (383a1c1); `cargo build --workspace --all-targets` without
warnings; `cargo test --workspace` 36,325 passed, 0 failed; the script exits 0. Outputs
kept in `target/replace-compare/*.txt` (after) and `target/before/*.txt` (before); the
log directories deleted.

| Source | Before | Dec 11 (without the new constructs) | After (Dec 12) |
|---|---|---|---|
| Scenarios | 82 / 78 / 4 / 67 / 2 | 82 / 78 / 4 / 67 / 2 | 82 / 78 / 4 / 67 / 2 |
| Engine tests (`cargo test -p mtg-engine` with the log) | 7,175 / 7,142 / 33 / 54,643 / 5,291 | 8,612 / 8,564 / 48 / 55,392 / 3,719 | **9,066** / 9,013 / 53 / 55,405 / **3,273** |
| Random decks (300 games, `--min-applied 2`) | 21 / 18 / 3 / 0 / 18 | 25 / 22 / 3 / 0 / 14 | 25 / 22 / 3 / 0 / 14 |
| Corpus-biased random decks (`--random-pool`) | 3,299 / 3,248 / 51 / 24,400 / 1,913 | 3,710 / 3,655 / 55 / 24,400 / 1,470 | **3,837** / 3,774 / 63 / 24,400 / **1,343** |
| Corpus decks (`--deck corpus.txt` ×2, `--cards compiled`) | 7,075 / 6,773 / 302 / 19,439 / 43 | unchanged | 7,075 / 6,773 / 302 / 19,439 / 43 |

(compared / agree / disagree / trivial / skipped.) 20,085 groups compared in all (before:
17,652). Every disagreement left is at a registered reading, 0 to triage in every source
(before, Dec 11 and after). The trivial count of the engine tests grew with the suite's
merges and with life gains, losses and counters logged as batches.

Disagreements by registered reading, after (before): engine tests
`damage-life-loss-per-source` 19 (9), `replacing-instructions-run-as-the-effect-applies` 19
(10: + Breeding Pool with Watery Grave and with Lakeside Shack, Kalitas with Grumgully,
the umbra armor groups whose "destroy this Aura" the reference performs after the step,
and newly translated groups of Kalitas-like instructions), `dig-chosen-then-rest-separate-moves`
8 (8), `face-down-entry-checked-as-the-face-down-card` 1 (new: Yedora with Grafdigger's
Cage), `life-floor-counts-life-gained-in-the-same-damage-event` 2 (2),
`prevented-this-way-once-per-instance` 2 (2), `entering-counter-modifiers-after-enters-with`
1 (1), `land-played-this-way-enters-tapped-is-ordered` 1 (1); corpus-biased decks
`damage-life-loss-per-source` 58 (46), `replacing-instructions-run-as-the-effect-applies` 5
(5); random decks `damage-life-loss-per-source` 2, `replacing-instructions-run-as-the-effect-applies`
1 (unchanged); corpus decks unchanged (165, 124, 10, 3); scenarios unchanged (2, 2).

Skipped, by reason, before → after:
- Engine tests: untranslated effects 3,987 (949 sources) → 2,314 (607 sources): Dynamic
  Cloner 80, Vesuva 68, Aven Riftwatcher 65, Kavu Titan 48, Meddling Mage 45, Grumgully 33,
  Fiery Temper 30, Vorinclex 27, Harm's Way 24, Dauthi Voidwalker 23, Hyena Umbra 18 all
  leave the 60 largest the summary prints (so each is at most 9); the largest left: Wheel of Sun and Moon 42 (an enchanted player's
  graveyard), Infinite Reflection 23, Cover of Winter 22, Divine Deflection 22, Parallel
  Thoughts 22, Master Biomancer 21, Vesuvan Doppelganger 20, Spark Double 19, Vengeful Archon
  19; untranslated restrictions 410 (96 sources) → 61 (12; Grafdigger's Cage, Sigarda,
  Rhythm of the Wild, Vantress Gargoyle, Nils and Tamiyo all 0; Grievous Wound,
  Leovold and Stigma Lasher 10 each the largest left); "an effect of a permanent that
  entered or became a copy during the event" 101 → 70 (copies of a permanent whose copied
  effect isn't translated or has an amount evaluated for the original); a prevention effect
  following a permanent spell to its permanent 42 → 53, a permanent entering transformed
  5 → 18 and "as enters" type choices 5 → 16 (groups skipped earlier as untranslated now
  reach these checks); the others unchanged (shared team life 331, merged permanents 136,
  entering as a copy of a nonpermanent 116, limited range 73, token copies of a
  nonpermanent 23, keyword actions 30, game over 14, toxic 8, as though wither 6, 400.6 4,
  "(no source)" 16).
- Corpus-biased decks: untranslated effects 1,565 (360 sources) → 1,015 (224; Vorinclex 23 →
  0; the largest left Zur's Weirding 71, Abundance 68, Ghosts of the Innocent 44, Parallel
  Thoughts 41); untranslated restrictions 35 (Phyrexian Marauder 24, Delif's Cube 7, ...) →
  0; entering transformed 0 → 15; the others unchanged ("as enters" type choices 272, 400.7c
  34, keyword actions 7).
- Random decks: untranslated effects 18 (10 sources) → 14 (8; Copy Land and Phantasmal
  Image no longer among them).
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

Found with the clean-room agent's constructs (Dec 12; the first run of the engine-test log
with them: 82 disagreements to triage, all the harness's, each fixed in
`mtg-replace-compare`; none of ours, none of the reference's):

| # | Cards | What differed | Class | Fix |
|---|---|---|---|---|
| 9 | umbra armor (Hyena, Spider, Felidar, Mask, Crab Umbra, Umbra Mystic ...: the largest class) | ours counted the Aura's destruction twice (the nested destruction and the zone change it became) | harness error | a nested destruction is its zone change, as a group's own (`nested_superseded`); the order left (ours performs "destroy this Aura" as the effect applies, the reference after the step, its reading 20) is labelled `replacing-instructions-run-as-the-effect-applies` |
| 10 | Dauthi Voidwalker, Rayami, Draugr Necromancer, Darigaaz Reincarnated (the second largest) | ours: the move, then counters put on the card; reference: the move with `with_counters` | harness error | counters put on a card our engine moves off the battlefield are compared as part of the move |
| 11 | Grumgully, the Generous | the filter's "non-Human" was lost when merged into a conjunction | harness error | `not_subtypes` merged; and the "as enters" type-choice skip (layers) also looks at `not_subtypes` (Metallic Mimic choosing Human under Grumgully) |
| 12 | Kalitas with a Grumgully dying in the same event | ours: the Zombie with Grumgully's counter; reference: without | reading (decided: `replacing-instructions-run-as-the-effect-applies`, its alternative A, the reference's reading 3 defect noted by nversion-replacement-2's review) | labelled |
| 13 | Harm's Way, Shining Shoal | the reference's per-event amounts had no answer from our division of N among the recipients | harness error | our division (or, by default, the damage in our pipeline's order) replayed as the reference's amounts |
| 14 | Body Double, Echoing Deeps, Dynamic Cloner | the reference had no card to copy (the snapshot had none of a graveyard's cards) | harness error | the log gives the graveyards' and exile's cards, with their replacement abilities, when a permanent that may enter as a copy enters; their "this permanent ..." effects are the copy's |
| 15 | Clone copying Dryad Arbor under Worms of the Earth | ours: the pipeline's output had it enter; the reference stopped it ("Lands can't enter the battlefield") | harness error (our engine checks 614.17d after the pipeline, and the permanent spell goes to the graveyard, 608.3e: it didn't enter) | an entering the reference stopped and that isn't on our battlefield afterwards isn't compared as entering |
| 16 | Yedora, Grave Gardener's face-down Forest with Grafdigger's Cage | ours: enters (the face-down Forest land card); reference: stopped (the creature card where it is) | reading (provisional: `face-down-entry-checked-as-the-face-down-card`, whose alternative is the reference's) | labelled; the entry notes the reference's reading 19 |

Harness limits met (skipped with a reason, unchanged): the ones nversion-replacement-3
listed. The skip "an effect of a permanent that entered or became a copy during the event"
(101 → see Counts) was the Clone/Metamorph copy mapping (#6, #7), not 614.4's reverse case.


## Reference constructs added (clean-room agent)

Added by a clean-room agent from the specs this item wrote (the CR, Oracle text and rulings
only; commits 351f41716 "nine constructs", 5fbac3aa0 README and readings 14–21, d5360f9ee
"change_destination counters onto the battlefield are counters it enters with"; each with
tests citing the CR and rulings; the reference's suite: 170 tests pass). The JSON shapes are
in `crates/mtg-replace-ref/README.md`. Translated by the harness as listed ("Harness").

| # | Construct | Cards | Readings the agent chose |
|---|---|---|---|
| 1 | `enter_as_copy` `tapped` (only if a copy is chosen) | Vesuva, Echoing Deeps | 14: tapped is part of how the copy enters, not an exception a later copy effect cancels; "Lands you control enter untapped" applied after it untaps it |
| 2 | copy candidates in another zone (`of.zone`) or one given object (`of.is`) | Body Double, Dynamic Cloner (a test card) | 15: a card in another zone can be copied even while it enters at the same time (it's still in its zone as the choice is made; Port Town's ruling by analogy) |
| 3 | "can't enter" restrictions (614.17d), `object_in_from_zone` | Grafdigger's Cage | 19: checked as modified so far, each time an effect is to be chosen and as it would happen; then only self-replacement effects (614.17c), so a permanent that can't enter as itself can't become a copy that could (the Cage's Phyrexian Metamorph ruling); the Cage looks at the card where it is (its ruling) |
| 4 | who puts counters (`by` on events and patterns, `enter.counters_by`), `modify_count` `divide` | Vorinclex, Monstrous Raider | 16: an event without `by` is put by the object's controller (or the player they're put on); an instruction's counters by its effect's controller; damage results by the source's controller (120.3b, d). **Reading 6 changed**: counters different players' sources put on one recipient at the same time are one event per player (as our decided entry `damage-counters-put-by-different-players-are-separate-events`) |
| 5 | `redirect_next` with a remaining amount (`shield`) | Harm's Way, Shining Shoal | 17: the redirected part changes recipient, the rest stays a second event not offered again (614.5); the controller chooses, event by event in the step's order, how much each gives up |
| 6 | `change_destination` `counters`, zone changes `with_counters` | Dauthi Voidwalker | **21 (a behaviour change)**: a card changing zones off the battlefield is a new object with only `with_counters` (CR 400.7); before it kept its counters |
| 7 | filters `not_subtypes` | Grumgully, the Generous | — |
| 8 | templates `remove_all_damage`, `destroy` (object: event object, source, or one) | umbra armor | 20: "remove all damage ... and destroy this Aura" in that order after the step's other events (its reading 3); the Aura destroyed by what destroyed the creature (its cause and spell); destroyed at the same time as the creature, the later destruction finds it gone |
| 9 | template `reveal` (with `behold`) as an entering cost | Port Town and the other reveal lands, behold | 18: revealing records no decision or event (nothing moves, 701.20b) and the permanent enters with the step's other events (unlike reading 3's costs) |

Checked against the readings' behaviour changes:
- **Reading 6** now agrees with our decided register entry: the harness's label for it
  (which hid exactly that difference) is removed, so a difference there would now be a
  finding; none appeared in any source (the corpus decks' disagreements are the same 302,
  none of them about counters). The entry notes the reference reads it the same.
- **Reading 21** agrees with ours (CR 400.7: our engine makes a new object without
  counters for every zone change); the harness compares counters on a card moved off the
  battlefield as the move's (`with_counters`): Dauthi Voidwalker's void counter, and
  Rayami's and Draugr Necromancer's exiles with counters, agree in every group.
- No reference change looked wrong: the 82 disagreements the first run with the new
  constructs found were all the harness's (below), and those left are at registered
  readings.

## Remaining gaps

- **Untranslated effects** are still the largest skip; `logs --shapes` lists them. The long
  tail is mostly "as enters" procedures our ability language expresses as instructions
  (`AsEnters(Seq)` with dice, "choose one of" modes with counters,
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
- **"Can't" effects left**: Grievous Wound ("enchanted player can't gain life"), Leovold
  (draws per turn), Stigma Lasher (a "can't gain life" locked to a player): the
  reference's restrictions have no "enchanted player" or per-turn count.
- **Wheel of Sun and Moon** (an enchanted player's graveyard) and the copy cards whose
  copied card isn't a permanent nor in a graveyard or exile (116 groups "entering as a copy
  of an object that isn't a permanent"): the log doesn't give those cards' abilities.

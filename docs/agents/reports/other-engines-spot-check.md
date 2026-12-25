# Other-engines spot check: do the tests play what their notes say?

An independent check (item `other-engines-spot-check`), run Dec 25 on start commit **dcf4e311**, of the tests that item
`other-engines-bugs-1` wrote for bugs other Magic programs had (`docs/other-engines/index.tsv`): part 1, 70 tests for gorge-compliance's
list of XMage's and Forge's bugs, and part 2, 280 tests for Magic Online's patch notes. Each test but one, which has no row of its own, was
read blind: the reader first wrote down, from the row and its source's note alone, what the engine must do and by which rules, and only then
opened the test.

**Result:**
- **Error rate of the blind sample:** 8 of 88 tests had a clear error, 9.1% (95% interval 4.0–17.1%). Part 2: 7 of 60, 11.7%
  (4.8–22.6%); part 1: 1 of 28, 3.6% (0.1–18.3%). With the weak tests, whose main point is right but which cite a rule loosely or leave
  out a smaller claim of the note, 17 of 88, 19.3% (11.7–29.1%).
- That is over 5%, so **all 350 tests were gone through**, first by the auditor and then blind by other readers. As delivered, **29 had
  a clear error (8.3%)** and 102 more were weak. In 18 of the 29 the note's bug could have been there without the test failing, or something
  the note says wasn't checked; in 11 only a citation was wrong.
- **No test asserts anything the rules contradict.**
- **Eight engine bugs,** all of them found by playing or asserting what had been left out, or in the reviews of that. All are fixed.
- **Everything found is corrected,** and faults put into the engine show that the corrected tests now fail when they should.
- **The tests can be trusted now.** After the corrections, 60 of the 350 were drawn again and read blind by two readers new to them: **none
  had a clear error** (95% interval 0–6.0%). Eight were still weak, by a loose citation, a smaller claim or both, and are corrected too.
- **Gorge's register of differences isn't worth an item of its own:** 707 of its 966 rows are faults of its own test program, and the
  causes among the rest that nothing here had are indexed and played now (26 rows, 14 tests). They found no engine bug.

| Read blind | Tests | Clear errors | 95% interval | Clear or weak | 95% interval |
|---|---:|---:|---|---:|---|
| first sample, by the auditor | 88 | 8 (9.1%) | 4.0–17.1% | 17 (19.3%) | 11.7–29.1% |
| – part 2, `other_engines_mtgo_*.rs` | 60 of 280 | 7 (11.7%) | 4.8–22.6% | 14 (23.3%) | 13.4–36.0% |
| – part 1, `other_engines_xmage_*.rs` | 20 of 48 | 1 (5.0%) | 0.1–24.9% | 3 (15.0%) | 3.2–37.9% |
| – part 1, `other_engines_forge.rs` (added by the auditor) | 8 of 22 | 0 | 0–36.9% | 0 | 0–36.9% |
| *then the auditor's pass over the other 262, not blind: 13 clear, 10 weak, corrected* | | | | | |
| second sample, part 2, by two other readers | 60 | 1 (1.7%) | 0–8.9% | 19 (31.7%) | 20.3–45.0% |
| the rest, by seven other readers | 201 | 7 (3.5%) | | 78 (38.8%) | |
| **all tests as delivered** | **350** | **29 (8.3%)** | | **131 (37.4%)** | |
| *after the corrections: 60 of all 350 drawn again, by two more readers* | 60 | 0 | 0–6.0% | 8 (13.3%) | 5.9–24.6% |

| Rows that only an older test covers | Rows | Clear errors | Clear or weak |
|---|---:|---:|---:|
| read blind, 20 by the auditor and 40 by another reader | 60 of 213 | 2 (3.3%; 0.4–11.5%) | 23 (38.3%; 26.1–51.8%) |
| all, with the auditor's pass over the rest | 213 | 2 | 32 |

The intervals are exact (Clopper-Pearson, two-sided). A reader's *weak* went further than the auditor's: where a note names only a card,
they took all that the card says for the claim. In turn the auditor called some loose citations clear errors that they called weak. So the
first two columns of errors can't be compared line by line, but the errors behind them are all corrected.

| Kind of error, by its main one | Clear, first sample of 88 | 95% interval | Clear, all 350 | Weak, all 350 |
|---|---:|---|---:|---:|
| a citation the test doesn't exercise | 4 (4.5%) | 1.3–11.2% | 14 | 55 |
| an assertion that can't fail | 2 (2.3%) | 0.3–8.0% | 10 | 0 |
| a situation that isn't the note's | 1 (1.1%) | 0–6.2% | 3 | 4 |
| a claim of the note left unasserted | 1 (1.1%) | 0–6.2% | 2 | 49 |
| a wrong rule | 0 | 0–4.1% | 0 | 0 |

(Six tests were found weak twice, after a first correction. Three of the 14 also leave a claim unasserted.)

## Method

- **First sample** (`other-engines-spot-check.sample.py`, seed 20261225): 60 tests of part 2, 20 of part 1's XMage files, 20 rows called
  "covered", as the item asks, and 8 of Forge's, which it doesn't name. A test comes with every row that names it.
- **Blind:** for each of the 108 objects, the situation, the claims to assert and the rules were written down from the row and the source's own
  note (Magic Online's page, or gorge-compliance's entry). All 108 were finished before the first test was opened. They're in
  `other-engines-spot-check.json`, with each verdict, as are those of the later readings. The pages and the notes' words aren't in the
  repository.
- **Errors counted:** a situation that isn't the note's, a claim of the note left unasserted, a citation (`cr!`, `ruling!`) the test
  doesn't exercise, an assertion that can't fail, a wrong rule. *Clear* means that the note's bug could be there without the test failing,
  or that a cited rule has nothing to do with what the test does. *Weak* means that the main point is tested.
- **The auditor's pass** went through the other 262 tests and 193 "covered" rows with the test and the note side by side. It was less
  sensitive than the sample: in part 2 it found clear errors in 12 of 220 tests where the sample had found 7 in 60 (Fisher's exact test:
  p = 0.14), and clear or weak ones in 22 of 220 where the sample had 14 in 60 (p = 0.009).
- **So the rest was read blind too,** by readers (subagents) who knew nothing of the first results: a second sample of 60 of part 2's
  tests (seed 20261226), and, as a third of those were at least weak, all the others: 201 tests and 40 more "covered" rows, in eight
  batches (seeds 20261227 to 20261230). Every expectation file was hashed before its reader was told the names of the tests. One of the 350
  has no row of its own and was only read by the auditor. The auditor checked every verdict against the rules.
- **Doubtful cases proved by faults:** 71 switches, each turning one rule of the engine off or wrong, were compiled in for the time of the
  audit. 62 of them were run on the 350 tests as delivered, 9 only on corrected and new tests. The abilities of each of the 567 cards with
  rules text that the tests play (609 cards in all) were removed in turn, and so was each of 2,624 sentences or clauses of their texts. Every
  rule the tests cite (364) was read next to the tests that cite it.
- **Faults for the later corrections:** 33 more switches for what the later readers and the second review had found. With each, the test (or the
  "covered" row's older tests) passed as they had found it, and the corrected one fails. 26 more turn off the parts of the third to the eighth
  fix one at a time (see below).
- **After the corrections, a sample again:** 60 of the 350 (seed 20261231), read blind in the same way by two readers who knew nothing of the
  earlier results.
- **Reviews:** four reviewers (subagents) read the audit's own changes, in three rounds: the corrected and new tests against the notes and
  the rules, the fixes against the cards they concern, the last one also by playing them. They found the third, fourth, seventh and eighth
  engine bugs and what the first fixes of the third and sixth had left out, one new assertion that couldn't fail, and six citations that were
  wrong, missing or wrongly dropped. Two more of the audit's own new tests couldn't fail, which the faults showed.
- **Sweep:** two games for each of the 341 cards the fixes concern (a choice in an effect that lasts, or something revealed or chosen in secret): no
  failure.

## Clear errors

| Test (`other_engines_...`) | What was wrong | Now |
|---|---|---|
| `mtgo_4::hei_bai_reveals_the_whole_library_when_there_is_no_shrine` | cites 701.20a, but nothing asserts that a card is revealed | every card is revealed, from the top |
| `mtgo_1::nothing_is_revealed_when_the_sacrifice_is_declined` (Kethek) | the note is that nothing is revealed; only the library's order is asserted | which cards are revealed, with the sacrifice and without it |
| `mtgo_4::reverent_silence_for_six_life` | without a Forest the cast fails for want of mana, whatever the alternative cost asks for | a Plains as the control, and one way to cast it with the Forest |
| `mtgo_4::settle_the_wreckages_lands_enter_tapped` | cites 614.1d (continuous effects) for a spell that puts lands onto the battlefield tapped | 110.5b |
| `mtgo_2::a_spliced_spell_is_reduced_then_raised_to_trinispheres_minimum` | the total is three mana with or without the reduction | spliced twice too, so that the reduction shows |
| `mtgo_7::a_double_faced_permanent_the_myriad_pools_made_a_copy_returns_transformed` | the note's copy exiles itself; the test's comes back from the graveyard | stays, beside a test of the note's situation |
| `mtgo_1::igneous_elemental_targets_only_creatures` | cites 115.4 ("any target") for "target creature" | 115.1d, 109.2 |
| `xmage_2::that_creature_is_the_spider_that_was_dealt_damage` | cites 608.2h, though the effect needs no information from an object | 608.2c |
| `xmage_1::if_its_a_creature_sees_a_stationed_spacecraft` | cites 722.2a, the form without power and toughness | 722.2b only |
| `mtgo_1::a_ninja_exiles_something_as_its_keyword_counter_is_removed` | cites 122.1b, but not that the counter gives the keyword | the keyword, before and after |
| `mtgo_1::an_oil_counter_ability_doesnt_work_from_the_graveyard` | passes though the ability triggers there, because no choice follows | counts the abilities on the stack |
| `mtgo_2::a_planeswalker_or_battle_dealt_too_much_damage_has_no_counters_left` | cites 704.5v, but not where the battle goes or what it waits for | it stays while its ability is on the stack, and then goes to the graveyard |
| `mtgo_2::forth_eorlingas_makes_you_the_monarch_though_you_were_damaged_in_that_combat` | the damaged player was the monarch, so the monarch's own ability does it | a third player is the monarch |
| `mtgo_3::six_doesnt_give_retrace_to_an_adventure` | passes though the Adventure is offered: a card's faces cast by one method are one action | looks at each way to cast it, with its face, and casts it |
| `mtgo_4::a_bronzehide_lion_with_nothing_to_enchant_stays_in_the_graveyard` | a card that returned and was put back at once looks the same | it must be the same object; a control with a creature to enchant |
| `mtgo_4::ledger_shredder_counts_each_players_spells_alone` | cites 701.50a, but asserts nothing about conniving | no longer cited |
| `mtgo_5::the_swarmlord_and_jeska_count_only_your_own_casts_of_a_commander` | cites 903.8, but the casts are written into the state and nobody pays the tax | the commanders are cast from the command zone, tax included |
| `mtgo_5::florians_other_cards_go_to_the_bottom_and_nothing_is_shuffled` | the note is about the opponents' libraries, and only one's own is looked at | nobody shuffles, and the opponent's library is as it was |
| `mtgo_6::nylea_takes_the_revealed_creature_card` | cites 701.20a, but not that the card is revealed | the reveal |
| `mtgo_6::commanders_plate_gives_no_protection_without_commanders` | cites 903.4 (what a color identity is) | 903.4f |
| `mtgo_6::ral_transforms_though_the_spell_was_countered` | cites 113.7a, but the source never leaves | no longer cited |
| *found by the later readers:* | | |
| `mtgo_6::every_siegebreakers_tokens_are_sacrificed` | cites 701.21a, but exiled tokens would pass, which is the point the note has wrong | each token was sacrificed |
| `mtgo_2::sacred_ground_ignores_lands_no_opponent_put_there` | if it triggered for the legend rule, the land would come back and go again, and look the same | nothing is on the stack after the legend rule |
| `mtgo_2::deadly_cover_up_exiles_only_cards_with_the_exiled_cards_name` | a card with Leyline's creature's name stays because the player doesn't ask for it | which cards the search offers |
| `mtgo_3::a_chapter_that_sacrifices_a_mountain_needs_one` | cites 701.21a, but not what became of the Mountain | the Mountain is sacrificed; an opponent's doesn't do |
| `mtgo_5::the_mysterious_stranger_takes_one_card_from_each_graveyard` | the player never tries for a second card of a graveyard | tries for both, and gets one |
| `mtgo_5::a_color_identity_counts_both_halves_and_no_other_colors` | looks at a function no deck check calls | the identity decks are checked with, and a deck |
| `mtgo_8::a_taken_spell_that_lost_its_target_goes_to_its_owners_graveyard` | the target is lost after Commandeer, not before; the test hands out priority itself | the target is lost first, and the game's own loop goes on |
| `xmage_2::each_reveals_does_what_it_can_with_an_empty_library` | the empty library has to be the first player's, not the last one's | both orders |
| row `mtgo-blog-04082025`, Gaea's Blessing (`covered`) | the note gives the spell a new target player; the named test makes the player illegal | a test of its own |
| row `mtgo-blog-02272024`, Surveillance Monitor (`covered`) | the note's opponent collects evidence for a card they don't own; the named test's for their own | a test of its own |

The first eight and Gaea's Blessing are the first sample's. The weak tests and rows, and what changed in each, are in
`other-engines-spot-check.json`.

**New tests:** 23 in `tests/rulings/other_engines_spot_check.rs`. Twenty play what the older tests of weak "covered" rows left out, two are for the
rows with a clear error, and one plays the note about The Myriad Pools. They found no engine bug in what they play.

## Engine bugs

1. **Cards revealed by a keyword's own rule were only written to the log.** The card a creature reveals as it explores (CR 701.44a), the
   cards of ripple (702.60a), the Lesson of learn (701.48a), a companion (103.2b, 702.139a) and the planar cards Spatial Merging reveals
   (701.20a) weren't recorded as revealed. A player connected through `mtg-api` wasn't told which cards they were, and a
   companion wasn't shown while it's outside the game ("It remains revealed outside the game as the game begins", Lurrus of the
   Dream-Den, 2020-04-17). A spliced card was announced, but forgotten at once. Now they're all revealed as an effect's cards are, and a
   player's view has their companion (`docs/AGENT_PROTOCOL.md`).
   - *Found by* giving Hei Bai's test the assertion it cited, and looking for other places that only wrote to the log.
   - *Tests:* `a701_020_reveal.rs::the_cards_a_keywords_rule_says_to_reveal_are_revealed`,
     `k702_047_splice.rs::a_spliced_card_stays_revealed_until_the_spell_leaves_the_stack`, `k702_139_companion.rs`,
     `r_s03_companion.rs`, `r901_planechase.rs::planeswalking_away_from_several_face_up_planes`, and in `mtg-api`'s `hidden_info.rs`
     `a_card_a_creature_reveals_as_it_explores_is_shown_to_everyone` and
     `a_companion_is_shown_to_everyone_for_as_long_as_its_outside_the_game`.
2. **An emblem didn't know the creature type chosen for it.** Oko, Shadowmoor Scion: "−6: Choose a creature type. You get an emblem with
   'Creatures you control of the chosen type get +3/+3 and have vigilance and hexproof.'" The emblem isn't the object the choice was made
   for, so it found none and did nothing. The abilities of an emblem and of the source that made it are linked (607.1d, 607.2d). It's the
   only card with such an emblem.
   - *Found by* playing the second of the two rows that Oko's test in `other_engines_xmage_1.rs` was written for.
   - *Tests:* `r114_emblems.rs::each_emblem_has_the_creature_type_chosen_as_it_was_created`, and that test.
3. **A lasting effect followed a later choice made for the same permanent.** Zombie Boa ("{1}{B}: Choose a color. Whenever this creature becomes
   blocked by a creature of that color this turn, destroy that creature.") used for red and then for green destroyed only green creatures. The
   source keeps one color, one type and one name, and delayed abilities, "can't be blocked" and "can't be cast" effects, cost changes and
   protection looked there each time. They now keep what was chosen as they began (607.2d, 608.2h). It concerns Sungold Sentinel, Skrelv,
   Defector Mite, Cheering Fanatic, The Clone Saga, Leori, Sparktouched Hunter, Seht's Tiger and Twins of Discord too, used twice or
   with their ability copied. And if nothing has been chosen as they begin, nothing chosen later counts: when Medomai's Prophecy's third chapter
   resolved before its second, its ability went by the name chosen afterwards, though it "can't possibly trigger" (ruling of 2020-01-24).
   - *Found by* the first review, which asked where else the emblem's fault was, and the Prophecy by the second.
   - *Tests:* `r608_002h_lasting_effects_keep_the_choice.rs`, one for each of these cards, and
     `r_p156_resolution.rs::medomais_prophecy_with_no_name_chosen_never_triggers`.
4. **A card revealed from an opening hand was forgotten at once.** "The card remains revealed until the first turn begins" (103.6b): the other
   player decides about their own opening hand knowing of the Chancellors.
   - *Found by* the first review, looking for more reveals like those of the first bug.
   - *Test:* `r600_opening_hand.rs::a_card_revealed_from_an_opening_hand_stays_revealed_until_the_first_turn`.
5. **"Creatures with mana value of that quality can't block this turn"** (Twins of Discord) held only for the creatures there were as the ability
   resolved. It changes the rules, not the creatures, so it applies to those that enter later too (611.2c).
   - *Found by* adding a creature that enters late to the test of the third bug, whose citation asked for one. No other card has this fault: the
     thirteen others whose compiled effect keeps to the creatures there were say "those creatures" or "dealt damage this way", or have a
     ruling that says so. The fix changes the compiled form of Twins of Discord alone, among those of 38,906 cards.
   - *Test:* `r608_002h_lasting_effects_keep_the_choice.rs::twins_of_discords_odd_and_even`.
6. **The event of a revealed secret choice didn't say what was chosen.** A player connected through `mtg-api` was told that each player's choice for
   Goblin Game had been revealed, but not the numbers (101.4). Of the two creatures each player chooses for Call to the Void, the engine kept only
   the second to show. Now the event tells exactly what was revealed, as it was then.
   - *Found by* looking at what players see of those numbers, for a row whose older test left it out; Call to the Void by the second review.
   - *Tests:* `mtg-api`'s `hidden_info.rs`: `goblin_games_numbers_are_hidden_until_every_player_has_chosen`,
     `both_creatures_each_player_chose_for_call_to_the_void_are_told` and
     `the_toymakers_trap_number_is_hidden_from_the_guesser_until_revealed`.
7. **A player controlling another player wasn't shown that player's secret choices.** Whoever controls the player who chose an opponent for
   Stalking Leonin makes their decisions and sees their hand, but was told only that a choice had been made. What the controlled player may see, their
   controller may too (724.4).
   - *Found by* the last review. *Test:* `mtg-api`'s
     `hidden_info.rs::a_controlled_players_secret_choice_is_shown_to_the_player_controlling_them`.
8. **Of a choice of two things only the first was shown.** Greymond, Avacyn's Stalwart was said to have vigilance chosen, though first strike was chosen
   with it; so were the two land types of Illusionary Terrain. What the cards do was right.
   - *Found by* the last review. *Test:* `mtg-api`'s `hidden_info.rs::a_choice_of_two_things_is_shown_whole`.

Each part of these fixes switched off alone fails a test, with two exceptions. Amplify's part of the first: its event was sent already, and how
long the cards stay revealed after it no rule lets anybody see. And seven parts of the third, for effects that no card has with a choice made
twice (reflexive abilities, "at the next ...", instructions for a later turn, "can't be cast", "the next spell", a noted type, and
a color or type an object is given): they keep the choice so that every such effect goes by the same rule.

## Readings of the audit's own

Four entries of the interpretation register, all provisional:

- `lasting-effect-keeps-the-choice-it-began-with`: the third bug's fix, and each emblem with a type of its own. A ruling on Medomai's Prophecy
  goes the same way, but none speaks of two choices for one permanent. It goes together with `the-chosen-name-is-any-name-chosen` (another
  item's, of the same day): an effect that begins after one ability chose two names for another keeps both.
- `spliced-card-stays-revealed-until-the-spell-leaves-the-stack`: 702.47a makes the splice cost a cost, not the revealing.
- `copys-new-targets-keep-the-unchanged-ones-legal`: 115.7d's clause that new targets mustn't make an unchanged one illegal applies to copies
  too, though 707.10c leaves it out (Gaea's Blessing copied by Twincast).
- `creature-that-saddled-it-is-chosen-on-the-battlefield`: Calamity, Galloping Inferno can't choose a creature that has left. It's close: 109.2
  and Magic Online's correction speak for it, the words of 608.2i for the opposite.

## Gorge's register

The item speaks of about 250 rows in gorge-compliance's `oracle/xengine/diagnosed*.tsv`. At the indexed commit there are 966, 221 in the
file itself and 745 in the two shards of its archive, for about a hundred causes:

| Whose fault, by gorge's own verdict | Rows | Causes | Here |
|---|---:|---:|---|
| its own test program (scripts, snapshots, comparison) | 707 | | nothing about Magic |
| XMage's or Forge's | 144 | about 50 | every one indexed; 13 weren't in the lists that part 1 had read |
| gorge's own | 115 | 47 | 7 indexed; the cards of the others are played by older tests here |

- **What was new is done:** 26 rows (source `gorge-diagnosed`; 13 for the new causes, the others for another situation of one that had a row, or
  gorge's own) and 14 tests (`tests/rulings/other_engines_gorge.rs`), whose expected outcomes were written down before the first run. All of them
  agreed with the engine.
- **Two are left:** Alexander, Ship's Fool isn't supported yet (row `out-of-scope`), and Rot Farm Mortipede under Doorkeeper Thrull has
  the user's decision of Nov 12 against gorge's reading (`docs/interpretations/triggers-durations.md`).
- **For later:** the register grows, and new rows whose verdict isn't `harness` can be read the same way when gorge-compliance is next
  looked at. The rest of gorge's own faults were compared by card, not claim by claim.

## Changed by others meanwhile

- The test of No Witnesses in `other_engines_xmage_2.rs` was read as it was, by the reading the user has since switched (Dec 25, item 110,
  `controls-the-most-with-none`). Item `deep-review-dec25` changed the engine and turned the test round, while this audit was going on.
- The row of Taskmaster, Mercenary Mimic said that the power-up ability of the same creature, copied again, stays used up, by a reading of
  602.5c that item `engine-fixes-dec24-2` had been asked to research (its point 17). The rulings of Volrath, the Shapestealer (2019-08-23),
  Lazav, the Multifarious (2018-10-05) and Likeness Looter (2023-09-01) say the opposite, as the engine does. That item came to the same answer
  while this audit was going on. The row says so now, and
  `other_engines_mtgo_5.rs::taskmaster_can_use_the_power_up_ability_of_each_creature_he_copies` plays it.

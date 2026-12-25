# Other-engines spot check: do the tests play what their notes say?

An independent check (item `other-engines-spot-check`), run Dec 25 on start commit **dcf4e311**, of the tests that item
`other-engines-bugs-1` wrote for bugs other Magic programs had (`docs/other-engines/index.tsv`): part 1, 70 tests for gorge-compliance's
list of XMage's and Forge's bugs, and part 2, 280 tests for Magic Online's patch notes. For each sampled row the auditor first wrote
down, from the row and its source's note alone, what the engine must do and by which rules, and only then opened the test.

**Result:**
- **Error rate of the blind sample:** 8 of 88 tests have a clear error, 9.1% (95% interval 4.0–17.1%). Part 2: 7 of 60, 11.7%
  (4.8–22.6%); part 1: 1 of 28, 3.6% (0.1–18.3%). With the weak tests, whose main point is right but which cite a rule loosely or leave
  out a smaller claim of the note, 17 of 88, 19.3% (11.7–29.1%).
- That is over 5%, so **all 350 tests were gone through:** 21 have a clear error (6.0%), 19 more are weak. Of the 213 rows that an older
  test covers, 1 names a test of something else and 12 are weak.
- **No test asserts anything the rules contradict.** Of the 21 clear errors, 12 are citations of a rule the test doesn't exercise, 6 are
  assertions that can't fail, 2 leave the note's main claim unasserted, and 1 plays another situation than the note's.
- **Two engine bugs,** both found where a correction played or asserted what had been left out: cards that a keyword's rule says to reveal
  weren't shown to the other players, and the emblem of Oko, Shadowmoor Scion did nothing.
- **Everything found is corrected.** Faults put into the engine one at a time show that the corrected tests now fail when they should.
SECOND_SAMPLE_RESULT
- **Gorge's register of differences isn't worth an item of its own:** 707 of its 966 rows are faults of its own test program, and the
  causes among the rest that nothing here had are indexed and played now (26 rows, 14 tests). They found no engine bug.

| Stratum | Checked | Clear errors | 95% interval | Clear or weak | 95% interval |
|---|---:|---:|---|---:|---|
| part 2, `other_engines_mtgo_*.rs` | 60 of 280 | 7 (11.7%) | 4.8–22.6% | 14 (23.3%) | 13.4–36.0% |
| part 1, `other_engines_xmage_*.rs` | 20 of 48 | 1 (5.0%) | 0.1–24.9% | 3 (15.0%) | 3.2–37.9% |
| part 1, `other_engines_forge.rs` (added by the auditor) | 8 of 22 | 0 | 0–36.9% | 0 | 0–36.9% |
| **tests of the sample** | **88 of 350** | **8 (9.1%)** | **4.0–17.1%** | **17 (19.3%)** | **11.7–29.1%** |
| rows called "covered" | 20 of 213 | 1 (5.0%) | 0.1–24.9% | 4 (20.0%) | 5.7–43.7% |
| all of part 2, not blind | 280 | 19 (6.8%) | | 36 (12.9%) | |
| all of part 1, not blind | 70 | 2 (2.9%) | | 4 (5.7%) | |
| all rows called "covered", not blind | 213 | 1 (0.5%) | | 13 (6.1%) | |

The intervals are exact (Clopper-Pearson, two-sided).

| Kind of error | Sample, clear | Sample, weak | All tests, clear | All tests, weak |
|---|---:|---:|---:|---:|
| a citation the test doesn't exercise | 4 | 6 | 12 | 10 |
| a claim of the note left unasserted | 1 | 3 | 2 | 7 |
| an assertion that can't fail | 2 | 0 | 6 | 0 |
| a situation that isn't the note's | 1 | 0 | 1 | 2 |
| a wrong rule | 0 | 0 | 0 | 0 |
| **tests** | **8** | **9** | **21** | **19** |

A test is counted once, by its main error: Hei Bai's and Oko's, which also left a claim unasserted, count as citations.

## Method

- **Sample** (`other-engines-spot-check.sample.py`, seed 20261225): 60 tests of part 2, 20 of part 1's XMage files, 20 rows called
  "covered", as the item asks, and 8 of Forge's, which it doesn't name. A test comes with every row that names it.
- **Blind:** for each of the 108 objects, the situation, the claims to assert and the rules were written down from the row and the source's own
  note (Magic Online's page, or gorge-compliance's entry). All 108 were finished before the first test was opened. They're in
  `other-engines-spot-check.json`, with each verdict. The pages and the notes' words aren't in the repository.
- **Errors counted:** a situation that isn't the note's, a claim of the note left unasserted, a citation (`cr!`, `ruling!`) the test
  doesn't exercise, an assertion that can't fail, a wrong rule. *Clear* means that the note's bug could be there without the test failing,
  or that a cited rule has nothing to do with what the test does. *Weak* means that the main point is tested.
- **Doubtful cases proved by faults:** 71 switches, each turning one rule of the engine off or wrong, were compiled in for the time of the
  audit, and the 350 tests run with each. The abilities of each of the 567 cards they play were removed in turn, and so was each of
  2,624 sentences or clauses of those cards' texts. Every rule the tests cite (364) was read next to the tests that cite it.
- **The full pass** went through the other 262 tests with the results of those runs, and through the other 193 "covered" rows, but not
  blind: the reader saw the test and the note side by side. It was less sensitive than the sample. In part 2 it found clear errors in
  12 of 220 tests where the sample had found 7 in 60 (Fisher's exact test: p = 0.14), and clear or weak ones in 22 of 220 where the
  sample had 14 in 60 (p = 0.009). At the sample's rate one would expect about 33 clear errors in part 2 (14 to 63) and 19 are known.
SECOND_SAMPLE_METHOD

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
| row 424, Gaea's Blessing (`covered`) | the note gives the spell a new target player; the named test makes the player illegal | a test of its own |

The first eight, and the last, are the sample's. The 19 weak tests, the 12 weak "covered" rows and what was done about each are in
`other-engines-spot-check.json`. Twelve new tests (`tests/rulings/other_engines_spot_check.rs`) play what those rows' older tests left
out; they found no engine bug.

## Engine bugs

1. **Cards revealed by a keyword's own rule were only written to the log.** The card a creature reveals as it explores (CR 701.44a), the
   cards of ripple (702.60a), the Lesson of learn (701.48a), a companion (103.2b, 702.139a) and the planar cards turned over to planeswalk to
   several planes (901.11c) weren't recorded as revealed. A player connected through `mtg-api` wasn't told which cards they were, and a
   companion wasn't shown while it's outside the game ("It remains revealed outside the game as the game begins", Lurrus of the
   Dream-Den, 2020-04-17). A spliced card was announced, but forgotten at once (701.20a: until the spell leaves the stack). Now they're all revealed
   as an effect's cards are, and a player's view has their companion (`docs/AGENT_PROTOCOL.md`).
   - *Found by* giving Hei Bai's test the assertion it cited, and looking for other places that only wrote to the log.
   - *Tests:* `a701_020_reveal.rs::the_cards_a_keywords_rule_says_to_reveal_are_revealed`,
     `k702_047_splice.rs::a_spliced_card_stays_revealed_until_the_spell_leaves_the_stack`, `k702_139_companion.rs`,
     `r_s03_companion.rs`, `r901_planechase.rs::planeswalking_away_from_several_face_up_planes`, and in `mtg-api`'s `hidden_info.rs`
     `a_card_a_creature_reveals_as_it_explores_is_shown_to_everyone` and
     `a_companion_is_shown_to_everyone_for_as_long_as_its_outside_the_game`.
2. **An emblem didn't know the creature type chosen for it.** Oko, Shadowmoor Scion: "−6: Choose a creature type. You get an emblem with
   'Creatures you control of the chosen type get +3/+3 and have vigilance and hexproof.'" The emblem isn't the object the choice was made
   for, so it found none and did nothing. The abilities of an emblem and of the source that made it are linked (607.1d, 607.2d). The emblem
   now keeps what had been chosen as it was made, so that a second one with another type leaves the first as it is. It's the only card
   with such an emblem.
   - *Found by* playing the second of the two rows that Oko's test in `other_engines_xmage_1.rs` was written for.
   - *Tests:* `r114_emblems.rs::each_emblem_has_the_creature_type_chosen_as_it_was_created`, and that test.

Each part of the two fixes switched off alone fails a test.

## Gorge's register

The item speaks of about 250 rows in gorge-compliance's `oracle/xengine/diagnosed*.tsv`. At the indexed commit there are 966, 221 in the
file itself and 745 in the two shards of its archive, for about a hundred causes:

| Whose fault, by gorge's own verdict | Rows | Causes | Here |
|---|---:|---:|---|
| its own test program (scripts, snapshots, comparison) | 707 | | nothing about Magic |
| XMage's or Forge's | 144 | about 50 | every one indexed, by the row that explains it; 13 weren't in the lists that part 1 had read |
| gorge's own | 115 | 47 | 7 indexed; the cards of the others are played by older tests here |

- **What was new is done:** 26 rows (source `gorge-diagnosed`) and 14 tests (`tests/rulings/other_engines_gorge.rs`), whose expected
  outcomes were written down before the first run. All of them agreed with the engine.
- **Two are left:** Alexander, Ship's Fool isn't supported yet (row `out-of-scope`), and Rot Farm Mortipede under Doorkeeper Thrull has
  the user's decision of Nov 12 against gorge's reading (`docs/interpretations/triggers-durations.md`).
- **For later:** the register grows, and new rows whose verdict isn't `harness` can be read the same way when gorge-compliance is next
  looked at. The rest of gorge's own faults were compared by card, not claim by claim.

## Left as it is

- `other_engines_xmage_2.rs::every_player_tied_for_the_most_creatures_investigates_even_with_none` (No Witnesses) follows the reading
  the user switched on Dec 25 (item 110, `controls-the-most-with-none`). Item `deep-review-dec25` changes the engine and that test together.
- Two readings of mine have no register entry, because the rules seem to settle them: a spliced card stays revealed until the spell leaves
  the stack (701.20a, since splicing it is part of the cost), and each emblem keeps its own chosen type (607.2d).

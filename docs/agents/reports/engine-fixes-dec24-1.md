# engine-fixes-dec24-1: what replace-ref-update left

Item: docs/agents/items/engine-fixes-dec24-1.md. Tests are in
`tests/cr/r614_006_what_leaves_in_an_event_applies_to_all_of_it.rs` unless another file is named.

| Point | Card | Now | Rule or ruling | Test |
|---|---|---|---|---|
| 1 | Ravenous Slime, Gemrazer on Grizzly Bears | 4 counters (2 with Gemrazer under), not 6: a merged permanent that leaves is one creature | 731.3c, 608.2h, the ruling of 2018-07-13 | `r730_merging.rs`: `a_merged_creatures_power_as_it_leaves_is_the_merged_permanents` |
| 2 | Enduring Angel | At 5 life, dealt 6 and gaining 2, it stays: the event leaves 1 life. Dealt 7, it transforms | 120.4d | `damage_and_life_gained_in_one_event_reduce_the_life_total_as_a_whole` |
| 3 | Risky Shortcut and two copies of Enduring Angel | "Each player loses N life" (and gains, sets, exchanges; the losers of a subgame; Two-Headed Giant) is one event: both lose, a draw | 608.2e, 101.4, 614.4, 104.4a, the ruling of 2021-09-24 | `each_player_loses_life_at_the_same_time` |
| 4 | The Mindskinner, Hostility | The additional effect happens for each source and each opponent (provisional, below) | 615.5, 615.13 | `damage_to_several_opponents_is_prevented_separately_for_each` |
| 5 | Blood Tyrant held with Control Magic | A player who loses keeps what they control until they leave: the trigger is theirs, and isn't put on the stack | 704.3, 800.4a, 800.4d | `a_player_loses_with_the_creature_they_control` |
| 6 | Suncleanser and Ravenous Slime; Conspiracy, Metallic Mimic and Kalitas | What lasts while a permanent remains, or what it gives, holds for the whole event the permanent leaves in | 611.2b, 614.17a, 614.4, 614.12 | `a_creature_that_cant_get_counters_while_another_remains_doesnt_as_that_one_leaves`, `a_token_created_in_the_event_an_enchantment_leaves_in_is_the_type_it_gave` |
| 7a | Dralnu and Control Magic | The creature held through the Aura sacrificed for the first damage can be sacrificed for the second | 510.2, 614.6 | `a_creature_whose_control_ends_in_the_event_can_be_sacrificed_in_it` |
| 7b | A custom card worded like Nemata, Primeval Warden | A "When you do" made inside an "instead" finds what arrived in the event. No printed card looks for anything in such a trigger, so the test isn't on a real card | 603.12 | `a_trigger_made_as_part_of_the_event_finds_what_it_put_somewhere` |
| 7c | Szadek, Nefarious Lich, Lich's Mirror | Not asked, on purpose: see below. The cards milled are the ones on top before the event, whichever damage is worked out first | 510.2, 614.6, 701.17a | `cards_milled_in_the_event_are_those_on_top_of_the_library_before_it` |
| 8 | Snort, Chain of Silence, Horn of Plenty | All four questions (diff-triage-3's two included) read right, the same from every seat | 608.2d | `r608_002d_questions_to_a_player_who_follows_an_instruction.rs` |
| 9 | Land Equilibrium, Heart of Yavimaya | The Forest still to be sacrificed counts, alone too (`at_once` gone) | 616.1f, 614.12a | `r616_001_reference_comparison_readings.rs`: `land_equilibrium_applied_after_heart_of_yavimaya_counts_the_forest_still_to_be_sacrificed` |
| 10 | The reference | Seven commits by a clean-room agent, below | | 312 tests (257 before) |

**7c, why there's no question.** By `replacing-instructions-run-as-the-effect-applies` (decided) all
of it is one event, and nothing in it sees another part half done. The cards Szadek mills are those
on top as the event begins; Nefarious Lich exiles cards that were in the graveyard before it; Lich's
Mirror shuffles what was there before it. With that the outcome is the same in every order, so there
is nothing for a player to choose. The bug was that the engine's own order showed: the Mirror's
shuffle, worked out first, changed which five cards were milled.

## Provisional

`prevention-of-a-sources-damage-happens-for-each` (new; docs/interpretations/replacement-prevention.md
has the rules and rulings in full). The Mindskinner, "If a source you control would deal damage to an
opponent, prevent that damage and each opponent mills that many cards.", with 2 damage to one opponent
and 3 to another: two cards, then three, not five at once (The Water Crystal adds 4 to each). No ruling
is about several opponents.

## The reference (`crates/mtg-replace-ref`)

Written by a clean-room agent from a rules-only brief; the worker, who read the engine, wrote none of
it. Two Channel Harms end (reading 27: optional loops by 733.3, mandatory ones are a draw); "that many"
counts damage that can't be prevented (28); The Mimeoplasm (29); Ixidron (30); Dralnu's "sacrifice that
many" (3); who controls what once a player has left (31, 800.4a-g); test names and citations for
614.13a/b. Readings 4 and 26 weren't touched.

## Also found

- The replacement comparison showed 7 differences for token copies of Mox Diamond and Lotus Vale:
  the log didn't say that the card discarded was for a token whose entering itself follows from its
  creation, so the payment looked like something done after it. The engine was right; the log has
  `paid_for` now, with two scenarios (`a_token_copy_of_mox_diamond_with_a_land_card`,
  `a_tapped_token_copy_of_lotus_vale`).
- Questions: "each player may ..." says what's done to a player only if it's done to them (Snort's
  5 damage isn't mentioned to its controller), and that the rest depends on the answer ("You may
  discard your hand, then draw five cards."; Imposing Grandeur's question in
  `vg5_spell_draw_3.rs` reworded so).

## Checks

- Every-card sweep of the 1,012 cards the changes touch (each-player life, "instead", "for as long
  as", merged permanents, prevention, "they may copy or pay"): 2,024 games, 1 failure, Shahrazad's game 0,
  stopped at the 60 s limit. It isn't stuck: with `--slow 500` it ends cleanly in under 3 minutes
  (six Shahrazads and the subgames in their subgames), and that run is what the tier file has.
- Speed: `mtg-sim --games 20 --seed 9` runs 19.70 billion instructions (19.17 on Dec 12, before
  everything landed since); working out characteristics as they were before an event costs 0.003%
  of a random game.
- Seat property: seed 5000 game 52 and seed 241223 games 20 and 52 hold, and 150 more games.
- Live `layers-diff`, `combat-diff`, `settle-diff`, `stack-diff` and `costs-diff` (100 games each
  and their scenarios): everything agrees.
- The same over the engine tests' records: only the differences diff-triage-3 has (costs 73 + 3 +
  2, settle 4, layers 1).

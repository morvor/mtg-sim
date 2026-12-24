# engine-fixes-dec24-1: what replace-ref-update left

Item: docs/agents/items/engine-fixes-dec24-1.md. Tests are in
`tests/cr/r614_006_what_leaves_in_an_event_applies_to_all_of_it.rs` unless another file is named;
"once" is `tests/cr/r614_006_an_event_reduces_a_life_total_once.rs`, the review's.

| Point | Card | Now | Rule or ruling | Test |
|---|---|---|---|---|
| 1 | Ravenous Slime, Gemrazer on Grizzly Bears | 4 counters (2 with Gemrazer under), not 6: a merged permanent that leaves is one creature | 731.3c, 608.2h, the ruling of 2018-07-13 | `r730_merging.rs`: `a_merged_creatures_power_as_it_leaves_is_the_merged_permanents` |
| 2 | Enduring Angel | At 5 life, dealt 6 and gaining 2, it stays: the event leaves 1 life. Dealt 7, it transforms, and the life total ends at 3 (5 before the review). What the whole event does to a life total is replaced once, a team's too (provisional, below) | 120.4d, 119.5, 614.5, 810.9 | `damage_and_life_gained_in_one_event_reduce_the_life_total_as_a_whole`; once: all |
| 3 | Risky Shortcut and two copies of Enduring Angel | "Each player loses N life" (and gains, sets, exchanges; the losers of a subgame; Two-Headed Giant) is one event: both lose, a draw. A team's life total is reduced once | 608.2e, 101.4, 614.4, 104.4a, 810.9, the ruling of 2021-09-24 | `each_player_loses_life_at_the_same_time`; once: `each_player_losing_life_reduces_a_teams_life_total_once` |
| 4 | The Mindskinner, Hostility | The additional effect happens for each source and each opponent (provisional, below) | 615.5 | `damage_to_several_opponents_is_prevented_separately_for_each` |
| 5 | Blood Tyrant held with Control Magic | A player who loses keeps what they control until they leave: the trigger is theirs, and isn't put on the stack | 704.3, 800.4a, 800.4d | `a_player_loses_with_the_creature_they_control` |
| 6 | Suncleanser and Ravenous Slime; Conspiracy, Metallic Mimic and Kalitas | What lasts while a permanent remains, or what it gives, holds for the whole event the permanent leaves in | 611.2b, 614.17a, 614.4, 614.12 | `a_creature_that_cant_get_counters_while_another_remains_doesnt_as_that_one_leaves`, `a_token_created_in_the_event_an_enchantment_leaves_in_is_the_type_it_gave` |
| 7a | Dralnu and Control Magic | The creature held through the Aura sacrificed for the first damage can be sacrificed for the second | 510.2, 614.6 | `a_creature_whose_control_ends_in_the_event_can_be_sacrificed_in_it` |
| 7b | A custom card, "If this creature would be destroyed, instead put a +1/+1 counter on it. When you do, ..." | A "When you do" or a delayed trigger made inside an "instead" finds what arrived in the event. No printed card looks for anything in such a trigger, so the test isn't on a real card. (The wording of Nemata, Primeval Warden, all the test had at first, makes its trigger after the event, so it alone didn't test this) | 603.7a, 603.12 | `a_trigger_made_as_part_of_the_event_finds_what_it_put_somewhere` |
| 7c | Szadek, Nefarious Lich, Lich's Mirror, Crumbling Sanctuary | Not asked, on purpose: see below. The cards milled or exiled are the ones on top before the event, whichever damage is worked out first, and a player loses last, and once | 510.2, 614.6, 701.17a, 104.3e, the ruling of 2008-10-01 | `cards_milled_in_the_event_are_those_on_top_of_the_library_before_it`, `cards_exiled_from_a_library_in_the_event_are_those_on_top_of_it_before`, `a_player_who_loses_for_several_parts_of_an_event_loses_once` |
| 8 | Snort, Chain of Silence, Horn of Plenty | All four questions read right (diff-triage-3 landed first and did all four; the merge keeps its functions, with this item's joining of sentences and its tests), the same from every seat, and those of other cards the review found (below) | 608.2d | `r608_002d_questions_to_a_player_who_follows_an_instruction.rs` |
| 9 | Land Equilibrium, Heart of Yavimaya | The Forest still to be sacrificed counts, alone too (`at_once` gone) | 616.1f, 614.12a | `r616_001_reference_comparison_readings.rs`: `land_equilibrium_applied_after_heart_of_yavimaya_counts_the_forest_still_to_be_sacrificed` |
| 10 | The reference | Seven commits by a clean-room agent, and its merge with diff-triage-3's, below | | 322 tests (257 before) |

**7c, why there's no question.** By `replacing-instructions-run-as-the-effect-applies` (decided) all
of it is one event, and nothing in it sees another part half done. The cards Szadek mills, or
Crumbling Sanctuary exiles, are those on top as the event begins; Nefarious Lich exiles cards that
were in the graveyard before it; a player who loses does so once the rest is done, once, however many
parts of the event have them lose, so Lich's Mirror shuffles what's left and is applied once ("a
single Lich's Mirror will replace all of them", its ruling). With that the order doesn't matter, and
there is nothing for a player to choose. The bug was that the engine's own order showed: the
Mirror's shuffle, worked out first, changed which five cards were milled. (The review found that it
also changed which cards Crumbling Sanctuary exiled, and that two creatures' damage had the Mirror
applied twice, 14 cards in hand.)

Two cases are left to the engine's order, the one the damage is dealt in, which no rule gives and
nobody is asked about (the register entry says so): which cards are milled and which are exiled, when
one creature's damage mills (Szadek) and another's has cards exiled from the same library (Crumbling
Sanctuary); and how many cards a player exiles for Nefarious Lich before losing, when their graveyard
has enough for one creature's damage but not for both (three or four cards, 2 and 3 damage).

## Provisional

`prevention-of-a-sources-damage-happens-for-each` (new; docs/interpretations/replacement-prevention.md
has the rules and rulings in full). The Mindskinner, "If a source you control would deal damage to an
opponent, prevent that damage and each opponent mills that many cards.", with 2 damage to one opponent
and 3 to another: two cards, then three, not five at once (The Water Crystal adds 4 to each). No ruling
is about several opponents.

`life-total-reduced-by-an-event-replaced-once` (new, the review's; the same file). Enduring Angel, "If
your life total would be reduced to 0 or less, instead transform this creature and your life total
becomes 3.", replaces all that an event does to the life total, once: with two teammates losing life at
the same time it transforms once, and with life gained in the same event the life total still ends at
3. Life lost instead of life gained in the event (Tainted Remedy) is part of it, and an effect that has
applied to one of the losses replaced doesn't apply to what replaces them (614.5).

## The reference (`crates/mtg-replace-ref`)

Written by a clean-room agent from a rules-only brief; the worker, who read the engine, wrote none of
it. Two Channel Harms end (reading 27: optional loops by 733.3, mandatory ones are a draw); "that many"
counts damage that can't be prevented (28); The Mimeoplasm (29); Ixidron (30); Dralnu's "sacrifice that
many" (3); who controls what once a player has left (31, 800.4a-g); test names and citations for
614.13a/b. Reading 26 wasn't touched.

diff-triage-3 changed the same crate meanwhile (a cost before "if you do" is paid in full or not at
all). A second clean-room agent merged the two: one check of a cost, for "sacrifice that many" and The
Mimeoplasm too, all tests of both sides kept as they were, five more where the two meet. One thing
differs from this item's version (reading 4): a cost that isn't optional and that only players still
in the game pay is paid although the effect's controller has left, as 800.4f is about the player who
has to pay.

Left in it: "you may [sacrifice, discard or move N]" as a prevention's additional effect is offered
though there's nothing to choose; multiples and halves of damage (Angel of Suffering, Sokrates);
counters actually removed (Bloatfly Swarm); entering face down or being turned face up; ante, teams
and range of influence; events that give a player control during a step.

## Also found

- The replacement comparison showed 7 differences for token copies of Mox Diamond and Lotus Vale:
  the log didn't say that the card discarded was for a token whose entering itself follows from its
  creation, so the payment looked like something done after it. The engine was right; the log has
  `paid_for` now, with two scenarios (`a_token_copy_of_mox_diamond_with_a_land_card`,
  `a_tapped_token_copy_of_lotus_vale`).
- Two more false differences of that comparison, older than this item, found by the review's games
  with decks of these cards, are fixed: Sakashima the Impostor's own effect, which isn't translated,
  was taken for the "can't" effect of what it enters as a copy of (Platinum Angel), and the life
  gained for Lich's Mirror was left out if "Players can't gain life" was true until the Mirror
  shuffled that permanent away.
- Questions: "each player may ..." says what's done to a player only if it's done to them (Snort's
  5 damage isn't mentioned to its controller), and that the rest depends on the answer ("You may
  discard your hand, then draw five cards."; Imposing Grandeur's question in
  `vg5_spell_draw_3.rs` reworded so).
- The review worded every question of every card (15,963, in three situations, to each player asked)
  with the base's code and with this item's: 84 changed, all for the better but Tempting Contract's,
  whose token's ability was said to be P0's. Fixed, with what else the sweep showed: abilities a
  question quotes named the card instead of the token that has them (Smothering Tithe and 21 more
  cards), "choose a color create" (Rith, the Awakener and three more), "you sacrifices" (The Eternal
  Wanderer, Winnowing), and what follows an answer now reads on in the same sentence (Step Between
  Worlds, Aurora Eidolon).
- Life totals (the review, `r614_006_an_event_reduces_a_life_total_once.rs`): Enduring Angel was
  offered a loss of life that can't happen (Platinum Emperion); life gained in the event was counted
  as it would be without the effects on it (Boon Reflection, Sulfuric Vortex), and not at all for
  Shadowbane ("If damage from a black source is prevented this way, you gain that much life.");
  Archon of Coronation also kept a teammate from losing life for damage dealt to them (810.9).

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
- The review: each point's test fails with that point's change taken out (1, 2, 3, 4, 5, 6 and 7a
  together, 7b, 7c, 8, 9), and so do the review's own. The round trip passes for 28,793 of 32,076
  cards (28,791 before the item).
- The review's games with decks of 61 cards that change damage, life or losing the game (380 games of
  two to four players): 7,310 groups of events compared with the reference, all agree. Three of them
  ran into the 60 s limit, for Sanguine Bond and Exquisite Blood with a player who can't lose
  (`growing-loops-run-to-the-limit`). The seat property held for 900 games that begin with four such
  cards on each player's battlefield.
- Enduring Angel isn't in the reference, so the review compared the life totals after 28,974 random
  damage events and 12,000 Exsanguinates (with Worship, Tainted Remedy, Boon Reflection, Bloodletter of
  Aclazotz, Archon of Coronation, teams) with a small model written from the rules. That found the
  Remedy applied twice to one event; now they agree.
- 7c: the review dealt the same damage in two orders on 17,213 random boards without the two cases
  left to the engine's order (above): none came out differently. With those let in, 73 of 3,013 did.
- Speed: 20 games with the default decks take 19.73 billion instructions (`--games 20 --seed 9`; 19.17
  on Dec 12, docs/BENCHMARKS.md), 2% of them in all the moves of objects together.
- On the merged tree that landed (diff-triage-3, cards7-names, user-decisions-dec23-d): `cargo test
  --workspace` 38,938 passed, 0 failed; the replacement comparison over the engine tests' records:
  13,293 groups compared, 27 differ at registered readings, none to triage (before the last merge); the
  live comparisons of layers, combat, settle, stack and costs, 30 games each with their scenarios: 0
  disagreements.
- Sweep on the merged engine of 1,125 cards (those above and the ones the review's changes to life
  totals and questions touch): 2,250 games, only Shahrazad's two stopped at 60 s, and both end cleanly
  with `--slow 560`. 18 of them again after the last merge, 36 games, no failure. 26,943 verified
  cards (26,914 before).
- After the last merge The Mindskinner and Hostility also do the rest for each source and each opponent
  where the damage can't be prevented, as the user's decision on
  `prevention-additional-effect-once-for-unpreventable-damage` has it for effects that name the source.

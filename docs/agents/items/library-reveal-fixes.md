# library-reveal-fixes: searches, reveals and library reordering (CR 701.20, 701.23, 701.24, 401.4)

WHY: verified-gap-2 (09a1e7df; docs/agents/items/verified-gap-2.md, Follow-ups) found three engine gaps around
libraries while fixing reveals (two of its four engine bugs were reveal bugs).

## Work
1. Winds of Abandon overloaded (`oracle/patterns/search_grammar_2.rs`, those_players_put_found): each search shuffles, so
   a player who lost 3 creatures shuffles 3 times, and a later search can find a card an earlier one already found.
   Read the card's Oracle text and every ruling of it and of the cards that share the construct ("for each creature
   destroyed this way, its controller searches ... then shuffles"; find them by AST shape); implement the rules' result
   (one search per player for the number of cards, one shuffle) with tests citing 701.23 (search), 701.24 (shuffle) and
   the rulings; re-sweep the affected cards with `--names --threads 2`.
2. `reveal.rs` library_reordered: it also turns cards into new objects from expired reveal records that weren't pruned.
   Prune records when the reveal ends (701.20b/c: how long a revealed card stays revealed) and test that a card revealed
   earlier and no longer revealed doesn't become a new object when its library is reordered for another reason.
3. CR 701.20d's "otherwise reordered" (read the rule text): cards put on the bottom in any order, cards put back in any
   order (scry, surveil, "look at the top N ... put the rest on the bottom in any order") — check what 701.20d (and 401.4,
   400.7) require for revealed cards and object identity, implement it as a hook used by every reorder, and test it
   on real cards (e.g. a revealed card then put on the bottom in any order).
4. Sweep the class: every effect that reorders a library (scry, surveil, mill-then-shuffle, "put the rest in a random
   order", Brainstorm-style put-back) goes through the same hook; list any that don't and fix them.
Check EVERY ruling of the cards involved before calling anything provisional; a reading you choose is registered
provisional. Report: fixes, tests, re-sweeps, entries. Effort high; reviewer at max on every engine fix. Merge the branch
before landing (cr-update-2026-11 is renumbering citations in parallel: merge carefully, cite the new rule numbers if it
has landed). `cargo test --workspace` passes; yield row; notify.

## Done (library-reveal-fixes, Dec 12)

1. **Winds of Abandon** (`oracle/patterns/search_grammar_2.rs`, `those_players_put_found`): the
   "for each creature exiled this way, its controller searches ... Those players put those cards onto the
   battlefield tapped, then shuffle" construct now compiles to one `SearchCards` whose searchers are the
   controllers of those creatures (APNAP, CR 701.23i), each searching once for as many cards as creatures
   they controlled (CR 701.23h), the cards entering together under their owners' control, then one shuffle
   per searcher. Found by AST shape (every loop containing a search, over all cards): Winds of Abandon is
   the only card with a loop that can search the same library twice before shuffling; Krenko's Buzzcrusher
   (one land per player), From the Ashes and Wave of Vitriol (each search moves its card at once, one
   shuffle after), Clarion Ultimatum (`search each same name`, one search) and the per-player loops
   (Scholarship Sponsor, Jace, Architect of Thought, Natural Balance, ...) were already right. Test:
   `tests/actions/a701_023_search.rs` `winds_of_abandon_overloaded_is_one_search_and_one_shuffle_per_player`.
2. **Expired reveal records** (`reveal.rs`): the reorder hook prunes ended reveals first and makes new
   objects only of cards revealed at that moment (`is_revealed`). Test:
   `a_card_no_longer_revealed_stays_the_same_object_when_its_library_is_reordered` (Lurking Predators).
3. **CR 701.20d hook** `reveal::reordered(g, p, cards)`: the revealed reordered cards (reveal records,
   the revealed top card, top-card play permissions) become new objects in place. Which cards an
   instruction reorders is `library::rearranged` (register `library-reorder-which-cards`, provisional:
   two or more cards put in a position together always, one card if its place changed; cards only looked
   at don't become new objects). Tests: `tests/actions/a701_020_reveal.rs` (Lurking Predators, Recross
   the Paths, Animist's Awakening, Courser of Kruphix with Temple of Mystery and Sage Owl, Spin into Myth,
   Telling Time, Munda, Ambush Leader).
4. **Sweep of the class** — every library reorder now goes through the hook:
   - shuffles (`Game::shuffle_library_by`, and the rollback replay in `reversal.rs`): all the cards;
   - `library::set_top` / `to_bottom` (`put_on_top`, `put_on_bottom`): scry, surveil's top part, dig's
     `place_rest` (top / bottom / random bottom), `dig_steps::rearrange`, Doomsday's found cards on top,
     "then shuffle and put that card on top", look-at-top reorders (`kw/basic_effects.rs`), procedures
     (`procedures.rs`), ripple;
   - fixed: `search_rules::place_in_library` "Nth from the top" and fateseal/clash's `arrange` rearranged
     the library vector directly (now `library::put_from_top`, `put_on_top_and_bottom`);
   - fixed: an `Effect::Move` of cards already in their owner's library to a position of it (Telling
     Time, Munda, Cream of the Crop, Lantern of Revealing, Kaboom!, Cosmic Cube, Voda Sea Scavenger, ...:
     49 cards by AST shape) was a zone change (new objects for every card, a library-to-library
     zone-change event); it now rearranges them (`dig_steps::rearrange_in_libraries`, no zone change,
     CR 400.7; arranged by the player `Destination::arranged_by` names, else their owner, CR 401.4) and
     keeps them out of a following "the rest";
   - fixed: `dig_steps::rearrange` left cards put "Nth from the top" where they were;
   - fixed: clash didn't reveal the clashed cards (no `revealed` event, no reveal record); it does now
     (CR 701.30a), so a clashed card put on the bottom becomes a new object;
   - not reorders: Brainstorm-style put-backs and other cards put into a library from another zone (zone
     changes), game setup (`start.rs`, `mulligan.rs`, `subgame.rs`), rollback's `reorder_library` (undoing
     an attempt, not a game action), CR 401.6's new top-card objects (`zones.rs`).
   Existing tests that assumed revealed cards keep their objects when put back follow them now
   (`g.current`): Crown of Convergence, Lurking Predators, Truth or Tale, Clifftop Lookout, Raph & Mikey,
   Lost in the Woods, Memories Returning, Temporal Aperture, clash.

Left: cards only looked at (701.20e) aren't tracked, so they never become new objects when reordered
(part (3) of the register entry, provisional). (A card found twice by one search made of several
instructions: fixed by engine-fixes-dec23, Dec 23, `search_rules::already_found`.)

## Review (library-reveal-fixes, Dec 12)

- Engine bugs found by the review (each with a test that fails when its fix is reverted):
  1. Which reordered cards were revealed was checked after they moved (`reveal::reordered` asked
     `is_revealed` once the library had changed): a top card revealed only while it's on top, under a
     permission to play it "for as long as that card remains on top of your library" (Temporal Aperture),
     wasn't revealed any more once a scry or a shuffle had moved it, so it stayed the same object. Now
     `reveal::revealed_in_library` is taken before the cards move (`library::Before`, also once before
     both parts of a scry's or fateseal's `put_on_top_and_bottom`, and before `shuffle_library_by`
     shuffles). Test `tests/actions/a701_020_reveal.rs`
     `a_top_card_revealed_while_it_may_be_played_and_scried_away_becomes_a_new_object`.
  2. A reversal (CR 734.1) that kept a shuffle put a card the attempt's shuffle had made a new object in
     its library (a revealed top card, CR 701.20d) at its old place, not where the attempt shuffled it:
     `reversal::Replay::map` followed the attempt's objects back only through zone-change events. It
     follows the objects' `prev` links too now. Test `tests/cr/r733_001_kept_library_actions.rs`
     `a_kept_shuffle_puts_a_reordered_revealed_card_where_the_attempt_put_it` (Crown of Convergence).
- Checked and right: From the Ashes and Wave of Vitriol search once per player (CR 701.23h) through
  `search_rules::begin`, which makes a further search of a library already being searched by the same
  ability no new search (Ob Nixilis, Unshackled triggers once; test
  `from_the_ashes_searches_each_library_once_however_many_lands_its_owner_lost`).
- Tests strengthened: the four existing tests that added a 701.20d citation now assert the revealed cards
  became new objects (Clifftop Lookout, Raph & Mikey, Lost in the Woods, Memories Returning; and the clash
  APNAP test, which now also checks both cards are revealed when the players decide, CR 701.30a, 701.30c);
  Recross the Paths and Munda check the order their owner chose (CR 401.4); Animist's Awakening checks no
  player orders the cards and nothing is shuffled (its ruling); Sage Owl with Courser checks only the new
  top card is revealed, once (Courser's ruling); Telling Time also checks Wan Shi Tong, All-Knowing doesn't
  trigger (its ruling: "otherwise reorder cards in your library"); Winds of Abandon's player who lost three
  creatures finds three lands (the count was indistinguishable from two).
- Register: part (3) of `library-reorder-which-cards` (cards only looked at stay the same objects) departs
  from 701.20e's letter, so it's its own provisional deviation, `looked-at-library-cards-stay-the-same-objects`,
  and the tests pinning it cite it instead of citing 701.20e; the entry now lists every ruling of the cards
  involved and Wan Shi Tong, All-Knowing's.
- Runs on the review's code (before the merge with cr-update-2026-11): the metamorphic properties on 50
  games (seat, snapshot, rollback, determinism, replay: all held), hidden information on 150 games (all
  held), 200 random-deck games (no failure), and the 111 names re-swept (107 in the pool, 214 games, 0
  failures, 106/106 cast: the same report as the implementer's sweep, so the tier file stands).
- Merged after cr-update-2026-11 landed: this item's one moved citation renumbered (733.1 -> 734.1,
  `scripts/cr_renumber.py apply --since`); every other rule it cites kept its number and text.
- Left: cards only looked at never become new objects (`looked-at-library-cards-stay-the-same-objects`).
- Fixed by engine-fixes-dec23 (Dec 23): rearrangements inside a library tell every player where the cards
  went (`library::tell_position`, the events a zone change into a library has; mtg-api's
  "library_position"; test `every_player_is_told_where_cards_rearranged_in_a_library_go` in
  `crates/mtg-api/tests/hidden_info.rs`), and a random order on the bottom of a library uses that
  player's randomness (`library::random_order`: `place_rest`, `dig_steps::rearrange`, cards put there
  from other zones, discover, a procedure).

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

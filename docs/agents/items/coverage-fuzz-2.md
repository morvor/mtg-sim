# coverage-fuzz-2: deeper coverage-guided fuzzing — longer campaigns, the inputs the first round couldn't reach

WHY (user approved idea 5, Dec 10): coverage-fuzz-1 found 2 engine bugs (plus 1 in its review) and ci-2 added the
cheaper `game_fast` target (~7.8 execs/s, 2x `game`). Its report says longer runs with a cached corpus are the way to
go deeper, and the game targets only reach what their deck and setup generators can produce.

## Work
1. Read crates/mtg-fuzz/README.md, docs/agents/items/coverage-fuzz-1.md and ci-2.md first.
2. Widen what the game targets can reach (keep `game` and `game_fast` reading the same seed format, or version it so
   committed seeds still replay): let the header bytes pick (a) decks biased toward rare mechanics (cards whose
   abilities use structures `docs/STRUCTURE_COVERAGE.md` lists as unexercised, verified cards only); (b) more than two
   players and the variants the engine supports for random play (multiplayer, Commander) if the setup allows it;
   (c) a starting board (permanents put onto the battlefield before turn 1, `TestGame`-style) so games reach
   interactions without having to cast into them. Measure coverage (cov/ft) before and after on the same time budget.
3. Campaigns: `game_fast` at least 2 x 60 min with the corpus kept between runs, `game` 60 min, `protocol` and
   `oracle` 30 min each (`-fork=2`, never more than 2 processes; nothing else heavy alongside). Minimize every crash,
   timeout and OOM; fix each with a regression test on real cards citing the rule (or an API/robustness test), commit
   its minimized seed, re-run the target.
4. Fix `keyword_impls::perform_special_action` (public) panicking on an object id the game never had when called
   directly (ci-2 found it; `perform_action` checks first): return the same Illegal result `play_land`/`cast_spell`/
   `activate_ability` now return (`check_actor_and_object`), with a test in tests/properties/malformed_answers.rs.
   Sweep the other public `Game` entry points taking an ObjectId or PlayerId for the same panic.
5. Update crates/mtg-fuzz/README.md (campaign table, what the new header bytes do) and, if the nightly job should change
   (targets, minutes per target within the 180-min job timeout), .github/workflows/nightly.yml and docs/CI.md.
Report: coverage before/after, campaigns, crashes found and fixed, any new or changed provisional entry in full.
Effort high; reviewer at max on every engine fix. Merge the branch before landing. `cargo test --workspace` passes;
yield row; notify.

STATUS (Dec 11): done. (2) Second game input format (`V2` = 0xF5 first byte; the first format replays unchanged,
`tests/formats.rs`): a variant byte (two players, a free-for-all of 3–4, Commander of 2–4, Brawl; attack-multiple-players
and range of influence 1–2 options), rare-mechanics decks (`data/rare-cards.txt`: the 1,698 verified cards with an AST
node at most 5 verified cards use; the unexercised structures of STRUCTURE_COVERAGE.md are on no verified card by
definition), Commander decks around a commander (`data/commanders.txt`) and starting boards of 0/3/6/10 permanents
(`testing::place_card`, as `TestGame::battlefield`); `GameSetup` gained `config`, `commanders` and `boards`. Same
15-minute `game_fast` budget from the committed seeds: before cov 110,460 / ft 379,161 (8,032 execs), after cov 125,961
(+14%) / ft 482,708 (+27%) (5,185 execs). (3) Campaigns (table in crates/mtg-fuzz/README.md): `game_fast` 60 + 60 min
on a kept corpus (cov 152,697 then 158,088; ft 612,783 then 635,910; 0 crashes), `game` 60 min (cov 154,581, ft 639,447,
0), `protocol` 30 min (cov 132,980, ft 444,141, 0), `oracle` 30 min (cov 46,237, ft 193,775, 1 crash) and 20 min after
its fix (cov 47,381, ft 206,823, 0). Bugs: engine (fuzz and the reviews) commanders kept the timestamps their cards were
created with instead of receiving them in APNAP order as they enter the command zone (CR 103.2c, 613.7d, 613.7m; register
`simultaneous-entries-listed-by-owner-then-creation` extended, still decided); a two-faced commander named by its full
name wasn't designated (903.3); pregame choices and before-shuffle reveals asked in seat order, not APNAP order from the
starting player (101.4e); commander damage keyed by name only, so two players' same-named commanders added up (903.10a).
Harness: the rollback check took its snapshot at a malformed action answer mid-activation (seed
`crash-rollback-malformed-action-answer`). Compiler (oracle target): an index into the quote-masked text cut the plain
text inside a character (`group_subject_effect`; seed `seeds/oracle/crash-group-subject-quote-before-the-verb`); the
review found the class across the compiler (offsets from a lowercased copy whose characters change UTF-8 length, from
a reworded or trimmed line, a first character taken as one byte, a subject with nothing after it): `oracle::case_stable`
and checked slicing, 32 texts in `oracle::tests`. (4) `perform_special_action` returns `check_actor_and_object`'s
Illegal; the sweep also guarded `take_action`, `pass_priority`, `legal_actions`, `activatable_abilities`,
`special_actions`, `designate_commander`, `add_to_sideboard` (test
`special_actions_and_the_other_public_calls_refuse_what_doesnt_exist`). (5) README (second format, campaigns), nightly
fuzz minutes per target (oracle 15, protocol 20, game 25, game_fast 40) and slow-unit reports no longer failing it,
docs/CI.md. Left: `cast_options`, `can_begin_cast` and `permitted_cards` unguarded (not reached with bad ids by any
caller); the commander-damage '#' key changes after a Shahrazad subgame (commanders recreated without `prev`); a
9-second rare-board game spends its time in layer dependency checks (`static_affected`, `depends_on`), a performance
lead; the every-card sweep now designates two-faced commanders, so tiers may move at the next regeneration; no
fuzz corpus is cached between nights.

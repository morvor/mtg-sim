# loop-watch-determinism: the loop watch's game-state hashes differ between two runs of a game

Fix item (effort high; review at max). Found by judge-audit-2's review (Dec 2) in a run of
properties 2–4 on 120 random games; the base commit ef540ad has it too, so it predates that item.

## The problem

```sh
cargo run --release -p mtg-sim -- --properties --property determinism --seed 41 --only 18 --players 3 --max-turns 40
cargo run --release -p mtg-sim -- --properties --property snapshot --seed 41 --only 18 --players 3 --max-turns 40
```

Both report a violation at the last line of the transcript (turn 37, P2's declare blockers step).
The transcripts agree up to there: only the final game's debug text differs, in the keys of
`ShortcutState::seen`, the hashed game states the fragmented-loop watch has seen at priority this
step (`shortcuts.rs`, `forbidden`; CR 732.3, 104.4b). Each key is `Game::loop_fingerprint`
(`game_end.rs`), a hash of strings built from the game, and some of those strings hold numbers
that come from counters shared by the whole process, which differ between two runs of one game in
one process (determinism) and between a game and its clone played on (snapshot). Likely
candidates (check which): `format!("{:?}", e.mods)` of the continuous effects (an `AddAbility`
prints the granted ability's `uid`), and `format!("{:?}", p.mana_pool)` (mana riders' `id`s come
from `next_ability_uid`). `properties::agent::rename_uids` renames those numbers in the debug
text the properties compare, but can't see them inside a hash.

## The fix

Build the fingerprint from values that don't depend on such counters (an ability by its text, as
`loop_object_key` already does; a mana rider without its id), so that equal game states hash
equally across runs, clones and seats. Don't drop `seen` from the comparison instead: two runs
of one game must also agree on which states the loop watch has seen. Pin it with a test that
fails today: the repro above, or a smaller game in `tests/properties/` whose loop watch hashes a
state with a granted ability or a mana rider. Then re-run properties 2–4 on a few hundred games.

`cargo test --workspace` passes; follow worker.md's one-item-per-session rule.

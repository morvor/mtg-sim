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

## Outcome

- Cause (confirmed by dumping the fingerprint's inputs in both runs of the repro): the
  mana pool's debug text. P2 had a {G} from Scaled Nurturer in its pool, whose rider
  ("When you spend this mana to cast a Dragon creature spell, you gain 2 life.") gets its
  `id` from the process-wide `next_ability_uid` as the mana is produced (9774 in the first
  run, 19467 in the second); nothing else differed in that game. The audit found the same
  kind of input in the continuous effects' text: an `AbilityDef` anywhere in `e.mods` or
  `e.layer1` (a granted ability, a copy effect's copiable values) prints its `uid`, and
  abilities created during a game (markers given to spells, abilities compiled anew) get
  new uids each run. Everything else the fingerprint hashes is game-local (object ids,
  effect ids, timestamps, links) or ordered (BTreeMaps, sorted sets).
- Fix: `ability::without_ability_uids` makes `AbilityDef`'s `Debug` (now hand-written,
  as derived otherwise) print `uid: _` however deeply nested; `Game::loop_fingerprint`
  runs inside it and zeroes mana riders' ids. So states that differ only in those ids now
  count as the same state, also for the mandatory-loop watch (recorded in
  `mandatory-loop-detection`).
- Test: `tests/properties/loop_watch.rs`: a fragmented loop (tap/untap rods) watched once
  with an ability granted by an artifact compiled anew, once with Scaled Nurturer's rider
  mana in the pool; the loop watch's bookkeeping (uids renamed as the properties do) is
  the same in two runs. Both failed before the fix.

## Review (Dec 2)

- **Repros**: both commands above hold. Each regression test fails with its half of the fix
  reverted (the uid hiding alone: the granted ability; the riders' ids alone: the rider) and
  passes with it.
- **The audit, run**: a temporary build fingerprinted the game at every priority decision
  (the loop watch does only once two players have acted in a step, or in a long stretch of
  passes) and chained the hashes into the loop watch's state, which determinism and
  snapshot compare. With the fix, 200 games of `--seed 41` held both (450,411 decisions),
  and 300 of `--seed 43` held snapshot and all but game 82 determinism (below, not the
  fingerprint); without it, 5 of the 200 differed in both (games 5, 18, 27, 66, 151).
  `next_ability_uid` is the engine's only process-wide counter; its numbers go to
  `AbilityDef::uid` and `ManaRider::id`, and the fields that copy them (actions, the
  activation and trigger maps, `CastMethod::Alternative`, replacement keys, stack info)
  aren't fingerprinted. Nothing fingerprinted holds a hash map or prints a pointer
  (`PrintedCard` prints its name). Corrections to the outcome above: effect ids and
  timestamps aren't hashed at all; markers given to spells are made as the card is compiled
  (cached for every game); abilities made during a game that reach the effects are those
  `ability_grants::snapshot` ("gains all activated abilities of ...") and
  `granted_captures::bind` make as an effect is created.
- **The thread-local flag** is sound: a drop guard restores the previous value on return and
  on unwinding, so calls nest; it changes only `AbilityDef`'s debug output on the calling
  thread while the fingerprint is built, which only reads the game (no layer computation,
  log or structure log runs inside); serialization and the properties' text are untouched.
  Outside it the output is the derived one, compact and pretty: new test
  `an_abilitys_debug_output_leaves_out_its_uid_only_inside_without_ability_uids` (it fails
  when a nested call resets the flag). Kept over a regex pass over the fingerprint's text,
  which would cost more on a path taken at every priority of a long stretch.
- **Test error (1)**: the rider test cited CR 106.6a (replacement effects that increase the
  mana produced), which it doesn't exercise; it cites 732.3.
- **Register**: the extension of `mandatory-loop-detection` stays decided, not provisional:
  732.3's "the same game state" and 104.4b's "repeating a sequence of events" are about the
  game, and no player sees the ids; what tells two abilities apart in the game (their text,
  their links, 607.5) is still fingerprinted, and how often an acquired ability was activated
  (its own restrictions, 602.5c) never was. The entry cited 106.6a for riders (now 106.6,
  quoted with 602.5c and 607.5) and said the fingerprint "describes the game, not the
  engine's numbering of it", too broad: object ids in effects and the fresh links of gained
  abilities are still hashed. Reworded, with a sentence in its Why.
- **Found by the review's property run, not a difference in the game**:
  `--property determinism --seed 43 --only 82 --players 3` failed with and without the fix
  (snapshot held). At turn 22 a Jace token's map of activations listed its two loyalty
  abilities in the other order in the second run: the maps keyed by ability ids list them
  by id, and one of the two kept its first-run id from a cache while the other got a newer,
  larger one. `rename_uids` now lists those maps' entries in the order of the new names,
  and renames `triggers_ever`'s keys too (left out before: an "only once" trigger of an
  ability made during a game would have shown its raw id). Tests
  `the_whole_games_text_doesnt_depend_on_the_order_of_ability_ids` and
  `every_map_keyed_by_ability_ids_is_compared_up_to_renaming` (both fail without it).
- **Property runs** (release, `--jobs 3`, after the review's changes): `--seed 43 --games 300`
  held seat 300/300, snapshot 300/300, rollback 300/300 (18,308 reversed actions checked),
  determinism 300/300 (game 82 included); the item's two repros hold.
- **Remaining gaps** (none of them this item's): the fingerprint still names objects inside
  effects and mana by id, so an effect whose source or affected object changes zones each
  time around makes a new state (CR 400.7), and abilities gained anew by "gains all
  activated abilities of" get new links each time (CR 607.5): such loops run to the action
  limit. It leaves out the command zone (emblems, dungeon progress), the monarch and the
  initiative, so a loop that changes only those looks repeated. The hashes hold player
  indices, but only which states are equal within one game matters, and a rotation of the
  seats keeps that. In the properties' text, sets of (object, ability id) pairs
  (`activated`, `state_triggers_active`, `continuous_affected`) are still ordered by raw id,
  which can flip between a first and a later run the same way (not seen).

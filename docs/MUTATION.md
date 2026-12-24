# Mutation testing of the core engine

Mutation testing changes engine code on purpose (flip a comparison, drop a statement,
return a default value) and checks that some test fails. A mutant that survives marks
behavior that no test pins down. This report covers the core rules files with
[cargo-mutants](https://mutants.rs/) against the `mtg-engine` test binaries
(the unit tests plus `actions`, `cards`, `cr`, `keywords`, `rulings`, `smoke`).

## How to repeat the measurement

```sh
cargo install cargo-mutants --locked          # v27.1.0 was used
export CARGO_BUILD_JOBS=2
scripts/mutants.sh sba trigger_timing ...     # one file at a time, results in target/mutants/<stem>/
RERUN=1 scripts/mutants.sh sba                # re-test only that file's survivors (target/mutants/sba-rerun/)
FULL=1 REV=abc1234 scripts/mutants.sh x       # every mutant, of commit abc1234 (RESUME=1 continues it)
SAMPLE_SHARD=1 scripts/mutants.sh mana        # a fresh 1-in-10 sample: round-robin shard 1/10, not 0/10
```

`scripts/mutants.sh` runs, for each file stem, under the global build lock
(`flock /tmp/cargo-heavy.lock`):

```sh
cargo mutants --in-place -d target/mutsrc -f crates/mtg-engine/src/<stem>.rs \
  --timeout 600 --build-timeout 900 --cap-lints true --test-package mtg-engine \
  --shard 0/10 --sharding round-robin -o target/mutants/<stem>
```

(`SAMPLE_SHARD=i` takes shard `i/10` instead of `0/10`: October's samples were shard 0, so the
second round's fresh samples use shard 1, a different tenth of each file's mutants.)

(`TIMEOUT=<seconds>` overrides the 600 s test timeout. It was 300 s until November 2026,
when the unmutated `mtg-engine` suite, ~105 s in October, had grown to ~290 s: cards 66 s,
cr 49 s, properties 42 s, rulings 109 s, plus the unit, actions, keywords and smoke binaries.
A baseline that doesn't fit the timeout means no mutant is tested at all.)

- `target/mutsrc` is a copy of the committed tree (`git archive HEAD`, so commit the tests
  first; uncommitted changes aren't measured) refreshed before each file, so one
  incremental build serves every mutant and an interrupted run never leaves a mutation in
  the real tree. `--in-place` there also means one mutant at a time.
- A whole run over the 15 files would be about 5,200 mutants at roughly two minutes each
  (an incremental build of the engine and its seven test binaries takes ~50 s, the full
  `mtg-engine` suite ~105 s), i.e. a week. So each file is **sampled**: round-robin shard
  `0/10` takes every tenth mutant in source order, which spreads the sample evenly across
  the file. Files with fewer than 60 mutants run in full.
- `--timeout 600` (300 before November 2026) bounds a mutant's test run (the unmutated
  suite took ~105 s in October and ~290 s in November), so a mutant that makes the engine
  loop counts as `timeout`, which is a detection.
- The re-run after adding tests (`RERUN=1`) finds each survivor again in the file's
  current mutant list (same function and mutation whose diff, the mutated line with the
  lines around it as saved in the earlier run's `mutants.out/diff/`, matches best,
  whitespace aside; then the same column and the nearest line, since merges move lines)
  and tests exactly those. Matching by line distance alone picked a neighbouring identical
  mutation once code had moved by more than the distance between them, and comparing the
  indentation too matched two survivors to unrelated mutants once a fix had re-indented
  their function (replacement.rs, November 2026). A best match less than half the same is
  reported as a weak match: usually the survivor's code is gone. cargo-mutants
  27.1 applies neither `-F` nor `-E` to "delete field" mutants (it selected every one of
  them, 163 for triggers.rs), so the re-run applies each survivor's diff to
  `target/mutsrc` itself and runs the same build and `cargo test -p mtg-engine` (the same
  timeout), recording caught/missed/timeout/unviable in `target/mutants/<stem>-rerun/`.
  `ONLY=<regex>` re-runs just the matching survivors, keeping the others' results.

Kill rate = (caught + timeout) / (caught + missed + timeout); unviable mutants (that do
not compile) are excluded.

## Triage of survivors

Each surviving mutant is classified as

- **(a) equivalent**: the change cannot alter behavior (the reason is given);
- **(b) missing test**: behavior the CR or a card needs that no test checked; a test that
  kills it was added (named in the entry);
- **(c) engine bug**: fixed with a regression test.

## Results

| File | Mutants (all) | Sampled | Caught | Missed | Timeout | Unviable | Kill rate | After new tests |
|---|---|---|---|---|---|---|---|---|
| sba.rs | 154 | 16 (1/10) | 14 | 2 | 0 | 0 | 87.5% | 87.5% (both survivors equivalent) |
| trigger_timing.rs | 17 | 17 (all) | 14 | 2 | 0 | 1 | 87.5% | 93.8% (15/16) |
| permissions.rs | 169 | 17 (1/10) | 10 | 4 | 0 | 3 | 71.4% | 78.6% (11/14) |
| simultaneous.rs | 171 | 18 (1/10) | 6 | 12 | 0 | 0 | 33.3% | 55.6% (10/18) |
| turn.rs | 234 | 24 (1/10) | 21 | 2 | 0 | 1 | 91.3% | 95.7% (22/23) |
| mana.rs | 228 | 23 (1/10) | 15 | 6 | 0 | 2 | 71.4% | 81.0% (17/21) |
| eval.rs | 268 | 27 (1/10) | 25 | 0 | 0 | 2 | 100% | 100% |
| stack.rs | 361 | 37 (1/10) | 33 | 3 | 0 | 1 | 91.7% | 94.4% (34/36) |
| replacement.rs | 361 | 37 (1/10) | 28 | 6 | 0 | 3 | 82.4% | 82.4% (28/34; its two tests' mutants are equivalent now) |
| triggers.rs | 474 | 48 (1/10) | 32 | 16 | 0 | 0 | 66.7% | 75.0% (36/48) |
| triggers.rs (2026-11-11, after the triggers audit; 17 of 55 sampled reached when written, see below) | 541 | 55 (1/10) | 14 | 3 | 0 | 0 | 82.4% | 82.4% (all three survivors equivalent) |
| resolve.rs | 314 | 32 (1/10) | 22 | 8 | 0 | 2 | 73.3% | 86.7% (26/30) |
| actions.rs | 390 | 39 (1/10) | 27 | 5 | 3 | 4 | 85.7% | 85.7% (no new tests: no killable survivor found) |
| layers.rs | 423 | 43 (1/10) | 34 | 5 | 1 | 3 | 87.5% | 87.5% (no killable survivor) |
| layers.rs (2026-11-10, after the layers audit; all 53 tested, see below) | 524 | 53 (1/10) | 45 | 6 | 2 | 0 | 88.7% | 88.7% (no killable survivor) |
| casting.rs | 841 | 85 (1/10) | 74 | 9 | 0 | 2 | 89.2% | 96.4% (80/83) |
| casting.rs (2026-11-10, after the casting-costs audit; all 105 tested, see below) | 1049 | 105 (1/10) | 87 | 16 | 1 | 1 | 84.6% | 89.4% (93/104): the 5 killable survivors and the timed-out mutant caught in the re-run, 11 equivalent |
| combat.rs | 876 | 88 (1/10) | 68 | 13 | 0 | 7 | 84.0% | 93.8% (76/81) |
| zones.rs (2026-11-12, during the zones-lki audit; all 29 sampled tested, see below) | 288 | 29 (1/10) | 19 | 6 | 1 | 3 | 76.9% | 84.6% (22/26): the 2 killable survivors killed by review tests, each checked with the mutant applied by hand (no `RERUN` yet); 4 equivalent |
| **all 15** | 5,281 | 551 | 423 | 93 | 4 | 31 | **82.1%** | **88.3%** (459/520) |

"After new tests" re-tests the first run's survivors (`RERUN=1`, 2026-10-21, on the tree
with all the new tests): each survivor now caught counts as caught. Some were killed by
tests other work added in the meantime (noted in their entries); five whose tests were
written for them turned out to be equivalent in today's code and are re-triaged below.

### sba.rs

Run 2026-10-14, 16 of 154 mutants (round-robin 0/10), 23 minutes.

- `sba.rs:293:34: replace || with && in Game::check_sbas` (704.5p, `!(is_aura || is_equipment
  || is_fortification)` becomes `!(is_aura && is_equipment || is_fortification)`): **(a)
  equivalent**. The two differ only for a permanent with the Aura subtype that is not an
  enchantment, not a creature and not a battle (Auras that are enchantments take the branch
  above). The rules do not allow that object: Aura is an enchantment subtype, an object can't
  gain it without being an enchantment (CR 205.3d), and an object that stops being an
  enchantment loses it (CR 205.1a); `layers.rs` enforces both.
- `sba.rs:369:26: replace > with >= in Game::check_sbas` (704.5z roles, `ids.len() > 1`):
  **(a) equivalent**. With exactly one Role the mutant sorts the one-element list, pops it
  and puts nothing into the graveyard, the same result as skipping it.

### trigger_timing.rs

Run 2026-10-14, all 17 mutants, 27 minutes.

- `trigger_timing.rs:55:9: replace <impl Clone for TriggerTiming>::clone -> Self with
  Default::default()`: **(b) missing test**. A copy of the game must keep the count of
  actions in progress (a snapshot taken inside an atomic effect, such as a cast attempted
  while an effect resolves, is restored by `roll_back` when the cast is illegal), while the
  "triggers are being detected" flag is the original's own. No test reaches a rollback inside
  an atomic action followed by a trigger check in the same action, so the contract is pinned
  by the unit test `trigger_timing::tests::a_copy_keeps_the_actions_in_progress_but_not_the_check_in_progress`.
- `trigger_timing.rs:95:13: replace > with >= in creates_tokens_together`: **(a)
  equivalent**. It makes a one-instruction `Seq` of a token creation count as one atomic
  action instead of a sequence of one action. Either way the events before it are checked at
  the boundary before the `Seq`, the creation runs as one action, and its events are checked
  at the next boundary.

### permissions.rs

Run 2026-10-14, 17 of 169 mutants (round-robin 0/10), 23 minutes.

- `permissions.rs:69:9: replace <impl PartialEq for CastPermission>::eq -> bool with true`:
  **(a) equivalent**. Nothing compares two `CastPermission`s: `CastOption`, the only type
  holding one, has no `PartialEq`, and no code uses `==` on permissions.
- `permissions.rs:425:38: replace match guard matches!(**s, Sel::This) with true in
  spell_relative_cost`: **(a) equivalent with today's cards**. The guard rewrites "life
  equal to its mana value" in a permission's cost to the spell's mana value; the mutant also
  rewrites the mana value of any other object. Every permission cost in the card pool that
  mentions a mana value means the spell's own ("its mana value", Bolas's Citadel;
  "the spell's mana value", Bismuth Mindrender, which
  `tests/rulings/r_s22_bismuth.rs` covers), so no `ManaValueOf` with another selector
  reaches it.
- `permissions.rs:497:39: replace - with / in choose_cast_permission` (`i.min(ways.len() -
  1)` becomes `i.min(ways.len())`): **(a) equivalent**. The clamp only matters for an index
  out of range, and both `choose` and `Game::ask_option` already map invalid answers to a
  valid default.
- `permissions.rs:541:46: replace match guard i < perms.len() with true in choose`: **(b)
  missing test**. An agent's out-of-range answer to "which permission" was accepted (the
  cast then fell to the last permission; playing a land that way would index out of
  bounds). Killed by `tests/cr/r601_003_permission_choice_answers.rs`
  (Muldrotha's artifact and creature permissions for Ornithopter, answer `Index(7)`: the
  default, the artifact permission, is used).

### simultaneous.rs

Run 2026-10-14, 18 of 171 mutants (round-robin 0/10), 40 minutes. The weakest file so far:
the "each player" machinery is exercised by many card tests, but few of them distinguish
"performed for all players at once" from "performed for each player in turn", or one
player's results from another's.

- `simultaneous.rs:100:31: replace || with && in run` (stop performing the body's
  instructions once the game is over): **(a) equivalent**, found by the re-run (the test
  written for it, `tests/cr/r104_001_game_ends_during_each_player.rs`: Laboratory Maniac
  wins the game while each player draws for Burning Inquiry and nobody discards
  afterwards, CR 104.1, passes with the mutant). `Game::exec` performs nothing once the
  game has ended or is restarting, so the instructions after the one that ended it do
  nothing whether or not the loop stops; the test stays as the CR 104.1 check. The
  planned instructions (`perform_plans`: sacrifices, discards, moves chosen by every
  player and performed together) don't go through `Game::exec`, but a second test added in
  review (Lore Broker, "each player draws a card, then discards a card": a chosen discard
  after the winning draw) also passes with the mutant, so the claim holds for the cards
  tried.
  **Overturned in the second round** (`149:31` in the Nov 2026 full run, see "Second round,
  Nov 2026"): **(b)**. Planned instructions don't go through `Game::exec`, and a planned
  instruction that asks nothing (a sacrifice of "all creatures they control") is performed
  after the game has ended; the Lore Broker discard was skipped only because the draw that
  won had already ended the game before anyone was asked. Killed by
  `a_win_while_each_player_draws_ends_the_game_before_anyone_sacrifices` in the same file.
- `simultaneous.rs:224:20: replace == with != in updates_number::reads`: **(b) missing
  test, not killed**. The mutant makes every instruction that stores a number count as one
  whose number is shared by all players. The cards whose per-player "that many" goes
  through this code record it per player anyway (`RECORD_THAT_MANY`,
  `kw/hand_graveyard_actions.rs`), and the other per-player numbers seen in the card pool
  (the outer X of "each player ... X") hold the same value for every player, so no card
  test found shows the difference. The re-run (2026-10-21) found it **killed** by tests
  added since by other work.
- `simultaneous.rs:249:17: replace && with || in records_decision`: **(b) not killed**.
  It turns "if ..., [action]" inside an "each player" body into a choice attached to the
  next instruction; the actions still happen in the same order for each player, and only
  the trigger checks between the two instructions move (to after the second one). No
  observable case was found with today's cards.
  **Overturned in the second round** (`314:17` in the Nov 2026 full run): **(b)**. A
  trailing "if" goes into the previous instruction's `post`, which interleaves the players
  (Kwain, Itinerant Meddler: draw P0, gain P0, draw P1, ... instead of all the draws
  first), and a single-"if" body is performed in turn instead of planned (Borderland
  Explorer's searches stop being simultaneous). Killed by
  `kwain_every_player_draws_before_any_player_gains_life`
  (`tests/cards/followups_each_player.rs`) and
  `borderland_explorer_players_discard_then_search_together`
  (`tests/rulings/r_s33_each_player_searches.rs`).
- `simultaneous.rs:262:9: delete match arm Effect::Choose{..} in makes_choice`: **(b)
  missing test**. A "choose a creature type" became its own instruction, so all players
  chose before anyone acted and every player's action read the last choice. Killed by
  `tests/cr/r101_004_each_player_chooses_then_acts.rs` (Grave Sifter: each player returns
  cards of the type *they* chose).
- `simultaneous.rs:283:9: delete match arm Sel::Union(v) in choosers`: **(b) not killed**:
  needs an each-player move of "this and that" where another player chooses one of the
  parts; no such card was found.
  Second round (`349:9`): killed by
  `highcliff_felidar_no_opponent_is_recorded_as_choosing` (`r_p138_apnap_choices.rs`): the
  Union's chooser is the resolving player, whose choice for each opponent was recorded as
  the opponent's.
- `simultaneous.rs:552:5: replace plannable -> bool with true`, `557:41: replace && with
  || in plannable` (an "if" counts as plannable when only one branch is): **(b) not
  killed**. They plan actions whose choices another player makes (or "if/otherwise" with an
  unplannable branch) together instead of in turn. With the cards tested, the planned and
  the in-turn performance produce the same results; a test needs a card where one player's
  part depends on what an earlier player's part already did, chosen by a third player.
  The re-run (2026-10-21) found `plannable -> true` **killed** by tests added since by
  other work; the `&&`/`||` one still survives.
  Second round (`700:41`): **(c)**, HEAD was the one breaking CR 101.4 (an "if" after a
  choice was performed in turn, so the conditions weren't settled first and the sacrifices
  weren't simultaneous); fixed by making every "if" plannable, see "Second round".
- `simultaneous.rs:664:46: replace match guard plannable(g, e, ctx, p) with false in plan`
  (sacrificing chosen objects, "sacrifices the rest", in turn instead of together):
  **(b) not killed**. Simultaneous sacrifice is observable with a "whenever another
  creature dies" permanent sacrificed in the same event as another player's creature (it
  sees that death only if they leave together). The cards tried compile to their own
  effects instead of this path (Cataclysm is `KeepAndSacrificeRest`, Balance is
  unsupported); the behavior itself is now pinned for Cataclysm by
  `tests/cr/r608_002f_each_player_sacrifices_together.rs` (Blood Artist sees the death of
  the opponent's creature sacrificed with it). The re-run (2026-10-21) found it
  **killed** by tests added since by other work.
- `simultaneous.rs:628:38: replace == with != in plan` (link the moved permanents to the
  effect's source when they enter the battlefield, CR 607.1d): **(b) not killed**: no card
  puts a permanent onto the battlefield with an "each player" move whose abilities refer to
  the card linked to the object that put it there.
  Second round (`948:38`): killed by the hand-built
  `creatures_each_player_puts_onto_the_battlefield_are_put_there_with_the_source`
  (`tests/cr/r608_002f_planned_actions.rs`, CR 607.2c).
- `simultaneous.rs:766:17: replace && with || in plan` (a search that shuffles is performed
  in turn instead of planned): **(a) equivalent for the cards that reach it**. The
  "each player may search ... put onto the battlefield, then shuffle" cards (Veteran
  Explorer, Old-Growth Dryads) find basic lands, which make no choices as they enter, so the
  lands entering one player at a time inside one batch looks the same.
  Investigating it found a real bug in the other multi-player search path, see below.
  **Overturned in the second round** (`1090:17`, with `1090:28`, `1091:17` and `1086:14`
  → `false`): **(b)**. Performed in turn, each opponent searches, puts the card onto the
  battlefield and shuffles before the next one searches: the shuffles interleave (Old-Growth
  Dryads, `old_growth_dryads_opponents_search_then_shuffle_in_turn_order`,
  `r_s33_each_player_searches.rs`) and a Clone one opponent finds can copy a creature another
  found (Boldwyr Heavyweights,
  `boldwyr_heavyweights_a_clone_one_opponent_finds_cant_copy_what_another_finds`,
  `r701_023i_each_player_searches_then_cards_move.rs`); "for the cards that reach it" isn't
  (a) anyway.
- `simultaneous.rs:1061:21: delete match arm Event::Damage{source, target, ..} in record`,
  `1081:47: delete ! in record`: **(b) not killed**. They change a player's "damage dealt
  this way" total and "creatures dealt damage this way" when several players' parts deal
  damage from the same source; no card in the pool reads those results after an
  "each player" damage instruction.
  Second round (`1701:21`, `1725:43`): Spiteful Repossession now compiles and reads the
  total (`spiteful_repossession_counts_each_opponents_damage_once`,
  `tests/cards/referents_this_way.rs`); the players dealt damage this way are pinned by the
  hand-built
  `a_player_dealt_damage_by_two_sources_at_once_is_dealt_damage_this_way_once`
  (`tests/cr/r608_002f_individual_processes.rs`).

**(c) engine bug found**: `Effect::Search` with several searchers ("Each player searches
their library for ... puts them onto the battlefield", Incoming!) let all players choose
first (CR 701.23i) but then moved each player's cards separately, so a Clone found by P1
entered after P0's creature and could copy it (CR 614.12; Clone ruling "can't become a copy
of a creature entering at the same time"). `resolve.rs` now collects every searcher's moves
and makes one simultaneous zone change. Regression test:
`tests/cr/r701_023i_each_player_searches_then_cards_move.rs`.

### turn.rs

Run 2026-10-14, 24 of 234 mutants (round-robin 0/10), 31 minutes.

- `turn.rs:545:48: replace += with *= in Game::take_action` (count an agent's illegal
  attempts in a row): **(b) missing test**. The count never grew, so an agent that keeps
  proposing illegal actions kept priority forever and the game stalled. Killed by
  `tests/cr/r733_002_repeated_illegal_actions.rs` (the third illegal attempt in a row
  passes priority).
- `turn.rs:725:17: replace || with && in Game::current_phase_end` (`|| s.is_main() ||
  matches!(s, Untap | BeginningOfCombat)` becomes `|| s.is_main() && matches!(..)`, so
  only a change of phase or a step earlier than the one before it ends the current
  phase): **(a) equivalent**, found by the re-run (the test written for it,
  `tests/cr/r500_008_combat_after_the_postcombat_main_phase.rs`, Relentless Assault in the
  postcombat main phase, passes with the mutant and stays as the CR 500.8 check). The
  first step of a phase (a main phase, untap, beginning of combat) that follows a step of
  the same phase is either earlier in the turn's order than that step (an additional combat
  phase after this one: beginning of combat after end of combat), which `*s < prev`
  catches, or the same step again, which would need an additional main phase directly
  after a main phase, or an additional beginning phase directly after an untap step. No
  effect adds those: additional main phases come after an additional combat phase
  ("followed by an additional main phase"), and additional beginning phases come after a
  main phase (Sphinx of the Second Sun).

### mana.rs

Run 2026-10-14, 23 of 228 mutants (round-robin 0/10), 28 minutes.

- `mana.rs:98:13: delete match arm ManaSymbol::Half(_) in ManaSymbol::mana_value` and
  `mana.rs:147:13: delete match arm ["½"] in ManaSymbol::parse`: **(a) out of scope**.
  Half-mana symbols ({½}, {HW}) appear only on Un-set cards that aren't legal in any
  format, which `docs/DEFERRED.md` excludes; the Comprehensive Rules have no rules for
  them.
- `mana.rs:214:30: replace + with - in ManaCost::parse` (`rest = &rest[end + 1..]` becomes
  `end - 1`): **(a) equivalent for in-scope cards**. The next search for `{` skips the
  leftover last character of the symbol just read, so ASCII costs parse the same; only a
  multi-byte symbol ({∞}, {½}, Un-set cards again) would slice inside a character.
- `mana.rs:507:21: replace && with || in ManaRestriction::allows` ("Spend this mana only to
  cast an instant or sorcery spell" allowed any spell): **(b) missing test**. Killed by
  `tests/cr/r106_006_instant_or_sorcery_mana.rs` (Vodalian Arcanist's mana pays for
  Titanic Growth, not for Grizzly Bears).
- `mana.rs:586:9: replace <impl PartialEq for ManaRider>::eq -> bool with false`: **(a)
  equivalent**. Nothing compares mana units that carry a rider (the pool removes spent
  mana by index), so the equality of riders is never consulted.
- `mana.rs:937:24: replace -= with += in PoolSolver<'_>::solve` (undo the count of
  Phyrexian symbols paid with life when a way of paying that tried life for one is
  abandoned): **(b) missing test**. The first test written,
  `tests/cr/r107_004f_phyrexian_payment_backtracking.rs` ({B/G}{G/P}{G/P} from {G}{B}
  with 3 life), pins the life undone on the line before and passed with the mutant (found
  by the re-run). The count is what Compleated reads (CR 702.150a): with the mutant the
  abandoned way's symbol stayed counted, and the planeswalker entered with two loyalty
  counters fewer for each. Killed by the second test in that file (the same cost on a
  compleated planeswalker with five loyalty enters with three).

### eval.rs

Run 2026-10-14, 27 of 268 mutants (round-robin 0/10), 39 minutes: every viable mutant was
caught.

### stack.rs

Run 2026-10-14, 37 of 361 mutants (round-robin 0/10), 55 minutes.

- `stack.rs:599:62: replace && with || in Game::is_legal_target` (for "target spell",
  `ob.zone == Battlefield && filter_allows_permanent(f)` becomes `||`): **(a)
  equivalent**, found by the re-run. The test written for it,
  `tests/cr/r115_001_target_spell_is_on_the_stack.rs` (Counterspell can't target Grizzly
  Bears on the battlefield; Unsubstantiate, "target spell or creature", can't target a
  creature card in a graveyard), passes with the mutant: the compiled spell filters include
  `Filter::Spell` for their spell part, and the candidates for "target spell" are the
  objects on the stack plus, only when the filter allows permanents, the permanents, for
  which both conditions agree. An answer naming anything else isn't a candidate, and a
  target that changes zones is a new object (CR 400.7).
- `stack.rs:740:13: replace || with && in Game::player_untargetable`: **(a) equivalent
  (dead path)**. It changes how `Restriction::PlayerCantBeTargeted` from static abilities
  and from resolved effects combine, but no compiled card or engine code creates that
  restriction (players get hexproof and shroud as `PlayerModification`s, which are checked
  before it).
- `stack.rs:1745:9: delete match arm Filter::And(v) | Filter::Or(v) in
  filter_mentions_attached` (CR 603.6e: an Aura's "when enchanted creature dies" trigger
  finds the Aura card in the graveyard): **(b) missing test**. The existing test used a
  bare "enchanted permanent" filter. Killed by
  `tests/cr/r603_006e_aura_finds_itself_enchanted_creature_filter.rs` (the filter "a
  creature that is the enchanted permanent").

### replacement.rs

Run 2026-10-14, 37 of 361 mutants (round-robin 0/10), 54 minutes.

- `replacement.rs:233:18: replace > with >= in Game::replace_rec` (recursion guard at
  depth 32): **(a) equivalent**. Each replacement effect applies to an event at most once
  (CR 614.5), so no real chain gets near 32 levels; the guard only stops runaway loops.
- `replacement.rs:1054:20: replace > with >= in Game::repl_event_matches` ("If you would
  put one or more counters on a permanent or player" also matching zero counters):
  **(a) equivalent**. The only effects compiled for that event double or halve the
  number, and twice or half of 0 is 0; adding no counters does nothing.
- `replacement.rs:1207:74: replace ^ with & in Game::apply_replacement` (the key that
  identifies a player-level replacement effect loses the player): **(b) not killed**. The
  key only names a prevention shield for "damage prevented this way"; it would matter for
  two players' shields of the same kind preventing damage in the same event and a card
  reading the amount, which no card in the pool combines.
- `replacement.rs:1600:28: replace match guard ... with true in Game::apply_replacement`
  ("it deals N damage instead" handled as "amount minus (amount minus N)"): **(a)
  equivalent for the compiled forms**. The other `Subtract(Diff(..))` the compiler makes
  is "deals half that damage" (amount minus (amount minus half)), and both branches give
  half.
- `replacement.rs:1786:9: replace <impl View for EnteringView>::controller_override ->
  Option<PlayerId> with None`: **(a) equivalent now**, found by the re-run. When it was
  found, "Creatures your opponents control enter tapped" was checked against the card's
  owner instead of the player it enters under (CR 614.12), and
  `tests/cr/r614_012_enters_under_another_players_control.rs` (Reanimate on a creature
  card in the opponent's graveyard, Authority of the Consuls) was written for it. Since
  then the effects that modify how a permanent enters are gathered inside
  `with_hypothetical_entry`, with the object on the battlefield under the player it
  enters under, so the test passes with the mutant. The override still covers the other
  replacement effects checked against the entering object in its old zone, but no card
  has one whose filter names the entering permanent's controller ("If a creature an
  opponent controls would enter ..." doesn't exist).
- `replacement.rs:1875:5: replace event_amount -> Option<u32> with None`: **(a)
  equivalent now**, found by the re-run. When it was found, damage a replacement reduced
  to 0 stayed an event that a later "deals that much damage plus 2" turned back into
  damage (CR 120.8), and `tests/cr/r120_008_zero_damage_isnt_dealt.rs` (Benevolent Unicorn
  and Torbran on Spark Jolt, in both orders) was written for it. Since then
  `repl_event_matches` itself refuses a damage event of 0 for every damage replacement, so
  the test passes with the mutant (and stays as the CR 120.8 check); the other amounts this
  drops (0 life, 0 counters, 0 tokens) do nothing when performed.

### triggers.rs

Run 2026-10-14, 48 of 474 mutants (round-robin 0/10), 2 hours. Most survivors delete one
field of the `EventInfo` a trigger records (what "it", "that player", "that source" and
so on refer to); the field is only read by abilities whose wording refers to it.

- `triggers.rs:17:5: replace keyword_has_trigger -> bool with true` and
  `triggers.rs:530:9: replace Game::check_triggers with ()`: **(a) equivalent (dead
  code)**. Neither public function has a caller.
- `triggers.rs:269:73: replace != with == in Game::check_batch_triggers` (which sources
  in a batch's look-back snapshot have left the battlefield): **(b) not killed**. An object
  that left has a new id (CR 400.7), so its old id is never live and the `!is_live` half
  decides; the mutant differs only for a source still on the battlefield that lost the
  triggered ability between the event and the check, which no test sets up. 2026-11-11:
  that case was an engine bug (CR 603.10a: the abilities that existed immediately before
  the event look back, also on a permanent that stays but lost the ability because of the
  event), found by the `engine-audit-1/triggers` audit. The code is gone:
  `check_batch_triggers` adds every snapshot source that doesn't have the ability now,
  pinned by `a_one_or_more_ability_lost_because_of_the_event_still_triggers_on_it`
  (`tests/cr/r603_audit_simultaneous.rs`: an artifact with a "one or more creatures you
  control die" ability only while you control a Cleric, and a Wrath).
- `triggers.rs:602:29: replace && with || in Game::detect_triggers` (abilities of a
  permanent that phases out, and of what's attached to it, that look back for the phasing
  event): **(a) equivalent**. The extra abilities the mutant adds don't trigger on a
  phase-out event (the phase-out triggers were added anyway), and phased-out objects aren't
  in the source list, so nothing is added twice.
- `triggers.rs:688:40: replace += with *= in Game::detect_triggers` (the order number of a
  detected trigger): **(a) equivalent in practice**. Pending triggers are kept in detection
  order and the sort by order number is stable, so equal numbers keep the same order.
- `triggers.rs:731:43: replace == with != in Game::detect_triggers` ("at the beginning of
  the next end step" created during that step doesn't fire in it, except in a cleanup step
  that's followed by another, CR 514.3a): **(b) not killed**. The check only matters for a
  delayed trigger created between a step's beginning and the trigger check for it; no
  card creates one there. The re-run (2026-10-21) found it **killed** by tests added
  since by other work.
- `triggers.rs:1088:21` (Attacks: `objects`, all the attackers), `1272:25`
  (IsDealtDamage: `other`, the source), `1528:25` (SpellCopied: `object`; `spell` holds the
  same copy), `1606:25` (TokenCreated: `player`), `1650:25` (TappedForManaOfType:
  `object`), `1758:25` (Mills: `objects`), `1843:25` (chapter abilities: `lki`): **(b) not
  killed**: no card was found whose ability reads that field for that trigger (the "they" of
  "whenever one or more creatures you control attack" comes from each attacker's
  `object`, which Angelic Guardian's test checks).
- `triggers.rs:1204:29: delete field object` (BlocksOrBecomesBlocked, the attacking
  creature that became blocked): **(b) missing test**. The first tests,
  `tests/cr/r509_003_blocks_or_becomes_blocked_it.rs` (Raging Gorilla gets +2/-2 when it
  blocks and when it becomes blocked), passed with the mutant (found by the re-run): its
  "it" is the source itself. Killed by the Gift of the Woods tests added to that file
  ("whenever enchanted creature blocks or becomes blocked, it gets +0/+3": "it" is the
  creature the trigger recorded).
- `triggers.rs:1934:25: delete match arm TriggerCond::CastSpell{..} | ... in
  player_event`: **(b) missing test**. "Their first spell each turn" stopped being per
  player: a second opponent's first spell no longer triggered once someone else had cast
  one. Killed by `tests/cr/r603_002_first_spell_each_turn_per_player.rs` (Esper Sentinel in
  a three-player game).
- `triggers.rs:2051:50: replace && with || in Game::trigger_matches_ctx` ("is dealt excess
  damage" stopped triggering on combat damage): **(b) missing test**. The one card with an
  excess-damage trigger that isn't "noncombat" only, Aegar, the Freezing Flame, isn't
  supported yet, so the test uses a custom permanent. Killed by
  `tests/cr/r120_010_excess_combat_damage_trigger.rs` (a 3/3 blocked by a 1/1 deals
  excess combat damage).

### triggers.rs, second run (2026-11-11)

Run after the `engine-audit-1/triggers` tests (the implementer's 74 tests in
`tests/cr/r603_audit_*.rs`, with that audit's three engine fixes) against the file at the
implementer's last commit `7ee1be9`: 55 of 541 mutants (round-robin 0/10). Line numbers are
`7ee1be9`'s; the review's later edits to the file (the look-back snapshot of the "triggers an
additional time" effects in `check_batch_triggers`, the cause object in the
`AbilityTriggered` arm of `trigger_matches_ctx`) aren't in the measured copy. The run was
still going when the audit landed (about five minutes per mutant, more beside the review's
own builds): 17 of the 55 were reached when this was written, 14 caught, 3 missed, 0
timeouts, 0 unviable, kill rate **82.4%** (14/17); all three survivors are equivalent. The
first run's `269:73` survivor is gone with the code it mutated (see "triggers.rs" above).

- `triggers.rs:17:5: replace keyword_has_trigger -> bool with true`: **(a) equivalent (dead
  code)**, as in the first run: the function still has no caller.
- `triggers.rs:561:49: replace > with >= in Game::check_batch_triggers` ("Do this only once
  each turn", CR 603.2h: whether the action was taken this turn): **(a) equivalent**. The
  `DONE_ONCE` count is only ever inserted as it's incremented (`or_insert(0) += 1` in
  `resolve_ability`, `stack.rs`), and `triggers_this_turn` is cleared as each turn begins
  (`turn.rs`), so a present count is at least 1 and `> 0` and `>= 0` agree.
- `triggers.rs:877:40: replace += with *= in Game::detect_triggers` (the order number of a
  detected trigger): **(a) equivalent in practice**, as `688:40` in the first run. The
  counter only grows (the other detection paths still increment it), so the pending
  triggers' numbers stay non-decreasing in detection order, and the stable sort in
  `put_triggers_on_stack`, the number's only reader, keeps that order.
- One sampled mutant not yet reached has a test written for it in the review:
  `triggers.rs:2169:33: replace && with || in Game::trigger_matches_ctx` (`LoseControl` on a
  control change: the change is from the ability's controller *and* of the object it names).
  `a_lose_control_of_itself_ability_ignores_the_permanents_taken_with_it`
  (`tests/cr/r603_audit_lookback.rs`: Insurrection takes Khârn the Betrayer with two other
  permanents; one trigger, for Khârn) fails with it applied to the worktree and passes
  without it.
- Remaining (not reached when this was written, to be tested one at a time as the layers.rs
  second run's last 16 were, or with a new `scripts/mutants.sh triggers` run): the 38
  sampled mutants from `936:25` on, in source order: `936:25` and `978:24`
  (`detect_triggers`); `1056:39` (`fire_once_delayed`); `1094:9` (`additional_triggers`);
  `1135:9` (`trigger_matches`); the 29 in `trigger_matches_ctx` (`1172:25` to `2426:50`, with
  `player_event`'s `2309:25`);
  `2528:39` (`put_triggers_on_stack`); `2612:45` (`put_trigger_on_this_stack`); `2681:38`
  (`resolve_trigger_immediately`); and `2728:9` (`on_sacrifice`).

### resolve.rs

Run 2026-10-14, 32 of 314 mutants (round-robin 0/10), 52 minutes.

- `resolve.rs:658:31: replace += with *= in Game::exec_effect` ("that many" after putting
  one object's counters on another stayed 0), `1317:37: delete ! in Game::exec_effect`
  (turning a permanent face down reported "didn't happen"), `1610:43: replace && with ||
  in Game::exec_effect` (scrying 0 reported "happened", CR 701.22b): **(b) missing
  tests**. No card in the pool reads these results yet, but they're what "if you do" and
  "that many" read (CR 608.2c). Killed by
  `tests/actions/a701_022b_instruction_results.rs`.
- `resolve.rs:2364:26: replace > with >= in Game::effect_on_entering_object` ("enters with
  N counters" with N = 0 records an entry of 0 counters): **(a) equivalent**. Putting 0
  counters on the entering permanent does nothing.
- `resolve.rs:2847:9: replace Game::lock_replacement_objects -> Option<Vec<ObjectId>> with
  None` and `3274:9: delete match arm ReplacementEvent::Where{event, ..} in
  unlock_replacement_def`: **(b) not killed**. They concern a replacement effect created
  by a resolving effect with an extra condition (`Where`) whose affected objects are
  locked in as it's created (CR 611.2c); no card found produces that combination.
- `resolve.rs:3230:35: replace < with <= in Game::choose_mana_color`: **(b) missing
  test**. An answer one past the last offered mana type indexed out of bounds (a panic)
  instead of getting the default. Killed by
  `tests/cr/r106_004_mana_type_choice_answers.rs` (Selesnya Guildgate, answer `Index(2)`).
- `resolve.rs:3407:20: replace match guard c != ctx.controller with true in
  delayed_controller`: **(a) equivalent**. When the resolving spell's controller is the
  same player, the mutant names that player as both the controller and the performer of
  the delayed trigger, which is the same as naming no separate performer.

### actions.rs

Run 2026-10-14, 39 of 390 mutants (round-robin 0/10), 58 minutes. Three mutants
(`87:16` in `move_objects`, `292:39` in `move_forbidden`, `339:13` in `can_move`) made the
suite hang and count as detected (timeout).

- `actions.rs:498:42: replace && with || in Game::perform_move_now` (remember a commander
  put into a graveyard or exile for CR 704.6d): **(a) equivalent**. The state-based action
  checks again that the object is a commander in a graveyard or exile before offering the
  command zone, so the extra objects the mutant remembers are ignored.
- `actions.rs:822:38: replace && with || in Game::perform_move_now` (record a permanent
  that entered the battlefield): **(a) equivalent**. By this point an object moved to the
  battlefield is on it (moves that can't happen were dropped before), and an object moved
  elsewhere isn't, so both conditions agree.
- `actions.rs:1477:35: replace += with *= in Game::perform_add_counters`
  (`history.counters_put`): **(a) equivalent (dead state)**. Nothing reads that total.
- `actions.rs:1561:20: delete ! in Game::gain_life` (when the player can't gain life, which
  replaced events still happen): **(a) equivalent**. An "instead" self-replacement runs its
  instruction while it's applied and returns no event, and a life-gain event that remains
  is checked against "can't gain life" again when performed; CR 614.17c is pinned by
  `tests/cr/r609_616_interaction.rs`, which passes with the mutant.
- `actions.rs:1973:31: replace match guard spec.card.is_some() with true in
  Game::token_entry` (a token copy of a double-faced permanent with no card of its own):
  **(b) not killed**. Every path found that copies a double-faced permanent into a token
  gives the token its card, so the guard's false branch isn't reached by the tests.

### layers.rs

Run 2026-10-14, 43 of 423 mutants (round-robin 0/10), 72 minutes. One mutant (`741:17` in
`layer_candidates`) made the suite hang (timeout, detected).

- `layers.rs:1092:28: delete ! in Game::apply_effect_in_layer` (remember the objects a
  filter-defined resolved effect started applying to, CR 613.6): **(a) equivalent (dead
  path)**. `Affected::Filter` is never constructed: resolved effects lock in their objects
  (`Affected::Objects`, CR 611.2c), and the CR 613.6 examples for those are covered in
  `tests/cr/r609_613_layers.rs`.
- `layers.rs:1489:49: replace + with * in Game::compute_player_effects` and
  `layers.rs:1550:56: replace | with & in key_order`: **(a) equivalent**. Both change only
  the tie-break between effects with the same timestamp; the effects in question (several
  player effects created at once, several static abilities of one object) keep their
  relative order because the sort is stable and they're collected in that order.
- `layers.rs:1519:28: replace match guard crate::choices::filter_mentions_choice(&f) with
  true in Game::compute_player_effects`: **(a) equivalent in practice**. Binding the
  source's choices into a protection filter that mentions no choice leaves it unchanged;
  it would differ only for a player protection effect with no source, which nothing
  creates.
- `layers.rs:2018:12: delete ! in drop_ungainable_subtypes` (CR 205.3d: a copy
  exception's "every creature type" on a noncreature copy is dropped): **(b) not killed**.
  No card found gives a copy of a noncreature permanent all creature types as a copy
  exception.

### layers.rs, second run (2026-11-10)

Run after the `engine-audit-1/layers` tests (65 new tests in `tests/cr/r613_audit_*.rs`)
against the current file: 53 of 524 mutants (round-robin 0/10). The run took two passes:
cargo-mutants' 300 s test timeout no longer fit the unmutated suite (~290 s), so
`scripts/mutants.sh` now takes `TIMEOUT` (default 600 s); the first 37 mutants ran in one
2-hour `cargo mutants` invocation, the remaining 16 one at a time the way the RERUN path
does (apply the diff in `target/mutsrc`, build, run the suite), the loop finishing during the
review. Of the 53 mutants tested: 45 caught, 6 missed, 2 timeouts, 0 unviable, kill rate
**88.7%**; every survivor is equivalent, so no re-run was needed. Every sampled mutant
was reached.

- `layers.rs:408:25: delete field rules_text from struct Characteristics expression in
  Game::compute_characteristics` (the characteristics of a card exiled face down):
  **(a) equivalent**. `Characteristics` derives `Default`, and the default `Arc<str>` is the
  empty string the field was set to.
- `layers.rs:766:48: replace || with && in Game::expire_dependent_effects` (removing a
  `Duration::UntilHostLeaves` effect whose objects have all left the battlefield): **(a)
  equivalent (dead path)**. `Duration::UntilHostLeaves` is defined and rendered but never
  constructed, so the branch never runs.
- `layers.rs:1256:28: delete ! in Game::apply_effect_in_layer` (recording the objects a
  resolved effect started applying to, CR 613.6): **(a) equivalent (dead path)**, the same
  site as `1092:28` in the first run. A resolved effect's `Affected::Objects` set is already
  locked (CR 611.2c), so recording it on trial applications instead of real ones changes
  nothing; it would matter only for `Affected::Filter`, which is never constructed.
- `layers.rs:1696:49: replace + with * in Game::compute_player_effects`: **(a) equivalent**,
  the same site as `1489:49` in the first run. It changes only the tie-break key among
  effects with identical timestamps; the sort is stable, the key stays monotonic in the
  effect's index, and a resolved player effect never shares a timestamp with a static one
  (each comes from its own `new_timestamp()` call).
- Timeouts (detections): `layers.rs:896:17: replace && with || in Game::layer_candidates`
  (layer-1 effects become candidates in every layer on every pass) and `layers.rs:931:40:
  replace || with && in Game::layer_candidates` (an applied static ability is gathered
  again every pass); both make `apply_layer` run to its iteration cap.
- The 16 sampled mutants the run didn't reach, in `filter_is_self`, `key_order`,
  `mod_values`, `parse_pt_counter`, `keyword_counter` (the "flying" and "menace" arms),
  `apply_mod` (four), `acquired_ability`, `copied_link`, `drop_ungainable_subtypes`,
  `subtype_still_valid`, `intrinsic_mana_ability` (the "Forest" arm) and `qualities_among`,
  were tested afterwards one at a time (results in `target/mutants/layers-rest/`); the loop
  finished during the review. All 16 were reached: 14 were caught (`mod_values` `==` with
  `!=`, `parse_pt_counter` `Some((1, 1))`, the "flying" and "menace" `keyword_counter`
  arms, the four `apply_mod` mutants `1899:5`, `1985:20`, `2099:25` and `2179:20`,
  `acquired_ability` `2218:55`, `copied_link` `2273:12`, `drop_ungainable_subtypes`
  `2282:5`, `subtype_still_valid` `2299:52`, the "Forest" arm of `intrinsic_mana_ability`
  `2354:9` and the `qualities_among` guard `2393:37`); the two below survived.
- `layers.rs:1749:5: replace filter_is_self -> bool with true` (`static_affected` then
  includes an ability's own source in its effect even when the source isn't on the
  battlefield): **(a) equivalent in practice**. It can only reach a static ability that
  functions outside the battlefield with a filter that isn't zone-bound, such as Wonder's
  "creatures you control have flying" while it's in a graveyard, where the card would give
  itself flying in the graveyard; nothing reads abilities of a graveyard card.
- `layers.rs:1759:50: replace << with >> in key_order`: **(a) equivalent**, like `1550:56`
  in the first run. The key only breaks ties between static effects with identical
  timestamps: abilities of one object still sort by uid, and two objects never share a
  timestamp (each gets its own `new_timestamp()`; the sort is stable).

### casting.rs, second run (2026-11-10)

Run after the `engine-audit-1/casting-costs` tests (64 new tests in `tests/cr/r601_audit_*.rs`
and `tests/cr/r701_018b_face_down_card_played_as_what_it_is.rs`, with that audit's engine fixes)
against the current file: 105 of 1049 mutants (round-robin 0/10), six hours (65–115 s build
+ 320–550 s test per mutant; the first hours overlapped the review's own builds). All 105 were
reached: 87 caught, 16 missed, 1 timeout, 1 unviable, kill rate **84.6%** (88/104). Five of
the sixteen survivors are killable and have tests, each checked to fail with its mutant applied
to the worktree and to pass without it; the re-run (`RERUN=1 scripts/mutants.sh casting`)
over all sixteen (and the timed-out mutant, which it caught outright) caught the five and
missed the eleven again, kill rate after it **89.4%** (93/104). The re-run matched each
survivor to its line in the current file (e.g. `420:41` had become `495:41`); the numbers
below are the first run's. The other eleven are equivalent or dead paths.

- `casting.rs:50:9: replace CastOption::normal -> CastOption with Default::default()`:
  unviable (`CastOption` has no `Default`).
- `casting.rs:194:9: delete match arm 1 in choose_face_to_cast` (one castable face): **(a)
  equivalent**. `Game::ask_option` returns 0 without asking for one option or none, so the
  `_` arm yields `faces[0]` as the deleted arm did. Re-run: missed again (equivalent).
- `casting.rs:420:41: replace != with == in free_cast_options` (the "(prototype)" suffix on
  the name of a tagged way to cast a card without paying its mana cost): **(b) missing
  test**. The suffix moved onto `CastMethod::Free` options, none of which is tagged, and
  off the prototyped one, so cascade and discover offered "Goring Warplow" twice. Killed by
  `tests/cr/r601_audit_alternative_additional.rs`
  (`an_effect_casting_a_card_free_offers_each_way_to_cast_it_by_name`: Maelstrom Wanderer
  cascading into Goring Warplow offers "Cast Goring Warplow (mana value 6)" and "Cast Goring
  Warplow (prototype) (mana value 2)"). Re-run: caught.
- `casting.rs:686:17: replace && with || in Game::card_has_land_face`: **(b) missing test**.
  `o.face_down || (zone != Battlefield && front is a land)` made any face-down card outside
  the battlefield a land card to play: a creature card exiled face down with a play
  permission (Praetor's Grasp) was offered as a land play and `play_land` accepted it. Killed
  by `tests/cr/r701_018b_face_down_card_played_as_what_it_is.rs` (Grizzly Bears exiled face
  down is cast, never played as a land; an Island is played as a land face up, CR 701.18b).
  Re-run: caught.
- `casting.rs:958:41: replace && with || in Game::face_characteristics`: **(a) equivalent in
  practice**. For a face-up card outside the battlefield the mutant returns the printed front
  characteristics instead of the computed ones. They differ only under effects that change
  cards' characteristics outside the battlefield (Painter's Servant, Conspiracy, Maskwood
  Nexus, Mycosynth Lattice), all of which also mention spells, so
  `spell_preview::spell_characteristics` recomputes the characteristics on the stack before
  any prohibition or permission is judged; the other callers filter lands
  (`castable_faces`, `card_has_land_face`), name the face (`choose_face_to_cast`) or check
  keyword prohibitions printed on the card. Re-run: missed again (equivalent).
- `casting.rs:1342:32: replace || with && in Game::play_land_during_resolution`: **(a)
  equivalent (dead path)**. The guard `!is_live(card) || !card_has_land_face(card)` is
  reached only from `Effect::PlayCard`, for the live objects a selection resolved whose front
  face is a land, so neither disjunct is ever true there. Re-run: missed again (equivalent).
- `casting.rs:1703:42: replace match guard n >= 0 with true in Game::cast_inner` (how many
  times a repeatable optional additional cost is paid, multikicker and replicate): **(b)
  missing test**, and an engine bug behind it. A negative answer became `u32::MAX` times, and
  on the unmutated engine an absurd count (a billion) built the total cost up one copy at a
  time without a bound: unbounded memory through the agent protocol. `cast_inner` now caps
  the count at the mana available plus the permanents on the battlefield plus 100 (any larger
  count is unpayable, so the casting is reversed as before), and the test
  `a_repeatable_additional_cost_is_paid_a_whole_number_of_times`
  (`tests/cr/r601_audit_alternative_additional.rs`: Everflowing Chalice kicked twice, then
  answered -1, 3 and 1_000_000_000) kills the mutant in a second instead of running out of
  memory. Re-run: caught.
- `casting.rs:2168:31: replace += with *= in Game::cast_inner` (`cast.life_paid` of a spell):
  **(a) equivalent (dead field for spells)**. A spell's `life_paid` is recorded here and in
  `mana_abilities::pay_mana` but read nowhere: the only readers (`kw/trigger_modifiers.rs`,
  "if life was paid to activate it", "the amount of life paid") read an activated ability's,
  recorded by `activate_inner`. Re-run: missed again (equivalent).
- `casting.rs:2689:30: replace && with || in Game::can_activate` (the search for a value of X
  the cost can be paid at): **(a) equivalent in practice**. With no X in the cost the search
  tries the same cost at every x and fails as before. It differs only for an ability whose
  condition needs X ≥ 1 (`least_x` set) and whose non-mana X cost is payable at some X but
  not at the least one, where the mutant would (rightly) find the other X; the one printed
  card with both, Ruthless Technomancer ("Sacrifice X artifacts", "X can't be 0"), can pay at
  X = 1 whenever it can pay at any X. Re-run: missed again (equivalent).
- `casting.rs:3549:13: delete field source from struct SpendContext expression in
  Game::pay_cost` (a cost paid while a spell or ability resolves, an attack tax, a face-up
  cost): **(a) equivalent**. Every reader of `SpendContext::source` is gated on `is_spell` or
  `is_ability` (`ManaRestriction::allows_in`'s CastSpell, ActivateAbilityOf and
  ArtifactSpellOrAbility arms, `cast_history::record_payment`, the cast-record paths of
  `mana_abilities::pay_mana`), both false for `pay_cost`. Re-run: missed again (equivalent).
- `casting.rs:3770:27: replace >= with < in Game::cost_part_payable` ("Remove X counters from
  an artifact or creature you control", `CostPart::RemoveCountersFromOne`; Moxite Refinery is
  the one printed card compiled to it, the n = 1 form being another part): **(b) missing
  test**. The production check is right (a permanent must carry at least X counters); the
  mutant inverts it, which shows in the X a player leaves to the engine, the least value the
  cost can be paid at (`default-numbers`): 0 with the check, 1 with the mutant. Killed by
  `tests/cr/r601_audit_x.rs`
  (`an_unannounced_x_of_an_activation_cost_paid_with_counters_is_the_least_payable_value`:
  Moxite Refinery with a Grizzly Bears carrying two +1/+1 counters, the default X removes
  nothing and puts no charge counter on Bonesplitter; X = 2 announced removes both and puts
  two). Re-run: caught.
- `casting.rs:3810:29: replace && with || in Game::cost_part_payable` ("Put a card from your
  hand on top of your library: ...", `CostPart::PutFromHandOnLibrary`): **(a) equivalent in
  practice**. The three printed cards with that cost (Penance, Leashling, Hidden Retreat) take
  any card, so `usable_for_cost` (the filter) is true for every card in hand, and the
  ability's source is a permanent, never a card in the hand; both sides of the `||` are true
  for every card either way. Re-run: missed again (equivalent).
- `casting.rs:4278:81: replace < with > in Game::pay_cost_part` (`CostPart::RemoveCounters`:
  "not enough counters" after removing them): **(a) equivalent (dead path in practice)**.
  `pay_total_cost_ordered` checks every part's payability (`cost_part_payable`: the source
  carries at least X counters) right before paying any part, and nothing removes counters
  from the source in between (a mana ability removing counters from the same permanent during
  the payment would; no printed card has one beside such a cost). The test written for it,
  `an_x_greater_than_the_counters_the_source_carries_cant_be_paid` (`tests/cr/r601_audit_x.rs`:
  Calciform Pools with three storage counters and X = 5, an illegal activation reversed with
  nothing added), is satisfied by that earlier check and kept as a test of CR 601.2h and
  118.3. Re-run: missed again (equivalent).
- `casting.rs:4329:53: replace - with / in Game::pay_cost_part` (`kinds[i.min(kinds.len() -
  1)]`, the kind of counter to remove): **(a) equivalent**. `ask_option` returns an index
  below the number of options, so the `.min` guard never applies either way. Re-run: missed again (equivalent).
- `casting.rs:4637:21: delete field is_ability from struct SpendContext expression in
  Game::pay_cost_part` (the `Repeated` arm): **(a) equivalent (dead path)**.
  `kw::cumulative_upkeep::expand_repeated` flattens every `Repeated` part of a cost before
  `pay_cost_part` sees it (the first step of `pay_total_cost_ordered`, and of `can_pay_cost`),
  so the arm is never reached. Its hardcoded `is_ability: true` would be wrong for a
  cumulative upkeep cost, which is paid as a triggered ability resolves, not an activation
  cost; the flattened payment uses the outer context (`is_ability` false), so mana that may
  be spent only to activate abilities (Omen Hawker) can't pay cumulative upkeep, as the rules
  say. Re-run: missed again (equivalent).
- `casting.rs:4671:21: delete field purpose from struct SpendContext expression in
  Game::pay_cost_part` (the arm paying a choice of costs): **(a) equivalent in practice**.
  `purpose` matters only to mana restricted to a purpose (Adarkar Unicorn's "only to pay
  cumulative upkeep costs", Qarsi Deceiver's face-up costs), and no cumulative upkeep or morph
  cost offers a choice of costs. Re-run: missed again (equivalent).
- `casting.rs:4735:41: replace match guard is_x(v) with false in Game::x_bound_of_parts` (the
  "pay X life" bound becomes the generic 20): **(b) missing test**. Killed by the 30-life
  Toxic Deluge scenario of
  `an_x_paid_as_life_is_bounded_by_the_life_total_not_by_the_mana_available`
  (`tests/cr/r601_audit_x.rs`: with 30 life, X up to 30 is offered). Re-run: caught.
- Timeout (a detection): `casting.rs:3725:45: replace && with || in Game::cost_part_payable`
  (the tapped permanents an "untap" cost could untap excluded every permanent whenever the
  cost untaps its own source): the suite ran past the 600 s timeout in the first run and
  failed outright in the re-run (caught).

### casting.rs

Run 2026-10-14/15, 85 of 841 mutants (round-robin 0/10), about 3 hours. Tests for the
(b) survivors were written on 2026-10-21; each was checked to fail with its mutant
applied to the worktree and to pass without it.

- `casting.rs:511:18: replace && with || in Game::permission_allows_with` ("a commander
  in the command zone may be cast" becomes "any nonland card the player may be permitted
  to cast passes the permission check"): **(a) equivalent**, not an engine bug. Every
  caller (casting from outside the hand in `permitted_cast_options`, and the keywords'
  own cast options: evoke, dash, morph, disguise, prototype, ...) only reaches the check
  for a card in `permitted_cards`, and for those the check is redundant: when an
  effect's permission may cover the card, `cast_options` rebuilds the ways to cast it from
  the card's own permissions plus `permissions::attach`, which keeps a way only if
  `permissions::allowing` finds a permission for the characteristics it would have
  (CR 601.3e). Without such a permission the only cards outside the hand in
  `permitted_cards` are castable commanders and prepared copies, which pass the check
  either way. Casting a graveyard or library card with no permission is refused before
  that (it isn't in `permitted_cards`), so the mutant can't let one through.
- `casting.rs:884:61: replace && with || in Game::can_begin_cast` ("X can't be 0" with
  an alternative cost that has X in its other parts only): **(b) missing test**. The
  mutant made such a spell uncastable for that cost. Light Up the Night (the one real card
  with that shape) isn't supported yet, so the test compiles the same shape from oracle
  text: `tests/cr/r107_003a_alternative_cost_with_x_in_another_part.rs` ("Flashback—{R},
  Pay X life." is offered as a legal action and cast with X = 2).
- `casting.rs:957:21: replace && with || in Game::flash_permitted` (a "next spell" effect
  that doesn't give flash still gave it when its filter matched): **(b) missing test**.
  Killed by `tests/cr/r601_003_next_spell_effect_without_flash.rs` (after Insist, Grizzly
  Bears can't be cast while Lightning Bolt is on the stack).
- `casting.rs:2142:21: replace + with - in Game::can_activate` (the bound for the search
  for a value of X that satisfies an activated ability's condition subtracts the source's
  loyalty counters instead of adding them): **(b) missing test**. For a planeswalker's {X}
  ability with "X can't be 0" and less mana than loyalty the subtraction underflows (a
  panic). Killed by `tests/cr/r602_002b_x_cant_be_zero_ability_of_a_planeswalker.rs` (a
  planeswalker compiled from oracle text, three loyalty, one Island).
- `casting.rs:2309:24: replace * with + in Game::ability_total_cost_and_x` (the generic
  mana {X} stands for): **(b) missing test**. "Spend only black mana on X" then covered
  part of a cost increase too. Killed by
  `tests/cr/r107_003_x_spend_restriction_with_cost_increase.rs` (Crypt Rats with X = 1
  under Suppression Field, paid with {B}{R}{R}).
- `casting.rs:2713:51: replace && with || in Game::any_color_mana`: **(a) equivalent
  (dead path)**. The arm is for `SpendAsAnyColor` applying to "this spell"; no compiled
  card produces it (the patterns in `spend_mana_as_though.rs` and
  `r613_abilities_of_objects.rs` make only `Spells` and `Abilities`; the cards that say "to
  cast this spell" are digital-only conjured cards, out of scope).
- `casting.rs:2960:43: delete - in Game::cost_part_payable` (a "−N" loyalty cost counted as
  payable with less than N loyalty): **(b) missing test**. The cost still couldn't be
  paid, but the ability was offered as a legal action. Killed by
  `tests/cr/r606_006_negative_loyalty_cost_isnt_offered.rs` (Liliana of the Veil with
  three loyalty: +1 and −2 offered, −6 not).
- `casting.rs:3663:41: replace && with || in Game::pay_cost_part` (the cards offered to
  pay a reveal-from-hand cost included cards without the cost's quality): **(b) missing
  test**. Killed by `tests/cr/r118_003_reveal_cost_cards_must_match.rs` (Martyr of
  Spores with X = 1: P0's answer naming Shock doesn't pay "reveal X green cards"; Llanowar
  Elves is revealed).
- `casting.rs:3903:9: delete match arm CostPart::Loyalty(_) in cost_part_has_x`: **(a)
  equivalent**. The arm returns `false`, as the catch-all arm does.

### combat.rs

Run 2026-10-21, 88 of 876 mutants (round-robin 0/10), 3 hours (the unmutated suite now
takes ~175 s). Tests for the (b) survivors were checked to fail with their mutant applied
to the worktree and to pass without it.

- `combat.rs:136:9: replace CombatState::attacked_alone -> bool with false`: **(b)
  missing test** (first triaged as dead code). No engine code calls it (exalted and
  "attacks alone" triggers use `TriggerCond::AttacksAlone` on the declaration event), but
  it's public API that `tests/cr/r506_combat_phase.rs` (`attacks_alone_and_attacking_alone`)
  called only to check that it's false, which the mutant satisfies. Killed by the
  assertions added there in review (Rogue Kavu declared alone attacked alone, the Bears
  didn't).
- `combat.rs:314:34: replace match guard self.obj(o).is(CardType::Battle) with false in
  Game::can_attack_target`: **(b) missing test**. An attack on a battle wasn't treated as
  an attack on its protector, so "~ can't attack unless defending player controls an
  Island" didn't stop it. Killed by
  `tests/cr/r508_005_defending_player_condition_attacking_a_battle.rs` (Sea Monster and
  P0's Invasion of Segovia protected by P1).
- `combat.rs:645:12: delete ! in attacking_players`: **(a) equivalent**. The combat state
  made at the beginning of combat always lists the attacking players (the active player,
  plus teammates with shared team turns), so the fallback for an empty list, which the
  mutant returns instead, is only reached by a combat state created by declaring attackers
  without a beginning of combat step, which the turn structure never does.
- `combat.rs:1073:14: replace > with == in best_attack` and `combat.rs:1808:14: replace >
  with == in best_blocks` (when there are too many possible declarations to search, more
  than 100,000, the greedy declaration that obeys the requirements is never kept): **(b)
  missing tests**. Declaring no attackers (or blockers) was then accepted against
  seventeen "attacks/blocks each combat if able" requirements. Killed by
  `tests/cr/r508_001d_509_001c_requirements_with_many_creatures.rs` (Grand Melee with
  seventeen Grizzly Bears attacking, and blocking).
- `combat.rs:1370:9: replace || with && in make_attacking` (a creature controlled by a
  player who isn't attacking could be made an attacking creature, CR 506.3b): **(b) not
  killed**. The only caller is Tahngarth, First Mate, which first gives control of it to
  the attacking player; no card makes a creature of a non-attacking player attacking.
- `combat.rs:1764:59: replace + with * in best_blocks` (the size of the search for the
  best block declaration counted without the "doesn't block" choice): **(a) equivalent**.
  It only makes the exhaustive search run where the greedy one would have; the exhaustive
  search finds a declaration obeying at least as many requirements, and both are only used
  to judge the declaration a player made.
- `combat.rs:2429:31: replace + with * in TrampleShape::valid` (for trample over
  planeswalkers, damage to the planeswalker's controller checked against the damage to the
  planeswalker instead): **(b) missing test**. An assignment of nothing to the planeswalker
  and the rest to its controller was accepted. Killed by
  `tests/keywords/k702_019c_trample_over_planeswalkers_skipping_the_planeswalker.rs`
  (Thrasta attacking Jace Beleren, blocked by Hill Giant, assignment 3/0/4).
- `combat.rs:2471:17: replace && with || in divide_freely` (an answer dividing a
  creature's damage among banding blockers was accepted with the right total but too few
  amounts): **(b) missing test**. Killed by
  `tests/keywords/k702_022j_banding_assignment_answers.rs` (Hill Giant blocked by
  Benalish Hero and Grizzly Bears; P1's answer `[3]` gets the default, both die).
- `combat.rs:2863:9: delete match arm 1 in block_attacker_of_choice`: **(a) equivalent**.
  With one attacking creature to choose from, the player is asked to choose it, and any
  answer other than that creature gets it anyway; only the pointless question differs.
- `combat.rs:3054:44: replace || with && in combat_timing_ok` ("after combat" was never
  reached): **(b) missing test**. Killed by `tests/cr/r506_008d_cast_only_after_combat.rs`
  (Glyph of Reincarnation can't be cast in the precombat main phase and can in the
  postcombat main phase).
- `combat.rs:3188:49: replace == with != in combat_trigger_matches` (the attackers
  recorded by "whenever [a player or permanent] is attacked" are those attacking something
  else): **(b) not killed**. No compiled card reads those attackers: the Curses of
  Commander 2017 find "each opponent attacking that player" from the combat itself
  (`kw/attacking_that_player.rs`), and "whenever one or more creatures attack you" cards
  compile to other triggers.
- `combat.rs:3245:29: replace && with || in combat_trigger_matches` ("whenever [a player]
  attacks [another player]" triggered when either player matched): **(b) missing test**.
  Killed by `tests/cr/r508_003e_player_attacks_you_trigger.rs` (Jolene, the Plunder Queen:
  only an attack on one of its controller's opponents makes a Treasure; the file also
  covers Emberwilde Captain, which compiles to a different trigger).

### zones.rs (2026-11-12)

First run, during the `engine-audit-1/zones-lki` audit, against the implementer's first
commit `d5a6c7b` (its tests then: the six phasing fixes' tests; `zones.rs` itself hasn't
changed since, so the line numbers are today's): 29 of 288 mutants (round-robin 0/10), 2
hours. 19 caught, 6 missed, 1 timeout, 3 unviable, kill rate **76.9%** (20/26). Every
sampled mutant was reached. Two survivors are killable and were killed by tests written in
the review, each checked by applying the mutant to the worktree by hand (the `cr` binary
then fails in that test alone; no `RERUN` yet): **84.6%** (22/26) with them. The other four
are equivalent.

- `zones.rs:164:26: replace || with && in own_move_replacements` (a moving object's own
  zone-change replacement abilities aren't looked at for a move to a hidden zone, nor for a
  face-down move): **(a) equivalent with today's cards**. The mutant also collects them for
  a face-up move into a library or hand, and for a face-down move of an object that isn't
  face down yet (a card manifested from a library). The function only returns
  `ZoneChange` replacements about the object itself: "If ~ would be put into a graveyard
  from anywhere", "If ~ would die" and a granted "If this permanent would leave the
  battlefield, exile it instead". None matches a move into a hand or library from a hidden
  zone, a permanent's are already collected with the battlefield's static abilities (and
  deduplicated), and no face-down move goes to a graveyard. The "If ~ would enter, ...
  instead" ones (Mox Diamond, Lotus Vale) are `EntersBattlefield` replacements, which the
  hypothetical entry hides for a face-down permanent. The review's
  `a_manifested_card_enters_without_its_own_enters_replacement`
  (`tests/cr/r708_003_audit_face_down_entry.rs`: Soul Summons manifests Mox Diamond, which
  doesn't ask for a land or go to the graveyard; cast face up, it goes to the graveyard)
  passes with the mutant; it pins that hiding instead (it fails, with
  `r708_face_down::permanents_put_onto_the_battlefield_face_down_have_no_enters_abilities`,
  when `with_hypothetical_entry` doesn't turn the card face down).
- `zones.rs:335:36: replace && with || in record_cost_moved` (the cards an action in the
  cost exiled, `COST_EXILED`): **(a) equivalent with today's cards**. The mutant adds every
  other live object the cost used (a creature it tapped, a card it revealed) and dead
  objects last seen in exile. Only an ability whose cost has an exile part reads
  `COST_EXILED` ("the exiled card"), and no such cost in the pool also taps, reveals or
  uses a permanent or card that stays where it is, or moves a card out of exile.
- `zones.rs:922:76: replace == with != in update_revealed_tops` (a top card revealed again
  became a new object, CR 401.6: the entries of players who may look at that library's top
  card follow it): **(a) equivalent in practice**. `looked_top_by` is rebuilt from the
  effects at the start of every call, and the function runs on every recompute; the card
  that became a new object is revealed, so everyone sees it anyway. Until the next
  recompute the mutant leaves a stale entry for the old object (dead, so never visible) and
  points a viewer's entries for other players' top cards at the revealed one.
- `zones.rs:1073:10: replace < with > in order_simultaneous_stack_objects` and
  `zones.rs:1092:28: replace - with / in order_simultaneous_stack_objects` (CR 405.3, the
  copies of "each other player copies that spell"): **(b) missing test**. The first returns
  early whenever anything is below the new objects (always: the copied spell is), so a player
  with more than one copy doesn't order them; the second truncates the stack to `n / k`
  objects before putting the copies back, which loses objects below once there are enough of
  them (here, with the resolving trigger still on the stack, five below two copies).
  Killed by `a_player_orders_their_simultaneous_copies_above_the_rest_of_the_stack`
  (`tests/cr/r405_003_audit_simultaneous_copies.rs`: three Prodigal Pyromancer pings below
  Lightning Bolt; Hive Mind and Twinning Staff give P0 two copies, which P0 orders second
  copy lowest): with the first the copies keep their creation order, with the second the
  stack has 5 objects instead of 6 (the Bolt is gone).
- `zones.rs:1169:40: replace && with || in face_down_exiled` (pruning the piles of
  face-down exiled cards, CR 406.4): **(a) equivalent**. The mutant keeps the entries of
  objects that are no longer face down in exile. Pile numbers come from a counter, and a
  pile is looked up only for a face-down exiled card that can't be looked at, whose own
  entry both versions keep; the extra entries (dead objects, a card turned face up in exile)
  are never looked up.
- The timeout, `zones.rs:99:5: replace contradictory_moves -> Vec<MoveEv> with vec![]`,
  drops every batch of zone moves (the function filters all of them, not only those a
  state-based action contradicts), so a state-based action that should move an object
  repeats forever: a detection.

## Status (2026-10-21)

Done. All 15 core files are sampled (551 of 5,281 mutants, 520 viable): 427 killed
before the new tests (**82.1%**), 459 after (**88.3%**), counting the first run's
survivors that the re-run found caught (and `combat.rs:136`, killed by a test added in
review and checked by hand). The 61 survivors left are each triaged above:
equivalent (a), or behavior no card in the pool reaches yet (b, "not killed", with what a
test would need). One engine bug was found and fixed (multi-player search moves,
simultaneous.rs). Re-running a file later: `scripts/mutants.sh <stem>` for a new sample,
`RERUN=1 scripts/mutants.sh <stem>` for the survivors.

2026-11-10: `layers.rs` was re-sampled after the `engine-audit-1/layers` tests (66 tests after
the review, see "layers.rs, second run" above): 53 of 53 sampled mutants tested, 45 killed and 2
timeouts (**88.7%**), 6 equivalent survivors.

2026-11-11: `triggers.rs` was re-sampled after the `engine-audit-1/triggers` tests (see
"triggers.rs, second run" above): 17 of 55 sampled mutants reached when the audit landed, 14
killed (**82.4%**), 3 equivalent survivors; the other 38 remain to be tested.

2026-11-12: `zones.rs` was sampled for the first time, during the `engine-audit-1/zones-lki`
audit (see "zones.rs" above): 29 of 29 sampled mutants tested, 19 killed and 1 timeout
(**76.9%**), 6 survivors: 2 killed by review tests (**84.6%**), 4 equivalent.

## Second round, Nov 2026

The `mutation-2` item (`docs/agents/items/mutation-2.md`): full runs (every mutant, `FULL=1`
in `scripts/mutants.sh`) of the weakest core files, then fresh 1-in-10 samples of the rest.
Kill rate as above: (caught + timeout) / (caught + missed + timeout).

| File | Mutants | Caught | Missed | Timeout | Unviable | Kill rate | After new tests |
|---|---|---|---|---|---|---|---|
| simultaneous.rs (full run) | 279 | 191 | 75 | 0 | 13 | 71.8% (191/266) | 98.1% (261/266): the 5 survivors not killed are equivalent (one, `1117:14`, in code the fixes removed) |
| permissions.rs (full run) | 238 | 153 | 74 | 0 | 11 | 67.4% (153/227) | 81.9% (186/227): the 41 survivors not killed are equivalent (three, `514:17`–`516:17`, only since the `attach` fix) |
| trigger_timing.rs (full run) | 35 | 30 | 4 | 0 | 1 | 88.2% (30/34) | 91.2% (31/34): the 3 survivors not killed are equivalent (`123:13` since the L1 fix) |
| triggers.rs, half 1 (mutants 1–288 of 576) | 288 | 228 | 53 | 1 | 6 | 81.2% (229/282) | 88.3% (249/282): the 33 survivors not killed are equivalent (`361:24` since the C1 fix; `1245:25`, classified (b) in the triage, was equivalent all along) |
| triggers.rs, half 2 (mutants 299–586 of 586, and ten of half 1's region never tested) | 298 | 216 | 76 | 2 | 4 | 74.1% (218/294) | 86.4% (254/294): of the 40 survivors not killed, 38 are equivalent (two only since the fixes), 1 (`1706:25`) shows a limit left latent (M4: Cryoshatter) and 1 is gone with code a fix removed (87.8%, 258/294, counting the four engine problems among them as killed) |
| replacement.rs (full run) | 536 | 404 | 112 | 2 | 18 | 78.4% (406/518) | 88.2% (457/518): of the 61 survivors not killed, 55 are equivalent and 6 are gone with code the fixes removed (89.2%, 462/518, counting the five engine problems among them as killed, as for simultaneous.rs) |
| mana.rs (fresh sample, shard 1/10) | 26 of 256 | 19 | 5 | 0 | 2 | 79.2% (19/24) | 79.2% (19/24): the 3 survivors re-run are equivalent, 2 are gone with code the fix removed (83.3%, 20/24, counting the engine problem among them as killed, as for simultaneous.rs) |
| sba.rs (fresh sample, shard 1/10) | 17 of 168 | 16 | 1 | 0 | 0 | 94.1% (16/17) | 94.1% (16/17): the survivor re-run is equivalent |
| turn.rs (fresh sample, shard 1/10) | 27 of 266 | 23 | 3 | 0 | 1 | 88.5% (23/26) | 100% (26/26): the 3 survivors caught by the re-run |
| eval.rs (fresh sample, shard 1/10) | 40 of 400 | 33 | 5 | 0 | 2 | 86.8% (33/38) | 92.1% (35/38): 2 survivors caught by the re-run, the 3 left equivalent |
| stack.rs (fresh sample, shard 1/10) | 45 of 445 | 39 | 6 | 0 | 0 | 86.7% (39/45) | 91.1% (41/45): 2 survivors caught by the re-run, the 3 left equivalent, 1 gone with code the fix removed (93.3%, 42/45, counting the engine problem as killed) |
| actions.rs (fresh sample, shard 1/10) | 47 of 464 | 34 | 8 | 2 | 3 | 81.8% (36/44) | 86.4% (38/44): 2 survivors caught by the re-run (one, `644:76`, after the engine fix), the 6 left equivalent |
| layers.rs (fresh sample, shard 1/10) | 54 of 540 | 45 | 4 | 0 | 5 | 91.8% (45/49) | 93.9% (46/49): 1 survivor caught by the re-run, the 2 left equivalent, 1 gone with the dead code it was in (95.9%, 47/49, counting that one as killed) |
| resolve.rs (fresh sample, shard 1/10) | 52 of 516 | 37 | 11 | 0 | 4 | 77.1% (37/48) | 93.8% (45/48): 8 survivors caught by the re-run, the 3 left equivalent |
| casting.rs (fresh sample, shard 1/10) | 114 of 1141 | 86 | 22 | 0 | 6 | 79.6% (86/108) | 87.0% (94/108): 7 survivors caught by the re-run, 1 (`2166:25`) killed by the review's test once its engine fix R1 made it killable, the 14 left equivalent |
| combat.rs (fresh sample, shard 1/10) | 127 of 1,270 | 104 | 15 | 2 | 6 | 87.6% (106/121) | 98.3% (119/121): 11 survivors caught by the re-run, 2 more (`1536:34`, `2386:32`, triaged equivalent) by the review's tests, the 2 left equivalent |
| multiplayer/range.rs (fresh sample, shard 1/10) | 15 of 148 | 13 | 2 | 0 | 0 | 86.7% (13/15) | 93.3% (14/15): 1 survivor caught by the re-run, the 1 left equivalent |

Overall, the five full runs and eleven fresh samples (seventeen rows, triggers.rs in two halves):
77.9% (1,680/2,156) before, 89.6% (1,931/2,156) after the new tests and fixes (counting only
the survivors re-runs or the reviews' tests caught; with the engine problems among the
survivors counted as killed, as the rows above note, a few more). Every survivor left is
classified equivalent, except the triggers.rs half-2 survivor `1706:25`, which shows the latent
M4 (the conservative limits listed in docs/agents/engine-gaps.md, "Handed over by
register-sweep-5", 1., which no pool card shows; Cryoshatter's case, which `1706:25` first
showed, was fixed by item triggers-fixes on Dec 4: corrected by the review of register-sweep-7),
and the survivors gone with code fixes removed. Files under 90% after:
permissions.rs (81.9%), triggers.rs (88.3%, 86.4%), replacement.rs (88.2%), mana.rs (79.2%),
actions.rs (86.4%) and casting.rs (87.0%), every remaining survivor of which is equivalent but
triggers.rs half 2's `1706:25` (as `finish-line-plan.md`'s C5 notes, a file with that many
equivalent survivors can't reach 90%).

### simultaneous.rs (full run)

A full run (`FULL=1 scripts/mutants.sh simultaneous`) of the file at `e08e631`: all 279
mutants. The machine restarted after 87 of them, and the run was resumed with `FULL=1
RESUME=1` (which skips the mutants already tested and merges the results). About five
minutes per mutant (an incremental build, then the ~290 s `mtg-engine` suite), about 16 hours
in all. 191 caught, 75 missed, 0 timeouts, 13 unviable: kill rate **71.8%** (191/266).

The 75 survivors were classified from the code in six batches, which proposed tests T1–T37
and found ten engine problems (C1–C10, and the `any_player_may_have_damage` bug) and seven
latent ones (L1–L7). Every test was checked by hand to fail with its mutant applied to the
source (before the engine fixes) and to pass without it. Then the engine was fixed (commit
`cad08da`, with the tests) and the 75 survivors were re-run (`RERUN=1 scripts/mutants.sh
simultaneous`, about 3.5 hours): the 75 names matched 70 distinct mutants of the file at
`cad08da` (see "Gone with the fixes" for the five that two survivors shared), 64 caught and
6 missed. Two of the six were killable after all: the fixes' "search the same library
again" check had made the T24 search row blind to them (`764:17`, the re-run's `773:17`,
and `1086:14` → `true`, the re-run's `1099:14`); a test added for them
(`each_player_searches_once_for_each_opponent`, below) and a second re-run
(`RERUN=1 ONLY=...`, commit `e4adbed`) caught both. Final: **66 caught, 4 missed** (all
four equivalent). Of the seven survivors whose code the fixes removed, six were engine
problems the fixes replaced (counted as killed) and `1117:14` was equivalent in the run, so
the kill rate after the new tests is **98.1%** (261/266: 191 + 64 + 6), with 5 equivalent
survivors.

Line numbers below are the run's (`e08e631`); the fixes moved the code by 4 to 80 lines.

**Survivors killed by new tests (b)** (test file in brackets; the real-card ones first):

- `149:31` `||`→`&&` in `run` (keep performing the body's instructions after the game ended):
  a planned instruction is performed after a win. T3, `a_win_while_each_player_draws_ends_the_game_before_anyone_sacrifices` (`tests/cr/r104_001_game_ends_during_each_player.rs`). Overturns October's (a) for `100:31`.
- `314:17`, `315:17` `&&`→`||` in `records_decision` (every "if" a choice): Kwain's draws and life gains interleave, Borderland Explorer's searches stop being simultaneous. `kwain_every_player_draws_before_any_player_gains_life` (`tests/cards/followups_each_player.rs`), `borderland_explorer_players_discard_then_search_together` (`tests/rulings/r_s33_each_player_searches.rs`, which also cites Borderland Explorer's ruling), `a_decision_made_with_an_action_is_an_instruction_everyone_performs_first`. Overturns October's `249:17`.
- `346:9`, `349:9` (delete `Sel::Choose`/`Sel::Union` in `choosers`), `356:5` (`chosen_by` → `true`), `1441:24` (`&&`→`||` in `record_choice`): Highcliff Felidar's choices for each opponent recorded as the opponents' (CR 101.4b). `highcliff_felidar_no_opponent_is_recorded_as_choosing` (`tests/rulings/r_p138_apnap_choices.rs`); `345:5` (`choosers` → `()`), `346:9` and `356:5` also by the three tests of `tests/cr/r608_002f_one_player_chooses_for_each.rs`.
- `762:9` (delete the `Search` arm of `plannable`), `763:56`, `1086:14` (guard → `false`), `1090:17`, `1090:28`, `1091:17` (the "shuffle and put on top" test): opponents' searches performed in turn. `old_growth_dryads_opponents_search_then_shuffle_in_turn_order`, `borderland_explorer_players_discard_then_search_together` (`r_s33`), `boldwyr_heavyweights_a_clone_one_opponent_finds_cant_copy_what_another_finds` (`tests/cr/r701_023i_each_player_searches_then_cards_move.rs`, Clone's ruling). Overturns October's (a) for `766:17`.
- `803:55` `&&`→`||` in `choice_cost_candidates` (a creature that can't be sacrificed offered to pay "unless that player sacrifices a creature"): `acererak_the_equipped_creature_cant_pay_for_the_zombie` (`r_p138_apnap_choices.rs`, Assault Suit's ruling).
- `1037:49` `&&`→`||` (a planned discard ignores its filter): `flux_each_player_discards_the_cards_they_chose` (`tests/rulings/gap_simultaneity.rs`, Flux's ruling).
- `1175:55` (other players' life payments count against yours): `killing_wave_another_players_payment_doesnt_count_against_yours` (`tests/rulings/r_p137_resolution.rs`, Killing Wave's ruling).
- `1414:17`, `1414:63` (`>=`), `1423:5` (→ `1`), `1426:14` (guard → `false`): one action with what records it counted as a process, each player's part its own event. `browbeat_damage_to_every_player_who_takes_it_is_one_event` (`tests/cards/grant_targets.rs`: Master of Barbs triggers once), and `an_action_then_a_permission_and_what_records_it_is_one_action` (hand-built, `tests/cr/r608_002f_individual_processes.rs`), which also kills `1424:9` and `1425:9` (delete the `Seq` / `GrantPlayPermission` arms of `process_steps`).
- `1514:16` delete `!` (Opposition Agent never applies to a planned search): `an_opponents_cards_found_in_an_each_player_search_are_exiled` (`tests/cards/m_opposition_agent.rs`, Natural Balance).
- `1701:21`, `1702:64` (each part's "damage dealt this way" includes the others'): `spiteful_repossession_counts_each_opponents_damage_once` (`tests/cards/referents_this_way.rs`).
- `148:22` `-=`→`+=`, `/=` (`batch_hold` never released): `valgavoths_onslaught_manifests_one_at_a_time_after_an_each_player_spell` (`tests/rulings/r_p218_manifest.rs`, after Exhume).
- Hand-built bodies (no card in the pool reaches them), in `tests/cr/`:
  `r608_002e_each_player_instruction_parts.rs`: `139:14` (`==`, `<`: no trigger check between instructions; Archfiend of Ifnir sees the discards before it's sacrificed), `168:27` ("create a Treasure and a Clue" split; Ingenious Artillerist triggers once), `266:13`, `271:13` (a running count over coin flips / "may" not shared), `520:38`, `611:13` ("the life lost this way");
  `r101_004_each_player_simultaneous.rs`: `180:31` (`true`, `false`), `310:9`, `313:37`, `314:49`, `315:20`, `315:43`, `317:9`, `319:57`, `319:17`, `330:9` (how choices, records and recorded decisions are split into instructions; CR 101.4, 101.4c, 608.2e);
  `r608_002f_one_player_chooses_for_each.rs`: `928:38`, `953:14`, `984:46`, `1002:53`, `1026:14`, `1086:14` (`true`), `1052:54`, `1204:50`, `1204:74`, `764:17`, `345:5` (after the fixes, `764:17` and `1086:14` → `true` only by `each_player_searches_once_for_each_opponent`: "for each opponent, each player searches ...") ("for each opponent, you [act on an object you choose]" planned: the same object chosen twice, choices recorded as the opponents', damage counted twice; register `choices-for-each-player-made-in-turn`, provisional); `r701_023h_one_search_for_each_object.rs` also kills `764:17`;
  `r608_002f_planned_actions.rs`: `994:65` ("sacrifice ~" by a player who doesn't control it), `1100:17` ("if they do" after a planned search), `948:38` (CR 607.2c link);
  `r608_002f_individual_processes.rs`: `1374:23` (a step before every part after a process: the other players' single actions split; register `mixed-each-player-instruction`, provisional), `1725:36` (`==`, `<`), `1725:40`, `1725:43` ("players dealt damage this way");
  `r608_each_player_control.rs`: `each_chooser_knows_the_earlier_players_choices_of_what_to_gain_control_of` (`345:5`'s control record, CR 101.4b).

**Engine bugs (c)**, each fixed generally, with a regression test that fails before the fix:

- `any_player_may_have_damage` (Browbeat, Book Burning, Breaking Point, Vexing Devil; CR
  101.4, Vexing Devil's ruling "If any of them do, you sacrifice Vexing Devil."): the note
  that a player took the damage was each player's own, so an earlier player's choice was lost
  when the last one declined (Browbeat's target still drew; Vexing Devil wasn't sacrificed).
  The note now reads the flag it sets, so it is shared. `any_player_may_have_damage_an_earlier_players_choice_counts` (`tests/cards/grant_targets.rs`).
- C10 (the same cards; CR 101.4, 120.3f, 608.2f): each accepting player's damage was dealt
  in its own `deal_damage_batch`, so a source with lifelink gained life once per player.
  `plan` now plans a part that is one action and what records it as that action (`Plan::Then`),
  so the damage is dealt at once. `vexing_devil_with_lifelink_dealing_damage_to_two_opponents_is_one_life_gain` (Whip of Erebos, Ajani's Pridemate).
- C1 (`729:62`, `1233:14`; Parallel Evolution; CR 608.2f, 614.12, Squad Captain's ruling):
  token copies of objects nobody chooses were created one player at a time. Every token copy
  is now planned and created together; a copy choice is recorded under its real chooser.
  `parallel_evolution_creates_all_its_copies_at_the_same_time` (`tests/rulings/r_p200_creatures.rs`).
- C5 (outside this file, `resolve.rs`; Clone Legion, Doppelgang, Hate Mirage; Clone Legion's
  ruling "The token creatures all enter the battlefield at the same time."): each source's
  token copies were created in a separate event. `clone_legion_creates_all_its_copies_at_the_same_time`.
- C2, C3, C6 (`705:33` and `919:47`, `700:41`, `882:45`; no compiled card; CR 101.4,
  608.2e): "choose one", an "if" and "[that player] may" were settled player by player
  (after the earlier players had acted) when the action after them couldn't be planned or a
  choice came before them. They are now always plannable (their actions still fall back to
  being performed in turn). `each_player_chooses_one_before_anyone_creates_a_token`,
  `conditions_are_settled_for_every_player_before_anyone_sacrifices`,
  `each_controllers_you_may_is_asked_before_any_of_them_acts` (`r101_004_each_player_simultaneous.rs`).
- C4 (`764:17`; Krenko's Buzzcrusher, From the Ashes, Wave of Vitriol; CR 701.23i, 608.2f):
  the controllers of the destroyed lands searched, put the land onto the battlefield and
  shuffled one after another. Searches of object frames are now planned when they have one
  searcher, and a planned search reads "their library" (and looks for the cards) as the
  searcher, as `Game::exec` does. A player who searches the same library again in the
  instruction (two of their lands destroyed) continues the same search, one search for all
  those cards (CR 701.23h): a card found for one land isn't offered for the next, the cards
  found move together and the library is shuffled once (the review's version; see
  "Review"). `krenkos_buzzcrusher_the_controllers_search_then_shuffle_in_turn_order`,
  `a_player_searching_once_for_each_of_two_objects_finds_two_cards`,
  `searching_for_each_of_two_objects_then_shuffling_is_one_search_and_one_shuffle`.
- C8 (Identity Thief, Ugin's Labyrinth, Spell Queller's family; CR 607.2a, 400.7): "return the
  exiled card" read every object linked to the source in any zone, including the creature an
  earlier end step returned (linked as put onto the battlefield with it). It reads only cards
  still in exile now. `identity_thief_returns_only_the_card_it_exiled` (`tests/rulings/r_p024_misc.rs`).
- C9 (Old-Growth Dryads, Boldwyr Heavyweights, Tempt with Discovery, Hired Giant; Stranglehold's
  ruling "your opponents can’t choose to search, so they won’t shuffle"): an opponent who
  can't search was offered the search and then shuffled. The opt-in of "each opponent may
  search ..." is now offered only to a player who can search.
  `old_growth_dryads_an_opponent_who_cant_search_isnt_offered_it_and_doesnt_shuffle`.
- L5 (latent, but cheap; CR 614.6): a planned move onto the battlefield that a replacement sent
  elsewhere (Containment Priest) still counted as done ("if they do", "it").
  `a_card_put_into_exile_instead_of_onto_the_battlefield_wasnt_returned`. (**The "if they do" half was
  reversed on Dec 23**, work item user-decisions-dec23-a: CR 118.12, register
  `if-you-do-holds-though-the-action-was-replaced`; the test is now
  `a_card_put_into_exile_instead_of_onto_the_battlefield_was_still_returned`. "It" still refers only to what
  arrived.)

**Not engine bugs, or not fixed:**

- C7 (a design question): instructions whose choices someone other than the frame's player
  makes are performed for each frame in turn. Kept, register
  `choices-for-each-player-made-in-turn` (provisional).
- L1, L2 (`Frames::finish`): a part's "that many" is detected by a change of value, so a part
  setting it to the value it had drops out of the total, and with no part setting it the total
  is the stale number from before. No compiled card has a number-setting instruction before a
  conditional each-player life change. Not fixed (needs a "number was set" flag in `Ctx`).
  Fixed by gaps-fixes-5 (Dec 4): `Ctx::prev_value_set`, so a part that sets the number to the
  value it had counts (L1), as does every part doing so (L2's stale total). With no part
  setting it at all (every part's condition failed), the number from before stays, as after
  an `Effect::If` whose condition didn't hold: left as it is (engine-gaps.md, gaps-fixes-5).
- L3: two parts planning the same (source, recipient) damage each count both events (no card).
  Fixed by gaps-fixes-5 (Dec 4): the damage of the (merged) event is shared out among the
  parts, and a shared recipient's excess damage counts once (`claim_damage`; register
  `each-player-shared-damage-counted-once`).
- L4: the planned `Exile` skips some checks `Game::exec`'s `Exile` makes (the "can't cause you
  to exile" restriction, `found_after_move`, the face-down `looked_then_exiled`,
  `note_source_moved`, `set_dug`); no card reaches it.
- L6: in an instruction mixing processes and single actions, the first process's events share
  the single actions' batch (no card).
- L7: "dealt damage this way" isn't combined across the players after an each-player damage
  instruction, and a part's "excess damage" counts every part's (no card reads them).
- The other `Sel::Linked` readers without an exile filter (`r700_exiled_piles`,
  `gains_suspend(Sel::Linked)`) were left as they are (C8's note).

**Equivalent (a)**, still missed by the re-run:

- `139:14` `>`→`>=` in `run`: the extra boundary before the first instruction sees nothing new
  (`Game::exec` has just flushed; the state triggers were checked).
- `973:25` (delete `link` from the planned exile's `EtbInfo`): `move_objects` reads it as
  `unwrap_or(current_link)`, and `current_link == ctx.link` there.
- `1533:19` (guard `!found.is_empty()` → `true`): an empty search adds no move and its
  `enter`/`leave` pair writes back what it read.
- `1725:36` `>`→`>=`: no `Event::Damage` has amount 0 (CR 120.8).

**Gone with the fixes**: `700:41`, `705:33`, `729:62` (the `plannable` arms are now `true`),
`882:45`, `919:47`, `1117:14` (equivalent in the run, so counted as (a): `plannable(GainControl)`
was always true), `1233:14` (the guards are gone). The re-run script matches each survivor to
the most similar mutant of the file at `cad08da`; for these seven it found only unrelated ones (diff similarity
0.0–0.44: `700:41`, `705:33` → `755:17`, `729:62` → `752:59`, `882:45` → `1015:53`, `919:47` →
`941:38`, `1117:14` → `966:14`, `1233:14` → `1099:14`), so their re-run lines are those
mutants', not theirs. The new code (`Plan::Then`, the continued search, the `process_steps`
"if" arm, the shuffles of `perform_plans`) hasn't had its own mutants run; a later full run
of the file would.

**Review.** Every engine fix's regression test was checked again to fail with its fix
reverted (`any_player_may_have_damage`, C1, C2/C3/C6, C4, C5, C8, C9, C10, L5), and
`browbeat_damage_to_every_player_who_takes_it_is_one_event` turned out to pin the process
classification (`1414:17` and the rest), not C10, which `vexing_devil_with_lifelink_...`
pins. Changes:

- The merge with upstream's `per_object_order` (the order of one player's objects chosen
  as the instruction resolves, CR 608.2f): `choose_next_object` rotates the frames, plans and
  outcomes of a group, and now each part's `Plan::Then` records with them, so they stay with
  their part (`what_records_a_planned_part_stays_with_it_when_the_objects_are_reordered`,
  `tests/cr/r608_002f_individual_processes.rs`, hand-built: without the rotation a land's
  part ran the Bears' record).
- C4's repeated search: the implementer had a player's second search of the same library
  wait until the first one's cards had moved; with "then shuffle" after each search that's a
  new search after the shuffle, so two searches and two shuffles, against CR 701.23h ("The
  player searches that library only once"). It now continues the same search
  (`library::search_excluding`: the cards found for the earlier parts can't be found again),
  all the found cards move together and the library is shuffled once
  (`searching_for_each_of_two_objects_then_shuffling_is_one_search_and_one_shuffle`, which
  fails with the implementer's version: two searches, two shuffles).
- The register entry `choices-for-each-player-made-in-turn` names its exceptions ("choose
  one", conditions and "[that player]", token copies, searches), quotes 701.23h, and names
  the compiled cards its search part affects (From the Ashes, Wave of Vitriol, Krenko's
  Buzzcrusher); the item had "no compiled card".
- Tests: Old-Growth Dryads with Stranglehold cited 701.23a and 118.12b, but the card has
  no "if they do" clause: now 101.2 and 608.2d (a player can't choose to search when they
  can't); the Krenko's Buzzcrusher test quoted its lands as targets (they aren't).
- `1117:14` (equivalent in the run, code removed) counted as equivalent, not killed: 98.1%.

### permissions.rs (full run)

A full run (`FULL=1 scripts/mutants.sh permissions`) of the file at `43fcf29`: all 238
mutants. The run was stopped by the 2-hour session limit several times and resumed each time
with `FULL=1 RESUME=1 REV=43fcf29` (this worktree's own `RESUME`, `9c8dd49`–`cb69cb6`, which
skips the mutants already tested through `--iterate`, with `REV` naming the measured commit;
the merge took the simultaneous.rs run's version of the script, whose `RESUME` skips them too
but has no `REV`). About 3.5 minutes per mutant. 153 caught, 74 missed, 0 timeouts, 11 unviable: kill rate **67.4%**
(153/227).

The 74 survivors were classified from the code in eight batches, written while the run went
on: 32 killable (b), 39 equivalent (a), and three (`514:17`, `515:17`, `516:17`) that only
drop a way the engine offered wrongly (c). The triage found three engine bugs, at `196:32`,
`514:17` and `969:45`. The tests were committed with their batches (`f67b79f`–`ccf8cb7`,
unbuilt until the run ended); once it had ended the engine was fixed (`c83fe93`: fixes 1 and
2 and the register entry `own-permission-first`; `09bc166`: fix 3). The 74 survivors were
re-run at the fixed commit (`RERUN=1 scripts/mutants.sh permissions`; the fixes moved the
code by up to 15 lines): the 32 killable ones caught; the three (c) ones missed, because fix
2 made them equivalent (below); the 39 equivalent ones missed. One of those, `347:13`, was killable after all (a land gets a free copy of its
permission, and playing it asks which permission; below): a test was added (`50c47b1`) and a
second re-run (`RERUN=1 ONLY=...`) caught it. Final: **33 caught, 41 missed** (all
equivalent), kill rate after the new tests **81.9%** (186/227: 153 + 33).

Line numbers below are the run's (`43fcf29`). New tests are in `tests/cr/` unless named
otherwise.

**Survivors killed by new tests (b)**:

- `played_this_way` (`74:28`, `75:28`, `75:50`, `&&`→`||`): a card played with any other
  permission counts as played "this way" (a delayed ability's way is never 0; every static
  permission's use is way 0, so `None` matched any source).
  `fires_of_mount_doom_ignores_a_land_played_with_another_permission` (a Mountain played with
  Crucible of Worlds deals no damage; Fires of Mount Doom's ruling "but don't play the exiled
  card this turn using that casting permission, ...") and
  `galea_ignores_an_equipment_cast_with_another_permission` (Bonesplitter cast with
  Muldrotha's permission doesn't trigger Galea), both in
  `r601_003_played_this_way_other_permissions.rs`.
- `in_permission_zone` (`180:5` → `true`, `184:30`/`184:44`, `196:32`, `197:32`, `201:27`,
  `202:34`) and `allowing`'s `279:53` (`||`→`&&`): a static permission applied to a card
  another permission lists outside its zone ("top of your library" as any library's top,
  "your graveyard" as any graveyard, "top of your graveyard" as the whole graveyard, "your
  hand" as any hand), or another player's permission read as yours (CR 109.5). One test
  per pair of permissions in `r601_003_permission_zones.rs`:
  `bosium_strip_casts_only_the_top_card_while_crucible_of_worlds_lists_the_graveyard`,
  `crucible_of_worlds_doesnt_play_a_land_from_another_players_graveyard` (Coram, the
  Undertaker lists every graveyard), `omniscience_doesnt_cast_spells_from_another_players_hand`
  (three players, Sen Triplets), `future_sight_doesnt_cast_the_top_card_of_another_players_library`
  (three players, Xanathar, Guild Kingpin), and for `279:53`'s second half
  `another_players_crucible_of_worlds_doesnt_play_a_land_from_your_graveyard` (Lurrus of the
  Dream-Den's ruling "Lurrus doesn't let you play lands from your graveyard.").
- `effect_permitted_cards` (`407:34`/`407:48`, `419:36`, `424:36`, `429:31`; the grants'
  loop `455:28`, `455:53`): the list of cards a player may play outside the hand included
  cards no permission of theirs covers, and mutate's way (which asks only that list) let them
  be cast for their mutate cost with no permission (CR 601.3). Four tests in
  `r601_003_permission_effects.rs`:
  `future_sight_doesnt_offer_mutate_for_the_top_card_of_another_players_library` (Future
  Sight's ruling "If the card has alternative or additional costs, you may pay those."),
  `bosium_strip_doesnt_offer_mutate_for_a_card_under_the_top_of_your_graveyard` (Muldrotha's
  ruling "You must pay the costs to cast a spell this way. If it has an alternative cost, you
  may cast it for that cost instead."), `omniscience_doesnt_offer_mutate_for_a_card_in_another_players_hand`,
  and `another_players_permission_for_a_card_doesnt_offer_you_mutate_for_it` (P1 activates
  Fires of Mount Doom: the Sea-Dasher Octopus it exiles is P1's to play, not P0's).
- `attach` (`510:46` `>`→`==`, `>=`): every permission "changes the way", so a card in the
  hand with Omniscience out gets a second "for its mana cost" way with Omniscience's
  permission, and casting it asks which permission. `a_card_cast_from_hand_for_its_mana_cost_with_omniscience_out_asks_no_permission`
  (`r601_003_permission_choice.rs`, `interp!("own-permission-first")`).
- `spell_relative_cost` (`583:38` guard → `false`, `598:21` delete the `KeywordAction` arm):
  "its mana value" left unresolved, so the legal-action check read it for the card where it
  is. `hama_waterbends_the_mana_value_of_the_half_cast_from_a_split_card` (Fire // Ice in
  exile: waterbend {2}, Fire's, not {4}; CR 709.4b; Fire // Ice's ruling "A split card's
  characteristics are a combination of its two halves while it is not on the stack" and Hama,
  the Bloodbender's on tapping creatures to waterbend), `r601_003_permission_choice.rs`.
- `choose_land_permission` (`620:42` `||`→`&&`): a land with its own mayhem permission
  (Oscorp Industries) was played with Muldrotha's once-each-turn land.
  `a_land_played_with_its_own_mayhem_ability_leaves_muldrothas_land_unused`
  (`r601_003_permission_choice.rs`, `interp!("own-permission-first")`; Muldrotha's ruling "If
  multiple effects allow you to play a card from your graveyard, you must announce which
  permission you're using ...").
- `choose` (`715:48` `<`→`<=`): an answer one past the last permission named was taken (the
  last way, not the default; for a land it would index out of bounds).
  `an_answer_one_past_the_last_permission_uses_the_default_permission`
  (`r601_003_permission_choice_answers.rs`, beside the `Index(7)` test; Muldrotha's ruling
  "you may cast an artifact creature spell as your artifact spell and cast another artifact
  creature spell as your creature spell").
- `label` (`984:5` → `String::new()`, `"xyzzy".into()`; `995:12` delete `!`): the
  permissions asked by name all read the same, so an agent can't announce the one it means
  (the same defect as `casting.rs:420:41`'s option names, also (b)).
  `the_permissions_asked_by_name_are_named_by_source_and_use` (the options "Muldrotha, the
  Gravetide's permission (as your artifact spell)" / "(as your creature spell)"; the "you must
  announce" ruling), `r601_003_permission_choice_answers.rs`.
- `record_use` (`811:72` `==`→`!=`): the count left of a limited group was written onto every
  other permission, so all of March of Reckless Joy's cards could be played.
  `march_of_reckless_joy_plays_only_two_of_the_exiled_cards` (`r601_003_permission_records.rs`;
  its ruling "You choose which cards that you are playing from exile as you play them, ...").
- `note_way` (`917:5` → `()`, `917:15` `>=`→`<`): the permissions kept way 0, so with two
  activations a card cast with the first's permission triggered both delayed abilities.
  `each_fires_of_mount_doom_activation_deals_damage_only_for_its_own_card`
  (`r601_003_permission_records.rs`, 18/18 not 16/16; Fires's "this casting permission"
  ruling).
- `given` (`969:45`, `975:64`, `&&`→`||`): "until you exile another card with ~" permissions
  ended by any permission with terms from the same object, or by any object's new one.
  `myr_welders_other_exile_ability_doesnt_end_its_unstable_amulet_permission` (Myr Welder
  with Unstable Amulet and Oracle's Vault imprinted; CR 607.1, 607.1c, 607.5; Myr Welder's
  ruling "treat Myr Welder's version of that ability as though it referenced Myr Welder by
  name instead") and `another_unstable_amulet_exiling_a_card_doesnt_end_this_ones_permission`
  (CR 700.7), both in the new `r601_003_permission_given.rs`. The Myr Welder kill rested on
  Oracle's Vault's free-play text compiling to `WithPlayTerms`; the re-run confirms it.
- `347:13` (`free_option`, `land || last.free || ...` → `land && last.free || ...`, classified
  (a) at first, killed after the re-run): a land the permission allows gets the "without
  paying their mana costs" way too, the same permission twice, and playing it asks "Choose
  the permission you're using". `a_land_ignite_the_future_exiled_after_flashback_is_played_without_a_permission_choice`
  (`r601_003_permission_choice.rs`: an Island Ignite the Future exiled after flashback is
  played with no question; CR 305.1, 116.2a).

**Engine bugs (c)**, each fixed generally, with a regression test that fails before the fix:

- Shaman's Trance (CR 609.4; found triaging `196:32`): "You may play lands and cast
  spells from other players' graveyards this turn as though those cards were in your
  graveyard" extended only the keywords' graveyard permissions (flashback, retrace, ...), not
  effects' "from your graveyard" ones (Crucible of Worlds, Muldrotha, Yawgmoth's Will,
  Lurrus). `in_permission_zone`'s graveyard arm now asks `as_though::in_graveyard_for`, and
  `effect_permitted_cards` adds `as_though::other_graveyard_cards`; the `any_owner` and
  "top of your graveyard" arms stay. `shamans_trance_lets_crucible_of_worlds_play_a_land_from_another_players_graveyard`
  (`r601_003_permission_zones.rs`). Commit `c83fe93`.
- One permission's cost per way (CR 702.81a, 601.2f; found triaging `514:17`–`516:17`):
  `attach` combined a card's own way whose additional cost comes with its own permission
  (retrace's, jump-start's, Rona, Sheoldred's Faithful's) with another permission's terms: Risen
  Executioner with retrace (Six) had a third way, a land discarded *and* {1} more for each
  other creature card. The player uses one permission (the Muldrotha ruling), and the total
  cost is that way's. `attach` now skips, outside the hand, own ways with an additional cost
  of their own, as it already did for flashback's alternative cost (in the hand an own
  additional cost belongs to a timing permission, which an effect's permission may combine
  with: `rout_cast_with_flash_and_a_permission_to_cast_it_free_costs_only_the_2_more`, added
  by the review). `risen_executioner_cast_with_retrace_doesnt_cost_more_for_other_creature_cards`
  (`r601_003_permission_ways.rs`). Commit `c83fe93`. Since the fix
  `514:17`, `515:17` and `516:17` are equivalent with today's cards (no own way without a
  cost of its own meets those terms), so they count as (a), not killed.
- Unstable Amulet's "until you exile another card with this artifact" (CR 109.5, 611.2a;
  found triaging `969:45`, `975:64`): `given` ended a source's earlier such permissions
  whichever player the new one was for, so P1 exiling a card with the Amulet they took (Steal
  Artifact) ended P0's (likewise Superior Foes of Spider-Man under Act of Treason, Furious
  Rise under Confiscate). `newer` now pairs the source with the player the permission is for.
  `another_player_exiling_a_card_with_your_unstable_amulet_doesnt_end_your_permission`
  (`r601_003_permission_given.rs`). Commit `09bc166`.

**Equivalent survivors (a)**, missed by the re-run:

- `102:9` (`true`, `false`), `102:19` (`CastPermission::eq`): dead code; nothing compares
  permissions (`CastOption` has no `PartialEq`, `same_way` leaves the permission out).
- `192:24` (`in_permission_zone`'s library branch without `top_only`): every library
  permission is for the top card.
- `202:9` (delete the `Hand` arm): differs only for a card in the player's own hand, where
  nothing reads the answer (the hand needs no effect's permission; hand permissions change no
  way). Likewise `435:13` in `effect_permitted_cards`: every reader takes the hand's cards
  without the list.
- `203:9`, `203:37`, `204:9`, `204:37` (`Command`/`Outside` arms), `436:13`, `439:13`: no play
  permission is built for the command zone or outside the game (commanders and Wish go other
  ways; the cards that would need one are legal in no format).
- `296:30` (delete `!` in a static permission's condition): dead path; no collected play
  permission has `PlayTerms::condition` set (a static ability's condition is checked by
  `collect_statics`, and no card's timed class permission has one).
- `347:26` (`free_option`'s guard, `||`→`&&`): the free rider exists only on Nahiri, Forged in
  Fury and Ignite the Future, whose grants have no free flag and no alternative cost, so the
  guard's last two terms are false and only `land` matters, as in the original.
- `371:30` (every custom quality dropped from the qualities rechecked once proposed): the
  custom qualities play permissions hold are provenance or graveyard history, which casting
  doesn't change; the recheck repeats the first check.
- `380:5`, `385:34`, `391:21` (`may_be_permitted` → `true`, or wider): a fast path; where the
  original says false, `attach` returns the card's own ways unchanged.
- `510:46` `>`→`<`, `511:17`, `512:17`, `513:17` (`attach`'s way-changing terms): Urianger
  Augurelt's reduction, the Adventure face, Abstruse Appropriation's and Draugr Necromancer's
  spend terms never meet a card's own way. `514:17`, `515:17`, `516:17`: equivalent since fix 2
  (above).
- `583:38` (guard → `true`): every relative amount reaching `spell_relative_cost` is
  `ManaValueOf(Sel::This)`.
- `671:39`, `697:47` (`-`→`+`, `/`; the clamps): the index is always below the length.
- `736:68` (`matches_for_some_x`, `&&`→`||`): trying X on a cost without {X} only merges its
  generic symbols, which no filter can tell; no land has an {X}.
- `906:13` (`lock_permission_players`, delete the `Not` arm): no class permission has an
  `OwnedByPlayer` under a `Not`.
- `921:20` (`true`), `921:23` `>=`: `THIS_WAY` is never stored as 0. `921:20` (`false`),
  `921:23` `==`, `<`: a fresh way for each permission instruction differs only for an effect
  with two such instructions and a "this way" ability, which no card has.
- `957:44`: the group id taken for nobody shifts every later effect id by one, which keeps
  every comparison. `960:36` (`+`→`*`, `-`): a group need only be nonzero and its own
  (`new_effect_id()` is at least 2 there). `962:41`: no limited `WithPlayTerms` wraps another
  or more than one grant.

**Not fixed / notes:**

- Myr Welder that has imprinted two Unstable Amulets (or Mairsil, the Pretender caging them):
  the engine identifies the "until another" ability by its source object, so each Amulet's
  ability ends the other's permissions, though CR 607.1c ("An ability printed on an object
  that fulfills both criteria described in rule 607.1 is linked to itself.") and 607.5 keep
  each linked only to itself. Telling them apart needs the ability's identity on the grant;
  no other card has two such abilities. Fixed by small-fixes-5: the permission records the
  link of the ability that gave it (`PlayTerms::given_by_link`), which `given` compares too
  (register `until-another-per-ability-instance`; tests
  `tests/cr/r607_005_until_another_instances.rs`).
- Register entry `own-permission-first` (`docs/interpretations/decisions-policies.md`,
  policy, provisional): a card's own permission is the one used when an effect's permission
  would allow the same way, without asking; the player is asked only among effects'
  permissions. Rules: 601.3 "A player can begin to cast a spell only if a rule or effect allows
  that player to cast it and no rule or effect prohibits that player from casting it.";
  702.187c "“Mayhem” without a cost means “You may play this card from your graveyard if you
  discarded it this turn.”"; Muldrotha, the Gravetide's ruling (2020-11-10): "If multiple
  effects allow you to play a card from your graveyard, you must announce which permission
  you're using as you begin to play the card." The card's own permission can't be used up,
  so announcing it leaves the player every option. Cited by the Omniscience, Oscorp
  Industries, Risen Executioner and Rout tests.
- Latent, no card: a static permission's use is identified only by its source (way 0), which
  would confuse two static permissions of one source; `choose_cast_permission`'s default for a
  group mixing the card's own way with effects' is option 0 (the own way), not the first
  payable one as its doc says (after fix 2 no such group arises with today's cards).
- The new code (the `as_though` arms, `attach`'s extra-cost skip, `given`'s per-player
  `newer`) hasn't had its own mutants run.

**Review.** Every engine fix's regression test was checked again to fail with its fix
reverted (the Shaman's Trance, Risen Executioner and stolen Unstable Amulet tests, each
failing alone), and fix 2's exception for the hand, which no test reached, now has one:
`rout_cast_with_flash_and_a_permission_to_cast_it_free_costs_only_the_2_more`
(`r601_003_permission_ways.rs`: Rout in P0's hand, with an effect's permission to cast it
without paying its mana cost, is cast during P1's turn for {2}; it fails with `attach`'s skip
applied in the hand too). Changes:

- Tests: the Risen Executioner test cited a Muldrotha, the Gravetide ruling with no Muldrotha
  in it (dropped; the ruling stays cited by the Muldrotha tests); the Ignite the Future land
  test cited 601.3, a rule for casting spells, for a land play (now 116.2a); the Coram, the
  Undertaker test also cites 109.5 ("your graveyard" is its controller's); the regression
  tests' "fails until the fix" notes now name the fix commits. Both tests of
  `r601_003_permission_ways.rs` cite `own-permission-first`, whose decision now says why an
  own way's additional cost is combined with an effect's permission in the hand (it comes
  with a timing permission there, CR 601.3c).
- This section: the classification (32 (b) and three (c), not "35 killable"), the script's
  `REV`, Shaman's Trance's rules (609.4a dropped: Crucible of Worlds isn't an "as though"
  effect), the Muldrotha ruling no longer listed for the Risen Executioner test.
- Found, not fixed (outside this file): with Omniscience on the battlefield, a card's own way
  to cast it as though it had flash for an additional cost isn't offered without paying its
  mana cost. `Game::permitted_cast_options` gives Omniscience's permission a plain
  `CastMethod::Free` way of its own, without flash, so Rout can't be cast during an opponent's
  turn for {2} (P0 with two Plains is refused), though its flash permission's {2} is an
  additional cost an alternative cost combines with (CR 601.3c, 118.9d; Omniscience's ruling
  "You can, however, pay additional costs, such as kicker costs."). It affects the nine cards
  with "as though it had flash if you pay {2} more" (Rout, Harbinger of the Tides, Ghitu Fire,
  Mystical Tether, ...); the fix belongs with the offered alternative costs
  (`kw::offered_costs::extend_cast_options`, which already extends every way without an
  alternative cost). Fixed by small-fixes-5: `Game::permitted_cast_options` offers
  Omniscience-style permissions with each of the card's own ways that has no alternative cost
  (the flash way, in each of its three wordings; fused, CR 702.102a, teamwork's flash way,
  offering, CR 702.48a, and prototyped, CR 718.3, which had the same gap), never with its own
  alternative costs (CR 118.9a); tests `tests/cr/r601_003c_omniscience_own_flash_cost.rs`.

### trigger_timing.rs (full run)

A full run (`FULL=1 scripts/mutants.sh trigger_timing`) of the file at `45bb684` (the engine is
the same at the docs commit `5781312`): all 35 mutants (17 in October), about 2 hours (an
incremental build of ~50 s, then the ~255 s `mtg-engine` suite). 30 caught, 4 missed, 0
timeouts, 1 unviable (`204:9`, `Game::atomically -> R` with `Default::default()`: `R` has no
`Default` bound): kill rate **88.2%** (30/34).

The survivors were classified from the code (no cargo ran while the run used the machine).
The tests and fixes are in `6b08efb`; every killing test was checked by hand to fail with its
mutant applied and to pass without it (the review re-checked `137:22`'s, applying the mutant
alone and running only that test). The re-run (`RERUN=1 scripts/mutants.sh trigger_timing` at
`6b08efb`, where this file is unchanged) caught `137:22` and missed the other three. Final:
**91.2%** (31/34), with 3 equivalent survivors.

**Survivor killed by a new test (b):**

- `137:22` `<`→`>` in `join_instructions` (a text of three or more instructions skipped the
  join, so a "deals A and B" damage sentence became two damage events, and three damage
  sentences of one source one event): `blaze_commando_counts_the_one_deals_of_a_spell_of_three_sentences`
  (`tests/rulings/r_p165_burn.rs`: The Fall of Kroog, one trigger and two Soldiers; Blaze
  Commando's ruling, "the number of times the word “deals” appears in its instructions"). The
  tests had only two-instruction texts (Orcish Cannonade, Twin Shot), so `==` and `<=` were
  caught and `>` wasn't. The test also pins the compiler fix C5 (below).

**Equivalent (a)**, still missed by the re-run:

- `123:13` `>`→`>=` in `deals_damage_together`: a one-element `[DealDamage]` (each sentence of
  an all-damage text of several sentences, which the join makes a sequence of one) is
  performed "together", with the event batch held. The triage classified it (b): under the
  hold a prevention follow-up (Deflecting Palm) joined the damage's batch, against CR 615.5.
  `a_prevention_follow_ups_damage_is_an_event_of_its_own` (`tests/rulings/r_p165_burn.rs`:
  Deflecting Palm and Chandra's Spitfire with a custom two-sentence sorcery; no card prints an
  all-damage text of several sentences without an "instead" or "if") kills it on the tree
  without L1's fix. With L1 fixed, riders wait for a held batch and run after it, so the hold
  no longer moves a follow-up, and the mutant is equivalent. (The hold's one other effect,
  keeping the events of several "instead" actions inside one damage effect in one batch, is
  where the unmutated code is the approximation the module documents.)
- `101:13` `>`→`>=` in `creates_tokens_together`: the only one-element creation sequence is
  Eternalize's ability (`kw/embalm.rs`), and nothing inside one token creation ends a batch
  (token-creation replacements modify the event, no `Also` rider applies to a token, and an
  `AsEnters` action runs before the creation's events). The `simultaneous.rs` callers never
  see a one-element body. This confirms October's `95:13`.
- `155:9` delete match arm `0` in `join_instructions`: the joined list is empty only when
  every instruction is a target declaration or every spell ability is modal (no card for
  either), and `Seq([])` does nothing, as `Noop` does.

**Engine bug (c)**, found while tracing `123:13`, fixed with a regression test that fails
before the fix:

- L1 (CR 615.5: "the rest of the effect takes place immediately afterward"): a prevention
  follow-up of one part of a held "together" event ran before the later parts and inside the
  event's batch. Deflecting Palm choosing Orcish Cannonade ("deals 2 damage to any target and
  3 damage to you") dealt its 2 damage before Cannonade's 3, in the same batch, so Chandra's
  Spitfire triggered once instead of twice. Riders queued while a batch is held now wait
  (`run_post_replacement_effects` does nothing while `batch_hold > 0`), and the hold's owners
  (the together `Seq` arm in `resolve.rs`, `simultaneous::run`) run them once the hold is
  released. Register `rider-order` (decided) updated: the riders come after the whole event.
  `a_prevention_follow_up_comes_after_the_whole_damage_event` (`tests/rulings/r_p165_burn.rs`).

**Compiler fix:**

- C5 (CR 608.2c, Blaze Commando's ruling; `oracle/effects.rs` `parse_effect_text`): the
  records a pronoun could refer to (`oracle_hardening_referents::finish_introduced`,
  `pronoun_groups::finish`) were removed, when nothing referred to them, from the effect
  `join_instructions` had already built, so the join saw them between the instructions: "deals
  A and B" sentences were flattened into two damage events (The Fall of Kroog; Fear, Fire,
  Foes!) and separate damage sentences were merged into one. They are now removed from each
  instruction before the join. Not changed: a text whose records are referred to keeps them
  among the instructions the join reads. The review compiled the whole pool with C5 and C1's
  compiler changes and without them and compared every ability's AST: exactly three cards
  differ, The Fall of Kroog and Fear, Fire, Foes! (now one damage event, the fix) and
  Camaraderie (verified; its first instruction is now a nested sequence, which adds only a
  no-op boundary; it still round-trips). C1's compiler changes alter no card. (Found on the way,
  unrelated: the compiled output isn't the same in every process. Wonderscape Sage's "a
  nonbasic land type" lists the land types in `HashSet` order,
  `referents_values_5::returned_land_had_nonbasic_type` iterating
  `types::subtype_lists().land`; the meaning is the same.) The regression test is
  `blaze_commando_counts_the_one_deals_of_a_spell_of_three_sentences`: it fails without the fix.

### triggers.rs, half 1 (mutants 1–288)

`triggers.rs` had 576 mutants at `45bb684`, about two days at five minutes each, so it is run
in two halves. `scripts/mutants.sh` gained `SHARD=k/n`: one contiguous slice of the file's
mutants in `cargo mutants --list` order (`--shard k/n --sharding slice`; the slice's names are
saved in `target/mutants/<stem>.shard`). With `RESUME=1` the script tests the slice's untested
mutants itself, since cargo-mutants shards after `--iterate`/`-E`, which would shift the slice.

Half 1 is `FULL=1 SHARD=0/2 scripts/mutants.sh triggers` at `45bb684` (engine identical at
`5781312`): mutants 1–288, from `triggers.rs:17:5: replace keyword_has_trigger -> bool with
true` to `triggers.rs:1491:33: delete field amount from struct EventInfo expression in
Game::trigger_matches_ctx`. The list isn't strictly in line order: the slice also holds
`2208:18`, a match guard of `trigger_matches_ctx` listed with `1240:18`. The run went from Nov
19 22:30 to Nov 20 16:10; the cloud container was reclaimed three times while the session was
idle, and the run was resumed each time with `FULL=1 SHARD=0/2 RESUME=1` (244, 209 and 208 of
the 288 left). A missed mutant took about five minutes (a ~55 s build, then the ~255 s suite).
228 caught, 53 missed, 1 timeout (`1197:9`, `Game::trigger_matches_ctx -> Vec<EventInfo>`
with `vec![Default::default()]`), 6 unviable (`37:5`, `175:9`, `382:29`, `684:9`, `1054:9`,
`1367:21`): kill rate **81.2%** (229/282).

The 53 survivors were classified from the code in five batches, which proposed tests T1–T14
and found four engine bugs (C1, behind `361:24`; C2–C4 on the way) and five latent problems
(L1–L5, of which the review fixed L2, a fifth engine bug). The tests and fixes are in
`6b08efb`, the review's in `9fce77f` and `852fa0c`; every killing test was checked by hand to
fail with its mutant applied and to pass without it. The review re-checked 13 of the 20 kills
(`90:32`, `139:26`, `162:9`, `421:30`, `436:24`, `581:49` `==`, `671:44`, `782:58`, `790:72`,
`790:81`, `986:16`, `1103:25`, `1298:40`): each mutant applied alone fails its own test. The
re-run (`RERUN=1 scripts/mutants.sh triggers` at `6b08efb`: the 53 survivors and the timeout,
about five hours): 20 caught, 33 missed, and `1197:9` timed out again. Final: **88.3%**
(249/282), with 33 equivalent survivors.

Line numbers below are the run's (`45bb684`). At `6b08efb` the code from line 364 on is 10 to
12 lines further down (the re-run's `1257:25` is `1245:25`).

**Survivors killed by new tests (b)** (test file in brackets):

- `90:32` `!=`→`==` in `looks_back` (only cards from `Nowhere` put into a hand or library
  looked back): Dutiful Knowledge Seeker and Wan Shi Tong, All-Knowing put into a library
  stopped seeing their own move (CR 603.10a). `one_or_more_cards_put_into_a_library_sees_its_own_permanent_put_there`
  (`tests/cards/triggers_events_zones.rs`).
- `139:9` delete arm `Filter::Or`, `139:26` delete `!` in `describes_permanents`: "a Goblin or
  Orc you control" stopped meaning permanents (CR 109.2), so a kindred Goblin spell's damage
  triggered it. Every card with such a subject is combat damage only, so the watcher is
  custom. `a_goblin_or_orc_you_control_ignores_damage_from_a_goblin_spell`
  (`tests/rulings/r_p018_damage.rs`: Raging Goblin, Tarfire).
- `162:9` delete the wrapper arm (`Where`, `FirstTimeEachTurn`, ...) in `phase_out_trigger`: a
  qualified phases-out ability ("during your turn") stopped looking back (CR 603.10b). No card
  qualifies one, but the compiler does. `a_qualified_phasing_out_ability_still_looks_back`
  (`tests/cr/r600_look_back.rs`, compiled text on a custom creature).
- `421:30` `&&`→`||` in `check_batch_triggers` (the look-back snapshot check also for current
  sources): Kotis, Sibsig Champion's batched enters ability stopped seeing Kotis itself enter
  from a graveyard (CR 603.6a, 603.10). `kotis_sees_itself_enter_from_a_graveyard`
  (`tests/cards/history_conditions.rs`, Reanimate).
- `436:24` delete `!` (the batch path's torpor check only for sacrifice abilities): Hushbringer
  stopped stopping "one or more ... die" abilities and started stopping "you sacrifice one or
  more" ones. `hushbringer_one_or_more_dies_abilities_dont_trigger_but_sacrifice_ones_do`
  (`tests/rulings/c3_trigger_modifiers.rs`: Vengeful Townsfolk, Forge Boss).
- `580:42` `|`→`&`, `581:49` `>`→`==` and `>`→`<` (the batch path's "Do this only once each
  turn" pre-check never fired): the ability triggered again and did nothing on resolution,
  against CR 603.2h ("This ability triggers only if ...") and Screeching Scorchbeast's ruling.
  `a_do_this_only_once_one_or_more_ability_no_longer_triggers_once_done`
  (`tests/cards/triggers_events_players.rs`, checking the stack).
- `671:44` `&&`→`||` in `record_history`: with two permanents entering in one event, the first
  one's "as it entered" record stayed empty and was read as it is now (Nimble Trapfinder's
  ruling: "It doesn’t apply if an entering object gained the type later in the turn").
  `nimble_trapfinder_looks_at_each_of_simultaneous_entrants_as_it_entered`
  (`tests/rulings/r_p040_curiosity.rs`: Raise the Alarm, Arcane Adaptation).
- `782:58` `==`→`!=` in the phase-out look-back block of `detect_triggers` (its sources became
  every permanent *not* attached to the one phasing out): a permanent that had phased out
  earlier saw another creature phase out (CR 702.26b, 603.10b).
  `a_permanent_phased_out_earlier_doesnt_see_another_phase_out` (`tests/cr/r600_look_back.rs`:
  a custom "whenever another creature phases out" watcher, Reality Ripple).
- `789:29`, `790:29` `&&`→`||`, `790:67`, `790:81` `==`→`!=` (the block's duplicate check): an
  Aura that Spatial Binding keeps phased in when its creature phases out (Spatial Binding's
  ruling) triggered twice for the one event (CR 603.2c).
  `an_aura_that_cant_phase_out_sees_its_creature_phase_out_once` (`tests/cr/r600_look_back.rs`:
  a custom "whenever enchanted creature phases out" Aura, Spatial Binding, Reality Ripple). This
  overturns the first run's (a) for `602:29`, whose "phased-out objects aren't in the source
  list" missed an attachment that can't phase out.
- `790:72` `&&`→`||`, and `790:67` again: two copies of a card share their abilities' uids, so a
  phased-in Teferi's Imp kept another one, phasing out, from seeing itself phase out (CR
  603.10b). `a_permanent_phasing_out_sees_itself_while_another_with_its_ability_stays`
  (`tests/cr/r603_audit_lookback.rs`: two Teferi's Imps, Reality Ripple).
- `986:16` delete `!` (the torpor check of delayed triggers only for sacrifice abilities):
  Hushbringer stopped no delayed "dies" ability; Searing Blood's "When that creature dies this
  turn" still dealt its 3 damage. `hushbringer_stops_searing_bloods_delayed_dies_ability`
  (`tests/rulings/c3_trigger_modifiers.rs`, Hushbringer's ruling).
- `1102:25`, `1103:25` (delete the arm naming an event's object, or its player, in the CR
  603.7b choice of `fire_once_delayed`): every option read "event", so the controller couldn't
  tell the simultaneous events apart (an agent gets only the option texts), like
  `casting.rs:420:41`. No card's once-delayed ability matches two simultaneous events, so the
  abilities are hand-built, as in the existing 603.7b test.
  `the_simultaneous_events_offered_are_named_by_their_object_or_player`
  (`tests/cr/r600_delayed_triggers.rs`: two creatures destroyed at once; each player losing life
  at once).
- `1298:40` `||`→`&&` in the `ZoneChange` arm of `trigger_matches_ctx`: "[a card] put into a
  hand or library from anywhere" was judged by the card in its new zone, not as the object last
  existed (CR 603.10a). The pool's two such abilities say "cards", which can't tell the
  difference; the compiler accepts any card subject.
  `put_into_a_library_from_anywhere_sees_the_permanent_as_it_last_existed`
  (`tests/cr/r600_zone_change_triggers.rs`: a compiled "creature card" watcher, Sol Ring
  animated by March of the Machines, Oust).

**Equivalent (a)**, still missed by the re-run:

- Dead code: `17:5` `keyword_has_trigger` → `true` and → `false`, and `705:9`
  `Game::check_triggers` → `()` (no caller in the workspace, as the first run's `17:5` and
  `530:9`); `97:9` delete the `(Sacrificed | YouSacrifice, Event::Sacrificed)` arm of
  `looks_back` (no trigger condition matches `Event::Sacrificed`: sacrifice triggers match the
  zone change).
- `24:33`, `26:34` `<<`→`>>` (`turn_keys::RESOLVED`, `DONE_ONCE` become 0): the count moves to
  the plain key, which is read only for once-per-turn abilities, as `> 0`. A once-per-turn
  ability has always been counted this turn before it resolves, and no ability is both
  once-per-turn and do-once or reads its own resolution count (Oracle scan). mtg-sim's
  coverage agent also reads `RESOLVED`, outside the measured package.
- `580:42`, `892:62` `|`→`^` (the do-once key, batch and per-event paths): uids come from a
  counter starting at 1, so bit 62 is clear and `uid ^ DONE_ONCE == uid | DONE_ONCE`.
  `581:49` `>`→`>=`: a `DONE_ONCE` count is only inserted as it's incremented, so a present one
  is at least 1 (the second run's `561:49`).
- `601:44`, `909:40`, `1034:40`, `1117:32` `+=`→`*=` (the order number of batch, detected,
  delayed-with-a-duration and fired once-delayed triggers): equivalent in practice, as the
  first run's `688:40` and the second run's `877:40`. A trigger taking the current number only
  ties with the one numbered before it, the numbers stay non-decreasing in push order, and the
  stable sort in `put_triggers_on_stack`, their only reader, keeps that order. The exception, a
  triggered mana ability resolved in the push loop that creates a reflexive trigger, doesn't
  exist.
- `156:5` `phase_out_trigger` → `true`: the extra abilities of a phased-out permanent can't
  match `Event::PhasedOut` (only `PhasesOut` and `Phases { phased_in: false }` do, through
  exactly the wrappers the function accepts), and the duplicate check prevents doubles.
- `194:35` `||`→`&&` in `flush_events`, for every card in the pool: the empty fast path then
  runs a pass that ends no "until" effect without a pending event and recomputes idempotently.
  Re-entrant passes come only from a triggered mana ability resolving during detection (its
  `TappedForMana` is the outer list's last event, and no batched or once-delayed trigger reads
  the activation's events) or from a rider of a move `check_untils` makes (Land Equilibrium on a
  land creature: no rules difference a test could pin).
- `319:36` delete `!` (the initiative check given only the "entering triggers nothing"
  events), in the pool: the filter is a no-op (`monarch_initiative::detect_batch` reads only
  combat damage to a player), and a batch with both a Torpor-suppressed entering and combat
  damage would need an inline "instead" damage replacement that creates a creature (only
  Oozeavite, an Un-card outside the pool).
- `361:24` guard `matches!(**trigger, TriggerCond::Batched { .. })` → `true` in
  `check_batch_triggers`: classified (c) in the triage. The mutant handled `Where { AnyOf([..,
  Batched, ..]) }`, the shape C1 (below) made and the unmutated code dropped. Since C1's fix the
  compiler doesn't make that shape, and a `Where` reaching the guard holds a `Batched` (the same
  in both versions) or a per-event trigger (`continue` in both).
- `952:17`, `954:17` (delete the `BeginningOf` / `Where { BeginningOf }` arms of `begins`),
  `966:39` `==`→`!=`, `969:34` `!=`→`==`, in the pool: they only change the "not in the step it
  was created in" skip of delayed triggers (CR 513.2, 603.7a), which never runs. It needs a
  delayed trigger created after its step's `StepBegan` was emitted and before that event was
  checked, and every creator flushes the pending events first (`Effect::DelayedTrigger`,
  `Effect::AtNext`, epic, `delayed_for_rest_of_game`) or runs only while a spell resolves
  (paradigm, CR 608.3g). A second cleanup step has its own `step_log` entry, so the
  `!= Cleanup` conjunct is redundant. The caught siblings (`967:25`, `967:43`, `968:25`,
  `969:25`) over-skip.
- `1098:39` `>`→`>=` (the CR 603.7b choice asked for one event): `Game::ask_option` returns 0
  without asking for one option (as `casting.rs:194:9`). `1118:73` `-`→`+`, `-`→`/`
  (`infos[pick.min(infos.len() - 1)]`): `ask_option` returns an index below the number of
  options, so the `.min` never applies (as `casting.rs:4329:53`).
- `1240:18`, `2208:18` (the guard `*to != Zone::Battlefield` of the `LeavesBattlefield` and
  `LoseControl` arms → `true`), in the pool: no zone change from the battlefield to the
  battlefield happens. No replacement sends a permanent leaving the battlefield there, every move
  onto the battlefield is of an object in another zone, and no effect leaves a permanent in
  place when it's exiled or bounced (so "exile it, then return that card" can't either).
- `1220:25`, `1269:25` delete `player` (entering, dying): the compiler never binds a pronoun of
  these triggers to the event's player ("that player" is the controller of the object or of its
  last known information), so only the range-of-influence check reads the field, and its object
  check asks the same question. For an entering battle the object check also counts its
  protector (CR 801.2d), a judgment call (L3).
- `1245:25` delete `player` (leaving; the re-run's `1257:25`): classified (b) in the triage, on
  a trace that missed the range check `Game::matches` itself makes (CR 801.10–801.11,
  `sees_object`): the trigger's filter is matched against the object as it last existed, so
  its controller then is already asked about whenever the filter matches, and before C4 a
  permanent leaving the game with its owner was seen by no one (below). The triage's test,
  `extractor_demon_a_bear_leaving_with_its_owner_is_judged_by_its_controller`
  (`tests/cr/r801_examples.rs`), fails without C4, mutant or not, so it never killed the
  mutant; it stays as one of C4's regression tests. Equivalent at `45bb684` too.
- `1246:25`, `1270:25` delete `cause` (leaving, dying): a trigger's `cause` is read only by
  "milled" (zone changes from a library) and "without being played" (entering only).
- `1345:25` delete `object` (`NthSpellCast`): `spell` holds the same object, and every reader
  that can see a cast trigger's info reads `spell` ("it" and "that spell" are `TriggerSpell`),
  or `spell` first, or checks it the same way (range).
- `1412:21` delete `objects` (attacks), in practice: no single attack trigger compiles to the
  trigger's objects, and the range check drops them for the bare combat conditions or finds
  them all controlled by the attacking player. This is the first run's `1088:21`, recorded then
  as "(b) not killed".

**Engine bugs (c)**, each fixed generally, with a regression test that fails before the fix:

- C1 (`361:24`; CR 603.2, 603.2c): a qualifier over alternatives with a "one or more" member
  ("becomes tapped or is dealt damage during your turn") wrapped the whole `AnyOf`
  (`where_events`, and the enchanted-player and "a spell causes" triggers), and the batch path
  dropped that shape, so the batched alternative never triggered. `where_events` now
  distributes the qualifier over the alternatives when one is batched, and the batch path
  accepts an alternative with its own batch condition ("attacks or is dealt 3 or more damage").
  No pool card has such a head. `a_qualified_trigger_with_a_one_or_more_alternative_triggers_once_for_its_batch`,
  `a_qualified_alternative_with_a_condition_on_its_batch_keeps_it`
  (`tests/cr/r603_002c_qualified_alternatives.rs`, compiled text on a custom creature).
- C2 (`layers.rs` `ability_functions`; CR 702.26b): a phased-out permanent's abilities that
  function everywhere (eminence) still functioned: a phased-out Edgar Markov made a Vampire
  token. `a_phased_out_permanents_eminence_ability_doesnt_trigger`
  (`tests/cr/r702_026_audit_phased_out_actions.rs`).
- C3 (CR 113.7, 603.7e): Elesh Norn, Mother of Machines stopped an opponent's delayed triggered
  ability whose source is a permanent (Thunder of Unity's chapter II): `kw::torpor` took a
  delayed ability's source for the permanent that has it. The delayed loop of `detect_triggers`
  now asks with no source. Register `delayed-abilities-arent-abilities-of-permanents`
  (provisional), which the review grounded in CR 603.2d: "An effect that states a triggered
  ability of an object triggers additional times refers only to triggered abilities that object
  has, not to any delayed or reflexive triggered abilities ... that may be created by abilities
  the object has." That settles Elesh Norn's other ability (her "triggers an additional time")
  and reads "abilities of permanents your opponents control" the same way (the entry's
  Alternatives had both abilities apply, against 603.2d).
  `elesh_norn_doesnt_stop_an_opponents_delayed_triggered_ability`, and for the other half the
  review's `elesh_norn_doesnt_double_your_delayed_triggered_ability`
  (`tests/rulings/c3_trigger_modifiers.rs`) and the existing
  `an_additional_trigger_effect_doesnt_double_delayed_abilities` (Cryptek and Teysa Karlov,
  `tests/cr/r603_audit_reflexive.rs`), which now cites the entry.
- C4 (`multiplayer/range.rs`; CR 603.6c, 800.4a, 801.7a): under the limited range of influence
  option, a permanent leaving the game with its owner was seen by no one. The range check of a
  trigger's filter (`Game::matches` → `sees_object` → `object_in_range`) judged it by its owner,
  who has left and is in no one's range, so nothing at all triggered on its leaving; and the
  check of the event judged it by its owner's seat, and a commander put into the command zone
  from the battlefield (CR 903.9b) by its owner there. An object that left the battlefield is
  now judged by its controller as it last existed there, wherever it went.
  `extractor_demon_a_bear_leaving_with_its_owner_is_judged_by_its_controller`,
  `extractor_demon_a_bear_leaving_with_an_owner_out_of_range_triggers_it` (801.7a's example
  with the Bears leaving with their owner) and the review's
  `extractor_demon_a_commander_put_into_the_command_zone_is_judged_by_its_controller`
  (`tests/cr/r801_examples.rs`): all three fail without the fix.
- L2 (found by the triage, fixed by the review; `delayed_batches.rs`; CR 603.7, Hushbringer's
  ruling "Hushbringer affects ... other triggered abilities that trigger when that creature
  enters the battlefield or dies"): the delayed "one or more" path
  (`delayed_batches::triggered_by_batch`) filtered a batch's events only by the all-scope
  entering statics, so Hushbringer didn't stop a delayed "this turn, whenever one or more
  creatures die" ability, though it stops the per-event one. The batch path now asks
  `torpor::suppressed_for` as the per-event path does (with no source, C3). No card creates
  such an ability, so the delayed abilities are hand-built:
  `hushbringer_stops_delayed_dies_abilities_per_event_or_one_or_more`
  (`tests/cr/r603_audit_stack.rs`, per event and batched, with and without Hushbringer).

**Latent, not fixed:**

- L1 (judgment call, no card): an attachment phasing out with its permanent sees it phase out
  (the phase-out block adds its abilities), unlike The War Doctor's ruling for permanents
  phasing out together ("If The War Doctor phases out at the same time as any other permanents,
  its first ability won't trigger."). No pool Aura or Equipment has a phase-out trigger; it
  needs a register entry if kept.
- L3 (judgment call): a battle entering under limited range of influence counts its
  controller as a party of the event, though CR 801.2d puts it in range through its protector.
  By `range-combat-trigger-events`' reading of 801.7 (the event is what the trigger condition
  names), the `1220:25` mutant's result would be the right one.
- L4: `trigger_in_range`'s exemption for combat conditions (`range-combat-trigger-events`)
  covers only the bare `Attacks`, `Blocks`, `BecomesBlocked` and `BlocksOrBecomesBlocked`
  conditions, not wrapped ones ("attacks alone", "enters or attacks").
- L5 (judgment call): "that player" of "whenever a creature an opponent controls enters"
  (Suture Priest, Blood Seeker) was the creature's current controller, so a control change
  before the ability resolves changed it. Covered since the run by the register entry
  `that-opponent-fixed-as-it-triggers` (provisional), landed upstream: it's the controller the
  object had as the ability triggered (`EventInfo::object_controller`, not the event's
  `player`, so `1220:25` stays equivalent).
- C1's `FirstTimeEachTurn` form: "the first time [A] or [one or more B] ... each turn" also wraps
  the `AnyOf` whole, so its batched alternative never triggers; it can't simply be distributed
  ("the first time X or Y happens" isn't "the first X, and the first Y"). No card.
  **Fixed (item triggers-fixes, Dec 4, GI13):** such a condition is detected per batch as one
  batched condition over the alternatives (`first_time_over_batched`); tests in
  `tests/cr/r603_002c_qualified_alternatives.rs`. (In its review: also when the whole condition
  is qualified, "... for the first time each turn during your turn", `Where { FirstTimeEachTurn
  (..), YourTurn }`, which had stopped triggering at all.)
- Dead code to delete later: `keyword_has_trigger`, `check_triggers`, the `Event::Sacrificed`
  arm of `looks_back`, and the no-op filter of the initiative pre-check (`319:36`). Deleting it
  removes five of the equivalent survivors. **Deleted (item triggers-fixes, Dec 4).**

**Half 2**: run and triaged in December, see "triggers.rs, half 2 (mutants 299–586)" below.

### triggers.rs, half 2 (mutants 299–586)

**The slice and the run.** `triggers.rs` had 586 mutants at `ef540ad` (the commit measured, Dec
2), and upstream had renamed `trigger_matches_ctx`'s body `Game::trigger_event_infos`. Half 1's
last mutant (`1491:33` at `45bb684`, the `amount` field of the `EventInfo` that the
`(PlayerAttacked, AttackersDeclared)` arm pushes) is the 298th at `ef540ad`, so half 2 is the
299th to the 586th, from `triggers.rs:1555:33: delete field objects from struct EventInfo
expression in Game::trigger_event_infos` to `triggers.rs:2976:9: delete match arm
TriggerCond::AnyOf(ts) in on_sacrifice` (288 mutants). A plain `SHARD=1/2` (the 294th on) would
have started five early, so the slice was made by hand and run with `RESUME=1`, which tests the
slice's mutants that have no outcome yet:

```sh
L=$(grep -n 'if n >= (\*min).max(1) {' crates/mtg-engine/src/triggers.rs | cut -d: -f1)
mkdir -p target/mutants && cargo mutants --list -f crates/mtg-engine/src/triggers.rs > target/mutants/triggers.all
first=$(grep -nF "triggers.rs:$((L + 4)):33: delete field objects from struct EventInfo expression in Game::trigger_event_infos" target/mutants/triggers.all | cut -d: -f1)  # 299
tail -n +"$first" target/mutants/triggers.all > target/mutants/triggers.shard
sed -n '58,60p;70p;73p;94,95p;124p;229,230p' target/mutants/triggers.all >> target/mutants/triggers.shard
FULL=1 SHARD=1/2 RESUME=1 REV=ef540ad scripts/mutants.sh triggers
```

The `sed` line appends the ten mutants of half 1's region that had never been tested (code added
after half 1's run: `295:9`, `295:61` twice, `383:17`, `400:29`, `554:25`, `555:25`, `694:13`,
`1246:9` twice), so the slice had 298 mutants. The run went from Dec 2 to Dec 3; two container
restarts interrupted it, and it was resumed with the same command each time. 216 caught, 76
missed, 2 timeouts (`1246:9` `Game::trigger_matches_ctx -> Vec<EventInfo>` and `2870:9`
`Game::tag_triggering_event -> Vec<EventInfo>`, both with `vec![Default::default()]`), 4
unviable (`1656:37`, `2830:5` twice, `2840:5`): kill rate **74.1%** (218/294). Of the ten
half-1-region mutants only `1246:9` → `vec![Default::default()]` wasn't caught (it timed out,
which counts as a detection); the other nine were caught. The unmutated suite took 306 s.

**Triage.** The 76 survivors were classified from the code in three batches (32, 26 and 18), then
re-checked against the code at the final commit, which reversed none of the first two batches'
classes but replaced their engine-bug numbering (below). 34 are (b), killed by new tests; 5 show
engine bugs (D1–D5), fixed; 37 are equivalent (a) (the review moved `2323:25` to (b), killed by
its test, and found `1706:25` not equivalent after D3; see "Review" below). Every killing test
was checked by hand: the mutant applied alone to the final code (`delete field` and operator
mutants by their position, the match-arm and function-body mutants by hand), the test run and
failing, the file restored, the test passing. Every regression test of a fix fails without the
fixes (`git stash` of `range.rs` and `triggers.rs`) and passes with them. Tests and fixes:
`c78e743`. Line numbers below are the run's (`ef540ad`); merges since have moved most of them.

The re-run (`RERUN=1 scripts/mutants.sh triggers` at `6ea8f51`, the merge of the upstream branch
on top of the tests and fixes; the 76 survivors and the two timeouts, Dec 3, about seven hours):
36 caught, 40 missed, the two timeouts again. The caught are the 34 (b), `1569:25` (D1's test
kills it: its control, "attacks a player and isn't blocked", keeps the defending player in the
event, so deleting the field makes it trigger), and the mutant the re-run matched `1594:25` to,
whose code D5 removed: `1778:25` (the `Draws` arm's `amount`, caught in the first run too; the
match's diff similarity was exactly 0.50, which the script then didn't report as a weak match:
it reported only matches below 0.50, and since the review those at 0.50 too), which isn't
counted. The 40 missed are the 37 (a) the implementer classified, `1583:25` and `2324:25`
(equivalent since D2 and D4) and `1706:25` (not equivalent after D3: the review's Cryoshatter
case, M4 below). The review killed one of the 37 with a new test, `2323:25` (below), caught by
`RERUN=1 ONLY='triggers.rs:2374:25: delete field lki' scripts/mutants.sh triggers` at `f158f8e`
(`ONLY` matches the survivor's name in today's list, `2374:25` there). Final: **86.4%** (254/294:
216 + 35 + 1 caught, 2 timeouts), with 38 equivalent survivors, `1706:25` (M4) and one gone with
the code D5 removed (87.8%, 258/294, counting the four engine problems among the survivors not
caught, `1583:25`, `1594:25`, `1706:25` and `2324:25`, as killed, as for simultaneous.rs).

**Survivors killed by new tests (b)** (all in `tests/cr/r603_trigger_event_infos.rs` unless
another file is named; "custom" = compiled text on a custom card, because no pool card has the
wording, as half 1's `162:9` and `1298:40`):

- `1555:33` delete `objects` (`PlayerAttacked`): "those creatures" of "whenever two or more
  creatures you control attack a player" found nothing. Custom:
  `creatures_attacking_a_player_together_are_those_creatures`.
- `1636:25` delete `object` (`BlocksOrBecomesBlocked` with an attacker made blocked by an effect,
  CR 509.1h): Gift of the Woods' "it" found nothing after Curtain of Light.
  `an_enchanted_creature_blocked_by_an_effect_is_it` (Curtain of Light's ruling "Curtain of
  Light does trigger bushido abilities.").
- `1673:29` `&&`→`||` (`DealsDamage` to a player or planeswalker, an object recipient): Psychic
  Frog drew a card for combat damage to a blocking creature.
  `deals_combat_damage_to_a_player_or_planeswalker_ignores_damage_to_a_creature`.
- `1848:29` delete `counter_kind` (`CountersPut`): "put the same number and kind of counters"
  put none. Custom (every pool card with that body triggers on "you put", `CountersPutBy`):
  `the_same_number_and_kind_of_counters_as_were_put_on_another_creature`.
- `1871:29` delete `object` (`CountersRemoved`): custom
  `a_creature_a_counter_is_removed_from_is_it`.
- `1903:25` delete `object` (`BecomesUntapped`): Mesmeric Orb's "that permanent's controller"
  milled nothing. `mesmeric_orbs_ability_mills_the_untapped_permanents_controller` (its ruling,
  the abilities of the untap step wait for the upkeep).
- `1947:25` delete `lki` (`Sacrificed`): under limited range, a creature P1 controls and P2
  (out of P0's range) owns, sacrificed, was judged by its owner (the card in the graveyard), so
  Merchant of Venom didn't trigger (CR 801.7a, 603.10a; C4 of half 1 for sacrifice abilities).
  `merchant_of_venom_a_stolen_creature_sacrificed_is_judged_by_its_controller`
  (`tests/cr/r801_trigger_event_parties.rs`).
- `1984:25` delete `player` (`SpellCopied`): Mage Hunter's "they" of a copy was no one.
  `mage_hunter_makes_an_opponent_who_copies_a_spell_lose_life` (Twincast).
- `2021:21` delete the arm `Event::TookInitiative { .. } => "initiative"`: taking the initiative
  fell to the `"shuffle"` default and triggered Cosi's Trickster.
  `taking_the_initiative_isnt_shuffling_a_library` (its ruling, "that specifically contains the
  word “shuffle”").
- `2048:25` delete `player` (`Expend`): custom `an_opponent_who_expends_is_that_player`.
- `2059:25` delete `object` (`TokenCreated`): custom `a_token_you_create_is_it`.
- `2104:25`, `2105:25`, `2107:25` delete `object`, `player`, `mana` (`TappedForManaOfType`):
  "its controller adds one mana of any type that land produced" and "that player adds an
  additional {G}" added nothing. Custom (the pool's "tapped for {C}" cards add {C} to "you"):
  `a_land_tapped_for_a_type_of_mana_names_the_land_its_mana_and_the_player`.
- `2118:25`, `2119:25` delete `object`, `player` (`Cycled`): custom
  `the_card_cycled_is_it_and_its_cycler_is_that_player`.
- `2179:25` delete `player` (`RollDie`): custom `a_player_who_rolls_a_die_is_that_player`.
- `2204:25` delete `player` (`FlipCoin`): under limited range a coin flip won by a player out of
  range triggered Okaun, Eye of Chaos (CR 801.7, 705.2).
  `a_coin_flip_won_outside_range_doesnt_trigger_okaun` (`r801_trigger_event_parties.rs`,
  Zndrsplt's and Okaun's ruling "only the player who flipped the coin wins or loses the flip").
- `2215:25` delete `player` (`Mills`, only in Lo and Li's "an opponent discards a card or mills
  one or more cards"): custom `an_opponent_who_mills_is_that_player`.
- `2227:25` delete `player` (`CommitCrime`): a crime out of range triggered Patrolling
  Peacemaker. `a_crime_committed_outside_range_doesnt_trigger_patrolling_peacemaker`
  (`r801_trigger_event_parties.rs`).
- `2240:25`, `2241:25` delete `object`, `player` (`PhasesOut`): custom
  `a_creature_phasing_out_is_it_and_its_controller_is_that_player`.
- `2272:53` `&&`→`||` (`LoseControl` on a zone change): Khârn the Betrayer's "When you lose
  control of Khârn" triggered on any permanent of its controller leaving.
  `a_lose_control_of_itself_ability_ignores_another_permanent_leaving` (its ruling "You lose
  control of Khârn the Betrayer when it leaves the battlefield or another player gains control
  of it.").
- `2274:25` delete `object` (`LoseControl` on a zone change): Stolen Uniform's intervening "if
  it's attached to a creature you control" didn't look back at the Equipment destroyed while
  attached (CR 603.10a, 603.4). `stolen_uniform_looks_back_at_the_equipment_destroyed_while_attached`
  (the visible difference is an ability that then does nothing).
- `2333:66` `&&`→`||` (`SpellCountered`): Multani's Presence drew for an opponent's countered
  spell. `multanis_presence_ignores_an_opponents_spell_being_countered`.
- `2335:25` delete `object` (`SpellCountered`): custom `a_spell_youve_cast_that_is_countered_is_it`.
- `2427:21` `player_event` → `true` (`FirstTimeEachTurn` judged per player for every event):
  Angelic Cub targeted by one player and then by another got a second counter.
  `angelic_cub_isnt_targeted_for_the_first_time_by_a_second_player` (its ruling "Angelic Cub's
  first ability will trigger as long as it hasn't yet been the target of a spell or ability this
  turn.", with Twincast's copy as the second targeting).
- `2428:25` delete the `Where` arm of `player_event`: "Whenever an opponent gains life for the
  first time during each of your turns" (`FirstTimeEachTurn(Where { GainsLife, YourTurn })`)
  stopped counting each opponent's first time. Valgavoth's "for the first time during each of
  their turns" can't tell the difference (only the active player matches). Custom:
  `the_first_time_each_turn_an_opponent_does_something_is_counted_for_each_opponent`.
- `2482:25` delete `player` (`AttachChanged`): custom
  `an_aura_becoming_attached_to_an_opponents_creature_names_that_player`.
- `2527:25` delete `object` (`Phases`): custom `a_creature_phasing_in_is_it`.
- `2549:25` delete `player` (`DealtExcessDamage`): custom
  `a_creature_dealt_excess_damage_names_its_controller`.
- `2945:9`, `2946:9` delete the `AnyOf` and wrapper arms of `names_zone_left` (the fast path of
  `matched_zone_left` then missed a leaving condition inside an alternative or a qualifier):
  "Whenever a creature card leaves your graveyard or a Goblin enters under your control during
  your turn or ~ attacks" (`AnyOf([Where { AnyOf([leaves, enters]) }, Attacks])`) matched only
  by a card leaving the graveyard as it is reanimated was taken for a permanent entering, so
  Strict Proctor triggered (`ability-triggered-cause-is-the-event`). Custom:
  `a_qualified_leaving_alternative_isnt_a_permanent_entering`.
- `2976:9` delete the `AnyOf` arm of `on_sacrifice`: Hushbringer stopped "Whenever you sacrifice a
  creature or an opponent sacrifices a creature" (Hushbringer's ruling "An ability that triggers
  on an event that causes a creature to die will still trigger."). Custom (Kingpin, Wilson
  Fisk's "you sacrifice Kingpin or another creature" is one condition with an `Or` filter):
  `a_sacrifice_ability_with_alternatives_isnt_stopped_by_hushbringer`.
- `2323:25` delete `lki` (`AbilityResolved`; the review, classified (a) by the implementer): under
  limited range, a stolen Saga (History of Benalia, owned by a player out of the range of its
  controller's Narci, Fable Singer) exiled while its final chapter ability is on the stack was
  judged as the card in exile, by its owner, so Narci didn't trigger (CR 801.7, 801.2d; the
  Saga of the event is the Saga as it last existed).
  `narci_sees_the_final_chapter_of_a_saga_that_left_resolve_as_the_saga_last_existed`
  (`r801_trigger_event_parties.rs`, History of Benalia's ruling "the ability on the stack won’t
  be affected ... if it leaves the battlefield"; the Knights get +2/+1).

**Engine bugs (c)**, each fixed generally, with a regression test that fails before the fix
(numbered D, after half 1's C1–C5; the batch-2 triage's "C5" is D4):

- D1 (`1569:25`, delete `player` of `AttacksUnblocked`; CR 801.7, 509.3g, 506.5): the range
  exemption of `range-combat-trigger-events` covered only the bare "attacks", "blocks", "becomes
  blocked" and "blocks or becomes blocked", so a third player's "Whenever enchanted creature
  attacks and isn't blocked" (Farrel's Mantle; Cloak of Confusion enchants only a creature its
  controller controls, which can attack only players within that range, CR 801.3) or "attacks
  alone" (Bilbo's Ring) counted the defending player. `trigger_in_range` now asks
  `names_only_its_object`, which also accepts those two. Register
  `range-combat-conditions-combined` (provisional).
  `attacks_and_isnt_blocked_and_attacks_alone_ignore_the_defending_player_out_of_range`
  (`tests/cr/r801_trigger_event_parties.rs`, with "attacks a player and isn't blocked", which
  names the player, as the control).
- D2 (`1583:25`, delete `other` of `Blocks`; half 1's L4): the exemption didn't reach
  alternatives or qualifiers, so Luminous Wake ("Whenever enchanted creature attacks or blocks")
  on another player's creature didn't trigger when it blocked, or attacked, a player out of the
  Wake controller's range. `names_only_its_object` accepts `AnyOf` of accepted conditions, the
  wrappers `Batched`, `FirstTimeEachTurn`, `ThisTurn`, `UntilYourNextTurn`, `ThisCombat`,
  `ForAsLongAs`, `Noncombat`, and `Where` only with "during your turn" / "during an opponent's
  turn"; any other `Where` condition may name another party and keeps it (Godsend's "blocks or
  becomes blocked by one or more creatures"). Same entry.
  `attacks_or_blocks_ignores_the_other_party_out_of_range` (Luminous Wake, and "attacks or
  blocks for the first time each turn"), `barreling_attacks_delayed_ability_ignores_blockers_out_of_range`
  (Barreling Attack's `ThisTurn(BecomesBlocked)`; it triggers, and as it resolves it doesn't see
  the blockers out of range, CR 801.11, so +0/+0) and, unchanged by the fix,
  `a_qualifier_naming_the_blocking_creatures_keeps_them_in_the_event`.
- D3 (`1706:25`, delete `other` of `IsDealtDamage`; CR 801.7, 120.1): the source of the damage
  was part of the event of "is dealt damage", and for a "one or more" batch only its first source
  was checked. Binding Agony on a creature within range blocking an attacker of a player out of
  range didn't trigger. `IsDealtDamage` is now in `names_only_its_object`. Register
  `range-damage-received-events` (provisional). `is_dealt_damage_ignores_a_source_out_of_range`.
- D4 (`2324:25`, delete `other` of `AbilityResolved`; CR 801.2, 113.8, 608.2n): an ability that
  had resolved (zone `Nowhere`, no last known information) was judged by the owner of its source
  (`event_object_in_range`'s last fallback, and `object_in_range`'s holder), though an ability
  isn't a card and has a controller. Narci, Fable Singer didn't see the final chapter of a Saga
  its controller controls but a player out of range owns. Both functions now judge an ability by
  its controller wherever it is. `narci_sees_the_final_chapter_of_a_saga_owned_outside_range_resolve`
  (and the opponents within range lose life, P2 doesn't, CR 801.10). No judgment call: 801.2
  ("Objects controlled by players within a player’s range of influence are also within that
  player’s range of influence.") with 113.8's controller of an ability.
- D5 (`1594:25`, delete `amount` of `BecomesBlocked`; CR 509.3c, 603.2c): each "becomes
  blocked" event carried its number of blockers as its amount, which nothing reads but a batch's
  sum, so "Whenever one or more creatures you control become blocked, draw that many cards" drew
  one card per blocker. The amount is gone (the batch then counts its events, as for
  `Attacks`), also in `delayed_batches`. No pool card reads it (Big Spender, Hezrou, Neyith).
  `that_many_creatures_become_blocked_counts_the_creatures_not_their_blockers` (custom). The
  mutant's code is gone with the fix.

After D2 and D4 the survivors `1583:25` and `2324:25` are equivalent (the fields they delete are
cleared or judged by the same player), and `2325:25` is equivalent outright. `1706:25` isn't, after
D3 either (found by the review): Cryoshatter ("When enchanted creature becomes tapped or is dealt
damage, destroy it.", `AnyOf([BecomesTapped, Batched(IsDealtDamage)])`) isn't exempt, "becomes
tapped" not being a condition `names_only_its_object` accepts, so the source of the damage stays
part of its event: on another player's creature within its controller's range, dealt damage by a
source out of that range, it doesn't trigger, and with the field deleted it does, as
`range-damage-received-events` says it should (M4 below, not fixed). `1569:25` isn't either: D1's
test catches it through "attacks a player and isn't blocked", which keeps the player.

**Equivalent (a)**:

- Range checks a `Game::matches` already makes (the filter's object is range-checked by
  `sees_object`, and the deleted field holds that object or its controller): `1970:25`
  (`YouSacrifice` `player`), `2060:25` (`TokenCreated` `player`), `2164:25` (`ControlChanged`
  `object`: Risky Move reads `player`, the history clauses count events), `2528:25` (`Phases`
  `player`: "that player" compiles to `ControllerAsTriggered(TriggerObject)`), `2252:25`,
  `2253:25` (`BecomesUnattached` `other`, `player`: the Equipment itself, and `None` whenever
  the Equipment was attached to a permanent), `2216:25`, `2217:25` (`Mills` `objects`,
  `amount`: no referent; "that many" can't compile for Lo and Li's alternatives).
- Fields that hold the same thing as another (`1982:25` `SpellCopied` `object` = `spell`, as
  half 1's `1345:25`; `2275:25` `LoseControl` `lki` = `object`; `2336:25`, `2337:25`, `2338:25`
  `SpellCountered` `lki`, `spell`, `player`: no referent reads `spell` for this condition, the
  player is "you", and the card's owner is in range whenever its caster could cast it; `2390:25`,
  `2392:25` `AbilityTriggered` `object`, `player`: the bodies read `TriggerSpell`, and the cause
  was matched with range).
- No reader of an amount or a kind: `2049:25` (`Expend`), `2088:25` (`TappedForMana`), `2106:25`
  (`TappedForManaOfType`), `2504:25` (`CounterThreshold`: "the Nth counter is put on ~" has no
  "that many"); `2503:25` (`CounterThreshold` `object`: the condition is the source's own and
  its body says `This`).
- Combat infos no referent reads, and whose range check is cleared or redundant: `1592:25`,
  `1593:25` (`BecomesBlocked` `other`, `objects`: the bare condition is exempt, and since D2
  Barreling Attack's `ThisTurn` form and Hezrou's batch too; a batch's objects are its
  attackers, not their blockers; Neyith of the Dire Hunt's batch,
  `Batched(AnyOf([Fights, BecomesBlocked]))`, isn't exempt ("fight", M4), but its creatures are
  its controller's, so their blockers are those of players they attack, within that range, CR
  801.3), `1608:29`, `1618:29`
  (`BlocksOrBecomesBlocked` `other`, both loops: Godsend's `Where` keeps the partners, which
  `Exists` has already range-checked; they differ only if the first partner is out of range and
  another within it, which needs shared team turns with a limited range, equivalent in
  practice).
- Dead code: `1737:65` (`!=`→`==` in the first-strike exception of `BeginningOf`: no condition
  is "the beginning of the combat damage step"), `1739:94` `>`→`<` (`main_ok`: every check of
  the precombat main phase's beginning sees `main_phases == 1`), `1766:25` (`TriggerStep::Turn`
  is never made), `2386:57` (the catch-all cause arm of `AbilityTriggered`: every compiled
  cause has its own arm).
- `2325:25` delete `player` (`AbilityResolved`): since D4 the ability (`other`) is judged by this
  same player, and no pool body reads it.
- `2614:36` `+=`→`*=` (the order number of state triggers): equivalent in practice, as half 1's
  `601:44` and the others (ties keep push order in the stable sort).
- `2648:39` `>`→`>=` in `put_triggers_on_stack`: `ask_order` returns `[0]` for one item without
  asking.
- `2709:20` (the guard of `cast_self_x`, "When you cast this spell, ... X", → `false`): the stack
  context of such an ability reads the spell's X as it resolves (`Game::stack_ctx`), also from
  the spell's last information once it has left the stack (Old Stickfingers' ruling; Hydroid
  Krasis countered in `r_p013_resolve_first.rs` gains 2 under the mutant), so the value set as the
  ability is put on the stack matters only for targets that depend on X, and no "When you cast"
  ability has those (Oracle scan: Old Stickfingers, Gluttonous Hellkite, Genesis Hydra, Naya
  Soulbeast, Hydroid Krasis, Prossh, Photon Blast Barrage).
- `2732:45` `&&`→`||` (`t.saved.is_none() && !x_known` before `choose_before_targets`): that
  function acts only on an ability whose targets mention X and that pays {X} as it resolves, and
  the pool's one such ability, Relentless Dead's dies ability, is neither delayed (`saved`) nor
  one with a known X.
- `2819:38` `|`→`^` (the resolution count key of a triggered mana ability): bit 62 of a uid is
  clear, as half 1's `580:42`.
- `2915:38` (the `AnyOf` fast path of `matched_zone_left` → `false`) and `2944:5`
  (`names_zone_left` → `true`): the fast path only skips the full computation, which gives the
  same `false` when no alternative names a leaving.

**Review** (Dec 3). Kills re-checked one mutant at a time on the final code (the mutant alone,
its test failing, the file restored): 17 of the 34 (b), the twelve on real cards (`1636:25`,
`1673:29`, `1903:25`, `1947:25`, `1984:25`, `2021:21`, `2204:25`, `2227:25`, `2272:53`,
`2274:25`, `2333:66`, `2427:21`) and `1555:33`, `2428:25`, `2945:9`, `2946:9`, `2976:9`; and
`1569:25` with D1's test. Each fix reverted alone (D1 the two conditions, D2 the alternatives and
wrappers, D3 `IsDealtDamage`, D4 the two branches for abilities, D5 the amount): its regression
tests fail, and pass with it (reverting D2 also fails D3's test, Binding Agony's condition being
a `Batched`). Findings:

- `2323:25` isn't equivalent: killed by a new test (above), caught by its re-run.
- `1706:25` isn't equivalent after D3 (Cryoshatter, M4); `1592:25`'s reason corrected (Neyith's
  batch isn't exempt).
- Test error (1): `mesmeric_orbs_ability_mills_the_untapped_permanents_controller` cited Mesmeric
  Orb's ruling that the abilities "wait to be put on the stack until the upkeep starts" but
  passed as well if they were put on the stack and resolved in the untap step; it now checks
  that nothing has been milled as the upkeep begins and that the ability goes on the stack then.
- Engine bug, found and not fixed (eval.rs, CR 608.2h): Narci, Fable Singer's "that Saga's mana
  value" is 0 when the Saga has gone to another player's hand or a library before Narci's
  ability resolves (a stolen Saga returned to its owner's hand while its final chapter ability
  is on the stack, in any game): `Sel::TriggerObject` leaves out an object in a zone hidden from
  the ability's controller (right for an effect that acts on it), and `Value::ManaValueOf` has
  no fallback to its last known information (`Sel::TriggerLki`), which 608.2h says an effect
  that needs information from it uses. (The `2323:25` test exiles the Saga instead.)
  **Fixed (item triggers-fixes, Dec 4):** a value or player read from such an object
  (`Game::info_sel`: power, toughness, mana value, loyalty, counters, X, base power,
  aggregates, its controller or owner) falls back to `Sel::TriggerLki`;
  `tests/cr/r608_002h_trigger_object_last_known.rs`.
- Register: `range-combat-conditions-combined` no longer lists Cloak of Confusion among the
  cards affected (it enchants only a creature its controller controls), and says what the six
  rulings that mention a range of influence are about (one is a draw, Divine Intervention's);
  `range-damage-received-events` states the M4 limit (Cryoshatter). Every ruling of the 28
  cards the two entries name was read: none mentions a range of influence (only six rulings in
  the data do), and Binding Agony has none.
- Checked, no change: D5 changes no other "that many" (the rampage-like "for each creature
  blocking it" compiles to a count of the blockers, not the event's amount; no pool card reads
  `BecomesBlocked`'s amount); the batches of exempt conditions lose no range check by having
  their objects cleared (each object of a batch passed `Game::matches`, which range-checks it).
- `scripts/mutants.sh` reports a re-run match at exactly 0.50 as weak (the re-run of `2323:25`
  printed `1594:25 -> 1809:25` as one), and its usage says that `ONLY` matches the survivor's
  name in today's list.

**Latent, not fixed:**

- M1 (the batch-2 triage's L6; CR 801.7a, 603.10a): the dies cause of "[a creature] dying causes
  a triggered ability to trigger" copies the other ability's `object` (the card in the
  graveyard) but not its `lki`, so the range check judges the dead creature by its owner. No
  pool card: Strict Proctor, Aboleth Spawn and Firebender Ascension name entering or attacking.
  Fix: copy `info.lki`. **Fixed (item triggers-fixes-2, Dec 4).**
- M2 (L7): "~ becomes unattached from a permanent" doesn't require the object it left to be a
  permanent; an Aura (a Curse) with the text would trigger on leaving a player. Only Equipment
  have it. **Fixed (item triggers-fixes-2, Dec 4):** the object it left must be a permanent.
- M3: `delayed_batches::triggered_by_batch` lacks `check_batch_triggers`' special case for
  `Attacks` amounts (each attack event reports the size of the whole declaration); no card
  creates a delayed "one or more creatures attack ... that many" ability. (D5 removed the other
  such amount.)
- M4 (rest of half 1's L4): `names_only_its_object` keeps conservative limits: an alternative
  that isn't a combat or damage condition ("enters or attacks") keeps every party of the event,
  and so does a qualifier other than the two turn conditions (a combat condition under "while
  saddled", say). A pool card where it shows (the review, from `1706:25`): Cryoshatter ("becomes
  tapped or is dealt damage") keeps the source of the damage in its event, against
  `range-damage-received-events`. Whether a party is part of the event depends on the
  alternative that matched, which `trigger_in_range` doesn't know: the `AnyOf` arm of
  `trigger_event_infos` would have to record it in the event info. **Fixed for alternatives
  (item triggers-fixes, Dec 4):** the event info records the alternative that matched
  (`EventInfo::alternative`, also for a batched alternative), and `names_only_its_object`
  judges that one (Cryoshatter, "attacks or becomes untapped": tests in
  `tests/cr/r801_trigger_event_parties.rs`). The qualifier limit stays. (Shows on no pool card: item triggers-fixes-2, Dec 4.)
- M5: compiled referents with no antecedent: the player referent of "the final chapter ability
  of a Saga you control resolves" (`2325:25`) and of "[a permanent] entering causes a triggered
  ability to trigger" (`2392:25`) is `TriggerPlayer`; no natural text uses it. They could be
  `ControllerOf(TriggerSpell)`.
- Dead code to delete later (four of this half's equivalent survivors): the `main_phases > 1`
  guard (`1739`), `TriggerStep::Turn` and its `TurnBegan` arm (`1766`), the first-strike
  exception's second conjunct (`1737`), the catch-all cause arm of `AbilityTriggered`
  (`2386`). **Deleted (item triggers-fixes, Dec 4):** the guard, the variant and its arm, the
  whole first-strike exception (whenever the step matched, its second conjunct was false,
  since both damage steps are `TriggerStep::CombatDamage`), and the catch-all arm (an
  uncompiled cause is `false`).
- `scripts/mutants.sh` saves one diff per position (`mutants.out/diff/<file>_line_L_col_C.diff`),
  so when several mutants share a position the saved diff is the last one tested (`1739:94`'s is
  the caught `>=`, `2427:21`'s the caught `false`). The re-run's matching isn't affected: it
  compares the saved diff only with today's mutants of the same mutation, whose lines around
  the change are the same, so the sibling's diff picks the same one. Left as is.

### replacement.rs (full run)

A full run (`FULL=1 REV=eaa55a4 scripts/mutants.sh replacement`) of the file at `eaa55a4`: all
536 mutants, in one go from 2026-11-20 06:08 to 2026-11-21 13:15 UTC (31 hours, about 3.5
minutes per mutant; the machine never restarted, so no `RESUME` was needed). `REV=<commit>` is
back in `scripts/mutants.sh` (`eaa55a4`; the permissions.rs worktree had one, which its merge
dropped): the run, and any `RESUME` of it, measures that commit's tree while the tests for its
survivors are committed on top. 404 caught, 112 missed, 2 timeouts, 18 unviable: kill rate
**78.4%** (406/518).

The 112 survivors were classified from the code in seven batches, written while the run went on:
58 killable (b), 50 equivalent (a), and 4 engine bugs (c) (`607:60` and `622:23`, two mutants of
one bug, and `497:33` → `false` and `497:40` of another). The tests of batches 1–6 were
committed unbuilt while the run used the machine (`d834032`–`5396924`); batch 7's (`1954907`)
were checked by hand against their mutants once the run had ended. The triage also found five
engine bugs that no survivor showed, and one survivor, `681:9`, rested on a judgment call (the
spell's controller's CR 616.1 choice). Then the engine was fixed (`cac3507`–`8cfcfee`, eight
fixes with the register entries they needed, below), and the judgment calls of batches 4 and 7
were registered (`190bab0`). The fixes changed six classes, (b) to (a): `424:18` (both),
`1536:20`, `1981:50`, `1990:29` and `2206:49` (each below). And they removed the code of six
survivors: `497:33` (both), `497:40`, `607:60`, `622:23` and `681:9`.

The 112 survivors and the 2 timeouts were re-run at the fixed commit (`RERUN=1
scripts/mutants.sh replacement` at `190bab0`, about 9 hours). The fixes moved the code by 5 to
85 lines, and fix 1 re-indented the body of `replace_rec` inside a loop. Five names are no
longer generated (`497:33` both ways, `607:60`, `622:23`, `681:9`). The other 109 matched 108
mutants: 52 caught, 54 missed, and the 2 timeouts again. Three of those matches were wrong, all
in `replace_rec`. The script compared the diffs with their indentation, so after the
re-indentation:

- `566:76` and `583:63` matched unrelated mutants of the same kind (`576:38` and `589:85`, both
  caught), so `566:76` looked killed without being tested;
- `497:40`, whose code fix 2 deleted, matched `492:89`'s mutant (`515:68`).

The script now compares the diffs whitespace aside, and it reports a best match that is less than
half the same as a weak match (only `497:40` is, at 0.39). With that change `566:76` is `595:80`
and `583:63` is `612:67`. The two wrong lines were dropped from the re-run's `caught.txt`, and a
second re-run (`ONLY='replacement\.rs:(595:80|612:67): ' RERUN=1`) caught `595:80` and missed
`612:67`. Final: **51 caught, 55 missed** (all equivalent), and 6 survivors gone. Kill rate after
the new tests: **88.2%** (457/518: 406 + 51). Of the six gone, five were engine problems whose fix
does what the mutant did: `497:33` → `false`, `497:40`, `607:60`, `622:23`, and `681:9` once the
616.1 choice was decided (fix 4). Counted as killed, the way the simultaneous.rs entry counts
them, the rate is 89.2% (462/518). `497:33` → `true` was equivalent. Each test named below for a
(b) survivor was also checked by hand: with the survivor's mutant applied to `replacement.rs` at
`190bab0`, the test fails. Where two tests are named, every mutant fails at least one of them:
`2779:9` only the Lashknife Barrier test, `2782:9` only the Wickerbough Elder one, `2582:26` only
the Captain's Maneuver one, `2590:27` only the Lancers en-Kor one.

Line numbers below are the run's (`eaa55a4`). New tests are in `tests/cr/`. The same policy as
for permissions.rs `347:13` applies throughout: a mutant that adds or drops a question or an
option to an agent is observable (the agent protocol shows every decision), so a survivor that
changes only the questions is (b).

**Survivors killed by new tests (b)** (51):

- Keys (`numeric_key`). `283:53` `^`→`|`: the counter effects' pseudo-uids have every high bit
  set, so every permanent's shield key comes out the same. Two shielded creatures dealt damage at
  once share one "remove a shield counter" follow-up, and the second keeps its counter.
  `pyroclasm_removes_a_shield_counter_from_each_shielded_creature`
  (`r615_013_separate_prevention_effects.rs`; Swooping Protector's ruling "that damage is
  prevented and only one shield counter is removed"). `285:70` `^`→`&` (every player key the
  same): two protection abilities of one player merge their prevented-damage events (CR 615.13),
  and Selfless Squire triggers once.
  `two_runed_halos_preventing_two_attackers_damage_trigger_selfless_squire_twice` (same file;
  its ruling "Selfless Squire's second triggered ability doesn't trigger only when damage is
  prevented by its first triggered ability's effect.").
- Cover of Winter's division (`divide_per_source_prevention`, `r615_per_source_division.rs`,
  register `per-source-prevention-division`):
  - `317:72` `&&`→`||`: another creature's damage joins the group.
    `cover_of_winter_divides_each_creatures_damage_on_its_own` (its rulings "This prevention is
    applied creature by creature" and "you decide how to divide the prevention effect").
  - `329:26` `<`→`>`: a division is asked for one recipient and never for three.
    `cover_of_winter_divides_x_among_a_tramplers_two_blockers_and_you` (the ruling's own example,
    "You may prevent damage that would be dealt to the first creature, the second creature,
    and/or you, as long as the total amount of that creature's damage that would be prevented is
    X.").
  - `329:30`, `329:40` `||`→`&&`: a division is asked with one recipient, with X = 0, or with no
    more damage than X. `cover_of_winter_asks_for_no_division_when_there_is_nothing_to_divide`;
    the register entry now says when nothing is asked.
  - `344:24` (guard → `true`), `345:25`, `346:25`, `347:25` `&&`→`||`: an answer that isn't a
    division of X is accepted ([2, 2] for X = 2 prevents 4).
    `cover_of_winter_an_answer_that_isnt_a_division_of_x_prevents_x_in_order` ("as long as the
    total amount of that creature's damage that would be prevented is X").
- `replace_rec`:
  - `535:21` delete `!`: for damage that "can't be prevented or dealt instead to another
    permanent or player", only the redirections are kept, not dropped. Furnace of Rath stops
    doubling Lava Burst, and Palisade Giant takes it.
    `lava_burst_to_a_creature_isnt_redirected_but_is_still_doubled`
    (`r614_009_damage_that_cant_be_redirected.rs`; CR 614.9; Lava Burst's ruling "Prevention and
    redirection effects will have no effect on damage dealt by Lava Burst to a creature.").
  - `575:37` (guard → `true`), `575:39` `<`→`<=`: an answer one past the last option indexes out
    of bounds (a panic) instead of taking the default.
    `an_answer_one_past_the_last_replacement_option_applies_the_first_listed`
    (`r616_001_choosing_among_effects.rs`, `interp!("default-first-listed-choice")`).
  - `566:76` `==`→`!=`: after one part of an ability, the next effect applied without a question
    is the first candidate *not* of that ability.
    `master_biomancers_second_part_follows_before_the_next_choice` (same file; Master
    Biomancer's "as a Mutant" follows its counters, then P0 chooses between Grumgully's and Spike
    Feeder's own; CR 616.1, 616.1e, 616.1f). This is the survivor the first re-run matched
    wrongly.
  - `492:89` `==`→`!=`: an effect of the entry snapshot is added back only once every other
    pending effect is applied, one question fewer.
    `riot_from_a_rhythm_of_the_wild_returned_as_the_sphinx_enters_is_still_one_of_the_choices`
    (`r614_012_effects_of_a_permanent_that_leaves.rs`; Rhythm of the Wild's ruling "If Rhythm of
    the Wild leaves the battlefield at the same time that a nontoken creature enters the
    battlefield (most likely because that creature has a replacement effect, such as that of
    Rescuer Sphinx), that creature still gets a +1/+1 counter or haste.").
  - `598:24` (guard → `true`), `599:25` `&&`→`||`: an optional effect's question names a card the
    deciding player can't see, or one with no name ("... ()").
    `the_question_about_a_face_down_commander_names_nothing`, with the control
    `the_question_names_a_face_up_commander_put_into_its_owners_hand`
    (`r614_optional_replacement_prompts.rs`; CR 903.9b, 708.2a, 708.5).
- `replacement_options` and `replacement_candidates`:
  - `641:70` `<`→`>`: a text no other option shares gets the "(controlled by P0, object N)"
    suffix, and three or more identical texts lose it.
    `effects_with_the_same_text_are_told_apart_and_a_unique_one_is_named_by_its_text`
    (`r616_001_option_names.rs`: three Hardened Scales and Corpsejack Menace; Hardened Scales's
    ruling "If two or more effects attempt to modify how many counters would be put on a
    creature you control, you choose the order to apply those effects, no matter who controls
    the sources of those effects.").
  - `853:20` delete `!`, `855:49` and `855:68` `==`→`!=`: the moving object's own zone-change
    ability (CR 400.6) is pushed a second time, so rebound is offered against two copies of Nexus
    of Fate's own effect. `nexus_of_fate_with_rebound_offers_rebound_and_its_own_effect_once_each`
    (`r616_001_spells_leaving_the_stack.rs`, with Cast Through Time; Cast Through Time's ruling
    "you choose whether to apply the rebound effect or the other effect as the spell resolves" and
    Nexus of Fate's "Nexus of Fate’s last ability applies if it would be put into a graveyard in
    any way, including while it’s resolving.").
- Shields (`instance_matches`: `1121:9` → `true`, `1123:17` and `1124:17` `&&`→`||`): every
  shield "applies" to every damage event, so a shield on one permanent is divided among, or
  ordered for, damage to recipients it doesn't cover (CR 615.7).
  `pyroclasm_leaves_a_shield_on_one_creature_undivided` and
  `two_attackers_damage_to_a_player_isnt_ordered_for_a_shield_on_a_creature`
  (`r615_007_shields_and_other_recipients.rs`, Samite Healer's shield).
- The permanent as it would exist (`with_hypothetical_entry`,
  `r614_012_entering_counters_and_effect_order.rs`; CR 614.12, 616.2):
  - `1185:59` and `1188:59` `+=`→`*=`: the hypothetical permanent has none of the counters it
    enters with, so Sigarda's Summons doesn't make it an Angel for Metallic Mimic naming Angel.
    `a_creature_given_a_counter_by_grumgully_enters_as_an_angel_under_sigardas_summons` and
    `tribute_counters_make_ornitharch_enter_as_an_angel_under_sigardas_summons` (Ornitharch's
    ruling "If the opponent pays tribute, the creature will enter the battlefield with the
    specified number of +1/+1 counters on it. It won’t enter the battlefield and then have the
    +1/+1 counters placed on it."). (Dec 23, research-settled-1: this pinned a wrong reading. The
    hypothetical permanent no longer has those counters, by the ruling on Arixmethes; register
    `entering-counters-dont-count-as-it-enters`. The two tests now show the opposite, renamed
    `..._isnt_an_angel_as_it_enters_...` and `tribute_counters_dont_make_ornitharch_...`.)
  - `1262:42` `-`, `*`: what the putting effect says the permanent is (CR 611.2e) is timestamped
    before the permanent's own static abilities, against 613.7n.
    `mephidross_vampire_put_onto_the_battlefield_by_the_master_is_a_mutant_and_no_vampire` (The
    Master, Transcendent).
  - `1287:46` `-`, `1287:50` `*` and `-`: an "enters as" modification is timestamped before the
    611.2e effect.
    `otherworldly_escort_returning_under_master_biomancer_enters_as_a_spirit_detective_mutant`
    (Rhythm of the Wild's ruling "If a creature enters the battlefield with two instances of riot,
    you may choose to have it get two +1/+1 counters, one +1/+1 counter and haste, or two
    instances of haste."; register `entry-types-added-after-what-the-effect-says-it-is`).
- `1330:24` `&&`→`||` in `cant_enter`: any "[cards] in [zones] can't enter the battlefield" that
  covers the card's zone stops a face-down entry, whatever the face-down card is.
  `yedoras_face_down_forest_is_checked_as_a_forest_land_card`
  (`r614_017d_face_down_entry_restrictions.rs`: Yedora's Forest enters under Grafdigger's Cage and
  Weathered Runestone, not under Soulless Jailer; Yedora's ruling "The face-down card has no name
  or colors. Its only type is land, its only subtype is Forest" and Soulless Jailer's "Putting a
  permanent card onto the battlefield from a graveyard is an impossible action while Soulless
  Jailer is on the battlefield."; register `face-down-entry-checked-as-the-face-down-card`).
- `repl_event_matches`:
  - `1500:21` `&&`→`||`: "damage that would reduce your life total to less than 1" and Archon of
    Coronation apply to damage dealt to every player.
    `angels_grace_keeps_only_its_controllers_life_total_at_1` (the one-shot form) and
    `ali_from_cairo_keeps_only_its_controllers_life_total_at_1` (the static form), in
    `r614_001a_damage_reducing_your_life_total.rs` (Angel's Grace's ruling "It only changes the
    result of damage dealt to you.").
  - `1558:21` `||`→`&&`: Prairie Dog's "one or more +1/+1 counters" also adds to Blastoderm's fade
    counters. `prairie_dog_adds_only_to_plus1_counters_and_only_when_some_are_put`
    (`r614_001a_one_or_more_counters_of_a_kind.rs`; its ruling "If a creature you control would
    enter the battlefield with a number of +1/+1 counters on it on a turn where Prairie Dog’s last
    ability has resolved once, it enters with that many plus one instead."). The test's Memnite X
    = 0 part no longer contributes since fix 6.
- Prevention bookkeeping (`apply_replacement`):
  - `1860:43` `==`→`!=`, `1860:50` and `1860:67` `&&`→`||`: each uses up the wrong division entry,
    so two Covers of Winter dividing the same damage use up each other's parts.
    `two_covers_of_winter_each_prevent_their_own_part_of_a_tramplers_damage`
    (`r615_divided_prevention_parts.rs`, in all four orders; Cover of Winter's ruling "you decide
    how to divide the prevention effect").
  - `1857:33` `||`→`&&`, `1857:55` delete `!`: a division part is never used up, so a recipient
    that more of a source's damage is redirected to gets its part again, and the shield runs out
    before another recipient's part.
    `a_divided_shield_gives_a_recipient_its_part_once_when_more_damage_is_redirected_to_it` (same
    file: Divine Deflection divided among Siege Mastodon under Pariah, P0 and Wall of Wood; its
    ruling "you choose which of that damage to prevent if the chosen value for X won’t prevent all
    the damage"; register `shield-divided-among-recipients`). It still kills them after fix 7:
    the part of 0 moves and adds nothing.
  - `1918:51` `+=`→`*=`: "that damage" of a follow-up merged over simultaneous damage is the
    product. `angel_of_suffering_mills_twice_the_damage_two_attackers_would_deal_at_once`
    (`r615_005_followup_of_simultaneous_damage.rs`; 2 + 3 damage mills 10, not 12; CR 615.5).
    The existing Rock Hydra test has 2 + 2 = 2 × 2.
- Entering (`apply_replacement`):
  - `2022:29` `&&`→`||` in `AsEnters`: effects that already applied to the spell are re-stamped
    for the permanent. `painters_servant_turned_red_as_a_spell_is_red_and_its_chosen_color`
    (`r614_012_effects_on_the_spell_keep_their_timestamp.rs`: Chaoslace on the spell, blue
    chosen; CR 400.7a, 613.7b; Painter's Servant's ruling "This ability doesn't overwrite any
    previous colors").
  - `2107:55` `&&`→`||` in `EnterAsCopy`: a chosen creature out of the copy effect's
    controller's range of influence is copied anyway.
    `mystic_reflection_doesnt_copy_its_chosen_creature_once_a_player_out_of_range_controls_it`
    (`r614_001c_copy_entry_out_of_range.rs`: five players, range 1; CR 801.11, 801.13).
- Life floors, the entering view, event amounts and redirection (`apply_replacement`,
  `EnteringView`, `event_amount`):
  - `2272:53` `+`→`-`: a life floor counts the life the player gains in the same damage event
    (lifelink, CR 120.4d) the wrong way.
    `worship_counts_the_life_a_lifelink_blocker_gains_in_the_same_damage_event`
    (`r614_001a_life_floor_counts_lifelink_gained_at_once.rs`; Worship's ruling "It reduces your
    life total to 1, not the damage to 1.").
  - `2682:9` (`EnteringView::controller_override` → `None`), `2682:13` `==`→`!=`: Uphill
    Battle's "Creatures played by your opponents enter tapped." reads a land's owner instead of
    the player who plays it.
    `uphill_battle_taps_its_controllers_dryad_arbor_an_opponent_plays_from_their_graveyard`
    (`r614_012_land_played_from_another_players_graveyard.rs`: P0 plays P1's Dryad Arbor from P1's
    graveyard with Shaman's Trance and Crucible of Worlds; Dryad Arbor's ruling "Dryad Arbor is
    played as a land."). Overturns October's (a) for `1786:9`.
  - `event_amount` (`2778:5` → `None` and → `Some(1)`, `2779:9` and `2782:9` delete the
    damage/life and counters arms): an event that a `Subtract` leaves at 0 is kept. Two tests:
    - `wickerbough_elder_entering_under_vizier_of_remedies_has_no_minus1_kind_to_move`
      (`r614_001a_counters_reduced_to_none.rs`: with the mutants Nesting Grounds offers an empty
      -1/-1 kind; Vizier of Remedies's ruling "it enters with that many counters minus one" and
      Nesting Grounds's "You choose which kind of counter to move as that ability resolves.");
    - `deathtouch_damage_lashknife_barrier_reduces_to_0_makes_no_excess_damage`
      (`r614_deathtouch_damage_reduced_or_redirected_away.rs`: with the mutants Typhoid Rats' 1,
      reduced to 0, still makes 1 damage lethal for Aegar's excess-damage trigger; Aegar, the
      Freezing Flame's ruling "Even 1 damage dealt to a creature from a source with deathtouch is
      considered lethal damage"; register `deathtouch-lethal-for-excess-by-damage-dealt`).

    The triage expected fix 6 to make their counters half equivalent, but a `Subtract` that the
    mutants leave at 0 still records the kind. Overturns October's (a) for `1875:5`.
  - `2582:26`, `2590:27` `>`→`>=` in `RedirectNext`: a 0-damage event is added for the new
    recipient, or for the old one when the shield redirects all of the damage.
    `a_redirection_of_the_next_0_damage_deals_none_of_the_deathtouch_damage_elsewhere` (Captain's
    Maneuver for X = 0) and `deathtouch_damage_lancers_en_kor_redirects_makes_no_excess_damage`,
    in the same file (with the same ruling and register entry).

**Engine bugs (c)**, each fixed generally, with a regression test that failed before the fix
(numbered as in the commits; 5 and 10 were judgment calls only, registered in `190bab0`):

- **Fix 1: the depth guard cut long chains** (CR 614.5, 616.1f; the survivors `607:60` and
  `622:23` (`depth + 1` → `depth * 1`, so the chain stops growing `depth`), found with
  `424:18`). Once 33 effects had been applied or declined along an event's chain, `replace_rec`
  returned the event unmodified, so 34 Hardened Scales turned Battlegrowth's one counter into
  34, not 35. A step that yields one event (or declines an optional effect) now goes on in a
  loop. The bound is `MAX_REPLACEMENT_STEPS` = 4096 steps, which only a loop reaches: `applied`
  bounds every real chain (CR 614.5), and the one effect that may apply again, the junkyard rule
  (CR 717.6), ends in the command zone. Raising the bound alone overflowed the stack at 300
  Hardened Scales (a debug `replace_rec` frame is about 9.9 KB). Tests:
  `thirty_four_hardened_scales_each_add_a_counter` and
  `three_hundred_hardened_scales_each_add_a_counter` (`r616_001_long_replacement_chains.rs`;
  Hardened Scales's ruling "Each additional Hardened Scales you control will increase the number
  of +1/+1 counters placed on a creature you control by one."). Overturns October's (a) for
  `233:18` ("no real chain gets near 32 levels"). Commit `cac3507`.
- **Fix 2: after a copy effect, the effects of a permanent that leaves were lost** (CR 614.12,
  616.1f, 616.2; the survivors `497:33` → `false` and `497:40`, which behave as the fix does).
  `EntrySnapshot` keeps an entering permanent's effects when a permanent that generated them
  leaves as it enters (Rhythm of the Wild's ruling above). It was taken once. So once a copy,
  control, face or face-down effect had changed how the permanent enters, the snapshot no longer
  matched, and nothing was kept: Clone entering as a copy of Rescuer Sphinx that returns
  Grumgully, the Generous lost Grumgully's counter. The snapshot is now retaken at every step
  until a permanent leaves (the arm `Some(sn) if sn.obj == m.obj => {}` is deleted; F2 of the
  triage, register `entry-effects-of-a-leaving-source`, provisional; since the merge with
  user-decisions-nov20b, at every step, see the review below). Tests:
  `a_clone_entering_as_rescuer_sphinx_returning_grumgully_still_gets_its_counter` (Clone's
  ruling "Any "as [this creature] enters" or "[this creature] enters with" abilities of the
  chosen creature will also work") and
  `metallic_mimics_effect_for_a_sphinx_made_a_mutant_still_applies_once_the_sphinx_returns_it`
  (4 counters; 3 under F1, which retakes the snapshot only when the entry's mode changes), both
  in `r614_012_effects_of_a_permanent_that_leaves.rs`. Commit `cac3507`.
- **Fix 3: copies lost the entry abilities that other effects grant them** (CR 614.12, "... and
  continuous effects that already exist and would apply to the permanent."; found triaging batch
  2). Once a permanent was entering as a copy (or with another face up), its own "enters"
  abilities were taken from the copiable values (or that face's characteristics) alone. So Clone
  entering as a copy of Grizzly Bears under Rhythm of the Wild had no riot. Inside the
  hypothetical entry, the entering object's abilities are now its computed ones: copied
  abilities with the same links, keywords' derived abilities, grants. Test:
  `clone_entering_as_a_copy_under_rhythm_of_the_wild_has_riot`
  (`r614_012_copies_have_granted_entry_abilities.rs`, CR 702.136a). Commit `cac3507`.
- **Fix 4: a spell's "exile this card instead of putting it anywhere else" wasn't one of the
  effects to choose from** (CR 616.1, 616.1e, 614.15, 702.34a, 701.6a, 608.2n; the survivor
  `681:9`, `self_replacement_applies` → `true`, (b) at triage pending this decision). A
  countered or resolving flashback (aftermath, jump-start, harmonize) spell was exiled by the
  keyword directly, so its controller could never choose Dauthi Voidwalker's "exile it with a
  void counter" or Valgavoth, Terror Eater's effect. Now `counter_or_fizzle` (stack.rs) and
  `keyword_impls::choose_resolved_spell_destination` propose the move to the owner's graveyard,
  where the keyword's static ability is one candidate among the others. Feather, the Redeemed's
  question still comes first, and a spell's own "Exile this spell." (paradigm) goes through the
  new `kw::own_instruction_destination`. Removed as dead code:
  `KeywordRules::countered_destination` and its four impls, `kw::countered_destination`,
  `keyword_impls::countered_spell_destination`, `Game::self_replacement_applies`. Register
  `leaving-the-stack-exile-among-other-replacements` (decided). Tests:
  `a_countered_flashback_spell_under_rest_in_peace_is_exiled_by_the_effect_its_controller_chooses`
  (it replaces batch 3's no-choice test) and
  `a_flashback_spell_leaving_the_stack_under_dauthi_voidwalker_gets_a_void_counter_only_if_chosen`
  (`r616_001_spells_leaving_the_stack.rs`; Think Twice's ruling "A spell cast using flashback
  will always be exiled afterward, whether it resolves, is countered, or leaves the stack in
  some other way."). `rulings/r_s14_rebound.rs`'s
  `flashback_exiles_the_card_whatever_else_would_apply` now expects the question. Commit
  `9892ff4`.
- **Fix 6: a kind of counter with no counters** (CR 122.5, 614.1c; batch 5's latent note, found
  triaging `1536:20`). A destination's "with X counters" for X = 0 (Abuelo's Awakening, Vision
  Quest) proposed a 0-counter event, and the permanent got that kind with 0 counters. Nesting
  Grounds' "Choose a kind of counter" offered it: Sphere of the Suns returned for X = 0 had
  "+1/+1" before "charge", and the default moved nothing. `perform_move_now`'s entering loop now
  skips a count of 0, as every "enters with" path already did. Test:
  `sphere_of_the_suns_returned_with_no_additional_counters_has_only_charge_counters_to_move`
  (`r614_001c_no_counters_of_a_kind.rs`). Commit `530639a`.
- **Fix 7: a division part on damage redirected before the dividing effect is applied was lost**
  (CR 615.7, 614.9, 616.1; Cover of Winter's ruling above, Divine Deflection's "If damage is
  dealt to multiple permanents you control, or is dealt to you and at least one permanent you
  control, you choose which of that damage to prevent if the chosen value for X won’t prevent
  all the damage. ..."; found triaging `1857:33`/`1857:55`). `per_source_division` is keyed by
  the damage as it was proposed. With Pariah's redirection applied first, Divine Deflection
  divided [Mastodon 1, P0 1, Wall 1] prevented 2, and the Mastodon died. The new
  `Game::move_division_parts`, called by the `Redirect` and `RedirectNext` arms, moves the parts
  of the effects not yet applied with the damage, up to the amount moved (a part of 0 goes too).
  Tests: `a_divided_shields_part_goes_with_damage_redirected_before_the_shield_is_applied`,
  `a_cover_of_winter_part_goes_with_damage_redirected_before_the_cover_is_applied` and
  `a_divided_shields_part_of_0_goes_with_damage_redirected_to_a_creature_dealt_none`
  (`r615_divided_prevention_parts.rs`). The register entries `shield-divided-among-recipients`
  and `per-source-prevention-division` each got the sentence, with the old behavior as an
  alternative. Commit `d3c238c`.
- **Fix 8: static grants of abilities that work only on the stack stayed on the permanent** (CR
  400.7, 400.7a, 400.7b, 611.3d, 702.51a; outside this file, found triaging `2022:29`).
  `perform_move`'s CR 400.7a loop rewrote every effect naming a resolving permanent spell to
  name the permanent. So Memnite cast with Chief Engineer's convoke kept convoke on the
  battlefield, and wasn't 3/3 under Muraganda Petroglyphs. `next_spell` now records a static
  ability's grant that doesn't function on the battlefield in the new
  `Game::stack_only_effects`, which the loop leaves behind. `functions_on_battlefield` also
  reads `AddKeywordOwnCost` and `AddAbility` (Henzie's blitz). Tests:
  `memnite_cast_with_chief_engineers_convoke_has_no_abilities_on_the_battlefield` and
  `memnite_cast_with_archway_of_innovations_improvise_keeps_it_on_the_battlefield` (a resolved
  ability's effect still follows, CR 400.7a, 611.2f), in
  `r400_007b_grants_that_dont_function_on_the_battlefield.rs`. Register
  `cast-grant-have-after-cast` updated. Commit `530639a`.
- **Fix 9: a move's cause and its exile link were one field** (CR 614.6, 616.1f, 607.2b,
  801.13a; found triaging `2206:49`). To link an exiled card, the `MoveInstead` arm overwrote
  `MoveEv::source` with the effect's source. So once the discarding player's own exile effect
  (Rest in Peace, madness) applied first, Mind Rot's discard was no longer an opponent's doing,
  and Nephalia Academy wasn't offered. The link is now `EtbInfo::exiled_with`. It is read by the
  linked exile, the counters an exiled card is given, the face-down exile piles and merged
  permanents' moves; `DiscardCausedBy`, the range of influence, the commander and ante rules
  keep reading the cause. Tests:
  `nephalia_academy_still_applies_to_a_discard_its_controllers_rest_in_peace_exiles` and
  `nephalia_academy_still_applies_to_a_discard_madness_exiles_and_then_it_cant_be_cast`
  (`r616_001f_discard_still_caused_by_the_opponent.rs`; Nephalia Academy's rulings "When you
  apply Nephalia Academy’s effect, the card was still discarded." and "If you discard a card
  with madness, you’ll choose whether to exile it or put it on top of your library. If you put
  it on top of your library, you can’t cast it using madness."). Commit `8cfcfee`.

**Equivalent survivors (a)** (55), missed by the re-run:

- Keys. `126:29` (`EtbInfo::copied_values`'s guard → `true`): `copy_values` is only written
  together with `copy_of`, for the same object, and every caller passes the `copy_of` object.
  `226:36` (`JUNKYARD_KEY = u64::MAX / 717`): the key is only compared with the same object's
  other static keys (ability uids counted from 1, 0, `u64::MAX - 1..3`, Silhouette's object id),
  none of which can be about 2.6·10^16.
  `284:46` `|`→`^`, `285:47` and `285:70` `^`→`|`: the operands share no bits. `284:39` `<<`→`>>`
  (an instance key is the bare instance id): keys are only compared for equality, and instance ids
  (below 2^32) still differ from every static key (an object id of at least 1 in the high 32 bits)
  and every player key (bits 62 and 63 set). `285:40`, `285:47` `^`→`&`, `285:63`: a player key
  loses the player (and the tag bits) but keeps its index. Player keys come only from players'
  protection, whose one consumer, `merge_prevention_events`, merges by recipient and key, and a
  player key's recipient is its own player. October's `1207:74` (the key losing the player, left
  "(b) not killed") is this case.
- `424:18` `>`→`==`, `>=` ((b) at triage, (a) since fix 1): the guard is now `depth >
  MAX_REPLACEMENT_STEPS`. The mutants take at most 4,096 steps instead of 4,097, which only a
  loop, or a chain of 4,097 effects on one event, reaches. The 33-, 34- and 300-Hardened-Scales
  tests pass with them.
- `434:35` (the entry branch's guard → `true`: every move is looked at as a hypothetical entry).
  For a move that isn't to the battlefield, the branch adds only entry effects, which need a move
  to the battlefield, or a counter effect listed twice under one key (a finality counter's), which
  is still one option. Its other differences (`entering_chars`, the own `Where` abilities, the
  snapshot) are read only for an entry, and `with_hypothetical_entry` restores what it changes.
- `584:18` (`next_part.is_none()` → `true`, → `false`), `583:63` (`ability_of(c) == a` → `!=`):
  the parts of one ability (Master Biomancer, the kicker creatures' "enters with A and with B",
  two instances of one keyword) apply to the same event and stay applicable, and none of them
  makes an effect of an earlier class applicable. The abilities whose parts are in different
  classes never have two parts among one class's candidates. So the ability these keep or drop
  as `parts_of` has no part left to find, or the next step offers just that one part.
- `733:17` (delete the `Where` arm of `replacement_candidates::entry`): it matters only for a
  `Where` nested in a `Where`, which no card compiles to.
- `763:46` (`f != o.face` → `false`: the other face an object enters with is never looked up).
  Inside the hypothetical entry the object already has that face, and since fix 3 its abilities
  there are its computed ones. Outside it, the face's characteristics give only its own `Where {
  EntersBattlefield(Source) }` abilities, and only Primeval Spawn has one (single-faced).
- `855:58` (`&&`→`||` in the CR 400.6 dedupe of the object's own zone-change abilities): it
  differs only for an object outside every zone (a token being created, a merged permanent's card
  component). No such object has an own zone-change replacement that applies to its entering, and
  the mutant pushes no second copy.
- `869:18` (`entering_now` → `true`: entering sources are skipped for counters put on any
  object): the only counters put while entering objects' statics are collected are the ones the
  entering permanents enter with, on themselves.
- `1039:28` `&&`→`||`, `1039:24` `>`→`>=` (keyword prevention offered for 0 damage, or in the
  `EntryOnly` scope): no damage event of 0 reaches the candidates (CR 120.8: `deal_damage_batch`
  drops 0 damage, and the pipeline drops an event left with 0), and no damage event is looked up
  in the `EntryOnly` scope.
- `1287:46` `*` (`S * 2 + k`): S is at least 2 there, so every "enters as" modification stays
  after everything at S and S+1, in the same order.
- `1359:25` (`&&`→`||` in a resolved "can't enter" rule effect): dead code. Only Worms of the
  Earth's static pattern makes a `CantEnter` or `CantEnterBattlefield` restriction, and no effect
  creates one, so no rule effect holds one.
- `1484:25` (GainLife), `1487:25` (LoseLife), `1499:25` (LifeLossFromDamage), `1582:25`
  (CreateTokens), `1592:24` (CreateTokensMatching), each `>`→`>=`: no event of 0 is proposed (CR
  119.10, 120.8; the token functions skip 0) or produced (the actions multiply, add, keep the
  number or drop an event left with 0).
- `1536:20` `>`→`>=` in `PutCountersBy` ((b) at triage, by the policy: two Vorinclexes were asked
  to order a return with 0 counters; (a) since fix 6): no counter event of 0 is proposed any more.
  Its test, `no_counters_put_leaves_two_vorinclexes_nothing_to_order`, stays.
- `1537:55` (`x == k` → `!=` in `PutCountersBy`'s kind check): `PutCountersBy` is only built
  with `kind: None`.
- `1665:35`, `1702:39` (`m.to == Zone::Battlefield` → `true` in `used_by_this_entry` and in the
  batch record). Every limited-use instance has one use and is about an entry, a draw, damage, a
  destruction, a loss of the game or a skipped combat phase, never another zone change. Unlimited
  instances are never looked up in the batch list.
- `1711:31` (`used.contains(&id)` → `false`): every limited-use effect has one use, and
  `saturating_sub` keeps 0 at 0.
- `1750:17` (delete the `Hand | Library | Graveyard` arm for the player who reveals the card): a
  card in those zones is controlled by its owner (CR 108.4a, 400.3), so both arms name the same
  player.
- `1772:21` (delete `ReplacementAction::Prevent => (None, None)`): the match falls through to
  `_ => (None, None)`.
- `1816:33` (`budget_key.is_some()` → `true`): with no key, the used budget sums no records.
  `1857:52` (`… || !unpreventable`): the extra effects have no division entry, and damage that
  can't be prevented takes 0 off. `1865:65` (`prevented > 0` → `>= 0`): a record of 0 adds 0.
- `1965:25` (delete `object` from the event info an "enters with" amount is evaluated with): no
  "enters with" amount in the pool reads the event's object.
- `1981:50` (`**n > 0` → `>=` among the kinds of counter on Blue, Loyal Raptor) and `1990:29`
  (`n > 0` → `>=` for a plain "enters with"), both (b) at triage and (a) since fix 6. No
  permanent has a kind with 0 counters any more, and the `(kind, 0)` that `1990:29` adds is
  skipped as the permanent enters (in the hypothetical permanent, every reader ignores a kind with
  0 counters). The two tests stay (Blue's copy returned for X = 0; Gorma with no creature dead).
  `1985:34` (`n > 0` → `>=` in the each-kind loop): its amount is always 1.
- `2206:49` (`&&`→`||` for the exile link in `MoveInstead`; (b) at triage, (a) since fix 9): the
  condition now sets only `exiled_with` and `link`. They are read for a move to exile, and
  `exiled_with` also for the counters a card is given as it moves to a zone other than the
  battlefield, but no `MoveInstead` destination other than exile gives counters. And no exile
  `MoveInstead` lacks a source. Its test stays (a CR 616.1f check, Darksteel Colossus).
- `2273:73` (`<`→`<=` in the life floor): at `life - amount == floor`, the replaced amount is
  `amount` itself.
- `2475:28` (guard → `true`), `2476:29` (`&&`→`||`): the only other `Subtract(Diff(..))` the
  compiler makes, "half that damage", gives the half either way (October's `1600:28`).
- `2670:24`, `2675:9`, `2675:15` (`EnteringView::chars`'s guard; `controller`): the view is only
  ever asked about the entering object, and `controller` is never called (`controller_override`
  answers first).
- `2783:9`, `2784:9` (delete `event_amount`'s `CreateTokens` and `Action` arms): no legal card
  subtracts from a token creation or a keyword action.
- `2792:39` (`FOLLOW_IT = vars::USER * 4242`): it is the key of one rider's fresh context, and
  both sides use the constant.
- `2891:17` (delete the `Where` arm of `watches`): no keyword-action pattern is wrapped in a
  `Where`.
- `2885:9`, `2889:13` (`statics_or_instances_have_action` and `watches` → `true`, the fast
  path): the extra work is a `run_post_replacement_effects` at the start of each keyword action.
  The only difference in the pool is Eye for an Eye's rider before Undead Alchemist's mill, which
  runs just before the milled cards move rather than just after, within one modified event, as the
  unmutated engine does too when an effect watches the mill (Bruvac the Grandiloquent). Only the
  order of the events in the event feed changes: the review applied the `2885:9` mutant and found
  the triggered abilities listed the same (Undead Alchemist's for the milled creature cards, then
  Sun Droplet's for Eye for an Eye's damage). Counted as no difference: the rules don't order the
  parts of one modified event, and nothing is checked between them (register
  `parts-of-one-modified-event-unordered`, pinned with and without Bruvac by
  `a_riders_damage_and_the_mill_that_replaced_its_event_trigger_together_whatever_their_order`,
  `r614_006_parts_of_one_modified_event.rs`).

**Gone with the fixes** (6): `497:33` (`true`, (a), and `false`, (c)), `497:40` ((c)), `607:60`
and `622:23` ((c)), `681:9` ((b); fix 4 does what it did). The `+`→`-` forms of `607:60` and
`622:23` were caught in the run. Fix 1 turned those expressions into `depth += 1` statements,
whose `-=` and `*=` mutants are mutants of new code, not survivors.

**The timeouts**, `378:9` (`replace_entering` → `vec![]`) and `424:9` (`replace_rec` →
`vec![]`), timed out again: every replaced event comes back as nothing, so an object that a
state-based action moves stays where it is, and the check repeats forever. These are detections.

**Not fixed / notes:**

- The step bound itself: a chain of more than 4,097 effects on one event (4,098 Hardened Scales)
  would be cut, against CR 616.1f. No game reaches it short of a loop, and 300 Hardened Scales is
  the longest chain tested.
- Latent, no card (batch 4):
  - `with_hypothetical_entry` keeps the counters the object had in its previous zone (a card
    exiled with Dauthi Voidwalker's void counter and played as a land), though the new permanent
    has none (CR 122.2, 400.7).
  - For a face-down entry, the hypothetical permanent gets the listed characteristics as a
    `Duration::Permanent` effect in layers 4–7, not as the layer-1b face-down values that
    `perform_move` creates. With today's cards the two agree.
  - In the hypothetical permanent, the keyword counters it enters with get the object's own
    timestamp, while on the battlefield they're put after the 611.2e effect (Xu-Ifit,
    Osteoharmonist's return with Tayam, Luminous Enigma's vigilance counter). Nothing reads an
    entering permanent's keywords.
- Readings the implementer left without a register entry, registered by the review (below):
  `2107:55`'s test reads CR 801.11 as applying to the object a copy effect copies
  (`copy-effect-doesnt-see-an-original-out-of-range`); the question about a face-down permanent
  names no card (`598:24`'s test, `replacement-question-names-the-card-as-it-is`); the parts of
  one modified event are unordered (`2885:9`/`2889:13`, `parts-of-one-modified-event-unordered`);
  an extra or missing question to an agent is observable (the policy of this section and of
  permissions.rs `347:13`, `questions-only-for-a-choice`).
- The new code (`replace_rec`'s loop and bound, `move_division_parts`, `exiled_with`,
  `stack_only_effects`, `own_instruction_destination`, the `functions_on_battlefield` cases, the
  zero-count skip, and the review's ordering of a spell's own effects) hasn't had its own mutants
  run.
- Register entries. New ones:
  - `entry-effects-of-a-leaving-source` (replacement-prevention, `cac3507`), provisional;
  - `face-down-entry-checked-as-the-face-down-card` (replacement-prevention, `190bab0`),
    provisional;
  - `entry-types-added-after-what-the-effect-says-it-is` (characteristics-layers, `190bab0`),
    provisional;
  - `deathtouch-lethal-for-excess-by-damage-dealt` (combat, `190bab0`), provisional;
  - `leaving-the-stack-exile-among-other-replacements` (replacement-prevention, `9892ff4`),
    decided: the CR text and Feather's ruling agree.

  Updated (all decided): `per-source-prevention-division` (when Cover of Winter asks nothing,
  `d834032`; fix 7) and `shield-divided-among-recipients` (fix 7), `cast-grant-have-after-cast`
  (fix 8), and `simultaneous-entries-ordered-by-controller` (a cross-reference to the first new
  entry). The four provisional ones, with their rules and rulings:
  - `entry-effects-of-a-leaving-source`: the effects that applied just before their source left
    the battlefield still apply (fix 2, F2). Rules: 614.12 "... To determine which replacement
    effects apply and how they apply, check the characteristics of the permanent as it would exist
    on the battlefield, taking into account replacement effects that have already modified how it
    enters the battlefield (see rule 616.1), continuous effects from the permanent’s own static
    abilities that would apply to it once it’s on the battlefield, and continuous effects that
    already exist and would apply to the permanent."; 616.1f "Once the chosen effect has been
    applied, this process is repeated (taking into account only replacement or prevention effects
    that would now be applicable) until there are no more left to apply."; 616.2 "A replacement or
    prevention effect can become applicable to an event as the result of another replacement or
    prevention effect that modifies the event."; 611.3b "The effect applies at all times that the
    permanent generating it is on the battlefield or the object generating it is in the
    appropriate zone."; 613.1 "The values of an object’s characteristics are determined by
    starting with the actual object. ... Then all applicable continuous effects are applied in a
    series of layers in the following order:". Rulings:
    - Rhythm of the Wild (2019-05-03), above;
    - Rescuer Sphinx (2019-05-03): "You choose whether to return a nonland permanent and which one
      to return for Rescuer Sphinx’s ability while it’s entering the battlefield. No player may take
      actions between the time you choose which permanent to return and the time Rescuer Sphinx is
      on the battlefield with a +1/+1 counter." and "If the returned permanent had an ability that
      would otherwise have triggered when Rescuer Sphinx enters the battlefield (such as that of
      Kronch Wrangler), that ability won’t trigger.";
    - Clone (2025-10-02): "Any enters abilities of the copied creature will trigger when Clone
      enters. Any "as [this creature] enters" or "[this creature] enters with" abilities of the
      chosen creature will also work.";
    - Grumgully, the Generous (2019-10-04): "If a non-Human creature enters the battlefield as a
      copy of a Human creature, it won't get a +1/+1 counter. Similarly, if a Human enters as a
      non-Human creature, it will get a +1/+1 counter.";
    - Metallic Mimic (2017-02-09): "Even though Metallic Mimic is a Shapeshifter, other
      Shapeshifter creatures you control won't get a +1/+1 counter unless you chose Shapeshifter as
      Metallic Mimic entered the battlefield. If you do, that creature must be entering the
      battlefield as a Shapeshifter to get a +1/+1 counter. It won't get a +1/+1 counter if it
      enters the battlefield as a copy of a non-Shapeshifter creature.";
    - Master Biomancer (2013-01-24): "To determine how many additional +1/+1 counters a creature
      enters with, use Master Biomancer's power as that creature is entering.".

    Provisional because no ruling covers an effect that became applicable through another (616.2)
    whose source then leaves.
  - `face-down-entry-checked-as-the-face-down-card`: Yedora, Grave Gardener's face-down card is
    checked against "[cards] in [zones] can't enter the battlefield" as the Forest land card it is
    turned into. Rules: 708.3 "Objects that are put onto the battlefield face down are turned face
    down before they enter the battlefield, so the permanent’s enters-the-battlefield abilities
    won’t trigger (if triggered) or have any effect (if static)."; 708.2 "Face-down spells and
    face-down permanents have no characteristics other than those listed by the ability or rules
    that allowed the spell or permanent to be face down. ..."; 708.2a "... A permanent that enters
    the battlefield face down also has these characteristics unless otherwise specified by the
    effect that put it onto the battlefield face down or allowed it to be cast face down. ...";
    701.40a "To manifest a card, turn it face down. It becomes a 2/2 face-down creature card with
    no text, no name, no subtypes, and no mana cost. ..."; 614.17d "... To determine which “can’t”
    effects apply, check the characteristics of the permanent as it would exist on the battlefield,
    ...". Rulings:
    - Yedora, Grave Gardener (2021-04-16): "The face-down card has no name or colors. Its only type
      is land, its only subtype is Forest, and its only ability is "{T}: Add {G}."";
    - Grafdigger's Cage (2019-07-12): "Look at the card as it exists in your graveyard to determine
      whether it can enter the battlefield. For example, Sculpting Steel can be put onto the
      battlefield as a copy of a creature, but Phyrexian Metamorph can't be put onto the
      battlefield, even if it would copy a noncreature artifact." and "Manifesting a card from a
      graveyard or library is an impossible action while Grafdigger's Cage is on the
      battlefield.";
    - Weathered Runestone (2021-02-05): "Look at the card as it exists in your graveyard or library
      to determine whether it can enter the battlefield. If it’s a double-faced card, use its
      front-face characteristics only.";
    - Kunoros, Hound of Athreos (2020-01-24): "Look at the card as it exists in your graveyard to
      determine whether it can enter the battlefield. ...";
    - Soulless Jailer (2023-02-04), above.

    Provisional because no ruling covers a face-down entry whose effect lists characteristics, and
    "as it exists in your graveyard" can be read as the face-up card.
  - `entry-types-added-after-what-the-effect-says-it-is`: Master Biomancer's "as a Mutant in
    addition to its other types" applies after Otherworldly Escort's "It's a Spirit Detective".
    Rules: 611.2e "If a resolving spell or ability both puts a nontoken permanent onto the
    battlefield and creates a continuous effect stating that the permanent “is [characteristic],”
    that it “has [characteristic],” or that it doesn’t have a particular characteristic, that
    continuous effect applies simultaneously with the permanent entering the battlefield. ...";
    613.7n "If a continuous effect generated by a static ability of an object and a continuous
    effect generated by a resolving spell or ability that applies to that object would receive a
    timestamp simultaneously, such as due to an effect that puts that object onto the battlefield
    and sets its characteristics (see rule 611.2e), the continuous effect from the object’s own
    static ability receives an earlier relative timestamp."; 613.7a "A continuous effect generated
    by a static ability has the same timestamp as the object the static ability is on, or the
    timestamp of the effect that created the ability, whichever is later. ..."; 613.7b "A
    continuous effect generated by the resolution of a spell or ability receives a timestamp at the
    time it’s created."; 614.1c "Effects that read “[This permanent] enters with . . . ,” “As [this
    permanent] enters . . . ,” or “[This permanent] enters as . . . “ are replacement effects.";
    614.12 (above). Ruling: Master Biomancer's only one (2013-01-24, above); Otherworldly Escort
    has none. Provisional because a judge could give the Mutant type Master Biomancer's timestamp
    (613.7a), and then "It's a Spirit Detective" overwrites it.
  - `deathtouch-lethal-for-excess-by-damage-dealt`: deathtouch makes 1 damage lethal for excess
    damage by the damage dealt, not the damage assigned. Rules: 702.2c "Any nonzero amount of
    combat damage assigned to a creature by a source with deathtouch is considered to be lethal
    damage for the purposes of determining if excess damage is being dealt."; 120.10 "Some
    triggered abilities check whether a permanent has been dealt excess damage. These abilities
    check after the permanent has been dealt damage by one or more sources. If those sources
    together dealt an amount of damage to a creature greater than lethal damage, excess damage
    equal to the difference was dealt to that creature. ..."; 120.8 "If a source would deal 0
    damage, it does not deal damage at all. ..."; 614.9 "Some effects replace damage dealt to one
    battle, creature, planeswalker, or player with the same damage dealt to another battle,
    creature, planeswalker, or player; such effects are called redirection effects. ...". Ruling:
    Aegar, the Freezing Flame (2021-02-05): "Even 1 damage dealt to a creature from a source with
    deathtouch is considered lethal damage, so any amount greater than that will cause excess
    damage to be dealt, even if the total amount of damage isn't greater than the creature's
    toughness. Note that a source of damage having deathtouch has no effect on damage dealt to
    planeswalkers.". Provisional because 702.2c says "assigned".

**Review** (the reviewer of `mutation-2` for replacement.rs):

- Each fix's regression tests fail with the fix reverted alone: fix 1 (the bound back at 32:
  the 34- and 300-Scales tests), 2 (the arm restored: both `entry-effects-of-a-leaving-source`
  tests), 3, 4 (the whole commit's engine part reverted: its two tests and the rebound file's), 6,
  7 (both calls removed: the three tests), 8 (the skip removed: the convoke test; every grant
  left behind: the Archway control; without the `AddKeywordOwnCost` case, removed with the
  `AddAbility` one: Henzie's two blitz tests in `tests/cards/spell_keyword_grants.rs`; no test
  pins the `AddAbility` case alone, new code) and 9 (the cause overwritten again: both Nephalia
  Academy tests).
- An engine problem in fix 4: the keyword's exile was listed after the other effects (the
  spell is the newest object), so a default answer applied Dauthi Voidwalker's first and a
  countered or resolving flashback, jump-start, harmonize or aftermath spell got a void counter,
  which Dauthi Voidwalker's controller may then play; before fix 4 the keyword's exile applied
  with no choice. `replace_rec` now lists a spell's own effects first as it leaves the stack, as
  `choose_resolved_spell_destination` lists rebound or buyback first (register
  `default-first-listed-choice`, `leaving-the-stack-exile-among-other-replacements`). Test:
  `by_default_a_spell_leaving_the_stack_is_exiled_by_its_own_keyword_with_no_void_counter`
  (`r616_001_spells_leaving_the_stack.rs`, all four keywords, countered and resolving; it fails
  without the ordering). Nexus of Fate countered under Rest in Peace is now shuffled into its
  owner's library by default (its own effect first), where Rest in Peace's was first before.
  Probed, not committed: under Rest in Peace (either player's), Leyline of the Void and Wheel of
  Sun and Moon the card is exiled whichever order is chosen (Wheel of Sun and Moon first: the
  bottom of the library, then the keyword's exile, CR 616.1f).
- Merged with user-decisions-nov20b, which landed while this item ran: `EntrySnapshot` keeps
  the effects determined as an entering event is proposed whatever happens to their source
  (Ixidron turning Grumgully face down; the user's decision of Nov 20 in
  `simultaneous-entries-ordered-by-controller`), adds them back at each step only while they
  still apply to the permanent as it would now exist (`Game::still_modifies`), and no longer
  compares the battlefield. Fix 2 is kept on top: the snapshot is taken again at each step, the
  effects that apply then with those kept, so an effect made applicable at a later step (after a
  copy effect, or through another effect, CR 616.2) is kept too once its source leaves
  (`entry-effects-of-a-leaving-source` rewritten to match). Both sides' tests pass
  (`r614_012_effects_of_a_permanent_that_leaves.rs`, `rulings/entering_together_order.rs`).
- Four register entries for the readings above: `questions-only-for-a-choice` (policy, decided),
  `replacement-question-names-the-card-as-it-is` (policy, decided),
  `copy-effect-doesnt-see-an-original-out-of-range` (interpretation, provisional: no rule or
  ruling names a copy effect with the limited range of influence option; a judge could let the
  choice made within range, or Mystic Reflection's last-known-information ruling, carry the copy)
  and `parts-of-one-modified-event-unordered` (interpretation, decided), each cited by the tests
  that pin it.
- The four provisional entries' quotations were checked against the CR and the rulings data, and
  every ruling of the cards each one involves was read (all dates): none settles them.
- Spot checks of (a) reasons against the code at `eaa55a4`: `126:29`, `226:36`, `733:17`,
  `1039:24`/`1039:28`, `1287:46` `*`, `1484:25`–`1499:25`, `1537:55` (`PutCountersBy` is built
  only by `r122_counters_put_by.rs`, with `kind: None`), `1772:21`, `2273:73`, and `2885:9` (by
  running it, above): they hold.

### mana.rs (fresh sample)

A fresh 1-in-10 sample (`REV=28d51e9 SAMPLE_SHARD=1 scripts/mutants.sh mana`) of the file at
`28d51e9`: round-robin shard 1/10 (October's was 0/10), 26 of its 256 mutants, 2026-12-02 18:05
to 19:25 UTC (80 minutes). 19 caught, 5 missed, no timeout, 2 unviable (`30:9`
`ManaType::color` → `Some(Default::default())` and `887:5` `requirements` →
`Some(vec![Default::default()])`: `Color` and `Req` have no `Default`): kill rate **79.2%**
(19/24). The fix and its tests are `acec0ed`; the re-run (`RERUN=1 scripts/mutants.sh mana`
at that commit, 19:51 to 20:15 UTC) found `354:30` and `588:34` no longer generated (their
functions are gone) and re-ran the other three: all missed, as triaged. After: **79.2%**
(19/24), all remaining survivors equivalent; counting the engine problem `588:34` showed as
killed, as for simultaneous.rs, 83.3% (20/24). Line numbers below are the run's (`28d51e9`).

- `mana.rs:588:34: replace && with || in SpendRules::is_empty`: **(c) engine bug**, CR 609.4b.
  `is_empty`'s one caller, `solve_payment` (`mana_abilities.rs`), turned off the one-type
  constraint of "Add three mana of any one color." (Gilded Lotus; `ManaSource::one_type`,
  small-fixes-8) whenever any mana could be spent as though it were mana of another type, and
  every planned unit was passed to its source as the type it would be *spent as*. With the
  mutant, rules with only `as_color` (Sunglasses of Urza: "You may spend white mana as though it
  were red mana.") counted as empty, so the constraint stayed on and no test noticed. Without
  it, the bug: with Sunglasses of Urza and Gilded Lotus alone, Lightning Helix ({R}{W}) was
  offered, planned as {R} and {W} from the Lotus, the Lotus made {R}{R}{R} (its one choice
  follows the first planned type) and the cast was reversed ("can't pay mana"); Coiling Oracle
  ({G}{U}), which no one color pays, was offered too; and an Azorius Guildgate planned to pay
  Lightning Bolt's {R} asked "Choose mana type" between {W} and {U}, where {U} reversed the cast.
  CR 609.4b: spending mana as though it were another type "doesn't change what mana was actually
  spent", so the plan has to make mana its abilities can make. Fix: each planned unit records
  the types it could be made as and what each may be spent as (`Unit::made`); a unit of one type
  fits a symbol only if one type it could be made as may be spent as that symbol's type and as
  every type its source's other units already pay as (`Planner::fits`, `one_paid` replacing
  `one_kind`), the source's one type is one such, the type most of its symbols ask for where
  it pays them all (`Planner::one_made`), and every other unit is made as its planned type where
  its ability makes that type, otherwise as the first type that may be spent as it
  (`Unit::made_as`): mana is spent as though it were another type only where it has to be (the
  review's change, below). Without as-though rules each type is spent only as itself, so
  planning is unchanged.
  `SpendRules::is_empty` lost its only caller and was deleted. Regression tests
  (`tests/cr/r609_004b_spend_as_though_one_type_mana.rs`, both fail without the fix):
  `gilded_lotus_white_mana_pays_lightning_helix_with_sunglasses_of_urza` (the Lotus makes
  {W}{W}{W}, one left over; Coiling Oracle not offered) and
  `a_dual_land_planned_to_pay_red_with_sunglasses_of_urza_is_tapped_for_white` (no question;
  a scripted {U} answer is never consulted). The `automatic-mana-payment` register entry says
  how such mana is made (609.4b quoted). No ruling of Sunglasses of Urza, Gilded Lotus, Azorius
  Guildgate, Lightning Helix, Lightning Bolt or Coiling Oracle covers it (the first two have
  none); Celestial Dawn's "If you do, and the spell or ability checks the actual color of the
  mana, it can tell the difference" (2004-10-04) agrees.
- `mana.rs:354:30: replace == with != in ManaCost::reduce_colored`: **(a) equivalent**. Nothing
  in the workspace calls `reduce_colored` (colored cost reductions go through
  `cost_rules`/`spell_costs`); the function was deleted with the fix.
- `mana.rs:223:56: replace + with * in ManaCost::parse` (`&rest[start + 1..end]` becomes
  `&rest[start * 1..end]`, so the symbol's text keeps its opening `{`): **(a) equivalent**.
  `ManaSymbol::parse` trims every leading and trailing `{` and `}` first, so `{2` and `2` parse
  alike, whatever the input.
- `mana.rs:156:13: delete match arm ["∞"] in ManaSymbol::parse` and `mana.rs:159:20: replace
  match guard c.len() == 2 && c.starts_with('H') with false in ManaSymbol::parse`: **(a) out of
  scope**, as October's `98:13`/`147:13`. In `data/oracle_cards.jsonl.gz` (mana costs and Oracle
  text of every face) {∞} appears only on Mox Lotus (Unhinged) and Urza's Fun House (Unfinity),
  {HR}/{HW} only on Mons's Goblin Waiters and Little Girl (Unhinged), and {½} on Flaccify and
  Cheap Ass (Unhinged): none is legal in any format (`docs/DEFERRED.md`, "Cards not legal in any
  format"). The engine's own {∞}, the unpayable cost of an object with no mana cost (CR 118.6,
  `cost_rules::unpayable`), is built directly and never parsed; "∞ — [ability]" (CR 702.186) is
  an ability word, not a mana symbol.

The implementer found no other engine bug in the neighbourhood; the review found one in the
planner (below). The pool solver's `matches_color` and `pays_colorless` agree with the
planner's widening of unit types for the rules cards give (as-though colors, colorless-only,
snow mana as any color); they would differ only for a type both spent only as colorless and
spent as though it were a color, which no card makes (Celestial Dawn's white mana isn't "other
mana").

**Review** (the reviewer of `mutation-2` for mana.rs):

- Both regression tests fail with the fix reverted (`mana.rs` and `mana_abilities.rs` as at
  `ef540ad`: their casts fail), and so does a third the review added for the other spend rules,
  `gilded_lotus_makes_white_mana_for_colored_symbols_under_celestial_dawn` (under Celestial Dawn
  Coiling Oracle was offered and its cast failed: the Lotus wasn't made white).
- A problem in the fix, not counted as an engine bug (the implementer's unlanded code):
  `Unit::made_as` and `Planner::one_made` took the first type in the ability's order that may
  be spent as the planned type, so with Sunglasses of Urza on the battlefield Birds of Paradise
  paid Firespout's {R/G} with {W} (Firespout then dealt no damage: no {R} was spent) and Gilded
  Lotus made {W}{W}{W} for Lightning Bolt, where before the fix both made red. Mana is now spent
  as though it were another type only where it has to be: a unit is made as its planned type
  where its ability makes that type, and mana of one color as the color most of its symbols ask
  for where that color pays them all (CR 609.4b: "it doesn’t change what mana was actually
  spent"; Celestial Dawn's ruling of 2004-10-04: "If you do, and the spell or ability checks the
  actual color of the mana, it can tell the difference."). Test:
  `mana_is_spent_as_though_it_were_another_type_only_where_it_has_to_be` (both cases; it fails
  with the first version and passes before the fix). `automatic-mana-payment` says so.
- An engine bug, found by probing hybrid symbols (CR 107.4e; in the planner since mana of one
  type was planned as one type, small-fixes-8's `a43cdf9`): a unit of one type paid a hybrid
  symbol only as the first half it could be, so Gilded Lotus alone didn't pay Toluz, Clever
  Conductor ({W/U}{U}{U/B}: the {U} fixed the Lotus's color, then {W/U} was tried only as {W}),
  nor {W/U}{U/B} (the first symbol taken as {W} leaves no color for the second).
  `Planner::try_each` now tries a unit of one type as each type the symbol allows that fits its
  source's others; any other unit only as the first, as before (the half it pays doesn't change
  what else it can pay). Tests (`r107_004e_hybrid_paid_with_mana_of_one_color.rs`, both failing
  without the change): `gilded_lotus_pays_toluz_hybrid_symbols_as_blue` (offered, cast,
  {U}{U}{U} all spent) and `mana_of_one_color_pays_the_hybrid_half_the_rest_of_it_pays` (a
  custom {W/U}{U/B} creature leaves one {U}; {W/U}{B/R} isn't offered).
- Checked: `reduce_colored` and `SpendRules::is_empty` have no callers left in the workspace
  (it builds without warnings); `ManaSymbol::parse` trims the brace `223:56` keeps; {∞}, {H*}
  and {½} appear only on the six Un-set cards named, none legal in any format, and the engine's
  {∞} is built by `cost_rules::unpayable`, never parsed; the counts above match
  `target/mutants/mana/` and `mana-rerun/`.

### sba.rs (fresh sample)

A fresh 1-in-10 sample (`REV=5ec4cd1 SAMPLE_SHARD=1 scripts/mutants.sh sba`) of the file at
`5ec4cd1`: round-robin shard 1/10 (October's was 0/10), 17 of its 168 mutants, 2026-12-02 22:10
to 22:58 UTC (47 minutes; the unmutated baseline took 258 s to build and 281 s to test). 16
caught, 1 missed, no timeout, no unviable: kill rate **94.1%** (16/17). The fix and its tests
are `3850b0c`; the re-run (`RERUN=1 scripts/mutants.sh sba` at that commit, 2026-12-02 23:30
to 23:40 UTC) found the survivor at `301:50` and missed it again, as triaged. After: **94.1%**
(16/17), the one survivor equivalent. Line numbers below are the run's (`5ec4cd1`).

- `sba.rs:296:50: replace || with && in Game::check_sbas` (704.5p, `!(is_aura || is_equipment
  || is_fortification)` becomes `!(is_aura || is_equipment && is_fortification)`): **(a)
  equivalent**, by the code path alone (unlike October's `293:34`, the first `||` of the same
  expression, whose equivalence rests on the rules and `layers.rs` never letting an Aura stop
  being an enchantment). The two differ only for a permanent that isn't an Aura and is an
  Equipment or a Fortification but not both. The attachment check reaches this last `else if`
  only after the branch above it, `(is_equipment || is_fortification) && !o.is_creature() &&
  !o.is(CardType::Battle)`, has failed, so such a permanent here is a creature or a battle, and
  the condition's first two disjuncts already make it true. For whatever reaches this
  disjunct (neither creature nor battle), `is_equipment` and `is_fortification` are both false,
  and both versions read `!is_aura`. The disjunct itself is exercised: Song of the Dryads on
  Holy Strength (`song_of_the_dryads_on_an_aura_or_equipment_unattaches_it`, an Aura that lost
  its subtype) would fail if it were dropped (Holy Strength would stay attached).

**Engine bug found nearby** (the 704.5m/n branches above the survivor; CR 701.3a "An Aura,
Equipment, or Fortification can't be attached to an object or player it couldn't enchant,
equip, or fortify, respectively.", 301.5 "An Equipment ... can't legally be attached to
anything that isn't a creature.", 301.6 (the same for Fortifications and lands), 704.5n "If an
Equipment or Fortification is attached to an illegal permanent or to a player, it becomes
unattached from that permanent or player."). `attach::legal_attachment` judged a permanent by
the first of its attachment subtypes it had (Aura, then Equipment, then Fortification), so a
permanent with two was checked only as the first. With Mycosynth Lattice and Bludgeon Brawl
("Each noncreature, non-Equipment artifact is an Equipment ...") every Aura is an Aura
Equipment (Bludgeon Brawl's ruling of 2011-06-01: "an Aura enchantment that somehow becomes an
artifact in addition to its other types will also become an Equipment"): Wild Growth on a
Forest and Curse of the Pierced Heart on a player stayed attached, though each is an Equipment
attached to a permanent it can't equip or to a player. And Bludgeon Brawl makes Darksteel
Garrison a Fortification Equipment with equip {2}, which could equip Grizzly Bears, a creature
it couldn't fortify. Fix: `legal_attachment` requires the object to be legal as each
attachment subtype it has (a land creature such as Dryad Arbor can be both equipped and
fortified); the 704.5m check asks `legal_aura_attachment` (the Aura rules alone), so an Aura
illegal as an Aura goes to the graveyard (704.5m), and one legal as an Aura but not as an
Equipment becomes unattached (704.5n), then goes to the graveyard as an unattached Aura
(704.5m) on the next check. The implementer called this no judgment call (701.3a and 704.5n
read the same for an object with one subtype or several, and Bludgeon Brawl's ruling, "If you
try to attach the Aura Equipment to a creature it can't legally be attached to, it remains
where it is.", holds an Aura Equipment to its Aura rules); the review registered the order of
704.5n and 704.5m, with the entry rules and 704.5n's scope, as the provisional
`aura-equipment-legal-as-each-subtype` (below). Regression tests
(`tests/cr/r704_005n_several_attachment_subtypes.rs`, both fail without the fix):
`an_aura_equipment_on_a_land_or_a_player_becomes_unattached_then_goes_to_the_graveyard`
(Holy Strength on a creature stays, with both bonuses) and
`a_fortification_that_is_also_an_equipment_attaches_only_to_a_land_creature` (Darksteel
Garrison under Bludgeon Brawl falls off its Forest, equipping Grizzly Bears and fortifying a
Forest don't move it, equipping Dryad Arbor does). (Since Dec 24 that test uses Dan Lewis: by
the user's answer in `equipment-replaces-other-artifact-types`, Bludgeon Brawl's Equipment
replaces the Fortification type, so under it the Garrison equips any creature.)

Also checked, no bug: an Equipment or a reconfigure Equipment that becomes a creature, an Aura
that becomes a creature (unattached, then graveyard: Encroaching Mycosynth's and Mycosynth
Lattice's rulings), an Aura or Equipment Song of the Dryads makes a land, Clues that stop being
Equipment (Armed with Proof), and bestowed Auras (their own state-based action) are all tested
already; an Equipment attached to a player becomes unattached (`legal_attachment` allows only
Auras on players).

**Review** (the reviewer of `mutation-2` for sba.rs):

- The survivor's equivalence holds at `5ec4cd1` and at the fixed commit (the expression is
  unchanged, at `301:50` after the fix). cargo-mutants replaces the operator's text, so the
  mutant compiles as `!(is_aura || (is_equipment && is_fortification))` (`&&` binds tighter):
  it differs only for a permanent that isn't an Aura and is exactly one of Equipment and
  Fortification, which reaches the last `else if` only as a creature or a battle. The counts
  above match `target/mutants/sba/` (16 caught, 1 missed) and `sba-rerun/` (1 missed); the
  file had 168 mutants at `5ec4cd1` (`cargo mutants --list`), so shard 1/10 is mutants 1, 11,
  ..., 161.
- Both regression tests fail with the fix reverted (`attach.rs` and `sba.rs` as at `5ec4cd1`:
  Wild Growth and the Curse stay attached; Darksteel Garrison equips Grizzly Bears).
- Two problems in the fix, not counted as engine bugs (the implementer's unlanded code), both
  from `can_attach` now judging every subtype. (1) An Aura Equipment could enter the
  battlefield only attached to something legal as both: under Mycosynth Lattice and Bludgeon
  Brawl, Replenish left Wild Growth and Curse of the Pierced Heart in the graveyard, Show and
  Tell left Wild Growth in hand, and an effect putting Wild Growth onto the battlefield
  attached to a Forest left it where it was. Before the fix it entered by the Aura rules, as
  CR 303.4f ("a legal object or player according to the Aura’s enchant ability and any other
  applicable effects") and 303.4i ("can’t legally enchant", which 301.5e names for an
  Equipment that's also an Aura) say. Entry now asks `attach::can_enchant` (the Aura rules
  alone; `aura_entry_hosts`, `entry_attachment`): the Aura Equipment enters, then becomes
  unattached and goes to the graveyard. (2) Animate Dead under Lattice and Brawl, an Aura
  Equipment attached to a creature card in a graveyard, was unattached by the new 704.5n
  branch (`legal_attachment` refuses an Equipment off the battlefield) and put into the
  graveyard before its ability returned the creature. 704.5n is about "an illegal permanent
  or ... a player", so that branch now unattaches only from a permanent or a player; Animate
  Dead returns the Bears and attaches to them (-1/-0 and +2/+0).
- Register: the reading is a judgment call (no rule or ruling addresses an Aura Equipment
  attached to something it can't equip, and a judge could read 701.3a as making the land or
  player illegal for 704.5m too, putting it into the graveyard by the first check), now the
  provisional `aura-equipment-legal-as-each-subtype`, with the entry rules and 704.5n's scope.
  Every ruling of Bludgeon Brawl, Mycosynth Lattice, Encroaching Mycosynth, Animate Dead,
  Replenish, Wild Growth, Danitha, Benalia's Hope, Darksteel Garrison and Dan Lewis was read
  (Holy Strength and Curse of the Pierced Heart have none); the nearest the CR comes, 303.4d's
  Aura that's also a creature ("becomes unattached, then is put into its owner’s graveyard"),
  and Mycosynth Lattice's 2009-10-01 ruling agree with the order chosen.
- Review tests (same file): `an_aura_equipment_enters_by_the_aura_rules_then_becomes_unattached`
  (Replenish, and a move attached to a Forest, with Darksteel Garrison entering unattached by
  301.5e) and `an_aura_equipment_attached_to_a_card_in_a_graveyard_stays_attached` (Animate
  Dead). Each fails with its change reverted (the entry change whole and for a named host
  alone, the 704.5n scope); with the other reading (the Aura Equipment put into the
  graveyard by the first check) the implementer's first test and the entry test fail.
- Checked, no regression: the other callers of `can_attach` and `legal_attachment` (the attach
  primitive behind equip, fortify and "attach" effects, `attach_each`, `attach_choice`, bestow's
  state-based action; Retether, Takklemaggot, Storm Herald and aura swap judge cards in hand or
  graveyards, which Bludgeon Brawl doesn't make Equipment, and their entry then goes through
  `entry_attachment`); equip targets "target creature you control", and an equip it can't
  complete does nothing as it resolves (CR 701.3b). Noted, not changed: Show and Tell offers an
  Aura with nothing it could enchant (its choice is a stored selection, which `only_enterable`
  doesn't filter); the card then stays in hand (CR 303.4g), and none of Show and Tell's rulings
  forbids the choice (Thieves' Auction's does, for its own card).

### turn.rs (fresh sample)

A fresh 1-in-10 sample (`REV=35a296e SAMPLE_SHARD=1 scripts/mutants.sh turn`) of the file at
`35a296e`: round-robin shard 1/10 (October's was 0/10), 27 of its 266 mutants, 2026-12-03 00:27
to 01:38 UTC (71 minutes; the unmutated baseline took 243 s to build and 257 s to test). 23
caught, 3 missed, no timeout, 1 unviable (`195:9` `TurnState::default_schedule` →
`vec![Default::default()]`: `Step` has no `Default`): kill rate **88.5%** (23/26). The tests
for the survivors are `7f44d09`, the fixes of the engine bugs found next to them `02eb67b` and
`671f5bf`; the re-run (`RERUN=1 REV=02eb67b scripts/mutants.sh turn`, 2026-12-03 02:07 to 02:18
UTC) found the three survivors at `505:30`, `945:51` and `1185:87` and caught all three.
After: **100%** (26/26). Line numbers below are the run's (`35a296e`).

- `turn.rs:503:30: replace || with && in Game::begin_step` (CR 514.3a, `did_something ||
  !self.stack.is_empty()` in the cleanup step): **(b) missing test**. With `&&` the cleanup step
  gave priority only when `settle` did something *and* the stack wasn't empty, i.e. only when
  an ability triggered: a state-based action alone gave no one priority and no second cleanup
  step followed. Every earlier 514.3a test (14, from
  `triggers_during_cleanup_give_priority_and_another_cleanup_step` to the rulings tests of
  discards and delayed triggers in cleanup) has an ability trigger there. Killed by `a_creature_dying_in_cleanup_gives_priority_without_a_trigger`
  (`tests/cr/r514_003a_state_based_actions_in_cleanup.rs`: Giant Growth, then Black Sun's
  Zenith for two -1/-1 counters, on Grizzly Bears; as Giant Growth ends the Bears are 0/0, die
  (704.5f), the active player gets priority with an empty stack, another cleanup step begins,
  and that one gives no priority).
- `turn.rs:943:51: replace - with + in Game::expire_through_next_untap_step` (the `n > 2`
  branch of "doesn't untap during its controller's next N untap steps"): **(b) missing test**,
  for text no card in the pool prints. The compiler reads "next two untap steps" and "next
  three untap steps" (`oracle/patterns/paper_combat.rs`, `doesnt_untap_next_n_steps`), but
  compiling every paper card finds `Duration::ThroughNextUntapSteps` only on Telekinesis, with
  2 (an `n` of 2 takes the other branch, `ThroughNextUntapStep`). With the mutant a count of
  three grew at each untap step and the permanent never untapped. Killed by the hand-built
  `a_creature_stays_tapped_through_its_controllers_next_three_untap_steps`
  (`tests/cr/r502_003_next_n_untap_steps.rs`: "Tap target creature. It doesn't untap during
  its controller's next three untap steps." compiled from text; tapped after three of its
  controller's untap steps, untapped after the fourth).
- `turn.rs:1179:87: replace == with != in Game::expire_until_next_turn` (a replacement effect
  "until the end of your next turn" becomes "until end of turn" as its controller's next turn
  begins): **(b) missing test**, for an effect no card creates. With `!=` the replacement became
  "until end of turn" as the *next other* player's turn began and ended with that turn, not
  lasting through its controller's next turn. The same compile of every paper card finds the
  duration on 97 card faces, all permissions to play cards, control-changing, rule (Teferi,
  Timeless Voyager's "can't phase in") or ability-granting effects and delayed triggers
  (Season of the Bold); no replacement or prevention effect, and the replacement grammar's leading durations
  (`replacement_grammar::duration_prefix`) stop at "until your next turn" (Morningtide's
  Light). Killed by the hand-built
  `prevention_until_the_end_of_your_next_turn_lasts_through_that_turn`
  (`tests/cr/r611_002a_until_the_end_of_your_next_turn.rs`: `Effect::PreventDamage` for its
  controller with that duration; Shock is prevented in the opponent's turn and in the
  controller's next turn, and deals its 2 in the opponent's turn after that).

**Engine bugs found nearby** (the turn order and the cleanup step around the survivors), each
fixed generally with regression tests that fail without the fix:

- C1 (CR 500.7, 800.4m; `02eb67b`): a departed player's "until your next turn" effects ended
  as the first normal turn after another player's extra turn began. `begin_turn` passed the
  ending turn's active player to `multiplayer::turn_began`, which ends the effects of the
  departed players seated between that player and the new one; after an extra turn the turn
  order resumes from the turn it was added after (500.7: "adding the turns directly after the
  specified turn"), so counting from the extra turn's player went round the table. With four
  players, P3 gone and P0 giving P2 an extra turn (Time Warp), the seats from P2 to P1 include
  P3, whose Mass Diminish effect ("Until your next turn, creatures target player controls
  have base power and toughness 1/1.") ended as P1's turn began, though P3's turn would have
  begun only after P2's normal turn. `begin_turn` now passes the ending turn's place in the
  turn order (`TurnState::turn_order_position`, which the phasing rule for departed players,
  702.26n, already used). `previous_active` keeps its meaning. Test:
  `a_departed_players_effect_outlasts_another_players_extra_turn`
  (`tests/cr/r800_004m_a_departed_players_next_turn.rs`; written with Hag of Inner Weakness in
  `r800_004m_turn_order_after_an_extra_turn.rs`, rewritten and renamed by the review, below).
- C2 (CR 800.4k, 800.4m; `671f5bf`): a departed player's extra turn doesn't begin, but it was
  their next turn, so their effects lasting until it end as it would have begun ("until that
  turn would have begun"). The extra turn was dropped silently, and the effects lasted until
  the player's normal turn's place in the turn order came round. With three players, P0 giving
  P2 an extra turn and P2 leaving, P2's Mass Diminish effect now ends before P1's turn
  (`multiplayer::departed_extra_turn_would_have_begun` since the review, which also passes
  over an extra turn that would have been skipped; `next_step` then phases in the player's
  phased-out permanents after it). Test:
  `a_departed_players_extra_turn_would_have_been_their_next_turn` (same file).
- C3 (CR 514.3, 514.3a, 800.4c; `02eb67b`): an object exiled because the effect giving another
  player control of it ended in the cleanup step and its default controller had left the game
  gave the active player priority and another cleanup step. 800.4c: "This is not a state-based
  action. It happens as soon as the control-changing effect ends."; 514.3a gives priority only
  for state-based actions and triggered abilities. The exile happened in `settle`, whose
  result decides 514.3a. `cleanup_actions` now exiles such objects as the "until end of turn"
  effects end (an ability the exile triggers still gives priority, through `settle`). Test:
  `an_object_exiled_by_rule_in_cleanup_doesnt_give_priority` (`r514_003a_...`: P1 reanimates
  P2's Grizzly Bears, P0 Threatens them, P1 leaves; the Bears are exiled in the cleanup step
  with no one asked for priority).

None is a judgment call: 500.7 and 800.4k/m say whose turn would have begun when, and 800.4c
and 514.3a what gives priority in cleanup, so no register entry (the review agrees, and
registered the reading its own changes needed, below). Rulings read: Hill Giant, Grizzly
Bears, Giant Growth, Threaten and Shock have none; Time Warp's one (2022-12-08, the order of
several extra turns) and Black Sun's Zenith's one (2011-06-01) are about other things;
Reanimate's five (2025-09-19) are about its life loss, X and 800.4a; Telekinesis's one
(2007-09-16, "regardless of who its controller was") is already cited by
`tests/cards/paper_combat.rs`.

Also checked, no bug: a skipped untap step (614.10) doesn't count as one of the "next untap
steps" (`expire_through_next_untap_step` runs only in the untap step's turn-based actions, and
a skipped step never begins); a phased-out permanent's "doesn't untap during its controller's
next untap step" ends with that untap step (702.26f: effects may expire while it's phased
out); a turn another player controls (723.3: the controlled player is still the active
player) ends its own active player's "until your next turn" effects; an extra turn of the
effect's controller is their next turn (500.7); the other "until the end of your next turn"
conversions (permissions, continuous, rule and player effects) only see effects created before
the turn began, since `expire_until_next_turn` runs as the turn begins and, for a departed
player, after that player's such effects were removed.

**Review** (the reviewer of `mutation-2` for turn.rs):

- The counts above match `target/mutants/turn/` (23 caught, 3 missed, 1 unviable) and
  `turn-rerun/` (3 caught); `cargo mutants --list` at `35a296e` gives the file 266 mutants, and
  round-robin shard 1/10 is exactly the 27 run. The three survivors' tests fail with their
  mutants applied to the fixed commit (one build: no priority in the cleanup step, "fourth: it
  untaps", the Shock in the controller's next turn), and the three regression tests fail with
  C1, C2 and C3 reverted (one build). The hand-built tests stand: no card prints "next three
  untap steps" (Telekinesis, the only count of untap steps, says two), and of the cards with
  "until the end of your next turn" none creates a replacement or prevention effect with it
  (Evil's Thrall's "instead" replaces words of its own effect).
- Test errors (3). C1's and C2's tests used Hag of Inner Weakness, a digital-only Alchemy card
  (hbg; `docs/DEFERRED.md`, "Digital-only cards"); they use Mass Diminish now, citing its
  ruling of 2019-08-23 ("In a multiplayer game, if you leave the game after Mass Diminish
  resolves but before your next turn begins, its effect lasts until your next turn would have
  begun."). C3's test cited Reanimate's ruling "If you leave the game, the creature you control
  from Reanimate is exiled.", which is 800.4a's case (`tests/rulings/r_s31_leave_game.rs` cites
  it): in the test P0 controls the Bears as P1 leaves, and they stay; the citation is gone. The
  514.3a test ended on a tautology (the step is the untap step as P1's turn begins); it now
  checks that the turn had exactly two cleanup steps and no priority in the second.
- Problems in the fixes, not counted as engine bugs (the implementer's unlanded code). (1) C2
  ended a departed player's effects at an extra turn of theirs that would have been skipped
  (Gerrard's Hourglass Pendant, Ugin's Nexus, Stranglehold), where before it they lasted until
  the player's normal turn would have begun: a turn that wouldn't have begun had the player
  stayed isn't the one 800.4m waits for (614.10a), the provisional `departed-players-next-turn`.
  Test: `a_departed_players_extra_turn_that_would_have_been_skipped_isnt_their_next_turn` (it
  passes at `35a296e` and fails with the implementer's C2). (2) C2 left 702.26n out: a
  permanent that phased out under the departed player phased in after their normal turn's place
  in the turn order, not after the extra turn; `begin_turn` and `next_step` now hand the same
  players to `phasing::turns_would_have_begun`. Test:
  `phased_out_under_a_player_whose_extra_turn_would_have_begun`
  (`tests/keywords/k702_026_phasing.rs`, citing Spectral Adversary's ruling "If they leave the
  game before their next untap step, it phases in as the next untap step begins after their
  turn would have begun"). (3) C3 exiled the object before the cleanup step removed the "until
  end of turn, whenever ..." and "this turn" delayed triggered abilities, which then saw the
  exile (before C3 the exile came later, in `settle`). 514.2 ends them with the control effect,
  and 800.4c's exile follows "as soon as the control-changing effect ends", so it now comes
  after their removal, as before C3. `an_ability_triggered_by_that_exile_gives_priority_in_cleanup`
  (Soulherder: the active player gets priority and a second cleanup step follows) holds the
  other half of C3.
- Engine bugs found by the review (4), next to C1 and C2, each with a test that fails without
  its fix (`tests/cr/r800_004m_a_departed_players_next_turn.rs`). R1 (CR 500.7, 800.4k): a
  departed player's dropped extra turn let the turn order resume at once, before the extra
  turns added earlier: with P0 giving P2 and then P3 an extra turn and P3 leaving, P1's normal
  turn came before P2's extra turn (`next_step` fell through to the turn order instead of
  taking the next extra turn); `the_extra_turns_added_before_a_departed_players_come_next`. R2
  (CR 805.4, 800.4m, 702.26n): with shared team turns (Archenemy), a departed player's next turn
  was found by seat, so their effects ended one turn late if they left in another team's turn
  (as the archenemy's next turn began, not their team's) and at once if they left in their
  team's own turn (as the archenemy's turn began); it's now their team's next turn
  (`multiplayer::departed_turns_beginning`, which also gives the departed players seated between
  whose whole team has left); `a_departed_players_next_turn_is_their_teams`. R3 (CR 805.8):
  with shared team turns, an extra turn given to a player who then left was dropped; the team
  takes it, a player of the team still in the game taking it;
  `a_departed_players_extra_turn_is_their_teams`. R4 (CR 614.10a, 800.4m; under the
  provisional `departed-players-next-turn`): a departed player's turn in the turn order that a
  waiting "skip your next turn" would have skipped ended their effects (Chronatog); it's passed
  over and the skip used up;
  `a_departed_players_turn_that_would_have_been_skipped_isnt_their_next_turn`. All four fail at
  `35a296e` too: they predate the item.
- Judgment calls. C1, C2 and C3 are settled by the CR, as the implementer said: 500.7 adds an
  extra turn "directly after the specified turn" and 800.4k has a departed player's turns,
  extra ones included, "would begin" and not begin, so the extra turn is "that player's next
  turn" of 800.4m; 800.4c says the exile "is not a state-based action" and "happens as soon as
  the control-changing effect ends", and 514.3a gives priority only for state-based actions and
  triggered abilities. R2 and R3 follow from 805.4 ("Each team takes turns rather than each
  player.") and 805.8. Applying a skip effect to a departed player's turns (the fixes' problem
  (1), R4) is a reading: a judge could hold that a skip effect has nothing to skip for a player
  who has left (800.4k already stops every turn of theirs), so their first turn ends the
  effects; registered as the provisional `departed-players-next-turn`. Every ruling of the
  cards involved was read: Mass Diminish's and Spectral Adversary's quoted above; Gerrard's
  Hourglass Pendant's five (2022-09-09) and Ugin's Nexus's three (2014-09-20), which say extra
  turns are "not skipped until they would begin"; Chronatog's one (2004-10-04, once each turn) and
  Soulherder's four (2019-06-14) are about other things. No ruling covers a skip effect or an
  extra turn of a player who has left the game.
- Checked, no bug: a turn another player controls (723.3) ends its active player's "until your
  next turn" effects, not the controller's; a departed player's effects are ended again,
  harmlessly, at each later turn of theirs that would have begun (nothing of theirs is created
  after they leave); Grand Melee's turns (807) take the same path as before but for the skip
  check; a two-player game ends as a player leaves. Not pursued: 800.4i's "last turn"
  information about a departed player is kept past their next turn that would have begun
  (`history_query::players_last_turn` doesn't stop there); and whether a "this turn" delayed
  triggered ability should see an event of the cleanup step after 514.2 (the engine ends them
  with the "until end of turn" effects, as before this item).

### eval.rs (fresh sample)

A fresh 1-in-10 sample (`REV=80b7aa3 SAMPLE_SHARD=1 scripts/mutants.sh eval`) of the file at
`80b7aa3`: round-robin shard 1/10 (October's was 0/10), 40 of its 400 mutants, 2026-12-03 03:30
to 05:13 UTC (102 minutes; the unmutated baseline took 272 s to build and 264 s to test). 33
caught, 5 missed, no timeout, 2 unviable (`1294:9` `Game::objects_matching_anywhere` and
`1683:9` `Game::eval_sel_objects` → `vec![Default::default()]`: `ObjectId` has no `Default`):
kill rate **86.8%** (33/38). The tests for the two killable survivors are `50052cc` (no engine
change); the re-run (`RERUN=1 REV=50052cc scripts/mutants.sh eval`, 2026-12-03 05:49 to 06:15
UTC) found the five survivors at their lines and caught `890:54` and `2195:13`, the other three
missed again, as triaged. After: **92.1%** (35/38), the three remaining survivors equivalent.
Line numbers below are the run's (`80b7aa3`; the file is unchanged at `50052cc`).

- `eval.rs:890:54: replace < with == in Game::matches_view` (`Filter::ControlledSinceTurnBegan`,
  "[a creature] the active player has controlled continuously since the beginning of the turn",
  `!o.summoning_sick || o.control_since < self.history.began_at`): **(b) missing test**.
  `began_at` is the timestamp the turn's first timestamped thing gets, so a creature whose
  control began at it came under its controller's control during the turn. The active
  player's permanents stop being summoning sick as the turn begins, so for them the second
  disjunct decides only for one that entered or changed control since, whose `control_since`
  is `began_at` or later: `<` and `==` differ only for the first. Every earlier test (Siren's
  Call, Norritt, Nettling Imp, Keldon Twilight, Total War, Arcum's Whistle) sets its turn up
  with `TestGame::set_step` (`began_at` stays 0) or has the upkeep's own timestamp (`upkeeps_begun`,
  for echo) come first. Killed by
  `a_land_creature_played_first_in_the_turn_wasnt_controlled_since_the_turn_began`
  (`tests/cr/r302_006_controlled_since_the_turn_began.rs`: Eon Hub skips the upkeep,
  Necropotence the draw step, so Dryad Arbor, played as a land with nothing on the stack, is
  the turn's first timestamped thing (the test asserts it, and since the review that the turn's
  steps were the untap step and the main phase, that P1 drew no card, and that the Arbor can't
  be tapped for mana, CR 302.6); at the end step Keldon Twilight's controller can't sacrifice
  it and sacrifices Grizzly Bears, controlled since before the turn).
- `eval.rs:2195:13: delete match arm Filter::And(v) in Game::matches_alternative_of_its_zone`
  (CR 109.2, 109.2b: each alternative of a static ability's affected objects in its own zone,
  "Noble creatures you control and Lesson spells you control"): **(b) missing test**, for a
  filter no card in the pool compiles to. Without the arm, alternatives inside an `And` (a
  qualifier shared by both, outside them) weren't kept to their zones: a Noble creature spell
  matched the "Noble creatures" alternative on the stack. The compiler distributes a shared
  qualifier into each alternative (Lo and Li, Twin Tutors compiles to a plain `Or`; so does
  "Green creatures you control and green spells you control have lifelink"), and compiling
  every paper card finds no static or continuous effect with such alternatives inside an `And`
  (the 47 card faces with one have it in a selection, a trigger, a value, a cost modifier, a
  restriction or a rule, which don't use this function). Killed by the hand-built
  `alternatives_under_a_shared_qualifier_each_apply_in_their_own_zone`
  (`tests/cr/r109_002_alternatives_under_a_shared_qualifier.rs`: Lo and Li's static rewritten
  as `And([ControlledBy(You), Or([Noble creature, Lesson spell])])`, the alternatives without
  "you control" of their own since the review; Arwen, Mortal Queen as a spell has no lifelink
  and on the battlefield has it, Start from Scratch on the stack has it and in hand doesn't,
  an opponent's Arwen doesn't).
- `eval.rs:826:37: replace && with || in Game::matches_view` (the last-known combat and
  attachment status of `Attacking`, `Blocking`, `Blocked`, `Enchanted` and `Equipped`, taken
  when `o.next.is_some() && o.left_battlefield.is_some()`): **(a) equivalent**, by the code
  path. The two differ only for an object with exactly one of `next` and `left_battlefield`.
  `left_battlefield` is set only by `perform_move_now` as the object leaves the battlefield,
  which then always makes its next incarnation (`create_incarnation` sets `next`); so the only
  such objects have moved from another zone (or been merged: a mutating spell, the exiled
  cards of a meld), and for them the mutant's branch answers `false` (no `left_battlefield`)
  where the original asks the combat (an object off the battlefield is in no combat, CR 506.4)
  or its attachments (only an Aura such as Animate Dead or Spellweaver Volute is attached to a
  card off the battlefield, to the card in the graveyard, and it moves to the returned
  creature or another card or goes to the graveyard; no ability asks whether a card that has
  left the graveyard is enchanted).
- `eval.rs:984:56: replace > with >= in Game::matches_view` (`Filter::HasCounter(None)`, "with
  a counter on it", `o.counters.values().any(|n| *n > 0)`): **(a) equivalent**. The two differ
  only for an object whose counter map holds a kind with 0 counters, and no permanent's does:
  `add_counters` returns on 0, an entering permanent's counters skip a kind with 0 (`n == 0`
  after the "enters with" effects merge) and a replacement that leaves 0 counters drops the
  event (`ReplacementAction::Subtract`, Vorinclex, Monstrous Raider's "half that many"),
  `remove_counters_by` deletes a kind that reaches 0, and the moves and copies of counters
  (counters that remain, `counter_rules`) copy maps that hold none. Only the hypothetical object of
  `with_hypothetical_entry` can hold a 0 ("with X counters" for X = 0, as it would enter, for
  the replacement effects that would apply), and no "enters" replacement or "can't enter"
  effect asks for a permanent with a counter on it (Murderous Redcap Avatar's "enters with a
  counter on it" is a trigger, judged on the real permanent). (`TestGame` gives a loyalty-0
  planeswalker a 0 loyalty entry; no card prints one.)
- `eval.rs:2011:50: replace == with != in Game::eval_value` (`Value::Pow`: on overflow, `-POW_CAP`
  for a negative base and an odd exponent): **(a) equivalent**. The only `Value::Pow` comes
  from "Nˣ" with a printed number (`oracle/phrases.rs`), and compiling every paper card finds
  it only on Mathemagics, "2ˣ": the base is never negative, so `base < 0 && ...` is false
  either way (register `power-value-capped`).

The implementer found no engine bug near the survivors; the review found two next to
`826:37` (below). Also checked: the other last-known combat filters
(`AttackingAlone`, `BlockingAlone`, `AttackingPlayerAlone`, the same guard, the same argument);
`ControlledSinceTurnBegan` in a turn with an upkeep (the upkeep's timestamp comes first, so
only a control change in the untap step can get `began_at`, and that one is correctly not
"since the turn began"), with shared team turns (summoning sickness ends for each player on the
active team, CR 805.4a) and in the existing tests of the six cards that use it;
`Value::Pow`'s 2⁰ (Mathemagics for X = 0 draws one card); `HasCounter(Some(k))` and
`CounterCount`. Rulings read: Keldon Twilight (none), Total War (2004-10-04), Siren's Call (4),
Norritt (2), Nettling Imp (4), Arcum's Whistle (1), Eon Hub (3, 2004-12-01: "The upkeep step is
skipped entirely."), Necropotence (4), Dryad Arbor (2021-03-19: "Dryad Arbor is played as a
land. It doesn't use the stack ..."), Lo and Li, Twin Tutors (1), Arwen, Mortal Queen (2), Start
from Scratch (2), Murderous Redcap Avatar (none), Vorinclex, Monstrous Raider (3) and Mathemagics
(none); none bears on a survivor beyond what the tests cite. No judgment call.

**Review** (the reviewer of `mutation-2` for eval.rs):

- The counts above match `target/mutants/eval/` (33 caught, 5 missed, 2 unviable; the baseline
  272 s to build and 264 s to test) and `eval-rerun/` (2 caught, 3 missed); the file had 400
  mutants at `50052cc` (eval.rs as at `80b7aa3`), and the 40 run are exactly round-robin shard
  1/10 (mutants 1, 11, ..., 391). Each survivor's test, as rewritten below, fails with its
  mutant applied (one build each in `target/mutsrc`: the Arbor sacrificed; the Arwen spell
  with lifelink).
- The three equivalences hold. `826:37`: `left_battlefield` is set only in `perform_move_now`,
  and `create_incarnation` follows with no return in between; the objects with `next` and no
  `left_battlefield` (cards cast, drawn or moved from any other zone, a mutating spell, meld's
  exiled cards, the command zone's renumbered cards) are in no combat. `984:56`: every write of
  a counter map was read (`add_counters` and `put_counters` return on 0; entering counters skip
  a kind with 0, and every replacement that changes a number of counters either drops a 0
  (`Subtract`) or can't make one (`Add`, `Multiply` by 2 or 3); `remove_counters_by` deletes a
  kind at 0). `2011:50`: `Value::Pow` is built only in `oracle/phrases.rs`, from a printed base.
  The hand-built test is justified: a probe compiling every paper card and walking each
  ability's tree finds alternatives in different zones inside an `And` on 47 faces, none in a
  `StaticEffect::Continuous` (the only way to `matches_alternative_of_its_zone`, since
  `Affected::Filter` is never built).
- Test errors (3). The 302.6 test measured P1's hand after the draw step, so `hand - 1` after
  the land play showed only that the land left the hand, not (as its comment said) that the
  draw step was skipped: P1's hand is now compared across the turn's beginning and the turn's
  steps checked. It cited Eon Hub's whole ruling, "The upkeep step is skipped entirely. The
  turn proceeds from untap step to draw step.", where Necropotence skips the draw step too: it
  cites the first sentence now (the second is cited by `r500_additional_turns_and_phases.rs`).
  The 109.2 test wrapped Lo and Li's compiled `Or`, whose alternatives each keep "you control",
  so its last assertion (an opponent's Arwen has no lifelink: "the shared qualifier") passed
  whatever the engine did with the shared qualifier: the filter is now built as described.
  Strengthened: the 302.6 test now shows 302.6 itself at the boundary (the Arbor can't be
  tapped for {G} to cast Llanowar Elves), and the 109.2 test a Lesson card in hand.
- Engine bugs found by the review next to `826:37` (the last-known combat and attachment
  status), each fixed generally with regression tests that fail without the fix
  (`tests/cr/r603_010a_leaving_together_as_they_were.rs`; all four fail at `50052cc`). R1 (CR
  603.10, 603.10a: a leaves-the-battlefield ability uses "the appearance of objects immediately
  prior to the event"): a permanent leaving together with an Aura or Equipment attached to it
  was enchanted or equipped as it last existed only if it was moved first, since its
  `enchanted` and `equipped` were taken as it moved, from what was still on the battlefield
  (the batch already restored `attachments` and `alone`). With Akroma's Vengeance, Stone Haven
  Outfitter's "Whenever an equipped creature you control dies, draw a card." didn't trigger for
  Grizzly Bears equipped with a Bonesplitter that had entered before them, and Hateful
  Eidolon's didn't trigger when its controller put Holy Strength into the graveyard before the
  creature it enchanted (CR 404.3; Hateful Eidolon's ruling of 2020-01-24: "If an Aura you
  control is destroyed at the same time as the creature it enchants, Hateful Eidolon's
  triggered ability counts that Aura to determine whether it triggers and how many cards
  you'll draw."). `move_objects` now takes each leaving permanent's whole status
  (`Game::battlefield_status`, which `perform_move_now` uses too) before any of them moves,
  replacing the two separate restores (it also takes each one's blocks before the others
  leave). Tests: `a_creature_destroyed_with_its_equipment_died_equipped` (the Equipment
  entering first or last) and `an_aura_put_into_the_graveyard_before_its_creature_still_enchanted_it`
  (both orders). R2 (CR 603.10, 603.10a): "a creature blocking ~" (`BlockingSource`, and
  `BlockedBySource` and `BlockingAnyOf` alike) asked only the source's last known blocks, so a
  blocker that had left while the source stayed was never "blocking it": Baneclaw Marauder's
  "Whenever a creature blocking this creature dies, that creature's controller loses 1 life."
  never triggered when the Marauder survived the combat, and when it died with its blockers,
  only if it was moved first (P1's Marauder, stolen with Act of Treason, put into P1's
  graveyard after the Hill Giants that blocked it). `Game::left_block` asks the last known
  blocks of either. Tests: `a_creature_blocking_baneclaw_marauder_was_blocking_it_as_it_died`
  and `creatures_blocking_baneclaw_marauder_that_die_with_it_were_blocking_it` (both orders).
- No judgment call: 603.10 says which appearance the look-back uses. Every ruling of the cards
  in the new tests was read: Stone Haven Outfitter (3, 2016-01-22), Hateful Eidolon (2, quoted
  above and its dying-at-the-same-time one), Baneblade Scoundrel // Baneclaw Marauder (10,
  2021-09-24: day and night, "becomes blocked" before damage), Akroma's Vengeance (1, cycling),
  Act of Treason (2, 2019-07-12), Llanowar Elves and Hill Giant, Bonesplitter and Holy Strength
  (none); none bears otherwise.
- Not pursued: `Unblocked`, `AttackingPlayer` and `AttackingObject` keep no last known
  information (no paper card's leaves-the-battlefield ability asks for an unblocked creature or
  one attacking a player or a permanent).

### stack.rs (fresh sample)

A fresh 1-in-10 sample (`REV=d4b70599 SAMPLE_SHARD=1 scripts/mutants.sh stack`) of the file at
`d4b70599`: round-robin shard 1/10 (October's was 0/10), 45 of its 445 mutants, 2026-12-03
07:58 to 10:17 UTC (139 minutes; the unmutated baseline took 312 s to build and 371 s to test).
39 caught, 6 missed, no timeout, no unviable: kill rate **86.7%** (39/45). The tests and the
fix of the engine bug one survivor showed are `a09d4538`; the re-run (`RERUN=1 REV=a09d4538
scripts/mutants.sh stack`, 2026-12-03 11:21 to 11:50 UTC) found four survivors at their lines
and `2044:9` at `2045:9`, reported `1999:9` as no longer generated (its function is gone with
the fix), caught `252:63` and `2045:9`, and missed `110:13`, `425:50` and `1305:35` again, as
triaged. After: **91.1%** (41/45), the three survivors re-run equivalent (93.3%, 42/45,
counting the engine problem as killed, as for simultaneous.rs).
Line numbers below are the run's (`d4b70599`).

- `stack.rs:110:13: delete match arm 0 in Game::spell_body` (a spell with no spell ability, a
  permanent spell): **(a) equivalent**. Without the arm `bodies.len() == 0` takes the
  several-bodies arm, which builds `Body::default()` (no targets, no modes) and sets its
  effect to `join_instructions(vec![])`, that is `Effect::seq(vec![])`, `Effect::Noop`, which
  is `Effect`'s default: the same body.
- `stack.rs:252:63: replace < with <= in Game::choose_modes_and_targets` (the default answer
  for "you may choose two" clears the modes when it found fewer than two): **(b) missing
  test**. With `<=` the default chose no mode even when it had found two, so Shadrix
  Silverquill's trigger was removed from the stack (CR 700.2b) whenever its controller's agent
  gave the default answer. Shadrix is the only card with an optional number of modes (the
  compiler's `you may choose one|two|three`; the pool's other "you may choose" texts are Far
  Out's, Weave the Nightmare's and Flame of Anor's "may choose two instead", and choices of a
  card). The existing Shadrix test answered the modes itself (its "one mode" case falls to the
  default, but asserts only that one mode isn't chosen). Killed by
  `by_default_shadrix_silverquill_chooses_its_first_two_modes`
  (`tests/cr/r700_002b_you_may_choose_two_by_default.rs`: two players, the default takes modes
  0 and 1, P0 creates the Inkling and P1, the second mode's different player, draws and loses
  1 life), with `by_default_shadrix_silverquill_chooses_no_mode_when_two_cant_be_chosen`
  (Leyline of Sanctity gives P1 hexproof, so only one mode could be chosen and none is; the
  mutant passes it too, and so would deleting the line, since the check after it removes an
  ability with fewer modes than the minimum anyway: it pins the outcome, corrected by the
  review). Register `default-first-listed-choice` extended to say so (a "you may" done at no
  cost, as in `default-yes-no`; the engine's default before the item); no new judgment call.
- `stack.rs:425:50: replace && with || in Game::each_slot_possible` (`cands.len() < min &&
  ctx.targets.is_empty()`: a slot that refers to an earlier target, "target creature that
  player controls", is possible with some legal target of that slot, if it has too few
  candidates before any target is chosen): **(a) equivalent**, checked against the whole pool.
  `candidates_with_earlier_target` answers only for a slot whose description refers to an
  earlier slot's target, and compiling every card finds 29 such slots (on 28 cards: Soul of
  Shandalar's two abilities have one each); the 19 with a minimum of 0 never get there
  (`min == 0 ||`). `each_slot_possible` is reached only through
  `targets_possible`: whether a spell can be cast or an ability activated (`casting.rs`,
  `default_x.rs`, `splice.rs`, each with a fresh context, no targets), and which modes of a
  modal spell or ability are available (`choose_modes_and_targets`, where a delayed or
  reflexive triggered ability's saved context can hold its parent's targets). The two
  differ (i) for a slot with enough candidates before any target is chosen, which the mutant
  replaces with the best of the earlier slot's legal targets: for the seven spells and
  activated abilities among the ten required slots (Breaking of the Fellowship, Glyph of
  Delusion, Keeper of the Dead, Mutiny, Searing Blaze, Suffer the Past, The Fall of Kroog) the
  reference with no target chosen matches nothing (`PlayerRel::Target` and
  `TargetOrController` with no target, `ControllerOf`/`OwnedBy` of an empty selection, a block
  relation with an empty one), so there are no candidates and both take the earlier target's;
  the other three (Daring Thief, Puca's Mischief, Spawnbroker) are triggered abilities without
  modes, whose targets `targets_possible` never judges; (ii) for a slot with too few
  candidates when targets are already in the context: only in a mode, and the only mode with
  such a slot is Quandrix Command's "up to three target cards" (a minimum of 0, a spell). Not
  fixed, as no card shows it: a required slot of a spell whose reference read with no target
  matches something (Spawnbroker's "power less than or equal to that creature's power" reads
  a missing power as 0) would be judged by those candidates.
- `stack.rs:1305:35: replace + with - in Game::divide_after_costs` (`slot.resize(i + 1, ..)`
  when a chosen mode's divisions are shorter than the slot divided after the costs are paid):
  **(a) equivalent**, by the code path: the branch never runs. A chosen mode's `divided` comes
  from `choose_divisions`, one entry for each target slot of the specs its targets were
  chosen with (`choose_targets_for` gives one per slot), and `divide_after_costs` reads its
  specs from `stack_body`, the same spell abilities, activated ability or mode (the cast's
  Aura target is added by both, `cast_target_forbidden` changes no slot count, entwine
  changes only the number of modes, a mutating spell's added target at 0 leaves `stack_body`
  with fewer slots, none divided), and nothing changes the chosen modes between choosing the
  targets and paying the costs: `i < divided.len()` always.
- `stack.rs:1999:9: replace filter_allows_permanent::names_permanent -> bool with true`
  (whether a "target spell" slot's filter allows permanents too): **(c) engine bug** (CR
  115.1d, 701.65a). The function asked an `Or` that mentions a spell for an alternative that
  isn't a spell, but anything else only for a literal `Filter::Permanent`, so "up to one other
  target creature or spell" (Aang, Swift Savior's enters ability, compiled to
  `And([Or([creature, spell]), other])`: the alternatives under the qualifier they share)
  allowed no permanent, and Aang could airbend only a spell, never a creature (its ruling of
  2025-10-02: "To airbend one or more permanents and/or spells means to exile each of those
  objects."). The mutant, allowing permanents to every such filter, was harmless elsewhere
  (every other "target spell" filter requires a spell) and right for Aang. Compiling the
  32,079 cards in scope finds 544 "target spell" slots: 29 whose filter allows permanents ("spell
  or permanent", "spell or creature", "spell or nonland permanent", Aether Gust's and Divide by
  Zero's qualified ones), as before, and 515 the old function said allow none, each of them but
  Aang's requiring a spell (the implementer's count, 526, took in cards out of scope; corrected
  by the review). Fixed generally: each part of an `And` that mentions a
  spell must allow a permanent (an `Or` that mentions a spell, by an alternative that isn't a
  spell or allows one; since the review, alternatives none of which mentions a spell allow one
  only by saying "permanent", as before the item). Regression test
  `aang_airbends_another_creature_on_the_battlefield`
  (`tests/cr/r115_001d_other_target_creature_or_spell.rs`: P1's Grizzly Bears is offered as a
  target and exiled, Aang itself isn't offered; it fails without the fix, with no target
  asked for). The survivor's function is gone with the fix.
- `stack.rs:2044:9: delete match arm Filter::In(_) in target_zones` (a target among the
  objects an earlier instruction acted on, "target card exiled this way", is looked for in the
  battlefield, graveyards and exile): **(b) missing test**, for a filter no card compiles to.
  Without the arm only a filter that is an `And` with an `In` inside counted, and a bare `In`
  was looked for on the battlefield only. Every such target in the pool says what it is too
  ("up to one target creature card exiled this way", Espers to Magicite: an `And`); compiling
  every card finds no target filter that is a bare `In`. Killed by the hand-built
  `a_target_card_exiled_this_way_is_looked_for_in_exile`
  (`tests/cr/r115_001d_target_among_objects_acted_on.rs`: Espers to Magicite with its
  reflexive target reduced to the bare `In`; P1's Grizzly Bears is exiled from the graveyard,
  targeted in exile, and copied).

Each new test fails with its mutant applied (`252:63` and `2044:9` applied together on
`d4b70599`, the two tests touching different code: the Shadrix trigger removed from the stack
with no mode, no token for the exiled Bears) and passes without; the Aang test fails at
`d4b70599`.
Also checked next to the survivors, with the same compile of every card: no target filter
has alternatives in different zones that `target_zones` misses (the only filter naming a zone
`target_zones` doesn't give is Temporary Insanity's, in a count); no fused split card or
Arcane card with splice is modal (`spell_body` keeps the first body's modes); the default
answer for modes in a 2-player game with hexproof. Rulings read: Shadrix Silverquill (2,
2021-04-16), Aang, Swift Savior (11, 2025-10-02: airbending, waterbend), Espers to Magicite (5,
2025-06-06; the reflexive target one cited), Leyline of Sanctity (1, opening hand), Grizzly
Bears (none); none bears on a survivor beyond what the tests cite. No new judgment call.

**Review** (the reviewer of `mutation-2` for stack.rs):

- The counts above match `target/mutants/stack/` (39 caught, 6 missed; the baseline 312 s to
  build and 371 s to test) and `stack-rerun/` (2 caught, 3 missed, `1999:9` no longer
  generated); `cargo mutants --list` at `d4b70599` gives the file 445 mutants, and the 45 run
  are exactly round-robin shard 1/10 (mutants 1, 11, ..., 441, counting from 0). The new tests
  fail with their mutants applied to the reviewed tree (one build with `252:63`, `2045:9` and
  the fix's problem below together: the Shadrix trigger removed, no token for the exiled
  Bears, Sol Ring offered as a target), and the Aang test with the old `filter_allows_permanent`
  (one build: no target asked for).
- The three equivalences hold. `110:13`: `join_instructions(vec![])` is `Effect::seq(vec![])`,
  `Effect::Noop`, `Effect`'s default. `425:50`: a probe compiling the 32,079 cards in scope
  finds the slots that refer to an earlier target as `mentions_target` does (29, on 28 cards:
  the report said 28 slots and 18 with a minimum of 0, now corrected); of the 10 required, the
  7 in spells and activated abilities match nothing before a target is chosen (`PlayerRel::Target`
  and `TargetOrController` read no target, `eval_players` of a missing target or its controller
  is empty, `block_relation` with no other object is false), and the 3 in triggered abilities
  without modes never reach `each_slot_possible`, whose only way in is `targets_possible`
  (casting, `default_x`, `splice`, each with a fresh context, and the modes of
  `choose_modes_and_targets`, where the only mode with such a slot is Quandrix Command's, with
  a minimum of 0). `1305:35`: `choose_divisions` gives one entry for each target slot; the
  keywords' changes to a spell's body (`adjust_spell_body`: entwine's numbers of modes,
  mutate's target, put into a creature spell whose `stack_body` has no slot) and the
  face-down body leave no divided slot out of step, and `divide_after_costs` runs only right
  after the costs are paid (casting and activation).
- Test error (1): the companion Shadrix test asserted only that nothing happened, so it also
  passed if the trigger never triggered; it now checks that the modes were asked for (and that
  P1 drew no card). Its description ("it pins the line itself") was wrong: with the `v.clear()`
  line deleted, the check after it (`picks.len() < min`) removes the ability all the same, so
  it pins the outcome, not the line (corrected above). Strengthened: the Aang test also shows
  that P1's Forest isn't offered ("creature" alone is a creature permanent, CR 109.2, now
  cited).
- A problem in the fix, not counted as an engine bug (the implementer's unlanded code): the
  rewritten `Or` arm lost its guard, so alternatives none of which mentions a spell were read
  as permanents. A "target artifact or enchantment spell" filter written without `Spell`,
  `TargetKind::Spell(Or([Type(Artifact), Type(Enchantment)]))` (the target kind says spell,
  CR 109.2b; hand-built tests write "target spell" as `TargetKind::Spell(Filter::Any)`), offered
  artifact and enchantment permanents as targets, which the old function didn't. No card in
  the pool was affected (each of the 544 compiled "target spell" filters has `Spell` in it,
  and the probe finds the guarded and the unguarded function agree on every one), so this
  changes nothing for a card; it keeps the function's meaning for any other filter. The guard
  is back: an `Or` reads its alternatives as permanents only if one of them mentions a spell,
  and a filter mentioning no spell allows a permanent only by saying "permanent", as before
  the item. Test: `a_spell_target_described_without_the_word_in_its_filter_is_still_only_spells`
  (`tests/cr/r115_001d_other_target_creature_or_spell.rs`: a hand-built Annul with that
  filter; Ornithopter's spell is the only candidate, Sol Ring isn't; it fails with the
  implementer's version).
- The report's pool counts were corrected: the implementer's probe counted 526 spell-target
  slots the old function said allow no permanent, taking in 14 slots of cards out of scope
  (legal in no format, Alchemy) and counting a card's identical slots once (Ghost-Lit
  Warder's two abilities, Echo Mage's two level abilities, two of Insidious Will's modes);
  over the cards in scope it's 515 of 544, and Aang's is still the only one whose answer the
  fix changes.
- No judgment call: the "you may choose two" default was the engine's before the item (only
  its description is new), and it follows `default-yes-no`'s rule; the register text was moved
  out of the parenthetical about repeated modes, says the default takes the available modes in
  order, skipping one that can't be chosen with those taken (first fit: for Shadrix, whose
  modes all target "target player", it misses no pair), and names the item in the entry's
  history (`docs/DECISIONS.md` regenerated). Every ruling of the cards in the tests was read:
  Shadrix Silverquill (2, 2021-04-16), Aang, Swift Savior (11, 2025-10-02), Espers to Magicite
  (5, 2025-06-06), Leyline of Sanctity (1, 2021-03-19, opening hand); Annul, Sol Ring,
  Ornithopter, Grizzly Bears and Forest have none.
- Checked, no bug: the 29 filters that allow permanents ("target spell or permanent", "spell or
  creature", "spell or nonland permanent", Aether Gust's "that's red or green", Press the
  Enemy's "an opponent controls", Divide by Zero's mana value) give the same answer under the
  old, the implementer's and the guarded function; Endless Detour's "target spell, nonland
  permanent, or card in a graveyard" is an object target judged by `target_zones`' alternatives,
  not by this function; the other targets among the objects acted on (`In(Linked)` with exile,
  "other than that creature") say their zone or keep the battlefield, so only Espers to
  Magicite's takes `among_selected`. Not pursued: the resize branch of `divide_after_costs` is
  dead code (`i < divided.len()` always), kept as a guard.

### actions.rs (fresh sample)

A fresh 1-in-10 sample (`REV=cdd015a7 SAMPLE_SHARD=1 scripts/mutants.sh actions`) of the file at
`cdd015a7`: round-robin shard 1/10 (October's was 0/10, of 390 mutants then), 47 of its 464
mutants, 2026-12-04 09:53 to 12:28 UTC (156 minutes; the unmutated baseline took 297 s to build
and 304 s to test). 34 caught, 8 missed, 2 timeouts (`325:13`, `368:9`), 3 unviable: kill rate
**81.8%** (36/44). The tests and the fix of the engine bug one survivor showed are `7d1c30b1`;
the re-run (`RERUN=1 REV=7d1c30b1 scripts/mutants.sh actions`, 2026-12-04 13:09 to 14:21
UTC) found every survivor and timeout (those after the fix 3 lines lower), caught `109:64` and
`644:76` (at `646:76`), missed the six triaged equivalent again and timed out on `325:13` and
`368:9` again.
After: **86.4%** (38/44), the six survivors left equivalent. Line numbers below are the run's (`cdd015a7`).

- `actions.rs:109:64: replace || with && in Game::move_objects` (`m.to == Zone::Battlefield &&
  self.cant_enter(m) || self.move_forbidden(m)`, checked before a move's replacement effects
  apply, becomes `... && self.move_forbidden(m)`): **(b) missing test**. The same checks run
  again after the replacement effects (`120:...`), so only a move that a replacement effect
  takes somewhere else shows the difference: a "can't enter" effect stops the event, which
  then can't be replaced (CR 614.17c, 614.17d). Reanimate on a creature card while P1 controls
  Grafdigger's Cage ("Creature cards in graveyards and libraries can't enter the
  battlefield.") and Containment Priest ("If a nontoken creature would enter and it wasn't
  cast, exile it instead."): the card stays in the graveyard; with the mutant
  the Priest's effect applied and the card was exiled. Killed by
  `a_creature_card_that_cant_enter_isnt_exiled_by_containment_priest`
  (`tests/cr/r614_017c_cant_enter_isnt_replaced.rs`, with a control without the Cage, where
  the Priest exiles it).
- `actions.rs:193:39: replace match guard m.to == Zone::Exile && m.etb.face_down.is_some() with
  true in Game::move_objects` (which moves record a face-down pile, CR 406.4): **(a)
  equivalent**. `zones::face_down_exiled` keeps only the records of live objects in exile face
  down, and a card is exiled face down only through `etb.face_down` (`perform_move_now`'s
  exile arm; undoing an illegal action, `reversal.rs`, turns a card it put back into exile
  face down after the move and records its pile itself), so every record the mutant adds is
  dropped in the same call. The mutant also
  makes that call prune earlier records whenever anything moves, not only at a face-down
  exile; the only records it prunes early are of cards turned face up in exile
  (`facedown::turn_exiled_face_up`, the same object), which `pile_of` never reads (only for a
  hidden card) and `piles::in_pile_order` reads only for `PileAction::Top`/`PutOnLibrary`, on
  piles that are shuffled face down just before or are their source's own linked face-down
  exiles (Parallel Thoughts, Mangara's Tome, Triumph of Saint Katherine: no card turns another
  card's linked face-down exiles face up).
- `actions.rs:229:24: replace match guard m.to != Zone::Battlefield &&
  self.obj(m.obj).zone == Zone::Battlefield with true in Game::move_objects` (which moves get
  the status before any of them left, CR 603.10): **(a) equivalent**. The status is written
  only to an object whose `left_battlefield` is set, which only `perform_move_now` does, for a
  move from the battlefield; with the guard true the only extra case is a move from the
  battlefield to the battlefield. No path makes one: a temporary probe logging such moves (and
  `570:40`'s) found none in the whole `mtg-engine` suite (34,381 tests) or in 300 random-deck
  games (`mtg-sim --random-decks --games 300`).
- `actions.rs:570:40: replace == with != in Game::perform_move_now` (`from == Zone::Exile &&
  kind == ObjKind::CardCopy`: a prepared permanent's prepare-spell copy leaving exile
  unprepares it): **(a) equivalent**. The copy leaves exile by being cast, and casting moves
  it without `perform_move_now` (`casting.rs` unprepares the permanent itself, CR 601.2i,
  722.3c, as Emeritus of Conflict's ruling cited in `tests/rulings/r_p221_prepared.rs` has
  it); otherwise nothing moves a card copy out of exile: `Filter::Card` excludes card copies
  (Pull from Eternity can't target it, checked), a player leaving the game removes their
  objects without a move, and so does the state-based action that makes a copy cease to exist
  (CR 704.5e); a restart (727) and a subgame's end (729) carry only cards; the same probe found
  no such move. With the mutant, a card
  leaving exile calls `prepared_copy_left_exile` for an id no permanent's `prepared` holds,
  which does nothing.
- `actions.rs:644:76: replace && with || in Game::perform_move_now` (whether a card put onto
  the battlefield "flipped" is a flip card, `c.layout == Flip && c.faces.len() > 1`): **(c)
  engine bug** (CR 110.5b, 110.5c, 707.3). The only "return it to the battlefield flipped" is
  Homura, Human Ascendant's dies ability, and a copy of Homura that dies returns its own card,
  which needn't be a flip card. The engine put any card that isn't a flip card onto the
  battlefield unflipped; but flipped is a status any permanent may have (110.5), a permanent
  enters unflipped "unless a spell or ability says otherwise" (110.5b), keeps a status that
  isn't relevant to it (110.5c, with its Dimir Doppelganger example), and a copy's copiable
  values are "as modified by the copy's status" (707.3); the Vesuvan Doppelganger (2004-12-01)
  and Red Herring (2019-11-12) rulings have permanents that aren't flip cards flipped. Fixed:
  such a card enters flipped with its normal characteristics, front face up (710.2: only a
  flip card has the alternative ones), or back face up and flipped if it also enters
  transformed (completed in the review, below). Regression test
  `a_clone_returned_flipped_enters_as_a_flipped_copy_of_homura`
  (`tests/cr/r110_005b_enters_flipped_by_an_ability.rs`: a Clone that copied P1's Homura is
  destroyed, returns flipped and enters as a copy of Homura: Homura's Essence; before the fix
  it was Homura, unflipped). The mutant, on the fixed code, keeps a double-faced card's face
  "flipped" instead of front: killed by
  `a_double_faced_card_returned_flipped_is_front_face_up_and_still_transforms` (Tavern Ruffian
  made a copy of Homura by Polymorphous Rush returns flipped, front face up, and transforms as
  it becomes night, Tavern Ruffian's ruling; with the mutant its face stayed "flipped" and it
  never transformed). Register `put-onto-the-battlefield-flipped-any-card` (decided).
  The review added `a_daybound_card_returned_flipped_at_night_enters_transformed_and_flipped`.
- `actions.rs:1853:34: replace match guard !self.is_live(o) with false in
  Game::remove_counters_by` (no counters removed from an object that has left its zone):
  **(a) equivalent** in every test build: the function opens with `assert_live`, a
  `debug_assert!` that panics on such an object before the guard is reached, with or without
  the mutant. Callers pass live objects (`Game::present`); the guard is a release-build
  fallback.
- `actions.rs:1924:19: replace || with && in Game::perform_gain_life` (`n == 0 ||
  self.cant_gain_life(p)`): **(a) equivalent**. `perform_gain_life` runs only for a final
  `ReplEvent::GainLife`, which starts in `gain_life` after the same two checks (0 life returns
  at once; a player who can't gain life gets only self-replacement effects, and their
  `GainLife` isn't performed); replacement effects keep a life gain's player (`scale_event`,
  no redirect arm for life gain), multiply it by at least 2 or add to it, and a reduction to
  0 drops the event ("gains no life instead" is a prevention): neither 0 nor a player who
  can't gain life reaches the guard.
- `actions.rs:2162:80: replace > with >= in Game::deal_damage_batch` (a final damage event is
  dealt only if its amount is more than 0): **(a) equivalent**. 0 damage is filtered out before
  the replacement effects (CR 120.8, 614.7a), and each that changes an amount drops an event
  it leaves at 0: prevention (`left == 0`), reduction (`event_amount == Some(0)`), a split
  between recipients (`moved > 0`, `amount > moved`); multiplication is by 2 or more.

Each new test fails with its mutant applied (`109:64` with the fix reverted, one build: the
Bears exiled; `644:76` on the fixed code: the Ruffian's face "flipped" and not transformed) and
passes without; both flipped tests fail at `cdd015a7` (the Clone is Homura, unflipped; the
Ruffian unflipped). Rulings read, every one: Grafdigger's Cage (4), Containment Priest (4),
Reanimate (5), Clone (8), Homura, Human Ascendant (1), Polymorphous Rush (10, strive included),
Tavern Ruffian (9, day and night; the transform one cited), Goblin Glasswright (15, prepare),
Pull from Eternity (3) and Emeritus of Conflict (18) for `570:40`; none bears on a survivor beyond
what the tests cite. Grizzly Bears, Swamp and Island have none.

**Review** (the reviewer of `mutation-2` for actions.rs):

- The counts above match `target/mutants/actions/` (34 caught, 8 missed, 2 timeouts, 3
  unviable; `outcomes.json` has the baseline at 298 s to build and 305 s to test) and
  `actions-rerun/` (2 caught, 6 missed, 2 timeouts); `cargo mutants --list` at `cdd015a7` gives
  the file 464 mutants, and the 47 run are exactly round-robin shard 1/10 (mutants 1, 11, ...,
  461, counting from 0). Re-applied to the reviewed tree, `109:64` and `644:76` (at its place
  after the fix) in one build: the Bears exiled, the Ruffian's face "flipped"; the fix reverted
  alone (one build): both flipped tests fail at their `flipped` assertions, the 614.17c tests
  pass.
- The six equivalences hold. `229:24` and `570:40`: the review's own probe, `assert!`s in
  `perform_move_now` that no permanent moves from the battlefield to the battlefield and no card
  copy leaves exile there, held over the whole `mtg-engine` suite (34,382 tests) and 200
  random-deck games in a debug build (`mtg-sim --random-decks --games 200 --seed 4242`, debug
  assertions on: no panic, no rules violation). By the code: `create_incarnation` makes a new
  object, so only an object that left the battlefield in this batch has `left_battlefield`;
  `Effect::Move` binds "it" only to what moved, and `found_after_move` follows an object only
  when an earlier instruction or a cost moved it, so "return it to the battlefield" after a
  move that didn't happen finds nothing; phasing, control changes, merging and transforming
  move nothing. A card copy leaves
  exile only by being cast (`casting.rs`), by ceasing to exist (CR 704.5e; the state-based
  action sets its zone) or with a player who leaves the game (zones set directly); a restart
  (727) and a subgame's end (729) carry only cards; `Filter::Card` excludes copies (CR 108.2,
  109.1: a card and a copy of a card are different objects) and `Filter::Copy` only qualifies
  ("that's a copy"). `193:39`: pile numbers are only compared for equality, and the early
  pruning loses only records of cards turned face up in exile, which only their own source's
  abilities do (Summoner's Egg, Clone Shell, Pyxis of Pandemonium, Grimoire Thief, The Creation
  of Avacyn, Hostile Negotiations: the Oracle texts that turn exiled cards face up). `1924:19`:
  the life-gain replacement effects in the pool double, add 1, prevent ("gains no life
  instead", a `Prevent` that drops the event) or turn the gain into another event (Tainted
  Remedy, Plague Drone, Lich, Nefarious Lich); none changes the player. `2162:80`: the compiler
  makes `Multiply` with 2 or 3 only, `Subtract` drops an event it leaves at 0, and
  `kw::before_damage` gets the events read-only. `1853:34`: as stated.
- A problem in the fix, not counted as an engine bug (the implementer's unlanded code, the same
  bug half fixed): the flipped status was set only if the card's face was still "flipped" after
  the entering-transformed check, so a card returned flipped that also enters transformed (a
  Tavern Ruffian returned at night, daybound's "If it is night and this permanent is
  represented by a double-faced card, it enters transformed", CR 702.145b) entered unflipped,
  against the register entry's own reading. Fixed: the status follows the instruction (moving
  onto the battlefield with `etb.face` flipped), whatever face ends up up. Test
  `a_daybound_card_returned_flipped_at_night_enters_transformed_and_flipped` (the Ruffian, a
  copy of Homura by Polymorphous Rush, dies at night and returns as Tavern Smasher, flipped; a
  second Polymorphous Rush makes it a copy of Homura: Homura's Essence, the Bears 4/4; it fails
  with the implementer's version, not flipped). `644:76` applied to the revised code is still
  killed by the day test.
- Test error (1): both flipped tests cited 110.5c ("A permanent retains its status until a
  spell, ability, or turn-based action changes it, even if that status is not relevant to it.")
  without showing a status retained: the Clone's is relevant as it enters. The Clone test no
  longer cites it; the day test now checks the Ruffian is still flipped after transforming at
  night, and the night test shows the retained status becoming relevant. Oracle quotes in the
  tests' comments corrected (Containment Priest's "would enter", Polymorphous Rush's "a copy of
  that creature"), and above.
- An engine bug found by the review (CR 722.3c, 702.26b, 704.5e), counted: a prepared
  permanent's prepare-spell copy "remains in exile for as long as the prepared permanent remains
  on the battlefield and has the prepared designation", and its controller creates one "as a
  permanent with a prepare spell gains the prepared designation or phases in prepared"; a
  phased-out permanent is treated as though it doesn't exist. The engine kept the copy in
  exile, castable, while the permanent was phased out (`designations::is_prepared_copy` and
  `castable_prepared_copies` counted phased-out permanents) and created none as it phased in.
  Fixed: the copy ceases to exist (the state-based action) while its permanent is phased out,
  and the permanent, still prepared, gets a new one as it phases in (`designations::phased_in`,
  called from `kw::phasing::phase_in`). Test
  `a_prepared_permanent_that_phases_out_loses_its_copy_and_gets_a_new_one_as_it_phases_in`
  (`tests/cr/r722_003c_phases_in_prepared.rs`: Emeritus of Conflict prepared, Reality Ripple
  phases it out, the Lightning Bolt copy is gone and can't be cast; it phases in at P0's next
  untap step with a new copy, cast for 3 damage). It fails before the fix (the copy still in
  exile) and with only the phase-in hook removed (no new copy).
- Register `put-onto-the-battlefield-flipped-any-card`: its quotes are verbatim (the CR, the
  Oracle text, the rulings and their dates); the Red Herring ruling is the Mystery Booster
  playtest card's (two cards share the name; the Murders at Karlov Manor one's ruling is
  unrelated), now said; 712.14a and 702.145b quoted, the alternative "the card stays in its
  zone, as 712.14a has it for transformed" added and answered, the decision extended to a card
  that also enters transformed and its Tests line to the night test. Decided is right: 110.5b
  lets a spell or ability make a permanent enter flipped, and where the CR limits such an
  instruction to some cards it says so (712.14a). `interpretations --check` and `cargo test -p
  mtg-data` pass; `docs/INTERPRETATIONS.md` and `docs/DECISIONS.md` regenerated (no change: the
  title and the decision's opening sentence are as before).
- Other consequences of a flipped permanent that isn't a flip card, checked, none needing a
  change: `layers.rs` (`apply_copy_values`: a flipped permanent copying a flip card gets its
  flipped side, any other card's values unchanged), `flip.rs` (`can_flip`: a flipped permanent
  can't flip again, 710.4), `merge.rs` (works from the components' faces; only a flip card
  component has a flipped side, 730.2h), `properties/canon.rs` (prints the status, the same for
  each seat), `mtg-api`'s view (shows it; status is public), `create_incarnation` (a new object
  is unflipped, 710.4). Doc comments of `Destination::flipped` and `return_flipped.rs` updated.
- Rulings read for the review's tests: Tavern Ruffian (9; the night-entry one now cited),
  Polymorphous Rush (10), Emeritus of Conflict (18, none about phasing; corrected above from
  17), Reality Ripple (none), Homura (1), Clone (8), Vesuvan Doppelganger (12) and both Red
  Herrings (5 and 1) for the register; none bears beyond what the tests cite. Mountain has none.

### layers.rs (fresh sample)

A fresh 1-in-10 sample (`REV=25eea602 SAMPLE_SHARD=1 scripts/mutants.sh layers`) of the file at
`25eea602`: round-robin shard 1/10 (both earlier runs were 0/10, of 423 and 524 mutants), 54 of
its 540 mutants, 2026-12-04 16:05 to 18:25 UTC (140 minutes; the unmutated baseline took 321 s
to build and 321 s to test). 45 caught, 4 missed, no timeouts, 5 unviable (the five
`Default::default()` replacements, for types without a default): kill rate **91.8%** (45/49).
The test and the dead-code deletion are `a181fdc6`; the re-run (`RERUN=1 REV=a181fdc6
scripts/mutants.sh layers`, 2026-12-04 18:57 to 19:22 UTC) caught `2480:12` (at `2472:12`),
missed `913:13` and `1840:5` again, and matched `801:48`, whose code is gone, weakly (similarity
0.00) to an unrelated mutant of the same kind, `830:21`, which it caught. After: **93.9%**
(46/49), the two survivors left equivalent (95.9%, 47/49, counting `801:48`, gone with the dead
code, as killed). No engine bug from the survivors; the review found one next to `913:13`'s
durations (CR 702.26f, below). Line numbers below are the run's (`25eea602`).

- `layers.rs:801:48: replace || with && in Game::expire_dependent_effects` (the
  `Duration::UntilHostLeaves` branch: an effect ends once none of its objects is on the
  battlefield): **(a) equivalent (dead path)**, as the October and November runs found
  (`766:48`): `Duration::UntilHostLeaves` was never constructed (only this branch and the
  Oracle renderer named it). Deleted with its branch (`ability.rs`, `layers.rs`,
  `oracle/render/values.rs`); the survivor is gone with it.
- `layers.rs:913:13: delete match arm (Duration::WhileAffectedHasCounter(kind), Some(v)) in
  Game::rule_effect_expired` (a rule effect "for as long as it has a [kind] counter on it" ends
  once none of its locked objects has one, CR 611.2b): **(a) equivalent**. Without the arm the
  duration falls to `effect_expired`, which never ends it, but the effect does nothing more:
  every recomputation first narrows its locked objects to those that have the counter (the
  rule-effect loop at the top of `expire_dependent_effects`, the same `has_counter_seen`
  test), and a rule effect locked to no objects restricts nothing (`Game::doesnt_untap`, the
  reader of the one such restriction, needs the object among the locked ones, as
  `restriction_applies` does for the combat ones; `turn.rs` drops only untap-step durations).
  The other caller, `resolve.rs` creating the effect, would create one whose objects have no
  counter (Dread Wight's counter replaced away, Solemnity); it is narrowed to no objects at
  the recomputation that follows the instruction (`dirty`), before any restriction is read.
  The pool's only rule effect with this duration is Dread Wight's ("doesn't untap ... for as
  long as it has a paralyzation counter on it", `DoesntUntap` locked to the creatures);
  Promise of Loyalty's "for as long as it has a vow counter on it" compiles to a
  `WhileCondition` on the creature, the arm above (corrected by the review). The extra effect
  left in `rule_effects` changes only the bookkeeping (`dependent_effects_shape` compares it
  before and after, unchanged; the loop fingerprint counts it, the same in every later state).
- `layers.rs:1840:5: replace key_order -> (u8, u64) with (1, 1)` (the tie-break among
  candidate effects with the same timestamp in a layer, after `(ts, key_order)` sorting):
  **(a) equivalent in practice**. With the tie-break constant the stable sort keeps the order
  `layer_candidates` gathers them in: resolved effects by index (the same as `Resolved(i)`),
  each live object's static abilities in ability order with its keyword-derived ones after,
  then effects of removed abilities that started in an earlier layer (CR 613.6, from a
  `HashMap`), then keyword counters (after the statics in both orders). Effects of one
  resolution can share its timestamp (the per-object parts of one `Modify`, what a lingering
  static leaves), gathered by index as `key_order` has them; the abilities one effect grants
  to several objects later than their own timestamps share that effect's (CR 613.7a), and are
  gathered in battlefield order, the order the objects were created in, as `key_order` has
  them (corrected by the review: "effects of different objects or of resolution never share
  a timestamp"). Otherwise each object, resolved effect and keyword counter has its own
  `new_timestamp()` (a sticker's effect is second-ordered by its own), so only one object's
  effects can tie in a different order, when its ability order differs from uid order or the
  `HashMap`'s order decides. A probe logging every layer pass where the gathered order and the
  `(ts, key_order)` order differed found 129 in the whole `mtg-engine` suite and 4,006 in 300
  random-deck games (`mtg-sim --random-decks --games 300 --seed 777`), all in layer 7c and all
  between two static abilities of one Aura or Equipment (Tahngarth's Rage, Nyx Infusion, Gift
  of Fangs, Clutch of Undeath, Sea Legs: "gets +3/+0 as long as it's attacking. Otherwise, it
  gets -2/-1", compiled as two abilities whose uids aren't in ability order; Bride's Gown,
  Groom's Finery, Tenza, Godo's Maul) or of one creature (Flourishing Bloom-Kin, Iron Man, Tony
  Stark, Demon of Wailing Agonies, Leafcrown Dryad): additions of amounts that don't depend on
  the creature's power or toughness, which commute. No started effect of a removed ability tied
  with another.
- `layers.rs:2480:12: delete ! in drop_ungainable_subtypes` (the "every creature type" a copy
  effect's exception adds is dropped if the copy is neither a creature nor a kindred, CR
  205.3d): **(b) missing test**, the October run's `2018:12` ("No card found gives a copy of a
  noncreature permanent all creature types as a copy exception"). The pool still has none: "except
  it has changeling" (Omni-Changeling, Moritte of the Frost) gives the keyword, whose
  characteristic-defining ability applies in layer 4, and no copy exception or copiable "as ...
  enters" effect compiles to `AllCreatureTypes` (checked against the compiler's exception
  grammar and the Oracle texts). Killed by two tests on a hand-built Omni-Changeling whose
  exception is `AllCreatureTypes` itself
  (`tests/cr/r205_003d_copy_exception_every_creature_type.rs`):
  `a_creature_copy_is_every_creature_type_by_its_copy_exception` (copying Grizzly Bears, it's a
  Goblin; the mutant drops the types from a creature) and
  `a_noncreature_copy_cant_gain_every_creature_type_by_its_copy_exception` (copying an animated
  Mishra's Factory it's the land, CR 707.2, with no creature types, and once its own ability
  makes it an Assembly-Worker creature it still isn't a Goblin, CR 707.9b, as Glasspool Mimic's
  ruling has it for a copy's subtypes; the mutant keeps the flag on the land, which layer 4
  hides until it's a creature). Both fail with the mutant applied and pass without.

Rulings read, every one: Omni-Changeling (14; the non-copy-effects one cited), Mishra's Factory
(2), Wastes (3), Promise of Loyalty (3), Solemnity (10), Tahngarth's Rage (1), Nyx Infusion (1);
none bears on a survivor beyond what the test cites. Grizzly Bears and Dread Wight have none.

**Review** (the reviewer of `mutation-2` for layers.rs):

- The counts above match `target/mutants/layers/` (45 caught, 4 missed, 5 unviable;
  `outcomes.json` has the run from 16:05 to 18:25 UTC and the baseline at 321 s to build and
  321 s to test) and `layers-rerun/` (caught `830:21`, the weak match for `801:48`, and
  `2472:12`; missed `905:13` and `1832:5`); `cargo mutants --list` at `25eea602` gives the file
  540 mutants, and the 54 run are exactly its round-robin shard 1/10. The rulings counts are
  right.
- `2480:12` re-applied to the reviewed tree (`2479:12` there), in one build with the fix below
  disabled: both tests fail, the creature test at its `all_creature_types` assertion, the
  noncreature test only at its last one, once the land copy is animated (so layer 4 hides the
  mutant's flag while the copy is a land, as stated); reverted, both pass. The tests exercise
  what they cite (707.9b, 205.3d, 707.2, 205.3m; the Omni-Changeling ruling that it doesn't
  copy "any non-copy effects that have changed its power, toughness, types": the copy of the
  animated Factory is the land, on a card that differs from the real one only in its
  exception, and the ruling is cited with the real card in
  `tests/rulings/r_p202_c_keywords.rs` too). The hand-built card is the real Omni-Changeling
  with its two-part exception ("has changeling": the keyword and its characteristic-defining
  ability) replaced by the layer-1 `AllCreatureTypes`, its abilities deserialized with their
  uids, alone in its game. No test error.
- No register entry needed for the noncreature test's "stays without creature types once
  animated": 707.9b makes the final set of values the copiable values, 205.3d keeps a land
  from gaining creature types, and Glasspool Mimic's and Pirated Copy's rulings say it of the
  creature types a copy exception adds ("it won't be a Shapeshifter Rogue, even if it becomes
  a creature later", `tests/rulings/r_p021_noncreature_copies.rs`), as 707.9f's Moritte of the
  Frost example does of a conditional exception;
  `subtype-gained-only-if-it-corresponds-as-the-effect-begins` already names copy exceptions as
  locked as the copy applies (it's about resolving effects, so the test doesn't cite it).
- `801:48`: at `25eea602` `Duration::UntilHostLeaves` appears only in its definition, this
  branch and the renderer (`git grep`: nothing constructs it in the engine, the compiler,
  `mtg-api`, `mtg-tools` or the tests, and no JSON names it); `Duration` derives no ordering and
  structural fingerprints name variants, not their indices (`structure.rs`), so the deletion
  changes nothing else. A closed item's brief (`docs/agents/items/cards-delayed-reflexive.md`)
  still says it exists; left as history.
- `913:13` stays equivalent, with two corrections above: the only rule effect with this
  duration in the pool is Dread Wight's (Promise of Loyalty's compiles to a `WhileCondition`),
  and its reader is `Game::doesnt_untap`, which needs the object among the locked ones.
  Nothing reads it between its creation and the recomputation that narrows it (the trigger
  resolves at end of combat; the untap step reads it).
- `1840:5` stays equivalent in practice, with the correction above (effects of one resolution,
  and abilities one effect grants to several objects, share a timestamp; both are gathered in
  `key_order`'s order). A review probe compiled every playable card legal in some format
  (32,817) and listed what can tie in another order: own continuous static abilities of one
  face sharing a layer with uids out of ability order (11 pairs: the "Otherwise" pairs of
  Tahngarth's Rage, Nyx Infusion, Gift of Fangs, Clutch of Undeath, Sea Legs, Serra's Boon,
  Phyrexian Boon and Hunter's Blowgun, which never both apply, and the 7c additions of Bride's
  Gown, Groom's Finery and Tenza, Godo's Maul); keyword-derived continuous statics sharing a
  layer with the face's own (1: Blade of the Oni, reconfigure's "isn't a creature" on itself,
  its own effect on the equipped creature); abilities granted together (none: no effect grants
  two static abilities); a face's statics that could both go on as removed abilities' effects
  (CR 613.6) into a shared later layer, the `HashMap` case (30 pairs on 28 cards: level bands
  and Timber Paladin's thresholds, never both; Aura colour pairs, Jetmir, Nexus of Revels and
  Hero of Bretagard, additions and grants). Latent (no pool card shows it), not fixed:
  `key_order` breaks one object's ties by ability uid, from a process-wide counter; a card's
  own abilities get theirs as it is first compiled in the process and keyword-derived ones as
  the keyword is first derived in it (`keyword_impls::derived_abilities_keyed`), so a derived
  and an own ability of one permanent could tie in another order in another process. **Listed
  as latent by register-sweep-6 (docs/agents/engine-gaps.md, "Handed over by register-sweep-6").**
- An engine bug found by the review next to `913:13`'s durations (CR 702.26f, 611.2b), counted:
  a "for as long as" duration whose condition names a permanent the resolution named, other
  than the affected objects and the source (fixed as the effect began: `duration_refs.rs`, and
  `Game::exec`'s `Effect::AddRestriction` for a rule effect), didn't end as that permanent
  phased out; the condition read it as before. Old Man of the Sea kept the creature Divine
  Smite phased out, and had it again as it phased in; Zygon Infiltrator stayed a copy of the
  phased-out creature; Promise of Loyalty's and Immortal Obligation's creatures, phased out and
  in, still couldn't attack (the latter still goaded). 702.26f: such durations "end when that
  permanent phases out because they can no longer see it"; the phasing cards' rulings: they
  "ignore phased-out objects. If ignoring those objects causes the effect's conditions to no
  longer be met, the duration will expire." (The affected objects, `seen_by_duration`, and the
  source, "~ remains tapped", were already left out.) Fixed: `duration_refs::tracks_phased_out`,
  checked wherever such a duration is (`effect_expired`, `rule_effect_expired`,
  `expire_dependent_effects`). The cards (the probe listed every duration of the pool that
  names an object): Old Man of the Sea, Zygon Infiltrator, Eriette, the Beguiler, Assimilation
  Aegis, Blade of Shared Souls, Promise of Loyalty, Immortal Obligation. Tests
  (`tests/cr/r702_026f_duration_naming_another_permanent.rs`, 4, with Divine Smite and Slip Out
  the Back): each fails with `tracks_phased_out` disabled.
- Rulings read for the review: Divine Smite (8; two cited), Slip Out the Back (7; one cited),
  Old Man of the Sea (4: "only that it’s on the battlefield and its power remains small
  enough" agrees), Zygon Infiltrator (4), Promise of Loyalty (3), and the Glasspool Mimic and
  Pirated Copy rulings on noncreature copies; Immortal Obligation, Hill Giant and Serra Angel
  have none.

### resolve.rs (fresh sample)

A fresh 1-in-10 sample (`REV=d4ef10b4 SAMPLE_SHARD=1 scripts/mutants.sh resolve`) of the file at
`d4ef10b4`: round-robin shard 1/10 (October's was 0/10), 52 of its 516 mutants, 2026-12-04
09:46 to 13:04 UTC (198 minutes; the unmutated baseline took 325 s to build and 372 s to
test). 37 caught, 11 missed, no timeout, 4 unviable: kill rate **77.1%** (37/48). The tests are
`19b61d96`; the re-run (`RERUN=1 REV=19b61d96 scripts/mutants.sh resolve`, 2026-12-04 13:46 to 14:36 UTC)
found all 11 survivors at their lines, caught the 8 killed below and missed `2566:31`,
`2672:26` and `4658:20` again, as triaged. After: **93.8%** (45/48), the three survivors left
equivalent. The implementer found no engine bug and recorded two latent problems (L1, L2
below); the review found L2 reachable by 178 cards in scope and fixed it, with a second
engine bug next to `1090:39` (R1, R2 in the review below).
Line numbers below are the run's (`d4ef10b4`).

A note on the run: a `RESUME=1` started by mistake while the run was still testing its
second-to-last mutant would have re-run a different sample: cargo-mutants applies the
round-robin shard after `--iterate`/`-E`, so the resumed shard was 47 other mutants. It waited
for the run's lock and was stopped before it tested any, but it had re-extracted the source
tree as it started, so the two mutants tested around then were checked again: `4625:5`
(`replace truncate -> String with String::new()`, caught), applied by hand, fails the suite
(`ratchet_converts_only_once_for_simultaneous_life_gains`); `4658:20` (missed), re-run alone
(`RERUN=1 ONLY='resolve.rs:4658'`), is missed again. `scripts/mutants.sh`
now resumes an interrupted sample as it resumes a slice (`SHARD=`): it lists the sample's
names and tests those without an outcome one by one (`SAMPLE_SHARD=1 RESUME=1 REV=...`).

- `resolve.rs:306:30: replace && with || in Game::exec_effect` (`!pays && then == Noop`: a
  declined payment counts as declining the [B] of "[A] unless [B]", which doesn't interrupt a
  stretch of mandatory actions, CR 732.6): **(b) missing test**. With `||` the decline of a
  payment whose effect is the payment's own consequence ("Then if any player pays {1}, you
  gain 1 life", Rhystic Scrying's wording, compiled to `PayOptional { then: GainLife }`)
  counted as an "unless" decline too, so a loop where every player declines it each time
  around was called a draw; it's a loop with an optional action (CR 104.4b's last
  sentence; register `mandatory-loop-detection`: only the [B] of an "unless" doesn't
  interrupt). Killed by `a_loop_with_a_declined_payment_that_isnt_an_unless_isnt_a_draw`
  (`tests/cr/r732_shortcuts.rs`: a custom "Whenever a creature dies, return that card ...
  Then if any player pays {1}, you gain 1 life." loop; no draw after 1,500 steps, where the
  mutant ends it in a draw).
- `resolve.rs:942:55: replace && with || in Game::exec_effect` (the number of times "Put ...
  counters on .... When you do" triggers is counted only when the counters went on one
  object): **(b) missing test**. With `||` an instruction putting a counter on each of
  several creatures triggered the reflexive ability once for each counter put. Register
  `reflexive-per-counters-put` (decided by the user, Nov 5): "An instruction putting counters
  on several objects triggers it once (no card has that form)." Killed by
  `putting_counters_on_several_creatures_triggers_when_you_do_once`
  (`tests/cr/r608_002c_if_you_do_after_counters.rs`: a custom "When this creature enters,
  put a +1/+1 counter on each creature you control. When you do, you gain 1 life." with two
  other creatures: 1 life, the mutant 3). Compiling the pool, the 9 cards whose "put ...
  counters" comes right before "When you do" (Craig Boone, Etched Slith, Red Hulk, ...) put
  them on one object, the permanent itself or one target (corrected by the review; the
  report said the pool's 27 "counter ... When you do" texts).
- `resolve.rs:1008:43: replace > with < in Game::exec_effect` (`RemoveCountersUpTo`'s "did
  it": some counter removed): **(b) missing test**. With `<` "you may remove up to two
  counters ... If you do, ..." never did. No card in scope reads it: Tetravus ("If you do,
  create that many ...") compiles to a comparison of the number removed, Galloping Lizrog's
  removal from among creatures is `CountersFromAmong`, Sensational Spider-Man draws the
  number removed. Killed by
  `if_you_do_after_removing_up_to_two_counters_holds_for_none_chosen` (its later name; same file:
  a custom upkeep "you may remove up to two +1/+1 counters from this creature. If you do, you
  gain 3 life.").
- `resolve.rs:1090:39: replace > with == in Game::exec_effect` (`PutEventCounters`'s "did
  it": some counter put): **(b) missing test**. With `==` "you may put the same number and
  kind of counters on this creature. If you do, ..." held only when none were put. No card in
  scope reads it (Captain Marvel, Apex Avenger, Bold Plagiarist and Aragorn, Company Leader
  have no "if you do"). Killed by
  `if_you_do_after_putting_the_same_counters_follows_whether_any_were_put` (same file: a
  custom Captain Marvel-like trigger with "If you do, you gain 1 life.", a custom "{0}: Put a
  +1/+1 counter on target creature." to trigger it).
- `resolve.rs:1371:33: replace && with || in Game::exec_effect` (a created token is "as
  specified" for "When you do" when its copiable name, card types and subtypes are the
  instruction's: register `reflexive-trigger-per-specified-token`): **(b) missing test**.
  With `||` a token created instead with the specified token's card types and subtypes but
  another name counted. Ajani, Nacatl Avenger's 0 with Mirrormind Crown on a Wild Nacatl (a
  Cat Warrior): the Crown's replacement makes a copy of Wild Nacatl instead of the Cat Warrior
  token, and the ruling (2024-06-07) says "If a replacement effect causes you to create
  different tokens instead (for example, the effect of Divine Visitation), the creation of
  those tokens won't cause the reflexive ability to trigger." The existing test (Divine
  Visitation's Angel) differs in subtypes as well. Killed by
  `ajani_reflexive_trigger_not_for_copies_of_a_cat_warrior_created_instead`
  (`tests/rulings/r_p138_misc.rs`: no reflexive trigger, P1 at 20 life; the mutant triggers it).
- `resolve.rs:2566:31: replace && with || in Game::exec_effect` (`AddTurnParts` records
  which combat phase "that combat" is only when it added exactly one turn part list starting
  with a combat phase): **(a) equivalent**. The recorded number is read only by an instruction
  waiting for "that combat" (`NextTurnPart::AddedCombatPhase`, `next_turn::schedule`), and the
  number is cleared before each `AddTurnParts`. Every text in scope with "that combat" for an
  added combat phase (Bumi, Unleashed; Illusionist's Gambit; Last Night Together; Moraug,
  Fury of Akoum; Swinging Ship; World at War) adds one combat phase first (Swinging Ship and
  World at War through `added_combat_phases::after_nth`, not this arm); with several added
  phases or none first "that combat" has no referent, so nothing reads the number the mutant
  records. (Throat Wolf, listed here before the review, is legal in no format; Noctis, Heir
  Apparent's "that combat" is the combat it returns attacking in.)
- `resolve.rs:2672:26: replace > with >= in Game::exec_effect` (a reflexive ability
  triggering several times takes a new `trigger_order` for each time after the first):
  **(a) equivalent**. The mutant increments it once more, before the first pending trigger
  as well; `trigger_order` is used only to sort pending triggers (`triggers.rs`,
  `mine.sort_by_key(|t| t.order)`), and the extra increment shifts the number of the
  reflexive ability and of every trigger created after it by the same one: earlier triggers
  stay before it, later ones after it, and radiation's trigger (`counter_rules.rs`, which
  reads the number before incrementing it) ties with the same trigger either way, so no order
  changes (the reason corrected by the review: not every source reads it after
  incrementing).
- `resolve.rs:3411:66: replace && with || in Game::fix_mods` (Excavator's "landwalk of each
  of the land types of the sacrificed land": its subtypes that are land types, once each):
  **(b) missing test**. With `||` every subtype of the sacrificed land gave a landwalk: a basic
  Forest enchanted by Living Terrain ("Enchanted land is a 5/6 green Treefolk creature that's
  still a land.") also gave "treefolkwalk", a landwalk of a creature type (CR 205.3i lists the
  land types; 702.14c, a land with the specified type). Killed by
  `excavator_grants_landwalk_of_the_land_types_only` (`tests/cards/cards3_statics.rs`: the
  defending player's only land is an Island also enchanted by Living Terrain, a Treefolk land,
  and its Hill Giant can block until it has a Forest; the implementer's first version, with a
  Treefolk creature, passed with the mutant, landwalk looking at lands only).
- `resolve.rs:3520:24: replace match guard name ==
  crate::kw::mana_ability_added::BECOMES_COLOR_ADDED with true in Game::fix_mods` (a custom
  modification "becomes that color" after "Add one mana of any color", Foraging Wickermaw,
  becomes the color of the mana added): **(b) missing test**. With the guard `true` any
  custom modification applied after the same resolution added colored mana became "is that
  color" instead (the record of the colors added stays in the context). No card in scope
  applies another custom modification after adding mana (the pool's texts with "Add" before
  "loses" or "becomes" are Foraging Wickermaw's and ones whose "loses" is life). Killed by
  `losing_land_types_after_adding_mana_isnt_becoming_its_color`
  (`tests/cr/r608_002h_effects_fixed_as_they_begin.rs`: a custom "{0}: Add {R}. Target land
  loses all land types and abilities until end of turn." on a Forest: no subtypes, no
  abilities, not red; the mutant leaves it a red Forest).
- `resolve.rs:4548:9: delete match arm Restriction::DoesntUntapDuringUntapStepOf{what, ..} in
  restriction_object_filter` (the restriction's object filter, which `fix_restriction` fixes
  as the effect begins): **(b) missing test**. Without the arm "Creatures with power X or less
  don't untap during target player's next untap step" kept X unevaluated, read as 0 when the
  untap step came. The pool's only text of the form is Blinding Beam's "Creatures don't untap
  ...", which has nothing to fix. Killed by `an_untap_restrictions_amount_is_fixed_as_it_begins`
  (same file: a custom "{X}: Creatures with power X or less don't untap during target
  player's next untap step." with X = 2: P1's Grizzly Bears stays tapped, its Hill Giant
  untaps; the mutant untaps both).
- `resolve.rs:4658:20: replace match guard c != ctx.controller with true in
  delayed_controller`: **(a) equivalent**, as October's `3407:20` (the same guard). When the
  player performing part of the resolving ability is its controller (that player's own frame
  of "each player ..."), the mutant names them the performer of the delayed or reflexive
  ability as well, which wraps its body in `AsPlayer` for that same player: `ctx.controller`
  stays the same, `resolving_controller` becomes `Some(controller)`, which every reader takes
  as `unwrap_or(controller)` (`event_causes`, the frames of `simultaneous.rs`, the payer
  context of `casting.rs`, `delayed_controller` again), and the helpers that read a body's
  structure see through `AsPlayer` or read it unwrapped (`is_triggered_mana_ability` reads
  a delayed ability's body before `delayed_pending` wraps it; a reflexive ability is never a
  mana ability). A departed controller's delayed triggers are removed
  (`multiplayer::remove_player_objects`), so `AsPlayer`'s player is never missing. Re-run alone
  at `d4ef10b4` (see above), missed again.

Found by the implementer, not fixed (they judged that no card in scope reaches either; the
review found L1 unreached and L2 reached and fixed, R2 below):

- L1 (CR 608.2h): `lock_filter_amounts` fixes a restriction's amount as the effect begins
  only when the amount refers to the resolution (X, a stored value, a choice, a target's or
  the triggering object's power, toughness or mana value). An amount that is information from
  the game ("Creatures with power less than or equal to the number of cards in your hand
  don't untap during target player's next untap step", "... this creature's power") is read
  again each time the restriction is checked (found while writing the 4548:9 test, whose first
  version used that wording and failed unmutated). The pool's class restrictions use
  constants, X, "that number" or targets.
- L2 (CR 732.6, 104.4b): "you may pay [B]. If you do, [C]" compiled to a payment with no
  effect of its own (`PayOptional { then: Noop, otherwise: Noop }`) followed by the "if you
  do" has the shape of "you may pay [B]. If you don't, [A]", so the arm `306:30` guards
  counted declining it as declining the [B] of "[A] unless [B]" (not interrupting the
  stretch), while register `mandatory-loop-detection` names only "unless". Telling them apart
  needs the instruction after the payment, and whether "If you don't, [A]" is an "unless"
  under 732.6 is a judgment call (the CR names the wording "[A] unless [B]"). (The report's
  example, "you may pay {1}. If you do, you gain 1 life", compiles to `PayOptional { then:
  GainLife }`, whose decline already interrupted the stretch; but 178 cards in scope have the
  shape, Erebos, Bleak-Hearted's "you may pay 2 life. If you do, draw a card" among them:
  corrected and fixed by the review, R2.)

**Review** (the reviewer of `mutation-2` for resolve.rs):

- The counts above match `target/mutants/resolve/` (37 caught, 11 missed, 4 unviable; the
  baseline 325 s to build and 372 s to test; 09:46:01 to 13:03:51 UTC) and `resolve-rerun/`
  (8 caught, 3 missed), and the 52 run are exactly round-robin shard 1/10 of the 516 mutants
  `cargo mutants --list` gives at `d4ef10b4` (mutants 1, 11, ..., 511, counting from 0). Each
  of the 8 kills was re-applied alone to the reviewed tree (8 builds) and fails its test for
  the reason the test states (`306:30` a draw; `942:55` 23 life, not 21; `1008:43` 20, not 23;
  `1090:39` 20, not 21; `1371:33` the reflexive ability on the stack; `3411:66` the Hill Giant
  can't block, treefolkwalk; `3520:24` the Forest keeps its land type; `4548:9` the Grizzly
  Bears untaps), and passes without it. `4625:5` and `4658:20` were the run's last two
  mutants, tested as the mistaken `RESUME=1` re-extracted the source tree; the implementer's
  re-checks of both stand.
- The three equivalences hold (two reasons corrected above). Compiling the 32,079 cards in
  scope: `2566:31`: the only instructions waiting for "that combat" are Bumi's, Illusionist's
  Gambit's, Last Night Together's and Moraug's, each after one `AddTurnParts` of one combat
  phase (the original's case), and World at War's and Swinging Ship's, after `after_nth`; the
  other `AddTurnParts` (Full Throttle's two combat phases, Cyclonus's and the Second Sun
  cards' beginning phase, The Ninth Doctor's, Paradox Haze's and Obeka's upkeep, Y'shtola
  Rhul's end step) record a number only with the mutant, in resolutions where nothing reads
  it. `2672:26`: the shift argument above (radiation's read-then-increment included).
  `4658:20`: every reader of `resolving_controller` (`event_causes`, `payer_ctx`,
  `casting.rs`'s payer context, the frames of `simultaneous.rs`, whose actor is the controller
  unless `as_player`) gives `Some(controller)` and `None` the same meaning.
- Pool counts checked with the same compile: 9 cards put counters right before "When you do",
  each on one object (corrected above); nothing reads "did it" after `RemoveCountersUpTo`
  (Tetravus's "If you do" compares the number removed) or `PutEventCounters` (Captain Marvel,
  Apex Avenger; Bold Plagiarist; Aragorn, Company Leader); the only custom modification in a
  resolution that adds mana is Foraging Wickermaw's (Ultima, Origin of Oblivion's "loses all
  land types" comes with the "{T}: Add {C}" it grants, which adds nothing as it resolves);
  Blinding Beam's is the only "don't untap during ... next untap step" restriction; every
  amount of a class restriction in the pool is a constant, X, a stored value or a target's,
  a variable's or the triggering spell's (L1 is unreached, as reported).
- Engine bug R1 (CR 400.7), next to `1090:39`: `put_event_counters` (`kw/counter_groups.rs`)
  put the counters on the object `Sel::This` named even after it had left the battlefield, so
  Captain Marvel, Apex Avenger or Bold Plagiarist leaving with its ability on the stack
  panicked a debug build (the liveness assertion of `Game::put_counters`; a release build put
  nothing, as the rule says). It now skips objects that have left their zones, as
  `Effect::AddCounters` and `Effect::RemoveCounters` do. Regression test
  `the_same_counters_arent_put_on_a_creature_gone_before_its_ability_resolves` (both cards,
  Battlegrowth putting the counter); `if_you_do_after_putting_the_same_counters_follows_whether_any_were_put`
  now also has the Squire gone (no counter, no life). Both panic with the fix reverted.
- Engine bug R2 (CR 104.4b, 732.6; L2, reachable): 178 cards in scope compile "[a player] may
  pay [B]. If [they] do, [C]" (or "When you do") to a payment that does nothing either way
  followed by the "if you do" (Erebos, Bleak-Hearted; Genesis; Crypt Lurker; Mtenda Lion;
  Paralyze; Horn of Plenty; ...), and declining any of them counted as declining the [B] of
  "[A] unless [B]", so a loop in which one was declined each time around was a draw, against
  `mandatory-loop-detection` (any other action interrupts the stretch). Fixed generally
  (`shortcuts::is_unless_payment`): a declined payment is an "unless" decline only when paying
  does nothing more and not paying does something, the payment's alternative ("[A] unless
  [B]") or the instruction after it (`shortcuts::unless_follows`: "If you don't, [A]", "If you
  do, [C]. Otherwise, [A]", "enters tapped unless you revealed ... or you control ..."), which
  a sequence of instructions marks as it performs each one (`UNLESS_FOLLOWS`, set by
  `resolve.rs`'s `Effect::Seq` and by `simultaneous.rs`'s `run`, for Tidal Flats's "for each
  ... If that player doesn't"); a decline that only offers the next of alternative payments
  ("pay {R}{R} or 2 life", Emberwilde Djinn; Isu the Abominable) is an optional action.
  Regression test `a_loop_with_a_declined_if_you_do_payment_isnt_a_draw` (Erebos's ability in
  a loop: a draw with the fix reverted). A model of the rule run over the compiled pool: 178
  cards change from "unless" to optional, none the other way; the 69 cards with an "If you
  don't" payment (most of them lands that enter tapped unless their controller pays life)
  keep the engine's reading, registered as the provisional `if-you-dont-pay-as-unless-in-loops`
  (the user's call the implementer named), pinned by
  `a_loop_with_a_declined_if_you_dont_payment_is_a_draw` (two wordings; fails with the mark
  ignored). The guard `306:30` mutated is now `!pays && unless`; its analog `||` is caught by
  the `306:30` test and by the Erebos test. Latent, not fixed: a payment that does something
  itself and has an alternative ("[A] unless [B]. If they do, [C]", Rhystic Lightning; "If you
  do, [C]. If you don't, [A]" compiled into one payment, Imprison, Transmute Artifact) is
  still an optional action, as before the review; none of them can be part of a loop of
  mandatory actions (instants, sorceries, abilities a player activates or triggered by one),
  and the Adversaries' "pay ... any number of times" has their shape, so telling them apart
  would need the wording.
- Test errors (3): the Excavator test cited CR 608.2h, which it doesn't exercise (forestwalk
  alone comes from the sacrificed Forest's last known information and from its card alike;
  dropped); the `1008:43` and `1090:39` tests were named for both outcomes ("follows whether
  any were removed", "... put") and checked only the one where counters moved (now also none
  removed, citing the decided `if-you-do-any-number-removed`, and the Squire gone).
- Checked, no change: the `scripts/mutants.sh` change (its branches under `set -euo
  pipefail` for a slice, a slice resumed, a sample resumed, a full run resumed and no
  resume); every ruling of the cards in the tests (Ajani, Nacatl Pariah // Ajani, Nacatl
  Avenger 15; Mirrormind Crown 5; Wild Nacatl 1; Excavator 1; Living Terrain 3; Erebos,
  Bleak-Hearted 16; Bold Plagiarist 1; Wastes 3; Captain Marvel, Apex Avenger, Battlegrowth,
  Raging Goblin, Hill Giant, Grizzly Bears, Forest and Island none): none contradicts a test.
  Excavator's "If a land with the supertype 'basic' somehow has multiple subtypes, then the
  creature will gain landwalk of all those types" (2005-11-01) is about its land types (the
  Oracle text says "each of the land types", and a landwalk names a land type, CR 702.14a),
  so the Living Terrain test agrees with it (noted in the test). Erebos's "The abilities of
  Gods function as long as they're on the battlefield, regardless of whether they're
  creatures." (2020-01-24) is cited by the Erebos test (Erebos isn't a creature there).
  Kill rates unchanged: 77.1% (37/48) before, 93.8% (45/48) after.

### casting.rs (fresh sample)

A fresh 1-in-10 sample (`REV=51ecd499 SAMPLE_SHARD=1 scripts/mutants.sh casting`) of the file at
`51ecd499`: round-robin shard 1/10 (the October run and the second run of Nov 10 were 0/10),
114 of its 1,141 mutants (the 2nd, 12th, ..., 1,132nd in `cargo mutants --list` order),
2026-12-04 16:30 to 22:04 UTC (334 minutes; the unmutated baseline took 282 s to build and
300 s to test). 86 caught, 22 missed, no timeout, 6 unviable: kill rate **79.6%** (86/108).
The tests are `293f22fe`; the re-run (`RERUN=1 REV=293f22fe scripts/mutants.sh casting`,
2026-12-04 22:38 to 2026-12-05 00:27 UTC) found all 22 survivors at their lines, caught the 7 killed below and missed the
15 classified equivalent again. After: **86.1%** (93/108), the 15 survivors left equivalent.
No engine bug, compiler fix or register entry. Line numbers below are the run's (`51ecd499`).

Killed (b), 7 new tests, each checked to fail with its mutant applied to the worktree (7
builds) and to pass without it:

- `casting.rs:2099:33: replace + with * in Game::cast_inner` (the search for the greatest X a
  spell with {X} could be cast with looks up to 64 past the mana available, for cost
  reductions, CR 601.2f): with `avail * 64` and no mana at all the search never ran, so a
  reduction couldn't let X exceed 0. Killed by
  `a_cost_reduction_lets_x_exceed_the_mana_available_with_no_mana_at_all`
  (`tests/cr/r107_003_x_values_offered.rs`: Etherium Sculptor, no lands, Stonecoil Serpent
  cast with the default X: X = 1 costs {0}, offered and taken, a 1/1 with a +1/+1 counter;
  the mutant offers and takes 0).
- `casting.rs:2206:55: replace || with && in Game::cast_inner` ("no legal value of X" when the
  value X falls back to is above "X can't be greater than" or not one the text allows): with
  `&&` a value the text doesn't allow went ahead whenever it was within the cap. Spoils of War
  (X is the number of artifact and creature cards in an opponent's graveyard, CR 107.3c) with
  three in it, two Swamps and Goblin Electromancer: X = 3 costs {2}{B}, unaffordable, so no
  allowed value is feasible and X falls back to 2 (the mana-bound maximum), which the mutant
  let be cast for {1}{B}. Killed by
  `x_defined_by_an_opponents_graveyard_cant_be_another_value_even_one_you_can_pay_for` (same
  file: the casting is reversed with three cards there; with two, X = 2 is cast and resolves;
  ruling 2008-08-01 "You can’t choose a higher or lower value for X.").
- `casting.rs:2330:13: replace || with && in Game::cast_inner` (whether any mana may pay the
  spell's X despite "Spend only black mana on X": mana of any type, mana as though of any
  color, or a permission allowing either): with `&&` an effect letting mana be spent as though
  it were mana of any color (Opposition Agent's, CR 609.4b) no longer lifted the X restriction
  unless the permission also said so. Killed by
  `mana_spent_as_any_color_pays_an_x_only_black_mana_may_pay`
  (`tests/cards/m_opposition_agent.rs`: Consume Spirit found by the opponent's Demonic Tutor,
  cast by the Agent's controller with three Mountains and X = 1; the mutant can't pay).
- `casting.rs:3342:17: delete field card_types from struct SpendContext expression in
  Game::activate_inner` (the spending context of an activated mana ability's cost): without
  the source's card types, mana that may be spent only "to cast artifact spells or activate
  abilities of artifacts" (CR 106.6) couldn't pay an artifact's mana ability. Killed by
  `artifact_only_mana_pays_the_cost_of_an_artifacts_mana_ability`
  (`tests/cr/r601_002g_spending_contexts.rs`: Grand Architect's {C}{C} pays Prismite's "{2}:
  Add one mana of any color.").
- `casting.rs:3868:17: delete field cost_of from struct SpendContext expression in
  Game::can_pay_cost_optimistic_spending` (what the cost being checked is for, which says
  whether life may pay Phyrexian symbols): without it the check ignored "Players can't pay
  life ... to cast spells" (Yasharn, Implacable Earth; CR 119.4, 601.2h) and offered a spell
  payable only with life. Killed by
  `a_phyrexian_spell_payable_only_with_life_isnt_offered_under_yasharn` (same file: Mutagenic
  Growth with no mana is a legal action without Yasharn and not with it; Yasharn's ruling
  2020-09-25 "that spell or ability can’t be cast or activated.").
- `casting.rs:3944:33: replace != with == in Game::can_pay_cost_with` (a cost another player
  pays as a spell or ability resolves is judged with the resolving controller as what causes
  it): with `==` the payer was taken as the cause, so a player under Sigarda, Host of Herons
  was offered the sacrifice of an opponent's "unless they sacrifice a creature", which then
  failed. Killed by `an_unless_sacrifice_an_opponents_ability_would_cause_isnt_offered`
  (`tests/rulings/sacrifice_causes.rs`: Mogis, God of Slaughter's upkeep trigger; with Sigarda
  P0 isn't asked and takes 2, without it P0 is asked and sacrifices; Sigarda's ruling
  2018-12-07 naming Mogis, Mogis's 2014-02-01).
- `casting.rs:4179:41: replace && with || in Game::cost_part_payable` (the cards that can pay
  a "reveal ... from your hand" cost: not the source, and with the cost's quality): with `||`
  any other card in hand counted, so Draconic Roar's optional "reveal a Dragon card from your
  hand" was offered with no Dragon card in hand (CR 118.3, 601.2b). Killed by
  `a_reveal_cost_is_payable_only_with_cards_that_have_its_quality`
  (`tests/cr/r118_003_reveal_cost_cards_must_match.rs`: offered with Shivan Dragon in hand,
  not with only Hill Giant).

Equivalent (a), 15 (14 after the review, which killed `2166:25` with its engine fix R1 and
corrected the reasons of `2166:25`, `5264:41` and `5294:26`; see **Review**):

- `casting.rs:207:37: replace - with + in choose_face_to_cast` and `casting.rs:5029:53:
  replace - with + in Game::pay_cost_part` (`v[i.min(v.len() - 1)]` after `ask_option`):
  `Game::ask_option` returns an index below the number of options (or 0), and both are
  reached with at least one option, so the `.min` never applies, as October's `4329:53`.
- `casting.rs:574:37: replace && with || in Game::can_play_land_now`: dead code, no caller in
  the workspace (the land-play checks use `land_play_available` and `land_play_timing_ok`).
- `casting.rs:1835:20: replace match guard opt.face == FaceState::Half(1) &&
  !self.obj(card).chars.has_keyword(k) with true in Game::cast_inner` (a keyword an effect
  gives an adventurer or omen card only with its inset's characteristics, kept by the spell,
  CR 601.3e, 400.7g): the keyword found is used only by `keep_granted_casting_keyword`, after
  the card's own instance of that keyword (`.or(inset)`), and `inset_granted_keywords` leaves
  out every keyword the card has now. So computing it also when the card has the keyword
  changes nothing, and computing it for another face matters only when an adventurer or omen
  card is cast with a keyword it doesn't have as that face while its inset gains it in that
  zone: every way to cast with a keyword (`kw/*.rs`) comes from the face being cast having it.
- `casting.rs:2166:25: delete match arm (Some(_), Some(c)) in Game::cast_inner` (the search
  for the greatest X also requiring an alternative cost that uses an object described with X,
  "exile a blue card with mana value X from your hand", to be payable at that X): the only
  such costs in scope are the five Shoals', whose alternative cost has no mana, so the search
  starts at the greatest payable value; feasibility there depends on targets (none depends on
  X) and the total cost, which changes with X only through a mana-value threshold (Reidane,
  God of the Worthy: +{2} at mana value 4 or more, every X ≥ 1 for a Shoal), so either every
  value is feasible (both find the start) or only 0 is (both find 0, or the original none and
  falls back to an unpayable value: the casting fails either way). A player's own X is checked
  by `payable` regardless. **Overturned by the review**: a Shoal ({X}{R}{R}) has mana value X +
  2, so Reidane's {2} applies from X = 2, not 1, and values between the payable ones become
  feasible (X = 1 with only 0 and 2 payable); it looked equivalent only because the search
  judged every X at the mana value of X = 0 (engine bug R1). Killed since R1's fix, below.
- `casting.rs:2243:13: replace && with || in Game::cast_inner` (an Aura spell targets what it
  will enchant): for a spell that isn't an Aura `aura_target_spec` reads only Enchant
  abilities, and no card in scope has one without the Aura subtype (an Oracle scan); a
  face-down (morph) spell's body is replaced by an empty one right after (CR 708.2).
- `casting.rs:2379:17: replace || with && in Game::cast_inner` (the cost contains {X} for
  "Spend this mana only on costs that contain {X}": the mutated `||` is the last, so the
  mutant reads `base || alt || (extra && extra_cost)`): `CostPart::DefinedX` is built only
  for Kentaro, the Smiling Cat's offered alternative cost, attack and block taxes a resolving
  ability sets up, and "unless" costs; no additional cost of a spell (`extra`) or offered
  additional cost (`opt.extra_cost`) has one, so both operands are always false (Kentaro's
  cast, instrumented: base false, alternative true, the others false).
- `casting.rs:3671:58: replace == with != in Game::any_color_mana` (`CostTarget::ThisSpell`):
  dead path, as October's `2713:51`: the patterns that make `SpendAsAnyColor`
  (`r613_abilities_of_objects.rs`, `spend_mana_as_though.rs`) make only `Spells` and
  `Abilities`.
- `casting.rs:4608:51: replace && with || in Game::pay_cost_part` ("sacrifice ~" as a cost
  fails if the sacrifice didn't happen and the source is still there): a sacrifice that
  happens makes the source a new object (CR 400.7), and `sacrifice` returns `None` only when
  the move doesn't happen (not on the battlefield, another controller, can't be sacrificed,
  can't move, replaced by something that isn't a move), so `None` and a source gone never
  meet. A probe (a panic on that case) never fired over the engine suite.
- `casting.rs:4801:54: replace > with >= in Game::pay_cost_part` (the kinds of counter a
  permanent has, for "remove a counter from a permanent you control"): no permanent keeps a
  kind with no counters: `remove_counters_by` deletes an emptied kind, `put_counters` returns
  on 0, and every "enters with" counter is pushed only when positive (sunburst, devour,
  amplify, `EnterWithCounters`, the replacement-built ones); the replacement code's `+=` of 0
  happens only on the hypothetical entering object of `with_hypothetical_entry`, restored
  afterwards (probes: panics on a 0 added there and on the entering `AddCounters` path; only
  the hypothetical one fired). Abuelo's Awakening with X = 0 returns Sphere of the Suns with
  `{"charge": 3}` and Memnite with no counters; a Power Conduit test on that Sphere passed
  with the mutant and wasn't kept.
- `casting.rs:5155:21: delete field purpose from struct SpendContext expression in
  Game::pay_cost_part` (the `Repeated` arm): dead path, as October's `4637:21`: both callers
  of `pay_cost_part` come after `expand_repeated` flattened every `Repeated` part (nested ones
  recursively).
- `casting.rs:5212:21: delete field cost_of from struct SpendContext expression in
  Game::pay_cost_part` (the `DefinedX` arm): dead path: both callers come after
  `defined_x_costs::fold` turned every `DefinedX` part into generic mana (a nested cost is
  paid through `pay_total_cost`, which folds again).
- `casting.rs:5264:41: replace match guard is_x(v) with true in Game::x_bound_of_parts` and
  `casting.rs:5294:26: replace match guard cost_part_has_x(other) with true in
  Game::x_bound_of_parts` (the upper end of the search for the greatest X of a spell whose X
  isn't paid with mana): the mutants only raise that bound (to the life total for a constant
  "pay N life", to the greater of the mana available and 20 for any other part). Every value
  of the descending search is checked by `spell_x_feasible` (each part's `cost_part_payable`
  at that X), and each original bound is already at least what its part can pay (life,
  energy, library, objects, counters), so the values added are infeasible and the greatest
  feasible one (the offered maximum and the default) is the same; with none feasible the
  casting fails either way. (No spell in scope has a constant life payment besides a non-mana
  X.) **Corrected by the review**: the bound of "waterbend {X}" and "blight X" (the greater of
  the mana available and 20) was below what they can pay, and a constant life payment does
  come with a non-mana X when a permission's alternative cost brings it (Bolas's Citadel, Eye
  of Duskmantle: pay life equal to the spell's mana value), so `5264:41` raised the bound to
  the life total there and offered more, sometimes the greatest legal X the original missed
  (engine bug R3). Both are equivalent since R3's fix; `5294:26` was all along, its raise
  being that same practical bound.
- `casting.rs:5505:9: delete match arm Filter::Not(f) in filter_mentions_x`: no compiled
  ability in scope has a `Not` over a comparison with X (a scan of every in-scope card's
  compiled abilities; the five Shoals' `ManaValue(Eq, X)` found as a check), and eight custom
  wordings that would ("with mana value other than X", "that doesn't have mana value X",
  "without mana value X", "not equal to X", "that isn't X/X", in costs and in a trigger's
  target) don't compile.

Not fixed: `can_play_land_now` is dead code to delete. An activated ability's offered X isn't
narrowed by what its non-mana parts can pay (Martyr of Spores with one green card among three
in hand is offered X up to 5; the spell path narrows it with `spell_x_feasible`): an X it
can't pay is refused as the cost is paid, so only the offer is wider. **Both done by register-sweep-6 (Dec 10,
`fb0f8824`): the function deleted, the offered X narrowed (docs/agents/engine-gaps.md, "Handed over by
register-sweep-6").**

**Review** (the reviewer of `mutation-2` for casting.rs):

- The counts above match `target/mutants/casting/` (86 caught, 22 missed, 6 unviable; the
  baseline 282 s to build and 300 s to test) and `casting-rerun/` (7 caught, 15 missed), and
  the 114 run are exactly round-robin shard 1/10 of the 1,141 mutants `cargo mutants --list`
  gives at `51ecd499` (mutants 1, 11, ..., 1131, counting from 0). Each of the 7 kills was
  re-applied alone to the unfixed tree (7 builds) and fails its test for the reason the test
  states (`2099:33` X 0 offered, not 1; `2206:55` Spoils of War cast with X = 2; `2330:13`
  and `3342:17` "can't pay mana" for Consume Spirit and for Prismite's {2}; `3868:17`
  Mutagenic Growth offered under Yasharn; `3944:33` Mogis's sacrifice offered under Sigarda;
  `4179:41` the reveal offered with no Dragon card), and passes without it. R1's fix rewrote
  `2099:33`'s loop; the analog there (`avail * 64` as the end of the range) fails the same test.
- Engine bug R1 (CR 202.3e, 601.2e, 601.2f; register `default-numbers`, decided), from
  `2166:25`: the greatest X a spell could be cast with (the offered maximum and the default)
  was judged while the spell on the stack had no X yet, so its mana value counted X as 0. A
  cost increase from a mana value on was never seen (Blaze with five Mountains under an
  opponent's Reidane, God of the Worthy: offered and defaulted to 4, a casting that failed,
  as X = 3 or 4 costs {2} more; 2 is the greatest it can be cast with), nor a reduction
  (Krosan Drover's {2} less from mana value 6: Endless One with four Forests was offered 4,
  though X = 6 costs {4}; the search also stopped at the first X the mana couldn't cover),
  and the prohibitions on the proposed spell weren't checked at all (Void Winnower's even
  mana values: Endless One with six Wastes defaulted to 6, a casting that failed; X = 5 is
  the ruling's own example). Reidane's ruling (2021-02-05): "If a spell has {X} in its mana
  cost, use the value of X to determine whether its mana value is 4 or greater. If it is,
  Reidane's last ability will apply. If not, it won't."; Void Winnower's (2015-08-25): "For
  spells with {X} in their mana costs, use the value chosen for X to determine if the
  spell's mana value is even or not. For example, your opponent could cast Endless One (with
  mana cost {X}) with X equal to 5, but not with X equal to 6." Fixed in `cast_inner`: each
  value is judged with the spell having it as its X (`Game::with_spell_x`), the mana bound
  looks at every value up to 64 past the mana available, and a value must also pass the
  601.2e check (now `proposed_cast_prohibited`, shared with the casting's own). Regression
  tests `the_greatest_x_counts_a_cost_increase_for_the_mana_value_it_gives`,
  `the_greatest_x_counts_a_reduction_from_a_mana_value_on` and
  `the_greatest_x_isnt_one_a_prohibition_on_its_mana_value_forbids`
  (`tests/cr/r107_003_x_values_offered.rs`), each failing on the unfixed tree.
- `2166:25` overturned (reason corrected above): equivalent only through R1. With it fixed,
  killed by `a_shoals_greatest_x_is_one_its_alternative_cost_can_be_paid_with` (same file):
  Blazing Shoal with Crimson Kobolds (mana value 0) and Goblin Piker (2) in hand and no
  lands; without Reidane X is 2 (the Piker); under an opponent's Reidane X = 2 costs {2}
  more and no card pays for X = 1, so X is 0 (the Kobolds). The mutant (the same arm deleted
  from the fixed loop, by hand) offered and defaulted to 1, a casting that failed; the
  unfixed tree offered 2, which failed too.
- Engine bug R2 (CR 601.2h, 701.67a), found while checking `5264:41`: the optimistic cost
  check judged a spell's "waterbend" additional cost and its mana cost each on its own, so
  the same lands counted for both. Benevolent River Spirit ({U}{U}, "As an additional cost
  to cast this spell, waterbend {5}.") was offered with five Islands and nothing to tap, and
  Crashing Wave ({U}{U}, waterbend {X}) with three Islands and five Memnites was offered and
  defaulted to X = 8, a casting that failed (6 is the greatest). Fixed in
  `can_pay_cost_optimistic_spending`: the mana checked includes the waterbend's generic mana
  that the untapped artifacts and creatures that couldn't make mana don't pay
  (`kwa::bending::waterbend_mana_needed`; those that could make mana count as their mana,
  as Crashing Wave's ruling on mana abilities says). Regression tests
  `a_spell_whose_mana_cost_and_waterbend_need_the_same_mana_isnt_offered` and
  `a_waterbend_xs_greatest_value_counts_what_can_be_tapped_and_each_mana_once`
  (`tests/actions/a701_065_067_bending.rs`).
- Engine bug R3 (register `default-numbers`; CR 701.67a, 701.68a), from `5264:41`:
  `x_bound_of_parts` gave "waterbend {X}" and "blight X" a practical bound, the greater of
  the mana available and 20, below the greatest X the policy offers: waterbend can also tap
  artifacts and creatures (Crashing Wave with two Islands and 21 Memnites was offered 20,
  not 21), and blight has no limit of its own, so Soul Immolation's "X can't be greater than
  the greatest toughness among creatures you control" was cut to 20 (a 27/27: offered 20,
  not 27). Fixed: waterbend's bound is the mana available plus the untapped artifacts and
  creatures, and a part with no limit of its own takes the spell's cap if it has one (the
  practical bound otherwise). Tests: the Crashing Wave test above (21) and
  `soul_immolation_offers_x_up_to_a_greatest_toughness_above_twenty` (`tests/cards/x_caps.rs`).
  R2's fix and each of R3's two parts were reverted alone (3 builds): their tests fail.
- `5264:41` and `5294:26` (reason corrected above): `5264:41` wasn't equivalent before R3. A
  constant life payment comes with a non-mana X when a permission's alternative cost brings it
  (Bolas's Citadel, Eye of Duskmantle: "pay life equal to its mana value"), and the mutant then
  raised the bound to the life total, offering more than the original, at times the greatest
  legal X the original missed, so no test could pin the original (checked on the unfixed
  tree: Crashing Wave cast from the top of the library under Bolas's Citadel, with two
  Islands, 21 Memnites and 30 life: the original offered and cast X = 20, the mutant 24, the
  Citadel itself being an artifact to tap; the fixed tree offers 24). Since R3 every bound
  is at least what its part can pay, or the spell's cap, and the values a mutant adds can't
  be paid or are above the cap: both equivalent (an uncapped "blight X" spell would still
  show `5264:41`; Soul Immolation is the pool's only blight X spell). `5294:26`'s raise was
  that same practical bound, so it was equivalent all along.
- The other 12 equivalences hold, checked with a dump of the compiled abilities of the
  32,769 cards in scope (playable, legal somewhere, no sticker sheets) and Oracle scans.
  `5505:9`: no `Not(...)` anywhere contains an X, and no Oracle text has a negated X
  comparison ("other than X", "isn't X", ...). `2243:13`: none of the 1,249 faces with an
  Enchant keyword lacks the Aura subtype; the 22 abilities granting Enchant give it to
  permanents (Licids, Rageform, Bronzehide Lion, ...), and bestow makes the spell an Aura.
  `2379:17`: DefinedX appears only in Kentaro's offered alternative cost and Sphere of
  Safety's, Collective Restraint's and Nils's attack taxes (and the resolving ones), never in
  an additional cost. `3671:58`: SpendAsAnyColor is built only for `Spells` and
  `Abilities`. `4801:54`: counter events are scaled only by `Multiply(2|3)` (the pool's only
  multipliers) and `Subtract`, which drops a zero; every other insertion is guarded or
  hypothetical. `1835:20` holds, but not every keyword casting comes from the card having
  the keyword: a plotted card is cast with plot without it (and foretold cards are face
  down, which `inset_granted_keywords` excludes); the inset would also have to gain that
  keyword where the card is, and the pool's grants to cards outside the battlefield are
  cycling, unearth, flashback, escape, warp, retrace, miracle, cascade, scavenge, madness,
  flash, jump-start, evoke, demonstrate, mayhem, dredge, encore and ninjutsu, never plot.
  `207:37`, `5029:53` (`ask_option`), `574:37` (no caller in the workspace), `5155:21`,
  `5212:21` (both callers after `expand_repeated` and `fold`) and `4608:51` as above.
- Test errors (4): the Spoils of War test cited CR 601.2e, which it doesn't exercise (the
  casting fails as the cost can't be paid: 601.2f, 601.2h and 733.1 now); the Yasharn test
  cited 119.4 and Mutagenic Growth's "choose how to pay ... at the same time" ruling, neither
  exercised (it now also checks the spell isn't offered at 1 life, citing that ruling: "If
  you're at 1 life or less, you can't pay 2 life."); the Draconic Roar test cited the ruling
  on the Dragon bonus without checking the bonus (now: no bonus without the reveal, 3 damage
  to P1 with it); the Etherium Sculptor test pinned `default-numbers` without citing it and
  didn't check the mana value its ruling cites (now: still 1).
- Checked, no change: every ruling of the cards in the tests (Etherium Sculptor 2, Spoils of
  War 1, Goblin Electromancer 3, Grand Architect 3, Yasharn 3, Mutagenic Growth 5, Opposition
  Agent 10, Consume Spirit 2, Demonic Tutor 3, Draconic Roar 4, Mogis, God of Slaughter 14,
  Sigarda, Host of Herons 3, Reidane 13, Void Winnower 5, Wastes 3, Crimson Kobolds 1,
  Crashing Wave 7, Benevolent River Spirit 5, Soul Immolation 6; Stonecoil Serpent, Prismite,
  Blaze, Krosan Drover, Endless One, Blazing Shoal, Goblin Piker, Memnite, Grizzly Bears,
  Hill Giant, Shivan Dragon and the basic lands but Wastes have none): none contradicts a
  test. The Opposition Agent test's reading (mana spent as though any color pays "Spend only
  black mana on X") is 609.4's ("treat the game exactly as if the stated condition were
  true"), not a judgment call.
- Not fixed: as above (`can_play_land_now`; an activated ability's X). An uncapped part with
  no limit of its own still gets the practical bound (no such spell in the pool). **The first two done by
  register-sweep-6 (Dec 10); the bound listed there as latent (docs/agents/engine-gaps.md, "Handed over by
  register-sweep-6").**
  Kill rate: 79.6% (86/108) before, 87.0% (94/108) after.

### combat.rs (fresh sample)

A fresh 1-in-10 sample (`REV=8fda27d1 SAMPLE_SHARD=1 scripts/mutants.sh combat`) of the file at
`8fda27d1`: round-robin shard 1/10 (October's was 0/10, of 876 mutants), 127 of its 1,270 mutants,
2026-12-04 20:46 to 2026-12-05 02:56 UTC (370 minutes; the unmutated baseline took 311 s to build
and 350 s to test). 104 caught, 15 missed, 2 timeouts, 6 unviable: kill rate **87.6%** (106/121).
The tests are `2cf6de9c` and `cdf6c13d`; the re-run (`RERUN=1 REV=cdf6c13d scripts/mutants.sh
combat`, 2026-12-05 03:31 to 05:00 UTC) found all 17 at their lines (the tests changed no engine
code), caught the 11 killed below, missed `1536:34`, `2386:32`, `3003:57` and `3159:36` again, as
triaged, and timed out on `1426:5` and `1436:49` again. After: **96.7%** (117/121), the four
survivors triaged equivalent; after the review, **98.3%** (119/121): `1536:34` and `2386:32` aren't
equivalent, and the review's tests kill them (see the Review below). No engine bug, no compiler
change, no judgment call (the review found two engine bugs). Line numbers below are the run's
(`8fda27d1`).

The two timeouts are the same change: `1426:5` (`replace split_count -> f64 with 1.0`) and `1436:49`
(`replace * with / in split_count`) make the size of the search for the declaration obeying the most
requirements look small, so the search is never limited (no 200,000-node budget, CR 508.1d/509.1c)
and on the suite's large board of twenty different goaded creatures under Crawlspace (3^20
declarations; `r506_audit_review::twenty_goaded_creatures_under_crawlspace_all_attack`, the one
test both mutants' logs show running past 60 s before the 600 s ran out) it doesn't finish. Counted
as killed, as cargo-mutants does.

- `combat.rs:270:13: replace || with && in Game::can_attack` (`o.zone != Battlefield || o.phased_out
  || ...` became `(o.zone != Battlefield && o.phased_out) || ...`): **(b) missing test**. Inside the
  engine the only caller, `attack_options`, asks only about permanents that are phased in
  (`Game::permanents`), but `Game::can_attack` is public and the tests call it directly (as
  October's `attacked_alone`); with the mutant a phased-out, untapped creature that isn't summoning
  sick could attack. Killed by `a_phased_out_creature_cant_be_declared_as_an_attacker`
  (`tests/keywords/k702_026_phasing.rs`, CR 702.26b, 508.1a: Grizzly Bears phased out and in).
- `combat.rs:1536:34: replace == with != in attacker_keys` (the key that groups interchangeable
  attackers on a large board took another creature's full list of attack targets, those needing a
  cost included): **(b) missing test** (triaged (a) equivalent; corrected by the review). The key
  already holds the creature's targets needing no cost (`ts`), and the search tries only those
  (`AttackSearch::dfs` places a creature at its `free` targets; `attack_restrictions_ok` checks the
  declaration's targets only for membership in the options, which hold every free target). The
  targets needing a cost decide nothing in the search (a creature that pays a cost to attack,
  `paid`, gets a key of its own), so with the mutant two creatures differing only there may share a
  key, which changes no result. But the mutated key of every creature holds the first creature's
  list (in battlefield order), and the first creature's the second's: where those two differ, the
  first creature is no longer grouped with the creatures alike to it, and the declarations counted
  can then pass 100,000, so that the search runs within its budget, which can stop short of the
  maximum. Killed by the review's `twenty_two_goaded_mogg_flunkies_and_a_loyal_pegasus_all_attack`
  (`tests/cr/r506_audit_review.rs`, CR 508.1c, 508.1d, 701.15b; Form of the Dragon's ruling "a
  creature that can't attack you can still attack a planeswalker you control"): three players; P1
  goaded P0's creatures and controls Form of the Dragon and three planeswalkers, P2 controls
  Crawlspace; P0's Mogg Flunkies, then Loyal Pegasus (which can attack P1), then twenty-one more
  Mogg Flunkies all attack, two of them P2. With the Flunkies grouped that's 89,700 declarations,
  searched in full; with the mutant 379,500, and the budget ran out before the first Flunky attacked
  (22 attackers).
- `combat.rs:2386:32: replace + with * in best_blocks` (whether to group interchangeable blockers
  was judged by the product of their numbers of blocks, without the "doesn't block" choice): **(b)
  missing test** (triaged (a) equivalent in practice, as October's `1764:59` in the same function;
  corrected by the review). The mutant only turns grouping off on boards where it was on (where the
  product of the blockers' numbers of blocks is at most 4,096: up to twelve blockers with two blocks
  each, any number with one, or a blocker whose every block needs a cost); ungrouped, the search
  either still tries every declaration (at most 100,000) and finds the same maximum, or is limited
  and starts from the greedy declarations (`greedy_block`, `greedy_legal_block`) with a budget of
  200,000 nodes, which can stop short of a maximum the grouped search finds (October's `1764:59`
  changed the other way: it made the search exhaustive where it was budgeted). Killed by the
  review's `twelve_mogg_flunkies_that_must_block_all_block_with_a_lured_attacker_only_one_can_block`
  (`tests/cr/r506_audit_review.rs`, CR 509.1b, 509.1c; Mogg Flunkies's ruling "If you control more
  than one Mogg Flunkies, they can attack or block together"): under Grand Melee, twelve Mogg
  Flunkies block Charging Rhino ("can't be blocked by more than one creature") enchanted with Lure
  and Grizzly Bears, one of them the Rhino; neither greedy start is legal. Grouped that's 91
  declarations; with the mutant 3^12 = 531,441, and the budget ran out before the first Flunky
  blocked (10 on the Bears, not 11).
- `combat.rs:2475:5: replace block_bound -> u32 with 1` (what a blocker's best block can obey of its
  own requirements, the search's bound for pruning): **(b) missing test**. A blocker whose one block
  obeys two requirements ("blocks each combat if able" and "blocks [that creature] if able") was
  counted as obeying one, so the search pruned the branch where it and an earlier blocker both
  block, and a declaration obeying two of three requirements was accepted. Killed by
  `a_block_obeying_two_requirements_counts_both`
  (`tests/cr/r509_001c_one_block_obeying_two_requirements.rs`, CR 509.1c; Lure's ruling "It just
  forces those creatures that are already able to block the creature to do so"): under Grand Melee,
  P0 attacks with Grizzly Bears and Serra Angel enchanted with Lure; P1's Grizzly Bears (no reach)
  and Giant Spider must each block and the Spider must block the Angel; P1 declares the Spider alone
  on the Angel, which is illegal, so the engine declares the Bears on the Bears too.
- `combat.rs:2738:38: replace > with < in declare_blockers_step` (with shared team turns the
  defending team's block was declared by its first player in APNAP order rather than its primary
  player): **(b) missing test**. The two are the same player in the usual turn order; with the turn
  order reversed (Aeon Engine) they differ. Killed by
  `the_primary_player_declares_the_block_whatever_the_turn_order`
  (`tests/cr/r805_shared_team_turns.rs`, CR 805.2, 805.10d: Two-Headed Giant with teams P0+P3 and
  P1+P2, turn order reversed; APNAP order from P3 is P3, P2, P1, P0, and P1, the rightmost seat,
  declares).
- `combat.rs:3003:57: replace || with && in combat_damage_step` (a blocker is skipped when it isn't
  live or isn't on the battlefield: `!live || zone != Battlefield` became `!live && zone !=
  Battlefield`): **(a) equivalent**. Every entry of `combat.blockers` is live and on the
  battlefield: a permanent leaving the battlefield is removed from combat as it moves (`actions.rs`,
  `remove_from_combat`), as is one phasing out (`kw/phasing.rs`), and nothing else changes a
  permanent's object while it stays. (Not one that left the game with its owner until the review,
  which fixed it: `multiplayer::remove_player_objects` put it in no zone without removing it from
  combat, CR 506.4, 800.4a. Such an entry, in no zone and not live, is skipped by both forms, so the
  equivalence held.) A probe aborting where an entry of `combat.blockers` wasn't
  live and on the battlefield, or an attacker's blocker wasn't such an entry, as each combat damage
  step assigns, held over the whole `mtg-engine` suite and 300 random-deck games (`mtg-sim
  --random-decks --games 300 --seed 777`).
- `combat.rs:3104:21: replace || with && in lethal_assigned` (the check made once every attacker has
  assigned, for a trampler that counted damage assigned after it: a blocker is assigned lethal
  damage if deathtouch damage is assigned to it or the total is at least its toughness): **(b)
  missing test**. With `&&` a total lethal by damage alone was judged not lethal and the attackers
  assigned again. Killed by `a_total_lethal_by_damage_alone_keeps_the_assignment`
  (`tests/keywords/k702_019_trample_counts_damage_assigned_after_it.rs`, CR 702.19b, 510.1e: two
  banded 3/3 tramplers blocked by a 0/4 assign 2+1 and 3+0, P1 at 19; assigned again, the defaults
  would leave P1 at 18).
- `combat.rs:3113:45: replace == with != in lethal_assigned` (the planeswalker part of that check,
  for an attacker with trample over planeswalkers: once it assigned damage to the planeswalker's
  controller, the planeswalker must be assigned its loyalty; the mutant looked at the other
  attackers' damage to that player): **(b) missing test**. Killed by
  `another_attackers_damage_to_the_controller_doesnt_bind_a_trampler_that_assigned_none` (same file,
  CR 702.19b, 702.19c, 510.1e): two 4/4s with trample over planeswalkers attack two of P1's
  planeswalkers (loyalty 10 and 1) and Palace Guard blocks both; the first counts the second's
  damage to the Guard and puts 2 on its planeswalker and none on P1, the second puts 1 beyond its
  planeswalker's loyalty on P1. With the mutant the second's damage to P1 made the first's
  assignment illegal and both assigned again. A first test,
  `a_trampler_relying_on_later_damage_to_a_blocker_needs_nothing_more_for_the_planeswalker` (banded
  attackers on one planeswalker, nobody assigning to P1), passed with the mutant; it is kept as a
  test of the rule.
- `combat.rs:3159:36: replace && with || in assign_attacker_damage` (whether all of a blocked
  attacker's blockers are gone: `any(live && on the battlefield && blocking)` became `any(live ||
  ...)`): **(a) equivalent**. An attacker's recorded blockers are always entries of
  `combat.blockers` (blocks are added to both lists together, `declare_blockers_step` and
  `add_block`, and moved between attackers only among existing blockers, Sorrow's Path's swaps;
  removal from combat removes them from both), so each is live, on the battlefield and blocking, and
  both forms are true exactly when it has a blocker. The probe above checked this too. (A blocker
  that left the game with its owner, in no zone and not live until the review's fix, makes both
  forms false.)
- `combat.rs:3196:27: replace && with || in assign_attacker_damage` (what an attacker with trample
  over planeswalkers must assign to the planeswalker before its controller if the attackers after it
  assign what they can to it: only when one of them can and the planeswalker needs damage): **(b)
  missing test**. With `||` the last attacker, with nobody after it, was offered a minimum "counting
  later damage" (the decision's `lethal_counting_later`) equal to the plain one: the assignments
  allowed are the same, but the decision tells the agent there is later damage to count. Killed by
  the assertion added to `trample_over_planeswalkers_counts_damage_assigned_after_it` (same file, CR
  702.19c, 510.1e): the second attacker's decision offers none.
- `combat.rs:3583:36: replace > with >= in TrampleShape::valid` (an assignment to the planeswalker's
  controller needs the planeswalker assigned its loyalty: `v[controller] > 0` became `>= 0`): **(b)
  missing test**. With the mutant an attacker with trample over planeswalkers had to assign the
  planeswalker its loyalty even when assigning nothing to the controller, so putting the excess on
  the blocker was illegal. Killed by
  `trample_over_planeswalkers_may_leave_the_planeswalker_short_with_nothing_beyond_it`
  (`tests/keywords/k702_019c_trample_over_planeswalkers_skipping_the_planeswalker.rs`, CR 702.19b,
  702.19c: Thrasta, Tempest's Roar attacking Jace Beleren, blocked by Hill Giant, assigns 5, 2, 0;
  Jace keeps 1 loyalty and P1 20 life, where the default 3, 3, 1 kills Jace).
- `combat.rs:3915:66: delete ! in choose_attacker_to_block` (with shared team turns, a creature
  entering the battlefield blocking may block a creature attacking a teammate, CR 805.10d): **(b)
  missing test**. No engine path calls `combat::choose_attacker_to_block` (the effects that put a
  creature onto the battlefield blocking name what it blocks); it is public, and
  `tests/cr/r509_block_triggers.rs` tests it in a free-for-all game. Killed by
  `in_two_headed_giant_a_creature_entering_blocking_may_block_a_teammates_attacker` (same file, CR
  509.4, 805.10d: P0 attacks P2; for P3 the attacker is the only candidate, for P1, on the attacking
  team, there is none).
- `combat.rs:3994:21: replace && with || in add_block` (a creature that becomes a blocker by an
  effect blocks each other creature of the attacker's band it isn't already blocking, CR 702.22h):
  **(b) missing test**. With `||` it blocked the band mates it already blocked again, without end (a
  stack overflow): no test put a creature onto the battlefield blocking one of a band. Killed by
  `a_creature_entering_blocking_one_of_a_band_blocks_the_whole_band`
  (`tests/cr/r509_block_triggers.rs`, CR 509.4, 702.22h; Benalish Hero's ruling "Blocking any
  creature in a band blocks the entire band": Benalish Hero and Grizzly Bears attack as a band, a
  creature enters blocking the Hero and blocks both, once each).
- `combat.rs:4366:21: delete field player from struct EventInfo expression in
  combat_trigger_matches` ("[a creature] attacks a player alone" recorded the player attacked):
  **(b) missing test**. The compiler reads the trigger's "that player" as that player
  (`PlayerRef::TriggerPlayer`), but neither card in scope with the trigger refers to it (Jiang
  Yanggu, Alone; Yuriko, Blade of the Mighty). Killed by
  `that_player_is_the_player_a_creature_attacks_alone` (`tests/cr/r509_audit_multiplayer.rs`, CR
  506.6): a custom enchantment with compiled text, "Whenever a creature you control attacks a player
  alone, that player loses 1 life", in a three-player game where Grizzly Bears attack P2 alone and
  two creatures attack P1; P2 loses 1 life, P1 none.
- `combat.rs:4698:29: delete field object from struct EventInfo expression in
  combat_trigger_matches` ("blocks or becomes blocked", the attacker's side of a block added after
  blockers are declared): **(b) missing test**. Killed by
  `an_enchanted_creature_is_it_when_it_becomes_blocked_by_a_creature_entering_blocking`
  (`tests/cr/r509_003_blocks_or_becomes_blocked_it.rs`, CR 509.3c, 509.4): Grizzly Bears enchanted
  with Gift of the Woods attack unblocked, a creature enters the battlefield blocking them, and Gift
  of the Woods's "it gets +0/+3" gives the Bears +0/+3. (Raging Gorilla's "it", the source itself,
  didn't show the mutant.)

Each killing test was checked with its mutant applied to the tests' commit (one build each, the test
failing for the reason stated; `3994:21` by the stack overflow) and passes without it.

Rulings read, every one: Lure (2; one cited), Giant Spider (1), Benalish Hero (4; one cited),
Thrasta, Tempest's Roar (5; the trample-and-trample-over-planeswalkers one agrees with the Thrasta
test's assignment), Jace Beleren (1). Grand Melee, Serra Angel, Grizzly Bears, Hill Giant, Palace
Guard, Gift of the Woods, Raging Gorilla, Yuriko, Blade of the Mighty and Jiang Yanggu, Alone have
none. Aeon Engine (4, not cited: the test reverses the turn order directly): its first ruling
("anything that cares about this order (such as determining in what order choices are made) will use
the new order") is about turn order, and CR 805.2 finds the primary player by seat, which reversing
the turn order doesn't move.

**Review** (the reviewer of `mutation-2` for combat.rs):

- The counts above match `target/mutants/combat/` (104 caught, 15 missed, 2 timeouts, 6 unviable;
  `outcomes.json` has the run from 20:46 to 02:56 UTC and the baseline at 311 s to build and 350 s
  to test) and `combat-rerun/` (the 11 caught, the 4 missed and the 2 timeouts named above), and the
  127 run are exactly round-robin shard 1/10 of the 1,270 mutants `cargo mutants --list` gives at
  `8fda27d1`. Each of the 11 kills was re-applied alone to the tests' tree (11 builds) and fails its
  test for the reason stated (`270:13` the phased-out Bears can attack; `2475:5` P1's Bears don't
  block; `2738:38` P2 is asked to declare; `3104:21` P1 at 18; `3113:45` both attackers assign
  twice; `3196:27` the last attacker is offered `Some([1])`; `3583:36` Jace dies; `3915:66` no
  attacker for P3; `3994:21` the stack overflow; `4366:21` P2 at 20; `4698:29` the Bears stay 2/2),
  and passes without it; the first `3113:45` test passes with its mutant, as reported.
- The timeouts are what the report says, but on another board (corrected above): both mutants'
  logs show `twenty_goaded_creatures_under_crawlspace_all_attack` running past 60 s, its twenty
  different creatures' 3^20 declarations searched without a budget.
- `1536:34` and `2386:32` aren't equivalent (both corrected above). The triage of `1536:34` held
  that creatures given different keys "only make the search try more splits", and that of
  `2386:32` that the budgeted search finds the maximum where the grouped one does; neither holds
  once the declarations counted pass 100,000 and the search runs within its budget. Each now has a
  test on alike Mogg Flunkies that no greedy start places (none can attack or block alone), where
  only the grouped search finds the maximum: 22 attackers instead of 23 with `1536:34`, 10 Flunkies
  on the Bears instead of 11 with `2386:32`, each checked with its mutant applied to the reviewed
  tree. (October's `1764:59`, which the triage compared `2386:32` to, changed the threshold the
  other way: it made the search exhaustive where it was budgeted.) A first board for `2386:32`,
  Giant Spider and seventeen Grizzly Bears blocking a Serra Angel that must be blocked (Irresistible
  Prey), killed it on the run's code and showed engine bug R1; with R1 fixed the ungrouped search
  finds that maximum too.
- Engine bug R1 (CR 508.1d, 509.1c), found from `2386:32`: the search's bound counted a requirement
  on an attacker ("must be blocked if able", "... by [a Dalek] if able", "... by two or more
  creatures if able") or on a player's declaration as a whole (Trove of Temptation's) as obeyable
  even when no creature still to choose could obey it. No greedy start places a creature for these,
  so when the declarations were too many to try, the budget went on the declarations without the
  only creature that could: with Giant Spider, the first of eighteen different creatures, the only
  one able to block a Serra Angel that must be blocked, declaring no blockers was accepted; with
  Trove of Temptation and Form of the Dragon, P0's Serra Angel, the first of eighteen different
  creatures and the only one able to attack P1, needn't attack. No restriction was involved: the
  decided register entry `requirement-search-budget` said only boards under restrictions no greedy
  start satisfies could miss the maximum. Fixed in `combat.rs`: the bound counts such a requirement
  only while a creature still to choose could obey it (`BlockSearch::obeyable_from`: a blocker left
  can block the attacker, one the requirement names for "by a Dalek", enough of them for "by two or
  more", and the attacker doesn't already have more blockers than allowed;
  `AttackSearch::open_whole`); it stays an upper bound, since blocks and attacks are only added as
  the search goes. Regression tests (`tests/cr/r506_audit_review.rs`):
  `an_attacker_that_must_be_blocked_is_blocked_by_the_only_creature_able_to_block_it` and
  `trove_of_temptation_binds_the_only_creature_able_to_attack_its_controller`, each with seventeen
  alike or different creatures; with the fix reverted the different ones fail. The register entry
  (decided) is updated: the bound, the cases and tests added, and a note that the entry's plan
  ("replace the budget with an exact method ... if a real case misses the maximum") met a real case
  that the bound fixed within the budget, whether that calls for the exact method being the user's
  call.
- Engine bug R2 (CR 506.4, 800.4a, 510.4), found checking the invariant `3003:57` and `3159:36` rest
  on: a player leaving the game put the objects they own in no zone
  (`multiplayer::remove_player_objects`) without removing them from combat, so a departed defending
  player's blocker stayed a blocking creature in the combat state, and a first striker among them
  gave the combat a first-strike combat damage step (a departed active player's attackers likewise,
  CR 800.4j). Leaving the game is leaving the battlefield (CR 603.6c), which removes a permanent
  from combat (506.4). Fixed: they're removed from combat as they leave. Regression tests
  (`tests/cr/r506_004_leaving_the_game_removes_from_combat.rs`, three players): White Knight blocks
  and its owner concedes (it's no longer blocking, the Bears stay blocked, CR 509.1h, one combat
  damage step); White Knight attacks and the active player concedes (no creature is attacking, the
  turn goes on without an active player, CR 800.4j, no first-strike step); both fail with the fix
  reverted. The implementer's probe couldn't meet it: random-deck games have two players. `3003:57`
  and `3159:36` stay equivalent (such an entry, in no zone and not live, is skipped by both forms;
  wording added above).
- No test error in the implementer's twelve tests and one assertion: each `cr!` rule and `ruling!`
  text is exercised (the Lure ruling by P1's Bears, which can't block the lured Serra Angel,
  blocking the Bears; Benalish Hero's by the creature entering blocking the Hero blocking the Bears
  too), and none is a tautology (each fails with its mutant). Checked, no change:
  `choose_attacker_to_block` has no caller in the engine and `Game::can_attack` none but
  `attack_options`, as the report says; Yuriko, Blade of the Mighty and Jiang Yanggu, Alone are in
  scope (legal in `future`) and verified.
- Rulings read for the review, every one: Mogg Flunkies (5; one cited), Loyal Pegasus (5), Form of
  the Dragon (3; one cited, the two about its life total untouched by the test), Crawlspace (1,
  about planeswalkers, which P2 doesn't control), Trove of Temptation (3; one cited, and "If a
  creature isn't able to attack you ... that creature doesn't have to attack" agrees), Irresistible
  Prey (4; one cited), Lure (2), Giant Spider (1); Charging Rhino, White Knight, Grand Melee, Serra
  Angel, Grizzly Bears and Hill Giant have none. None contradicts a test.
- Kill rate: 87.6% (106/121) before, 98.3% (119/121) after the review's tests (`RERUN=1
  ONLY='attacker_keys|in best_blocks' REV=243c7e87 scripts/mutants.sh combat`, 05:54 to 06:02 UTC,
  caught both, `2386:32` at its line in the reviewed tree, `2410:32`; `combat-rerun/missed.txt`
  keeps it under its run-time name); the two left, `3003:57` and `3159:36`, are equivalent.

### multiplayer/range.rs (fresh sample)

The first sample of the file (October's run predates it): `REV=dbd6066d SAMPLE_SHARD=1
scripts/mutants.sh multiplayer/range`, round-robin shard 1/10 of the file at `dbd6066d`, 15 of
its 148 mutants, 2026-12-10 06:22 to 07:12 UTC (50 minutes; the unmutated baseline took 259 s to
build and 258 s to test). 13 caught, 2 missed, no timeout, none unviable: kill rate **86.7%**
(13/15). `scripts/mutants.sh` named its output directory `target/mutants/multiplayer/range`
without creating `target/mutants/multiplayer`, so the first attempt stopped before the baseline;
it now creates the parent of a stem under a subdirectory (`799cd79a`). The test is in
`799cd79a`; the re-run (`RERUN=1 REV=799cd79a scripts/mutants.sh multiplayer/range`, 08:14 to
08:27 UTC) found both survivors at their lines (no engine change), caught `317:35` and missed
`154:14` again, as triaged. After: **93.3%** (14/15). No compiler change. The implementer found no
engine bug and left its judgment call (L1, below) unregistered; the review found two engine bugs
behind `317:35`'s pool claim (R1, R2) and registered L1. Line numbers are the run's (`dbd6066d`).

- `multiplayer/range.rs:154:14: replace match guard o.kind == ObjKind::StackAbility with true in
  object_in_range` (every object, not only an ability, judged by its controller rather than its
  owner outside the battlefield, the stack and the command zone): **(a) equivalent**. The two
  differ only for an object outside those zones, not an ability, whose controller isn't its
  owner. A card or token gets a new object as it changes zones (CR 400.7), made with its owner
  as its controller (`Game::create_incarnation`, `GameObject::new`); only a move to the
  battlefield or the stack sets another controller (the probe below found no control effect
  reaching a card elsewhere). Copies of cards made outside those zones are owned by the player
  who makes them (a prepare spell's copy in exile, `designations.rs`; `copy_rules::new_card_copy`).
  A probe panicking at each recomputation where such an object exists (and in `object_in_range`
  itself where it would judge one) ran over the whole `mtg-engine` suite with `--no-fail-fast`: it
  fired only for (1) ownership exchanged by the ante cards Bronze Tablet, Tempest Efreet,
  Timmerian Fiends and Darkpact (CR 407; banned in every format, out of scope, docs/DEFERRED.md:
  the card keeps its former owner as controller in a hand, graveyard, exile or the ante zone,
  which the unmutated code ignores by judging the owner); (2) a test that sets a card's owner by
  hand in a hand (`celestial_dawn_makes_a_spell_you_own_white_while_another_player_controls_it`);
  and (3) a mutating creature spell's own object once it has merged (`merge::mutate` keeps it in
  no zone, its `next` the merged permanent, under the player who cast it: Huntmaster Liger owned
  by P1 and cast by P0 with Mindleecher). The merged permanent's components aren't such objects
  (`merge::new_component` makes each with its owner as controller; a replacement effect applied
  to the merged permanent applies to each of them, CR 730.3d, checked with Leyline of the Void
  under a range of influence, P1's stolen merged creature dying: both cards exiled, as for a single
  stolen creature). The probe in `object_in_range` never fired, but the suite has no game under a
  range of influence that reaches it: `object_in_range` can judge the merged spell's object (the
  review), as a "first [quality] spell you cast each turn" check matches the spells its player
  cast this turn (`kw/first_spell_each_turn.rs`, `kw/spell_cost_grammar.rs`) through
  `Game::matches`, which asks `sees_object`. It judges it only for the player who cast it, though,
  and in the pool a player casts another player's card only through a choice or an effect that
  reaches cards whose owners are within their range (CR 801.5a, 801.10), as they stay for the
  rest of the turn (CR 801.2c; an owner who has left is judged by `left_with_owner`, alike in both
  versions), so in practice the owner and the caster give the same answer.
- `multiplayer/range.rs:317:35: replace && with || in names_only_its_object` (an `AnyOf` with no
  alternative recorded, `None => !v.is_empty() && v.iter().all(...)`, became true for any list):
  **(b) missing test**. No alternative is recorded when a "one or more" batch's events matched
  different alternatives of one condition (`check_batch_triggers`), and
  `range-combat-conditions-combined` keeps every party then unless each alternative names only its
  object. With the mutant every party but the event's own object (and its spell) was dropped.
  The implementer's claim that no card in scope reaches it was wrong until the review's fixes:
  Kaya, Spirits' Justice's, Aang, Airbending Master's and Dour Port-Mage's lists are zone changes
  of creatures their controller controls, which a player out of range may own, and the engine
  judged such a creature by that owner (R1, R2 below), so a batch matching two of the alternatives
  with such a creature in it triggered only with the mutant (the review's probes, custom cards
  with Kaya's and Aang's trigger conditions as compiled for them and a life gain, a creature P1
  gave P0 and P2 owns among those leaving: P0 at 21 with the mutant, 20 without; the mutant's
  answer was the CR's, 801.7a). Since the fixes no card in scope reaches it
  (a dump of every card's compiled abilities, the 38,690 Oracle entries with tokens, has the ten
  batched alternative lists the implementer found and no other): Vengeful Pharaoh's and Zurgo
  and Ojutai's group their events per object or recipient, so a group matches one alternative;
  Kaya's, Laelia, the Blade Reforged's, Aang's and Dour Port-Mage's are zone changes of their
  controller's own cards and of creatures it controlled, within range as they last existed;
  Hero of Bretagard's and Ranar the Ever-Watchful's add permanents exiled by their controller's
  own spells and abilities, which affect only objects within range (CR 801.10), judged as they
  last existed; Leyline of Combustion's keeps the spell or ability, a party both versions keep,
  whose controller is the event's player (its ruling has a spell that targets you and a permanent
  you control make it trigger once: one batch); and Neyith of the Dire Hunt's ("fight or become
  blocked") can't have both in one batch. The only other `AnyOf` inside an `AnyOf`, Mad Dog's, is
  an intervening-if count, not a trigger. Killed by
  `a_batch_matching_different_alternatives_keeps_every_party_unless_each_names_only_its_object`
  (`tests/cr/r801_trigger_event_parties.rs`, CR 801.7, 603.2c, 510.2): a hand-built "Whenever one
  or more creatures deal combat damage to a player or are dealt combat damage, you gain 1 life"
  (the compiler doesn't read the wording; the test assembles it from the compiled "Whenever a
  creature deals combat damage to a player" and "Whenever a creature is dealt combat damage" in
  the frame of "Whenever one or more creatures become blocked"), range 1 at a table of five: P1's
  Grizzly Bears and Phyrexian Walker (0/3) attack P2, out of P0's range, and P2's Grizzly Bears
  block the Walker; the combat damage batch has an event for each alternative, the defending
  player and the blocker stay part of it, and P0 gains no life (with the mutant, 1); with only
  the Walker attacking, the event matched "is dealt combat damage" (`range-damage-received-events`)
  and P0 gains 1. Checked with the mutant applied (P0 at 21, not 20) and passing without it (the
  review too, before and after its fixes).

A Godsend test written first ("Whenever equipped creature blocks or becomes blocked by one or
more creatures", a qualifier that keeps the blockers in the event) was dropped: it passed with
the `Where` arm's `&&` made `||` as well, because Godsend's own condition (one or more creatures
blocking or blocked by it) can't see the out-of-range blocker (CR 801.11), whatever the event's
parties are; that arm is already pinned by
`attacks_and_isnt_blocked_and_attacks_alone_ignore_the_defending_player_out_of_range`.

Found, not fixed (for the user):

- L1 (CR 801.7; registered by the review as `range-player-damage-events`, provisional; **switched by
  the user, Dec 23**, work item user-decisions-dec23-a: the source isn't part of the event): "combat
  damage is dealt to you" and the other `TriggerCond::PlayerDealtDamage` conditions keep the
  damage's source in the event (`EventInfo::other`; `names_only_its_object` lists `IsDealtDamage`
  but not `PlayerDealtDamage`), so a source out of the controller's range keeps it from
  triggering, while "[a permanent] is dealt damage" ignores its source.
  `range-damage-received-events` decides the permanent's case only (its Affects named Grievous
  Wound, an Aura on a player, among the cards it decides; corrected by the review); whether "[a
  player] is dealt damage" names the source is the same question for a player. For an ability
  about the controller itself it matters only where a source can damage a player out of its
  controller's range: different ranges (CR 801.2a) or the Emperor variant (CR 809.3a). Checked
  with a probe: five players with range 1, P2 with range 2; P2's Grizzly Bears attack P0. P0's
  custom "Whenever combat damage is dealt to you, you gain 1 life" doesn't trigger (P0 at 18),
  while "Whenever a creature you control is dealt damage, you gain 1 life" triggers when the Bears
  are blocked by P0's Phyrexian Walker (P0 at 21). Vengeful Pharaoh's first alternative is such a
  condition. For an ability about another player it matters at any ranges (the review): P0's
  Grievous Wound on P1 doesn't trigger when P2's Grizzly Bears (P2 out of P0's range, P1 within
  P2's) deal P1 combat damage, and does when P0's own do
  (`a_player_dealt_damage_by_a_source_out_of_range_grievous_wound`, renamed when the user switched the reading on Dec 23).
- The ante cards' ownership exchanges leave the card's former owner as its controller outside
  the battlefield (out of scope; harmless while the owner is what's judged there).

Rulings read, every one: Neyith of the Dire Hunt (8), Vengeful Pharaoh (6: it triggers twice for
damage to you and to a planeswalker at once, as its per-object grouping does), Godsend (4), Mad
Dog (none), Phyrexian Walker and Grizzly Bears (none). None is cited: the kill uses a hand-built
condition, and the cards read only bound the pool scan.

**Review** (Dec 10). Checked: the 15 mutants are exactly round-robin shard 1/10 of the 148
(`cargo mutants --list ... --shard 1/10 --sharding round-robin` in `target/mutsrc`, whose `range.rs`
the re-run left identical to `dbd6066d`'s); the counts and times against
`target/mutants/multiplayer/range{,-rerun}/mutants.out` and `outcomes.json` (06:22:16 to 07:12:35;
baseline 259.7 s build, 258.5 s test); the `scripts/mutants.sh` fix; the overall rate, 1,680 and
1,931 of 2,156 summed over the seventeen rows; `317:35` re-applied to the tree before and after
the review's fixes (the new test fails, P0 at 21 not 20, for the stated reason, and passes
without it; its citations, CR 801.7, 603.2c and 510.2, and both `interp!` entries are what it
exercises; not a tautology, as the case with only the Walker triggers); the pool claims, with a
dump of every card's compiled abilities, the ten lists' event fields read in `trigger_matches_ctx`
and probes of Kaya's, Aang's and Hero of Bretagard's conditions; `154:14` by the
code paths that create objects and set controllers or owners, and every caller of
`object_in_range`. Changed:
- Engine bug R1 (CR 801.7a and its example, 603.6c, 603.10a; `triggers.rs`, the
  `TriggerCond::ZoneChange` arm): the player of a zone change was the card's owner even for an
  ability that looks back at a permanent leaving the battlefield, unlike "leaves the battlefield"
  and "dies" (its controller then), so under a range of influence "put into exile" or "returned
  to its owner's hand" from the battlefield didn't trigger for a creature its controller
  controlled whose owner was out of range (Syr Vondam, Sunstar Exemplar's exile alternative;
  Imperial Cosmographer; Kaya, Spirits' Justice; Aang, Airbending Master; Dour Port-Mage), though
  dying did. Now that player is the controller as the permanent last existed.
  `a_creature_you_control_exiled_or_bounced_is_judged_as_it_last_existed`.
- Engine bug R2 (CR 801.7a, 603.10a; `multiplayer/range.rs`, `event_in_range`): a "one or more"
  batch's objects were judged without their last known information, as the cards in their new
  zones, so a creature its controller controlled and an out-of-range player owned kept
  "Whenever one or more other creatures you control die" (Vraan, Executioner Thane) from
  triggering, even with the controller's own creature dying in the same batch. Each object of a
  batch of zone changes is now judged with the object it was before, as the event's own object
  is. `one_or_more_creatures_leaving_are_each_judged_as_they_last_existed` (Vraan, alone and with
  another creature; Aang's batch matching two alternatives, which only `317:35` made trigger
  before). Both tests fail without the fixes.
- L1 registered (`range-player-damage-events`, provisional; the implementer's report left it
  unregistered), pinned by `a_player_dealt_damage_by_a_source_out_of_range_grievous_wound` (renamed
  when the user switched the reading, Dec 23);
  `range-damage-received-events`' Affects no longer names Grievous Wound (an error since
  triggers.rs half 2).
- Doc errors (5): the header's "no judgment call"; `154:14`'s (3), which called the merged
  spell's object the components and said `object_in_range` never judges it; `317:35`'s pool claim
  (also in the test's comment, the item file and the yield row); L1's "matters only where ... out
  of the damaged player's range" (wrong for an ability about another player); the overall
  paragraph's "simultaneous.rs is above it" and "every remaining survivor equivalent" (but
  `1706:25`). The implementer's test wasn't `rustfmt`-clean (formatted).
- No test error: the implementer's one test asserts what it cites and fails with its mutant.
- Not fixed (for the user): a "put into [a zone] from anywhere" trigger (not a
  leaves-the-battlefield ability, CR 603.6c, and not looking back, 603.10a) still judges a
  permanent that left the battlefield as it last existed (`event_object_in_range`: "wherever it
  went", since C4 of triggers.rs half 2), where 801.7a's "after the event as appropriate" points
  to the card in its new zone; it differs only for a permanent whose controller and owner are on
  different sides of the range. Also latent, with no card: a "one or more" batch grouped by its
  objects' controllers (`BatchPer::ObjectController`) reads the controller of each object in its
  new zone, so departures from the battlefield would be grouped by owner (no pool card groups a
  batch of departures that way). **Both fixed by register-sweep-7 (Dec 10: CR 603.6c, 603.10 and
  801.7a settle the first; docs/agents/engine-gaps.md, "Handed over by register-sweep-7"), with a
  bug found beside them: a "leaves your graveyard" trigger matched a card that left for the
  battlefield as the permanent it became, not as it last existed (CR 603.10a).**
- Rulings read for the review, every one: Kaya, Spirits' Justice (3), Laelia, the Blade Reforged
  (7), Aang, Airbending Master (7), Dour Port-Mage (2), Hero of Bretagard (4), Ranar the
  Ever-Watchful (4), Leyline of Combustion (3), Zurgo and Ojutai (3: once for each player or
  battle, as its per-recipient grouping does), Syr Vondam, Sunstar Exemplar (2), Grievous Wound
  (4); Vraan, Executioner Thane and Imperial Cosmographer have none. None speaks of a range of
  influence, and none contradicts a test.

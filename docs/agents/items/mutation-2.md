# mutation-2: full mutation runs of the weakest core files, fresh samples of the rest

WHY: docs/agents/finish-line-plan.md, criterion C5 and risks 3, 4, 6. docs/MUTATION.md sampled
one mutant in ten of the 15 core files (551 of 5,281) in October: 88.3% killed after new tests,
but simultaneous.rs 55.6%, triggers.rs 75.0%, permissions.rs 78.6%, mana.rs 81.0%,
replacement.rs 82.4%. Since then simultaneous.rs, permissions.rs, trigger_timing.rs,
casting.rs's cost code and range.rs were rewritten or extended by the gap items, and no
mutation run has looked at them. The one engine bug mutation testing found came from a
survivor in simultaneous.rs. The 15 files have grown to 33,113 lines since the October sample
(5,281 mutants then), so the mutant counts below are October's; take the current ones from the
run.

Machine rules (CLAUDE.md, docs/MUTATION.md): `export CARGO_BUILD_JOBS=2`; one file at a time
under `scripts/mutants.sh`; nothing else heavy on the machine while a run is going (tell the
coordinator which hours the machine is taken); land the report after every file so an
interruption loses at most one file.

## Runs

1. **Full runs** (every mutant, not a shard; edit the `--shard` argument or add a `FULL=1` switch
   to `scripts/mutants.sh`): `simultaneous.rs` (171 mutants, about 6 h), `trigger_timing.rs`
   (17) with `triggers.rs` (474, about 16 h: run it overnight in two halves),
   `permissions.rs` (169), `replacement.rs` (361, about 12 h). Order: simultaneous, permissions,
   trigger_timing, replacement, triggers.
2. **Fresh 1-in-10 samples** of the other eleven core files on the current code (sba, turn,
   mana, eval, stack, resolve, actions, layers, casting, combat, and `multiplayer/range.rs` as a
   new entry), with a different shard than October's (`--shard 1/10`) so the sample is new.
3. For every survivor: classify it as (a) equivalent (say why, with the rule or the code path
   that makes the change unobservable), (b) a missing test, or (c) an engine bug. Kill every (b)
   with a test using real cards and `cr!`/`ruling!` citations; fix every (c) generally with a
   regression test. Re-run the file's survivors (`RERUN=1`) and record before/after.

## Report (docs/MUTATION.md, new section "Second round, Nov 2026")

Per file: mutants, caught, missed, timeout, unviable, kill rate before and after; every
survivor with its classification; the engine bugs found with their rules. Then the overall
rate. Target: every file at or above 90% with every remaining survivor classified (a).

DONE when the five full runs and the eleven fresh samples are in docs/MUTATION.md with
their survivors classified and the (b)/(c) ones killed, `cargo test --workspace` passes, and the
item's row (mutants run, missing tests added, engine bugs) is in docs/agents/yield.tsv.

## Progress

- `simultaneous.rs` (landed Nov 19, `mutation-2/simultaneous`): full run of all 279 mutants,
  71.8% → 98.1% with 5 equivalent survivors; 8 engine bugs and 3 compiler fixes; two
  provisional register entries (`choices-for-each-player-made-in-turn`,
  `mixed-each-player-instruction`). Report: docs/MUTATION.md, "Second round, Nov 2026".
  `scripts/mutants.sh` gained `FULL=1` (every mutant) and `RESUME=1` (continue a run a
  machine restart interrupted). Next in the order above: `permissions.rs`.
- `trigger_timing.rs` + `triggers.rs` half 1 (landed Nov 21, `mutation-2/triggers-half-1`;
  runs at `45bb684`, tests and fixes in `6b08efb`, review in `9fce77f` and `852fa0c`):
  trigger_timing.rs full run, 35 mutants, 88.2% → 91.2% (31/34), 3 equivalent survivors;
  triggers.rs half 1 (`FULL=1 SHARD=0/2`, mutants 1–288 of 576), 81.2% → 88.3% (249/282), all
  33 remaining survivors equivalent (`361:24` since C1; `1245:25`, (b) in the triage, was
  equivalent all along: `Game::matches` already range-checks the object as it last existed).
  22 new tests (implementer), 3 (review). Engine bugs (6): C1 a qualifier over alternatives
  dropped the "one or more" one (CR 603.2c); C2 a phased-out Edgar Markov's eminence triggered
  (CR 702.26b); C3 Elesh Norn, Mother of Machines stopped an opponent's delayed triggered
  ability (Thunder of Unity; CR 113.7, 603.7e); C4 under limited range of influence nothing at
  all triggered on a permanent leaving the game with its owner (it was seen by no one, judged
  by its departed owner), and a commander put into the command zone was judged by its owner
  there (CR 801.7a, 903.9b; the commander case tested by the review); L1 a prevention follow-up
  ran inside a held "together" damage event (CR 615.5; `rider-order` updated); L2 (review)
  Hushbringer didn't stop delayed "one or more ... die" abilities (`delayed_batches.rs`).
  Compiler fix (1): C5, records stripped after `join_instructions` split or merged damage
  sentences (The Fall of Kroog, Fear, Fire, Foes!; the whole pool's compiled output compared,
  only those two and Camaraderie, unchanged in behaviour, differ). Provisional register entry
  `delayed-abilities-arent-abilities-of-permanents`, grounded by the review in CR 603.2d (which
  settles Elesh Norn's "triggers an additional time" half) and pinned for both halves
  (`elesh_norn_doesnt_double_your_delayed_triggered_ability`, review). Review test errors: one
  ruling citation a test didn't exercise; register-entry errors: two (603.2d not quoted, an
  alternative 603.2d rules out). Latent, not fixed: L1, L3, L4 of triggers.rs (L5 since covered
  upstream by `that-opponent-fixed-as-it-triggers`), C1's `FirstTimeEachTurn` form, C5's
  referenced-records case, and dead code to delete (`keyword_has_trigger`, `check_triggers`,
  `looks_back`'s `Event::Sacrificed` arm, the no-op filter at `319:36`). Report:
  docs/MUTATION.md, "trigger_timing.rs (full run)" and "triggers.rs, half 1".
  `scripts/mutants.sh` gained `SHARD=k/n` (a contiguous slice of the file's mutants in
  `cargo mutants --list` order, saved in `target/mutants/<stem>.shard`; `RESUME=1` with it
  tests the slice's untested mutants itself, since cargo-mutants shards after
  `--iterate`/`-E`).
  - **Half 2** (done Dec 3, below), 288 mutants (289–576 at `45bb684`). At `8199d6d` (the merge this report landed
    with) the file has 586 mutants and upstream renamed `trigger_matches_ctx`'s body
    `Game::trigger_event_infos`: half 1's last is the 298th (`triggers.rs:1554:33: delete field
    amount from struct EventInfo expression in Game::trigger_event_infos`, in the
    `(PlayerAttacked, AttackersDeclared)` arm), and half 2 is the 299th to the 586th, from
    `triggers.rs:1555:33: delete field objects from struct EventInfo expression in
    Game::trigger_event_infos` to `triggers.rs:2976:9: delete match arm TriggerCond::AnyOf(ts)
    in on_sacrifice`. A plain `SHARD=1/2` (the 294th on) would start five early, so make the
    slice by hand and run it with `RESUME=1` (docs/MUTATION.md, "triggers.rs, half 1", gives the
    commands, which find the slice from that arm at whatever commit is measured):
    `target/mutants/triggers.shard` = the list from the mutant after half 1's last, then
    `FULL=1 SHARD=1/2 RESUME=1 scripts/mutants.sh triggers`. Ten mutants of half 1's region
    added since its run (2 by C1, 8 upstream) have never been tested; the same section says how
    to append them to the slice.
  - **Operational lesson.** The cloud container is reclaimed when the session is idle with no
    harness-tracked background task; that killed this run three times. Keep the session
    active while a run goes: foreground waits of under 10 minutes, or a background
    `sleep 7000` keepalive re-armed when it expires. After an interruption resume with
    `RESUME=1` (with the same `SHARD` for a slice). Budget about 5 minutes for a mutant the
    suite misses (a ~55 s incremental build, then the ~255 s `mtg-engine` suite), less for a
    caught one, 10 for a timeout.
- `replacement.rs` (Nov 22, branch `wip/mutation-2-replacement`): full run of all 536 mutants at
  `eaa55a4` (31 h), 78.4% → 88.2% (457/518). The 51 killable survivors are caught (56 new tests
  with the fixes' regression tests, one adjusted); the 55 left are equivalent; 6 are gone with
  code the fixes removed (89.2% counting the five engine problems among them as killed). 8
  engine fixes (a replacement chain cut after 33 effects, CR 616.1f; entry effects after a copy
  effect and copies' granted entry abilities, CR 614.12; the CR 616.1 choice for a spell's
  "exile it instead"; a kind of counter with no counters; division parts on redirected damage;
  stack-only grants on the permanent, CR 400.7; a move's cause and its exile link). Four
  provisional register entries (`entry-effects-of-a-leaving-source`,
  `face-down-entry-checked-as-the-face-down-card`,
  `entry-types-added-after-what-the-effect-says-it-is`,
  `deathtouch-lethal-for-excess-by-damage-dealt`) and one decided
  (`leaving-the-stack-exile-among-other-replacements`). Report: docs/MUTATION.md,
  "replacement.rs (full run)". `scripts/mutants.sh` gained `REV=<commit>` (measure a fixed
  commit while tests land on top) and a re-run match that ignores whitespace and reports weak
  matches. Review: every fix's regression tests fail with the fix reverted; a problem in fix 4,
  not counted as an engine bug (the implementer's unlanded code: a default answer applied Dauthi
  Voidwalker's effect before a countered or resolving flashback spell's own exile, giving it a
  void counter; a spell leaving the stack now lists its own effects first); the merge kept
  user-decisions-nov20b's re-check of the entry effects (`Game::still_modifies`) with fix 2's
  snapshot taken again at each step; the implementer's four unregistered readings registered
  (`copy-effect-doesnt-see-an-original-out-of-range`, provisional; `questions-only-for-a-choice`,
  `replacement-question-names-the-card-as-it-is`, `parts-of-one-modified-event-unordered`,
  decided); `2885:9`/`2889:13` re-checked by running one (only the event feed's order changes).
- `mana.rs` fresh sample (Dec 2, branch `wip/mutation-2-mana`; run at `28d51e9`, fix and tests
  in `acec0ed`): `REV=28d51e9 SAMPLE_SHARD=1 scripts/mutants.sh mana`, round-robin shard 1/10
  (October's was 0/10), 26 of 256 mutants in 80 minutes: 19 caught, 5 missed, 2 unviable,
  79.2% (19/24) → 79.2% after (83.3%, 20/24, counting the engine problem as killed); every
  survivor left is equivalent. One engine bug (CR 609.4b, from `588:34`): under spend-as-though
  rules the payment planner dropped Gilded Lotus's one-color constraint and asked sources for
  the type the mana would be spent as, so with Sunglasses of Urza Lightning Helix was offered
  and then reversed (the Lotus made {R}{R}{R}) and a Guildgate could be told to make {U} for
  {R}; units now record what each type they could be made as may be spent as. Two regression
  tests (`r609_004b_spend_as_though_one_type_mana.rs`); `automatic-mana-payment` extended (no
  new entry). Dead code deleted: `SpendRules::is_empty` (its caller gone) and
  `ManaCost::reduce_colored` (`354:30`). The {∞}/{H*} parse arms (`156:13`, `159:20`) are out of
  scope (Un-set cards not legal anywhere, checked against the card data); `223:56` is
  equivalent (braces trimmed). `scripts/mutants.sh` gained `SAMPLE_SHARD=i` (`28d51e9`).
  Review: a problem in the fix (not counted: the first type in the ability's order was made
  where the planned type could be, so under Sunglasses of Urza Birds of Paradise paid
  Firespout's {R/G} with {W} and Firespout dealt no damage; mana is now spent as though it were
  another type only where it has to be) and one more engine bug (CR 107.4e: a unit of one type
  paid a hybrid symbol only as its first half, so Gilded Lotus alone didn't pay Toluz, Clever
  Conductor's {W/U}{U}{U/B}; `Planner::try_each` tries each half), 4 review tests (one for
  Celestial Dawn with Gilded Lotus). Report: docs/MUTATION.md, "mana.rs (fresh sample)".
- `sba.rs` fresh sample (Dec 2, branch `wip/mutation-2-sba`; run at `5ec4cd1`, fix and tests
  in `3850b0c`): `REV=5ec4cd1 SAMPLE_SHARD=1 scripts/mutants.sh sba`, round-robin shard 1/10
  (October's was 0/10), 17 of 168 mutants in 47 minutes: 16 caught, 1 missed, 94.1% (16/17) →
  94.1% after; the survivor (`296:50`, the second `||` of 704.5p's
  `!(is_aura || is_equipment || is_fortification)`) is equivalent by the code path: an
  Equipment or Fortification reaches that branch only as a creature or a battle, which the
  condition's first disjuncts already cover. One engine bug found next to it (CR 701.3a,
  704.5n): an attachment was judged only by the first of its attachment subtypes, so under
  Mycosynth Lattice and Bludgeon Brawl an Aura Equipment stayed on a land (Wild Growth) or a
  player (Curse of the Pierced Heart), and Darksteel Garrison made an Equipment could equip a
  creature that isn't a land; `legal_attachment` now checks each subtype, and an Aura legal
  only as an Aura becomes unattached (704.5n) before going to the graveyard. Two regression
  tests (`tests/cr/r704_005n_several_attachment_subtypes.rs`). Review: two problems in the fix
  (not counted: an Aura Equipment could enter only where legal as both, so under Lattice and
  Brawl Replenish left Wild Growth in the graveyard, where CR 303.4f/303.4i judge it as an
  Aura, now `attach::can_enchant`; Animate Dead attached to a card in a graveyard was
  unattached by 704.5n, which is about permanents and players) and two review tests; the
  reading registered as the provisional `aura-equipment-legal-as-each-subtype` (a judge could
  put the Aura Equipment into the graveyard by the first check). Report: docs/MUTATION.md,
  "sba.rs (fresh sample)".
- `turn.rs` fresh sample (Dec 3, branch `wip/mutation-2-turn`; run at `35a296e`, tests in
  `7f44d09`, fixes in `02eb67b` and `671f5bf`): `REV=35a296e SAMPLE_SHARD=1 scripts/mutants.sh
  turn`, round-robin shard 1/10 (October's was 0/10), 27 of 266 mutants in 71 minutes: 23
  caught, 3 missed, 1 unviable, 88.5% (23/26) → 100% (26/26) after (`RERUN=1` at `02eb67b`
  caught all three). All three survivors (b): `503:30` (CR 514.3a: a state-based action in
  cleanup with no trigger gives priority and another cleanup step; Giant Growth and Black
  Sun's Zenith on Grizzly Bears), `943:51` ("next three untap steps", which the compiler reads
  and no card prints) and `1179:87` (a prevention effect "until the end of your next turn",
  which no card creates), the last two killed by hand-built tests. Three engine bugs nearby, none
  a judgment call: C1 (CR 500.7, 800.4m) after another player's extra turn a departed player's
  "until your next turn" effects ended early (the seats were counted from the extra turn's
  player, not the turn it was added after); C2 (CR 800.4k, 800.4m) a departed player's extra
  turn didn't end them as it would have begun; C3 (CR 514.3a, 800.4c) an object exiled by 800.4c
  as a control effect ended in cleanup gave priority and another cleanup step (Reanimate and
  Threaten). Review: test errors (3: C1's and C2's tests used the digital-only Hag of Inner
  Weakness, now Mass Diminish with its ruling; C3's test cited a Reanimate ruling about 800.4a
  that it doesn't exercise; the 514.3a test ended on a tautology); problems in the fixes (not
  counted): C2 also ended the effects at an extra turn that would have been skipped (Gerrard's
  Hourglass Pendant), left out 702.26n's phase-in, and C3's exile came before the "this turn"
  delayed abilities ended; four more engine bugs (R1 CR 500.7: a departed player's dropped extra
  turn let the turn order resume before the extra turns added earlier; R2 CR 805.4: with shared
  team turns a departed player's next turn was found by seat, not as their team's; R3 CR 805.8:
  a departed player's extra turn wasn't taken by their team; R4 CR 614.10a: a departed player's
  turn a waiting skip would have skipped ended their effects), the reading registered as the
  provisional `departed-players-next-turn`; 7 review tests
  (`tests/cr/r800_004m_a_departed_players_next_turn.rs`, renamed, `r514_003a_...`,
  `k702_026_phasing.rs`). Report: docs/MUTATION.md, "turn.rs (fresh sample)" (with the table
  rows for sba.rs, which was missing, and turn.rs).
- `eval.rs` fresh sample (Dec 3, branch `wip/mutation-2-eval`; run at `80b7aa3`, tests in
  `50052cc`): `REV=80b7aa3 SAMPLE_SHARD=1 scripts/mutants.sh eval`, round-robin shard 1/10
  (October's was 0/10), 40 of 400 mutants in 102 minutes: 33 caught, 5 missed, 2 unviable,
  86.8% (33/38) → 92.1% (35/38) after (`RERUN=1` at `50052cc` caught `890:54` and `2195:13`).
  Two (b): `890:54` (`ControlledSinceTurnBegan` for a creature whose control began with the
  turn's first timestamp: Keldon Twilight, with Dryad Arbor played first under Eon Hub and
  Necropotence) and `2195:13` (alternatives in different zones inside an `And`, which no card
  compiles to: a hand-built Lo and Li, Twin Tutors). Three equivalent: `826:37` (an object
  with `left_battlefield` always has `next`), `984:56` (no permanent's counter map holds a
  kind with 0 counters) and `2011:50` (`Value::Pow`'s only base is Mathemagics's 2). The
  implementer found no engine bug. Review: test errors (3: the 302.6 test's hand-size check
  was a tautology and it cited a sentence of Eon Hub's ruling its turn doesn't show; the 109.2
  test's filter kept "you control" in each alternative, so its shared-qualifier assertion
  couldn't fail; both rewritten, each still failing with its mutant); two engine bugs next to
  `826:37`'s last-known status, both CR 603.10/603.10a, with regression tests
  (`tests/cr/r603_010a_leaving_together_as_they_were.rs`): R1 a permanent leaving together with
  its Aura or Equipment was enchanted or equipped as it last existed only if it moved first
  (Stone Haven Outfitter with a Bonesplitter that entered first, Hateful Eidolon with Holy
  Strength put into the graveyard first; `move_objects` now takes the whole last known status
  before any move); R2 a blocker that died was "blocking ~" only through the source's own last
  known blocks (Baneclaw Marauder's "Whenever a creature blocking this creature dies" never
  triggered while it survived; `Game::left_block`). No judgment call. Report: docs/MUTATION.md,
  "eval.rs (fresh sample)".
- `stack.rs` fresh sample (Dec 3, branch `wip/mutation-2-stack`; run at `d4b70599`, fix and
  tests in `a09d4538`): `REV=d4b70599 SAMPLE_SHARD=1 scripts/mutants.sh stack`, round-robin shard
  1/10 (October's was 0/10), 45 of 445 mutants in 139 minutes: 39 caught, 6 missed, 86.7%
  (39/45) → 91.1% (41/45) after (93.3% counting the engine problem as killed; `RERUN=1` at
  `a09d4538` caught `252:63` and `2044:9`, the three left equivalent). Two (b): `252:63` (the default answer for "you may choose two":
  Shadrix Silverquill's first two modes; `default-first-listed-choice` extended, no new
  judgment call) and `2044:9` (a target filter that is a bare "among the objects acted on",
  which no card compiles to: a hand-built Espers to Magicite). Three equivalent: `110:13` (an
  empty `join_instructions` is `Body::default()`'s effect), `425:50` (every required slot of
  a spell or activated ability that refers to an earlier target matches nothing before one is
  chosen; checked against all 28 such slots in the pool) and `1305:35` (a chosen mode's
  divisions always have a slot for each target slot). One engine bug, from `1999:9` (CR
  115.1d, 701.65a): "up to one other target creature or spell" (Aang, Swift Savior), an `And`
  over the alternatives, allowed no permanent, so Aang could airbend only spells;
  `filter_allows_permanent` now judges each part of an `And` that mentions a spell (the
  survivor's function is gone). Review: a test error (1: the companion Shadrix test, Leyline
  of Sanctity's, also passed if the trigger never triggered; it now checks the modes were
  asked for, and the report's "it pins the line itself" is corrected: deleting the line
  changes nothing for a trigger); a problem in the fix, not counted (the rewritten `Or` arm
  lost its guard, so alternatives none of which mentions a spell were read as permanents: a
  `TargetKind::Spell(Or([artifact, enchantment]))` filter offered artifact permanents, CR
  109.2b; no compiled card affected, every one of the 544 having `Spell` in it; guard restored,
  hand-built Annul test); the pool counts corrected (515 of 544 spell-target slots in scope,
  not 526; 29 slots referring to an earlier target, on 28 cards); the Aang test strengthened
  (a land isn't offered, CR 109.2 cited); the register text reworded (the default was the
  engine's before the item). No engine bug found by the review, no judgment call. Report:
  docs/MUTATION.md, "stack.rs (fresh sample)".
- `triggers.rs` half 2 (Dec 3, branch `wip/mutation-2-triggers-half-2`; run at `ef540ad`, tests
  and fixes in `c78e743`): the 288 mutants after half 1's last (299–586 at `ef540ad`) and the
  ten of half 1's region added since, `FULL=1 SHARD=1/2 RESUME=1 REV=ef540ad` over a slice made
  by hand (docs/MUTATION.md gives the commands): 216 caught, 76 missed, 2 timeouts, 4 unviable,
  74.1% (218/294) → 86.4% (254/294; 87.8% counting the four engine problems among the survivors
  left as killed; `RERUN=1` at `6ea8f51` caught 35 of the 76, the review's test one more,
  `2323:25`; of the 39 left 38 are equivalent and `1706:25` shows the latent M4, and 1 is gone
  with a fix's code). The 76 survivors: 34 (b), killed by 29 new tests (17 on custom cards with
  compiled text, where no pool card has the wording), each checked by hand with its mutant
  applied; 37 equivalent (a) (36 after the review); 5 engine bugs (D1–D5), fixed with
  regression tests that fail before the fixes: under the limited range of influence option,
  "attacks and isn't blocked" and
  "attacks alone" counted the defending player (D1), alternatives and qualifiers of the combat
  conditions weren't exempt (D2, half 1's L4: Luminous Wake), the source of "is dealt damage"
  was part of the event (D3: Binding Agony), and an ability that had left the stack was judged
  by its source's owner (D4: Narci, Fable Singer); a batched "become blocked ... that many"
  counted the blockers (D5); 6 regression tests and a control. Two provisional register
  entries, `range-combat-conditions-combined` and `range-damage-received-events`. Latent, not
  fixed: M1–M5 (M1, M2 the triage's L6, L7). Report: docs/MUTATION.md, "triggers.rs, half 2
  (mutants 299–586)". Review (`f158f8e` and the landing commit): 17 of the 34 kills and D1's
  re-checked one mutant at a time, each fix reverted alone (its tests fail); `2323:25` isn't
  equivalent (a new test: under limited range a stolen History of Benalia exiled while its
  final chapter is on the stack is judged as it last existed, so Narci triggers; re-run
  caught), nor is `1706:25` after D3 (Cryoshatter's "becomes tapped or is dealt damage" keeps
  the source in its event: M4, now stated in both entries); test error (1): the Mesmeric Orb
  test's ruling citation (the abilities wait until the upkeep) wasn't pinned; register-entry
  errors (3): Cloak of Confusion listed as affected (it enchants only its controller's
  creature), the six range-of-influence rulings' subjects, the M4 limit unstated; engine bug
  found and not fixed (CR 608.2h, eval.rs): Narci's "that Saga's mana value" is 0 once the Saga
  has gone to another player's hand or a library; `scripts/mutants.sh` reports re-run matches
  at exactly 0.50 as weak.
- `actions.rs` fresh sample (Dec 4, branch `wip/mutation-2-actions`; run at `cdd015a7`, tests and
  fix in `7d1c30b1`): `REV=cdd015a7 SAMPLE_SHARD=1 scripts/mutants.sh actions`, round-robin shard
  1/10 (October's was 0/10), 47 of 464 mutants in 156 minutes: 34 caught, 8 missed, 2 timeouts,
  3 unviable, 81.8% (36/44) → 86.4% (38/44) after (`RERUN=1` at `7d1c30b1` caught `109:64` and
  `644:76`; the six left equivalent). One (b): `109:64` (CR 614.17c: a creature card
  Grafdigger's Cage keeps in a graveyard isn't exiled by Containment Priest's replacement
  effect; the check before the replacement effects is the one that matters). One engine bug,
  from `644:76` (CR 110.5b, 110.5c, 707.3): a card that isn't a flip card put onto the
  battlefield "flipped" (Homura, Human Ascendant's dies ability on a copy of Homura) entered
  unflipped, so a Clone returned that way entered as Homura rather than Homura's Essence; it
  now enters flipped with its normal characteristics, front face up (the mutant, on the fixed
  code, killed by Tavern Ruffian's transforming at night); register
  `put-onto-the-battlefield-flipped-any-card` (decided). Six equivalent: `193:39` (face-down
  pile records outside exile are dropped in the same call), `229:24` and `570:40` (no path
  moves a permanent from the battlefield to the battlefield, or a card copy out of exile but
  by casting, which `casting.rs` handles: a probe found none in the engine suite or 300
  random-deck games), `1853:34` (`assert_live` panics first in test builds), `1924:19` and
  `2162:80` (no life gain of 0 or by a player who can't gain life, and no damage event of 0,
  reaches the guard). Review: the six equivalences confirmed (the review's own probe, asserts
  in `perform_move_now`, held over the whole engine suite and 200 debug random-deck games);
  the kills re-checked with their mutants and the fix reverted alone; a problem in the fix, not
  counted (a card returned flipped that also enters transformed, Tavern Ruffian at night, lost
  the flipped status; fixed, night test); a test error (1: both flipped tests cited 110.5c
  without showing a status retained; the day test now checks it after transforming, the Clone
  test no longer cites it; Oracle quotes in comments corrected); one engine bug found by the
  review (CR 722.3c, 702.26b, 704.5e: a prepared permanent's prepare-spell copy stayed in
  exile, castable, while the permanent was phased out, and none was created as it phased in;
  fixed in `designations.rs` and `kw/phasing.rs`, test
  `tests/cr/r722_003c_phases_in_prepared.rs`); the register entry extended (the transformed
  case, 712.14a's alternative, the Red Herring ruling's card named). Report: docs/MUTATION.md,
  "actions.rs (fresh sample)".
- `resolve.rs` fresh sample (Dec 4, branch `wip/mutation-2-resolve`; run at `d4ef10b4`, tests
  in `19b61d96`): `REV=d4ef10b4 SAMPLE_SHARD=1 scripts/mutants.sh resolve`, round-robin shard
  1/10 (October's was 0/10), 52 of 516 mutants in 198 minutes: 37 caught, 11 missed, 4
  unviable, 77.1% (37/48) → 93.8% (45/48) after (`RERUN=1` at `19b61d96` caught the 8 killed,
  the 3 left equivalent). Eight (b), killed by 8 new tests, each checked with its mutant
  applied: `306:30` (a declined payment that isn't an "unless" interrupts the loop detection:
  "Then if any player pays {1}, ..." in a loop isn't a draw, CR 104.4b), `942:55` ("put a
  counter on each creature you control. When you do" triggers once; register
  `reflexive-per-counters-put`), `1008:43` and `1090:39` ("If you do" after "remove up to two
  counters" and after "put the same number and kind of counters"), `1371:33` (Ajani, Nacatl
  Avenger with Mirrormind Crown on a Wild Nacatl: copies of a Cat Warrior made instead aren't
  the specified tokens; register `reflexive-trigger-per-specified-token`), `3411:66`
  (Excavator: landwalk of the sacrificed land's land types only, not a Living Terrain
  Forest's Treefolk), `3520:24` (a custom modification after "Add {R}" isn't "becomes that
  color"), `4548:9` ("{X}: Creatures with power X or less don't untap during target
  player's next untap step": X fixed as the effect begins). Six of them use custom cards with
  compiled text (no card in scope has the wording). Three equivalent: `2566:31` ("that
  combat" is recorded only for one added combat phase, the only form with a referent),
  `2672:26` (a skipped `trigger_order` number changes no order) and `4658:20` (October's
  `3407:20`: the controller as its own performer). The implementer found no engine bug, and
  left two latent problems it judged no card in scope reaches: L1, a restriction's
  game-information amount ("the number of cards in your hand", "this creature's power") isn't
  fixed as the effect begins (CR 608.2h, `lock_filter_amounts`); L2, declining "you may pay
  [B]. If you do, ..." counts as declining an "unless" in the loop detection (CR 732.6;
  whether "If you don't, [A]" is an "unless" is the user's call). `scripts/mutants.sh`:
  `RESUME=1` of an interrupted sample now tests the sample's untested mutants by name (with
  `--iterate`/`-E` cargo-mutants shifted the round-robin shard to 47 other mutants). Report:
  docs/MUTATION.md, "resolve.rs (fresh sample)". Review (the landing commit): the 8 kills
  re-applied one at a time (each test fails with its mutant, for its stated reason); the
  three equivalences confirmed over the 32,079 cards in scope (the reasons of `2566:31` and
  `2672:26` and four pool counts corrected); L1 unreached; L2 reached by 178 cards in scope
  (Erebos, Bleak-Hearted's "you may pay 2 life. If you do, draw a card", whose compiled
  payment does nothing of its own; the report's example compiles otherwise). Two engine
  bugs, fixed with regression tests that fail before the fixes: R1 (CR 400.7) Captain Marvel,
  Apex Avenger or Bold Plagiarist gone before its ability resolved still got the counters (a
  debug-build panic; `kw/counter_groups.rs`); R2 (CR 104.4b, 732.6; L2) a declined "you may
  pay [B]. If you do, [C]" counted as an "unless" decline, so a loop with Erebos's ability
  declined each time around was a draw (`shortcuts::is_unless_payment`, the next instruction
  marked by `Effect::Seq` and the frames' `run`). Provisional register entry
  `if-you-dont-pay-as-unless-in-loops` (the engine's reading of the 69 cards with "If you
  don't" payments, now stated in code). Test errors (3): the Excavator test's 608.2h
  citation (not exercised); the `1008:43` and `1090:39` tests checked one of the two outcomes
  their names state. Latent, not fixed: a payment that does something itself and has an
  alternative (Rhystic Lightning, Imprison) is still an optional action; none can be in a
  loop of mandatory actions.
- `casting.rs` fresh sample (Dec 5, branch `wip/mutation-2-casting`; run at `51ecd499`, tests
  in `293f22fe`): `REV=51ecd499 SAMPLE_SHARD=1 scripts/mutants.sh casting`, round-robin shard
  1/10 (October's and Nov 10's were 0/10), 114 of 1,141 mutants in 334 minutes: 86 caught, 22
  missed, 6 unviable, 79.6% (86/108) → 86.1% (93/108) after (`RERUN=1` at `293f22fe` caught the
  7 killed, the 15 left equivalent). Seven (b), killed by 7 new tests, each checked with its
  mutant applied: `2099:33` (a cost reduction lets X exceed the mana available with none at
  all: Etherium Sculptor, Stonecoil Serpent), `2206:55` (an X the text defines can't fall back
  to another value: Spoils of War with Goblin Electromancer, CR 107.3c), `2330:13` (mana spent
  as though any color pays an X only black mana may pay: Opposition Agent, Consume Spirit, CR
  609.4b), `3342:17` (artifact-only mana pays an artifact's mana ability: Grand Architect,
  Prismite, CR 106.6), `3868:17` (Yasharn: a Phyrexian spell payable only with life isn't
  offered), `3944:33` (an opponent's "unless they sacrifice" isn't offered under Sigarda: Mogis,
  God of Slaughter), `4179:41` (Draconic Roar's optional reveal isn't offered with no Dragon
  card in hand). Fifteen equivalent (dead code `can_play_land_now`; dead `Repeated`, `DefinedX`
  and `ThisSpell` arms; index guards after `ask_option`; bounds the feasibility check narrows;
  the inset keyword, the Shoals' X search, the Aura target, the defined-X disjuncts, zero-count
  counter kinds, the sacrificed source and `Not` over X, each with a pool scan or a probe). No
  engine bug, compiler fix or register entry. Not fixed: `can_play_land_now` is dead code; an
  activated ability's offered X isn't narrowed by its non-mana parts (Martyr of Spores). Report:
  docs/MUTATION.md, "casting.rs (fresh sample)".
  Review (Dec 5): counts and the shard re-derived; the 7 kills re-applied one at a time on the
  unfixed tree (each fails for its stated reason). Three engine bugs fixed: R1 (CR 202.3e,
  601.2e, 601.2f; from `2166:25`) the greatest X a spell could be cast with, offered and the
  default, was judged with X as 0 in its mana value and without the 601.2e prohibitions
  (Reidane's {2} more: Blaze defaulted to an X it couldn't pay; Krosan Drover's {2} less: X
  values it could pay never offered; Void Winnower: Endless One defaulted to an even mana
  value), now judged with the spell having each X (`with_spell_x`, `proposed_cast_prohibited`);
  R2 (CR 601.2h, 701.67a) the optimistic cost check counted the same mana for a spell's mana
  cost and its waterbend additional cost (Benevolent River Spirit offered with five Islands,
  Crashing Wave defaulted to an X it couldn't pay); R3 (`default-numbers`, CR 701.67a,
  701.68a; from `5264:41`) the X bound of "waterbend {X}" and "blight X" was a practical 20,
  below what they can pay or Soul Immolation's own cap. `2166:25` overturned (equivalent only
  through R1, killed since by a Blazing Shoal test under Reidane); `5264:41`'s and
  `5294:26`'s reasons corrected (`5264:41` was observable under Bolas's Citadel; both
  equivalent since R3); `1835:20`'s reason broadened (plotted cards). Test errors (4): the
  Spoils of War test's 601.2e, the Yasharn test's 119.4 and Mutagenic Growth ruling (it now
  also checks 1 life), the Draconic Roar test's bonus ruling unchecked, the Sculptor test's
  uncited `default-numbers` and unchecked mana value. Register: `default-numbers` (decided)
  extended with how each X is judged, no change to the policy. 87.0% (94/108) after.
- `layers.rs` fresh sample (Dec 4, branch `wip/mutation-2-layers`; run at `25eea602`, test and
  dead-code deletion in `a181fdc6`): `REV=25eea602 SAMPLE_SHARD=1 scripts/mutants.sh layers`,
  round-robin shard 1/10 (both earlier runs were 0/10), 54 of 540 mutants in 140 minutes: 45
  caught, 4 missed, 5 unviable, 91.8% (45/49) → 93.9% (46/49) after (`RERUN=1` at `a181fdc6`
  caught `2480:12`; 95.9% counting `801:48`, gone with the dead code it was in, as killed). One
  (b): `2480:12` (CR 205.3d, the October run's `2018:12`: a copy exception that makes a copy every
  creature type, which no card compiles to, so a hand-built Omni-Changeling; a creature copy
  keeps it, a land copy never gains it, not even once animated). Two equivalent: `913:13` (a
  rule effect's locked objects are narrowed to those with the counter first, and one locked to
  none restricts nothing) and `1840:5` (`key_order`'s tie-break: only one object's effects can
  tie, and a probe over the suite and 300 random-deck games found the gathered order different
  only for commuting layer-7c additions). `801:48` was in the never-constructed
  `Duration::UntilHostLeaves`, deleted. No engine bug, no judgment call. Report:
  docs/MUTATION.md, "layers.rs (fresh sample)". Review: the counts, the shard and the
  classifications confirmed (`2480:12` re-applied, both tests fail; `913:13`'s pool and reader
  corrected: Dread Wight's is the only such rule effect, Promise of Loyalty's compiles to a
  `WhileCondition`, and `Game::doesnt_untap` reads it; `1840:5`'s "never share a timestamp"
  corrected: one resolution's effects and one effect's grants to several objects do, gathered in
  `key_order`'s order; a probe of the whole pool found no tie gathered in another order that
  doesn't commute; latent, not fixed: one object's ties go by ability uid, from a process-wide
  counter); no test error, no register entry (a noncreature copy staying without the creature
  types a copy exception adds follows 707.9b, 205.3d and Glasspool Mimic's ruling); one engine
  bug next to `913:13`'s durations (CR 702.26f, 611.2b): a "for as long as" duration naming a
  permanent the resolution named, other than the affected objects and the source (Old Man of
  the Sea, Zygon Infiltrator, Eriette, the Beguiler, Assimilation Aegis, Blade of Shared Souls;
  Promise of Loyalty's and Immortal Obligation's rule effects), didn't end as that permanent
  phased out; fixed (`duration_refs::tracks_phased_out`), 4 regression tests
  (`tests/cr/r702_026f_duration_naming_another_permanent.rs`, Divine Smite and Slip Out the
  Back).
- `combat.rs` fresh sample (Dec 5, branch `wip/mutation-2-combat`; run at `8fda27d1`, tests in
  `2cf6de9c` and `cdf6c13d`): `REV=8fda27d1 SAMPLE_SHARD=1 scripts/mutants.sh combat`, round-robin
  shard 1/10 (October's was 0/10), 127 of 1,270 mutants in 370 minutes: 104 caught, 15 missed, 2
  timeouts, 6 unviable, 87.6% (106/121) → 96.7% (117/121) after (`RERUN=1` at `cdf6c13d` caught the
  11 killed, the 4 left equivalent, the 2 timeouts again). Eleven (b), killed by 12 new tests and an
  assertion, each checked with its mutant applied: `270:13` (`Game::can_attack` on a phased-out
  creature), `2475:5` (the block search's bound for a blocker whose block obeys two requirements:
  Grand Melee and Lure), `2738:38` (Two-Headed Giant with the turn order reversed: the primary
  player, by seat, declares the team's block, CR 805.2), `3104:21` and `3113:45` (the total check
  after a trampler counted later damage: lethal by damage alone; another attacker's damage to the
  planeswalker's controller), `3196:27` (the last attacker offered no "counting later" minimum),
  `3583:36` (trample over planeswalkers may leave the planeswalker short when nothing goes beyond
  it: Thrasta), `3915:66` (`choose_attacker_to_block` in Two-Headed Giant), `3994:21` (a creature
  entering blocking one of a band: a stack overflow with the mutant, CR 702.22h), `4366:21`
  ("attacks a player alone ... that player", a custom card with compiled text) and `4698:29` (Gift
  of the Woods on an attacker that becomes blocked by a creature entering blocking). Four
  equivalent: `1536:34` (the attacker key's cost-needing targets decide nothing in the search),
  `2386:32` (block grouping turned off: the budgeted search finds the same maximum on every board;
  as October's `1764:59`), `3003:57` and `3159:36` (every recorded blocker is live, on the
  battlefield and in `combat.blockers`; a probe held over the engine suite and 300 random-deck
  games). The timeouts (`1426:5`, `1436:49`) remove the search budget. No engine bug, no compiler
  change, no judgment call. Report: docs/MUTATION.md, "combat.rs (fresh sample)". Review
  (`0b23673b`, `243c7e87` and the last commit): the counts, the shard and the 11 kills confirmed
  (each re-applied alone, failing for its stated reason); `1536:34` and `2386:32` aren't equivalent
  (without the grouping the declarations counted can pass 100,000 and send the search to its budget,
  which can stop short) and are killed by two review tests on alike Mogg Flunkies none of which can
  attack or block alone (`tests/cr/r506_audit_review.rs`; `RERUN=1 ONLY=... REV=243c7e87` caught
  both): 98.3% (119/121), `3003:57` and `3159:36` equivalent; the timeouts' board corrected (twenty
  different goaded creatures under Crawlspace, not Grand Melee). Two engine bugs, fixed with
  regression tests that fail before the fixes: R1 (CR 508.1d, 509.1c) the search's bound counted a
  requirement on an attacker ("must be blocked if able") or on a declaration as a whole (Trove of
  Temptation's) while no creature still to choose could obey it, so with eighteen different
  creatures and no restriction at all the budget missed the maximum (Giant Spider the only blocker
  for an Irresistible Prey target; Serra Angel the only attacker for Trove of Temptation under Form
  of the Dragon); the decided register entry `requirement-search-budget` updated (its plan's "real
  case" met and fixed within the budget: the user's call whether it calls for the exact method); R2
  (CR 506.4, 800.4a, 510.4) a player leaving the game didn't remove the objects they own from
  combat, so a departed blocker stayed blocking and a first striker among them gave the combat a
  first-strike damage step (the active player's attackers too, CR 800.4j;
  `multiplayer::remove_player_objects`; the invariant `3003:57` and `3159:36` rest on, which the
  random-deck probe, two players a game, couldn't break). No test error.
- `multiplayer/range.rs` fresh sample (Dec 10, branch `wip/mutation-2-range`; run at `dbd6066d`,
  test in `799cd79a`): `REV=dbd6066d SAMPLE_SHARD=1 scripts/mutants.sh multiplayer/range`, the
  file's first sample (new since October), round-robin shard 1/10, 15 of 148 mutants in 50
  minutes: 13 caught, 2 missed, 86.7% (13/15) → 93.3% (14/15) after (`RERUN=1` at `799cd79a`
  caught `317:35`, missed `154:14` again). One (b): `317:35` (a "one or more" batch whose events
  matched different alternatives records none, and every party stays part of the event unless
  each alternative names only its object, `range-combat-conditions-combined`; killed by a
  hand-built "deal combat damage to a player or are dealt combat damage" test; the implementer
  found no card in scope reaching it over the ten batched alternative lists in the pool, but the
  review found Kaya, Spirits' Justice, Aang, Airbending Master and Dour Port-Mage reaching it with
  a creature their controller controlled and an out-of-range player owned, through R1 and R2
  below, and none since). One equivalent: `154:14` (a non-ability object outside the
  battlefield, stack and command zone has its owner as controller; a probe over the engine suite
  found otherwise only the ante cards' ownership exchanges, out of scope, a hand-set owner in a
  test, and a merged mutating spell's own object, which `object_in_range` judges only for the
  player who cast it, whose range its owner is within). No compiler change; the implementer
  reported no engine bug or judgment call. `scripts/mutants.sh` now creates the parent directory
  of a stem under a subdirectory. L1: "combat damage is dealt to you" (`PlayerDealtDamage`) keeps
  the damage's source in the event under a range of influence while "[a permanent] is dealt
  damage" doesn't (probed: with different ranges, CR 801.2a, the player's version doesn't
  trigger; for an ability about another player, Grievous Wound, at any ranges); whether "[a
  player] is dealt damage" names the source is the user's call (`range-damage-received-events`
  decides the permanent's case only), registered by the review. Report: docs/MUTATION.md,
  "multiplayer/range.rs (fresh sample)", with the table row and the round's overall rate, 77.9%
  (1,680/2,156) → 89.6% (1,931/2,156).
  Review (Dec 10): engine bugs (2, CR 801.7a): R1, a zone change's player was the card's owner
  even for an ability looking back at a permanent leaving the battlefield (now its controller
  then, as for "leaves the battlefield" and "dies"), and R2, a "one or more" batch's objects were
  judged in their new zones (now each as it last existed, `event_in_range`), so a creature its
  controller controlled and a player out of range owned didn't trigger "put into exile" or
  "returned to its owner's hand" abilities (Syr Vondam, Sunstar Exemplar; Imperial Cosmographer)
  or batched ones (Vraan, Executioner Thane; Kaya; Aang; Dour Port-Mage); regression tests
  `a_creature_you_control_exiled_or_bounced_is_judged_as_it_last_existed`,
  `one_or_more_creatures_leaving_are_each_judged_as_they_last_existed`. L1 registered,
  `range-player-damage-events` (provisional, for the user), pinned by
  `a_player_dealt_damage_keeps_the_source_in_the_event_grievous_wound`; Grievous Wound taken off
  `range-damage-received-events`' Affects. Doc errors (5) corrected; no test error. Not fixed
  (for the user): a "from anywhere" trigger judges a permanent that left the battlefield as it
  last existed (`event_object_in_range`), not as the card in its new zone (CR 603.6c, 801.7a).

**Done** (Dec 10): the five full runs and the eleven fresh samples are in docs/MUTATION.md, every
survivor classified and the (b)/(c) ones killed. Not every file reached the 90% target: those
under it after (permissions.rs, triggers.rs, replacement.rs, mana.rs, actions.rs, casting.rs)
have every remaining survivor equivalent, but for triggers.rs half 2's `1706:25` (latent M4).

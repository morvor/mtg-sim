# register-sweep-3: every behavioral difference written since Dec 2 18:00 registered or fixed

Work item `register-sweep-3` (docs/agents/items/register-sweep-3.md), Dec 3, 2026. Same method as
register-sweep-2 (docs/agents/items/register-sweep-2.md and its report). With its review ("Review",
below: what the review found and changed).

## Scope and method

"Written since Dec 2 18:00" is measured against `7374482` (the last first-parent commit before
2026-12-02 18:00 UTC; the next one, `ef540ad` at 18:01, added the briefs of register-sweep-2 and
gaps-inventory). The clone was shallow but holds that commit, so nothing had to be deepened.
`git diff 7374482 HEAD` on the five sources the brief names, register-sweep-2.md and
register-sweep-3.md themselves left out:

- docs/agents/items: 12 files: compile-manual-casting-costs, compile-manual-grammar,
  compile-manual-rule-statics, compile-manual-triggers-memory, gaps-fixes-1, gaps-fixes-2,
  gaps-inventory, if-you-do-replaced-action, loop-watch-determinism, mutation-2 (three progress
  bullets), ruling-conflicts-14, and MANUAL.texts.tsv (regenerated);
- docs/agents/reports: judge-audit-2.md, with its record judge-audit-2.json (read by script for
  every unsettled note, medium-confidence answer and adjudication) and its sampling script;
- docs/MUTATION.md: +420 lines, the fresh samples of mana.rs, sba.rs and turn.rs;
- docs/agents/engine-gaps.md: +483 lines (register-sweep-2's hand-over, gaps-inventory's GI01–GI30,
  the lists left for gaps-fixes-1 and -2, the readings, the cleanup list);
- docs/agents/yield.tsv: 12 rows (Dec 2 and 3).

compile-manual-triggers-memory landed during this item (merged at `6a0c940`): its "Done in this
item (Dec 3)" section and yield row were read too. gaps-fixes-2 landed as well (merged at
`c4f7b72`; the brief of gaps-fixes-3 was added after it, `3ff725a`, Dec 3 04:48 UTC), and these were
read: its item's "Status" section, its marks and lists in engine-gaps.md ("Fixed (gaps-fixes-2
...)", "Done by gaps-fixes-2", "Left for gaps-fixes-3"), the brief of gaps-fixes-3 and its yield row
(14 rows in all). Outcomes are as of that merge: a gap gaps-fixes-2 fixed counts as fixed, one it
left as on gaps-fixes-3's list.

Each added line with "Remaining", "Not done", "unless noted", "deviation", "approximation",
"reading", "we chose", "equivalent", "today's cards", "Left", "Not pursued", "Noted", "not fixed",
"latent", "provisional", "judgment", "no card" or "in practice" (197 lines) was read in its
passage, and every block of a "Left", "Remaining gaps", "Not pursued", "Also checked" or "Readings"
section. For each behavior a passage names, the register, the tests and the code were checked, and
where the passage didn't say what the engine does, a scratch probe (a test file not committed) ran
it. Outcomes, as register-sweep-2's:

- **registered**: a new register entry (provisional, CR quoted verbatim, every ruling of the cards
  involved quoted with its date, the alternatives), pinned by a test citing it;
- **cited**: an existing entry already registers the behavior and a test pins it;
- **fixed**: a plain bug, fixed here with a regression test, or by the item itself or a later one;
- **gaps**: a plain bug (the CR, Oracle text or a ruling settles it) not fixed here because it is
  already on a fix list (gaps-fixes-3's brief and engine-gaps.md's "Left for gaps-fixes-3", an item
  of its own, compile-manual-triggers-memory-2) or in docs/agents/engine-gaps.md;
- **none**: no difference: a plan or brief, wording or rendering, tooling, a compile scope, or a
  behavior the CR settles and the engine follows (the reason is given).

## Part 1: the known readings

1. **Who shuffles a stolen Darksteel Colossus** (gaps-inventory's review). Probed: P1's Darksteel
   Colossus, controlled by P0 through Control Magic and sacrificed to Ashnod's Altar, is revealed by
   P0 (`ReplacementAction::RevealAndMoveInstead`: the player it moves away from) and shuffled into
   P1's library by P1 (`actions.rs` `shuffled_by`: the library's owner, but for a resolving spell's
   own move, its controller's). → **registered** `shuffle-instead-shuffled-by-the-owner`
   (zones-objects, provisional; alternatives: the effect's controller does the whole modified
   event, by analogy with 608.2c and 109.5; or the owner does it, the reveal included); the decided
   `shuffle-into-owners-library-by-the-instructions-player` now points to it. Test: P0's Cosi's
   Trickster gets its counter (an opponent shuffled their library; under the alternative it
   wouldn't).
2. **Hardened Scales' one more counter with tribute and Vorinclex** (gaps-inventory). The
   inventory said every choice gives the same total "with effects that add or double"; a probe
   found the part does change the total when Vorinclex doubles the other part: P0's Hardened Scales
   and Master Biomancer (power 2), P1's Vorinclex, Monstrous Raider, P1 paying tribute 1 for P0's
   Fanatic of Xenagos: P0's part is 2 halved then one more (2), or 2 plus one halved (1), P1's is 1
   doubled (2): 4 or 3 counters, where the one more counter on P1's part, doubled, gives 5. →
   **registered** `entering-counter-addition-goes-to-the-controllers-part` (replacement-prevention,
   provisional; it lived only inside the user's accepted deviation
   `entering-counter-modifiers-after-enters-with`, written there by gaps-inventory on Dec 2, which
   now points to it).
3. **Celestial Dawn's "only as though colorless" against a permission to spend mana as any color**
   (mutation-2's mana.rs review, docs/MUTATION.md: the pool's payment and the planner "would differ
   only for a type both spent only as colorless and spent as though it were a color, which no card
   makes"). Celestial Dawn with Quicksilver Elemental (or Grell Philosopher) makes one. Probed: the
   planner (`mana_abilities::solve_payment`) treats Celestial Dawn's other mana as colorless first
   and applies the other permissions to colorless mana, so Quicksilver Elemental's permission for
   blue mana no longer reaches it (a gained "{R}: +1/+0" can't be paid with Mox Sapphire's {U})
   while Mycosynth Lattice's for any mana does (blue, green and colorless mana pay it); the pool's
   payment (`mana::matches_color`) let the permission for the mana's own type reach it. →
   **registered** `only-as-colorless-before-other-spend-permissions` (stack-casting-costs,
   provisional; alternatives: 609.4a, both permissions usable; 101.2, Celestial Dawn's "only" a
   restriction no permission overrides, Mycosynth Lattice's included, as its ruling "doesn't remove
   restrictions on the mana" may suggest), and **fixed** the pool's payment to read it as the
   planner does (latent: an activation is offered only when the planner finds a payment, so no game
   reached it; commit `2886e0c`).
4. **Indominus Rex, Alpha's hexproof counters** (gaps-fixes-1; gaps-fixes-2's step 3). When this
   was first done gaps-fixes-2 hadn't landed and no entry existed: a probe found one hexproof
   counter for Knight of Grace (first strike, hexproof from black), and one for Knight of Grace and
   Gladecover Scout together, and this item registered that as a provisional entry with a test
   (`abd940e`). gaps-fixes-2 then landed (`2574319`): Indominus Rex now enters with a counter of
   each hexproof variant the discarded cards have, by Kathril, Aspect Warper's ruling of
   2020-06-23 ("a counter of each variant kind"), registered as `keyword-counter-of-each-variant`
   (characteristics-layers, provisional; alternative: one hexproof counter for any variant, the
   engine before) and pinned by `tests/rulings/kathril_hexproof_variants.rs`. → **cited**
   `keyword-counter-of-each-variant`; this item's entry and test registered the old behavior and
   were dropped in the merge (`c4f7b72`).
5. **Opposition Agent's and Panglacial Wurm's exact-wording patterns, and "it wasn't cycled"**
   (compile-manual-casting-costs).
   - The two patterns (`oracle/patterns/cast_from_zone_grants.rs`) take only the two cards' exact
     texts. No other card in the data has either wording ("While you're searching your library"
     appears elsewhere only on Infernal Spawn of Infernal Spawn of Evil, legal in no format), so no
     other text compiles differently; what the two cards do is settled by their rulings, all
     cited (Opposition Agent's ten, of 2020-11-10: the latest Agent's controller controls the
     searcher and so makes the owner's choice between Agents, cards found in any searched zone are
     exiled, the rest of the effect still applies; Panglacial Wurm's seven, of 2006-07-15: cast
     before any card is found, can't be found by that search, several may be cast). → **none** (a
     compile scope, no reading).
   - "It wasn't cycled" was read as "discarded to pay the cost of an ability of its own while
     something is being cast or activated" (`kw/cycled_event.rs`). CR 702.29c settles it: "When you
     cycle this card" means "When you discard this card to pay an activation cost of a cycling
     ability."; Abandoned Sarcophagus's ruling (2017-07-14): "exiles them if they weren't discarded
     for their cycling variant's ability". No printed card has cycling and another ability that
     discards it (a scan of the data, reminder text left out), so the difference was latent. →
     **fixed** (commit `61f6753`): the condition checks that the innermost ability being activated
     is the card's own cycling ability (typecycling is derived under the same name, 702.29f).
     Regression test with a custom card that has cycling and "Discard this card: You gain 1 life.":
     discarded for the second ability it's exiled (it went to the graveyard before).
6. **Psychogenic Probe and a shuffle a replacement effect makes** (noticed by the implementer while
   pinning item 1, not in a swept passage; left in engine-gaps.md for the next sweep, taken up by the
   review). "Whenever a spell or ability causes a player to shuffle their library" looks for a spell
   or ability resolving as the shuffle happens, so a Darksteel Colossus sacrificed to Ashnod's Altar
   or dying with toughness 0 is shuffled in by its own replacement effect with no trigger (20 life),
   one milled by Glimpse the Unthinkable with one (18). Not settled: Felidar Umbra's ruling
   (2024-06-07) has a replacement effect's modified event caused by what caused the event it
   replaced, Firesong and Sunspeaker's (2018-04-27) counts a spell's cost as causing what it does,
   Guerrilla Tactics' and Psychic Purge's (2004-10-04) don't, and 609.1 with Cosi's Trickster's
   ruling reads as the Colossus's own ability causing it. → **registered**
   `modified-event-caused-only-by-a-resolving-spell-or-ability` (triggers-durations, provisional;
   the review's; also Lich's Mirror, and Kalitas, Traitor of Ghet with Hero of Bretagard and Ranar
   the Ever-Watchful).

## Part 2: the sweep

### docs/agents/items

- compile-manual-casting-costs: the brief (scope, constructs, recipe, rules notes) → **none** (a
  plan); its table's note on Unbound Flourishing → **cited** `changed-x-on-the-stack-counts-in-mana-value`
  (provisional, judge-audit-2's); "Left manual": Illusionary Mask → **none** (it stays hand-written
  with its tested behavior; three constructs no other card shares). Its results are in its yield row
  (below).
- compile-manual-grammar, STATUS: the register entries it names,
  `rule-modifying-requirement-follows-its-description` (decided),
  `choice-in-an-activation-cost-is-made-with-the-modes` and `comparison-with-an-illegal-target-fails`
  (provisional), `power-value-capped`, `ability-damage-cant-be-prevented-while-it-resolves`, and
  `unbounded-number-ceiling` extended → **cited** (each pinned by the item's tests); "defending
  player" in a continuous effect on an attacking creature read as the player that creature attacks
  (`Game::defending_player_for`) → **none** (CR 508.5: "the defending player it’s referring to is
  the player that creature is attacking", 508.5a); Akroma's ruling outdated in its friends-forever
  part → **none** (dated by the archived CRs, logged and exempt). "Left": Melira's and Multiple
  Choice's other abilities' renders → **none** (wording); Grip of Chaos and copies of abilities →
  **fixed** by compile-manual-triggers-memory (Dec 3, `ABILITY_COPIED`); Lifeline when every
  creature dies at once (its ruling: it triggers, then does nothing) → **gaps** (engine-gaps.md,
  "Left for gaps-fixes-3", 1: the check is in triggers.rs, which waits for its half-2 mutation
  run); Wonderscape Sage's land-type list in hash order → **fixed** by gaps-fixes-2 (`07dd893`).
- compile-manual-rule-statics: the brief → **none** (its results are in its yield row).
- compile-manual-triggers-memory: the brief's Grip of Chaos assignment → **fixed** by the item.
  Its "Done in this item (Dec 3)", landed during this item: nine cards left hand-written → **none**
  (construct scope; their tested behavior unchanged); the register entries it added,
  `delayed-this-way-triggers-once` and `choosing-targets-includes-changing-them` (provisional),
  `state-trigger-for-each-object` and `with-this-ability-is-this-objects-ability` (decided) →
  **cited**; Lagrella, the Magpie's "this way" triggering for one of its exiled cards put onto the
  battlefield by another effect, against its ruling of 2022-04-29 ("This way" refers to cards
  entering the battlefield as a result of Lagrella leaving the battlefield.) → **gaps** (listed for
  compile-manual-triggers-memory-2; named in `delayed-this-way-triggers-once`); The Celestial
  Toymaker's and Herald of Leshrac's renders → **none** (wording); Suffocation never cast by the
  sweep → **none** (tooling); Lodestone Bauble's default player → **cited** `player-chosen-before-targets`
  (its Decision states the default: "the player with the most basic land cards in their graveyard"),
  and a second card that would need another default → **none** (no card); Psychic Battle's
  "Changing targets this way doesn't trigger abilities of permanents named ~" compiled as no event
  at all → **cited** `choosing-targets-includes-changing-them` (the readings differ only for a
  permanent not named Psychic Battle that triggers on choosing targets; there is none).
- gaps-fixes-1, gaps-inventory → **none** (briefs; their results are in engine-gaps.md and their
  yield rows, below).
- gaps-fixes-2 (brief) → **none** (a plan; each gap it lists is classified under its source here,
  and its step 3, Indominus Rex, under Part 1). Its "Status (gaps-fixes-2, Dec 3)", landed during
  this item → **none** (a summary: each fix and each gap left is classified under its source here,
  and its review's corrections of test citations were to the item's own unlanded tests).
- gaps-fixes-3 (brief, Dec 3) → **none** (a plan). Its step 2 names three leftovers of turn.rs's
  mutation sample: 800.4i's "last turn" of a departed player, fixed here before the brief was
  written (`2886e0c`; the brief now says so); the older 800.4m test with the digital-only Hag of
  Inner Weakness (a test's card, no rules difference); and Grand Melee (under docs/MUTATION.md,
  below).
- if-you-do-replaced-action: "Each player who does" after a move a replacement effect sent
  elsewhere counts no player, where CR 118.12 counts the player who started the action (judge
  audit 2's cr-09), and the register conflict with `reflexive-trigger-per-specified-token` →
  **gaps** (an item of its own, held for the user's decision; in engine-gaps.md, "Found by
  judge-audit-2"); its note on docs/MUTATION.md's L5 → the same.
- loop-watch-determinism: the fix → **fixed** (the item); `mandatory-loop-detection`'s extension →
  **cited**. "Remaining gaps": object ids inside effects and mana, so a loop whose source changes
  zones each time around never repeats and runs to the action limit (CR 400.7), and abilities
  gained anew get new links (607.5, which the entry discloses) → **gaps** (gaps-fixes-2 keyed the
  continuous effects by object, `78cc78a`; the ids inside an effect's modifications and in mana and
  the fresh links are on gaps-fixes-3's brief, step 4); the command zone, the monarch and the
  initiative left out of the fingerprint, so a loop that changes only them looks repeated →
  **fixed** by gaps-fixes-2 (`78cc78a`); the properties' sets ordered by raw id → **none** (tooling;
  ordered since gaps-fixes-2, `53d8f6a`).
- mutation-2: its three progress bullets → as docs/MUTATION.md, below.
- ruling-conflicts-14: conclusion C → **cited** `processes-of-several-players-one-after-another`
  (provisional, for the user); the skeptic's two "each player" rulings performed one player at a
  time: Rootweaver Druid's, which the engine follows (`Effect::InTurnOrder`) → **cited** (the
  entry's Why discloses it) and now pinned (`interp!` added to
  `rootweaver_druid_each_opponent_splits_the_lands_they_find`, which asserts the order), and Círdan
  the Shipwright's, which the engine doesn't follow (its players' permanents enter at once, 608.2e)
  → **cited** (the entry's Why) and now pinned by a new test (`tests/cards/register_sweep_3.rs`: P1's
  Soul Warden sees P0's Grizzly Bears enter with it; the ruling stays in docs/RULING_DISCREPANCIES.md,
  "Not yet investigated"); Krenko's Buzzcrusher's per-object search performed at once (one
  `Effect::Search`) → **cited** (the entry's Affects names it; gaps-fixes-2 changed it to one land's
  process after another and reverted that, `fc5cf6c`, `9f3d298`, because the user's decided
  `choices-for-each-player-made-in-turn` names the card and pins one search, which the engine
  follows: the two entries conflict for this card, held for the user, engine-gaps.md, "Left for
  gaps-fixes-3", 7); the test error (the active player cast every
  Divergent Transformations test) → **fixed** (the item); sources it couldn't reach → **none**.
- MANUAL.texts.tsv → **none** (the generated list of hand-written texts and reasons).

### docs/agents/reports

- judge-audit-2.md: cr-09 → **gaps** (if-you-do-replaced-action, above); Magnetic Web's block
  requirement → **fixed** (the item; `rule-modifying-requirement-follows-its-description`); m-135,
  Titania's Song's continuing effect → **cited** `static-effect-continuing-after-its-source-leaves-keeps-its-objects`
  (provisional); the Song with a later March of the Machines → **fixed** (the item); m-140 →
  **cited** `changed-x-on-the-stack-counts-in-mana-value` (provisional); rulings-03, Shadow of the
  Second Sun in the first turn → **cited** `first-turn-skips-one-draw-step` (the user's); m-127, The
  Book of Vile Darkness → **none** (its Oracle text settles it, "all triggered abilities of the
  exiled cards"); the test-quality notes → **fixed** (the item); the loop watch's determinism
  failure → **fixed** (loop-watch-determinism); the recommended third pass over the 231 unaudited
  tests, and the limits → **none** (audit planning).
- judge-audit-2.json → **none** beyond the report: its four partly settled answers (m-127, m-135,
  m-140, rulings-03) and five medium-confidence answers are the report's.
- judge-audit-2.sample.py → **none** (tooling).

### docs/MUTATION.md

- mana.rs (fresh sample): `588:34` → **fixed** (the run: Gilded Lotus's one-color constraint under
  spend-as-though rules); the review's problem in the fix (mana spent as though another type where
  it needn't be) and the hybrid bug (Toluz, Clever Conductor) → **fixed**; `automatic-mana-payment`
  extended ("mana is spent as though it were another type only where it has to be") → **cited**
  (decided policy); `354:30` and `223:56` → **none** (equivalent: no caller, braces trimmed); `156:13`
  and `159:20` → **none** ({∞}, {H*} and {½} only on Un-set cards legal in no format,
  docs/DEFERRED.md); "they would differ only for a type both spent only as colorless and spent as
  though it were a color, which no card makes" → Part 1, item 3 (registered
  `only-as-colorless-before-other-spend-permissions`, and the pool's payment fixed).
- sba.rs (fresh sample): `296:50` → **none** (equivalent by the code path); the attachment bug and
  the review's two problems in its fix → **fixed** (the run); its reading → **cited**
  `aura-equipment-legal-as-each-subtype` (provisional); "Also checked, no bug" → **none** (303.4d,
  704.5m–n and the rulings settle each); Show and Tell offering an Aura with nothing it could enchant
  → **fixed** by gaps-fixes-2 (`7a5f9a3`; its reading registered as `unenterable-aura-not-chosen`,
  provisional, which discloses Thieves' Auction's 2005 ruling read literally the other way).
- turn.rs (fresh sample): `503:30`, `943:51` and `1179:87` → **fixed** (tests; the last two
  hand-built for texts no card prints); C1–C3 and R1–R4 → **fixed** (the run); its reading →
  **cited** `departed-players-next-turn` (provisional); "None is a judgment call" → **none** (500.7,
  800.4c, 800.4k, 800.4m, 514.3a, 805.4 and 805.8 settle them); "Also checked, no bug" (a skipped
  untap step isn't one of the "next untap steps", 614.10; 702.26f; 723.3; an extra turn of the
  controller is their next turn, 500.7) → **none** (settled), but for the review's "Grand Melee's
  turns (807) take the same path as before but for the skip check" → **gaps** (gaps-fixes-3's
  brief, step 2, has it as a leftover: "a departed player's turns still found by seat", as R2 was
  for shared team turns). "Not pursued": 800.4i's "last turn" of a departed player found past their
  next turn → **fixed** here (commit `2886e0c`; Avenge, a verified card, kept costing {2} less for a
  player who attacked in their last turn and then left, for as long as the game kept that turn's
  events; gaps-fixes-3's brief, written later, lists it in its step 2 and now notes the fix); "this
  turn" delayed abilities and the cleanup step after 514.2 → **registered**
  `this-turn-delayed-triggers-end-with-until-end-of-turn-effects` (triggers-durations, provisional:
  Graceful Reprieve doesn't return a creature that dies in the cleanup step as Giant Growth ends;
  alternative: the ability lasts through the cleanup step; Stolen Uniform's ruling, the nearest,
  has it see the control effect end at 514.2, which both readings give).

### docs/agents/engine-gaps.md

- "Handed over by register-sweep-2" → **none** here (that item's own list, classified in its
  report; North Star since fixed by gaps-fixes-1, the rest on gaps-fixes-2's list, then partly
  fixed by it and partly carried to "Left for gaps-fixes-3").
- GI01–GI06 (verified cards) → **fixed** (gaps-inventory; GI06's leftover by gaps-fixes-1), the
  register changes they made → **cited** (`shuffle-into-owners-library-by-the-instructions-player`,
  `word-of-command-lands-chosen-before-the-card-is-played` (provisional), `entering-counters-one-event`,
  `entering-counter-modifiers-after-enters-with`); GI03's part and GI06's "Left" (the replacement
  effects' shuffler) → Part 1.
- GI07–GI12 → **fixed** (gaps-fixes-1), GI09's reading → **cited**
  `delayed-counters-for-damage-prevented-this-way` (provisional); GI08's "Still open" (Bestial
  Menace's three kinds of tokens, three creations) → **fixed** by gaps-fixes-2 (`705ab06`); GI10's
  "Not done" (Indominus Rex) → Part 1.
- GI13–GI23 → **gaps** (gaps-fixes-2 fixed GI20, `83d489d`, and GI17's counters, `0dd088e`; the
  rest are on gaps-fixes-3's brief, step 4, GI13 and GI15 after the triggers.rs half-2 mutation
  run), the readings they name → **cited** (`legend-rule-groups-shared-names-transitively`,
  `requirement-search-budget`, `simultaneous-entries-ordered-by-controller`,
  `entry-order-chosen-before-control-changes`).
- GI24–GI30 → **fixed** (marked there).
- "Not a fix for now", Invoke the Firemind → **cited** `x-announced-before-modes` (the user's,
  "Revisit later"); "Out of scope or not settable up" (Tenacious Pup, Clown Car's and Attempted
  Murder's infinite X, Drop Tower's Grand Marshal Macie, Lore Seeker's Agent of Acquisitions, Comet,
  Stellar Pup) → **none** (digital-only or docs/DEFERRED.md, or no supported card sets it up).
- G32's copy-ordering bullet, marked fixed by gaps-inventory → **fixed** (`tests/cr/r405_copies_order.rs`).
- "Left for gaps-fixes-1" and "Left for gaps-fixes-2" → **gaps** (the lists themselves: what
  gaps-fixes-2 fixed is marked in them and classified under its source here, the rest is in "Left
  for gaps-fixes-3").
- gaps-fixes-2's marks in "Left for gaps-fixes-2" (landed during this item): Indominus Rex (2) →
  Part 1; K'rrik's life no longer paying a {B} under a spend-as-any-type or spend-as-any-color
  permission (3; CR 609.4b) → **fixed** by gaps-fixes-2 (`7665c81`, and its review, `fde33e9`, on
  the path the item missed); several kinds of tokens (5) → GI08 above; the review's reading that
  Frost Fair Lure Fish's two "create"s in one sentence are two creations → **cited**
  `create-verbs-of-one-sentence-separate-instructions` (provisional; it also covers one "create"
  naming several kinds as one creation, which the user's `for-each-tokens-counters-life-one-event`
  says it extends by analogy); its "Not covered" (an instruction of several kinds compiled with
  another instruction in its sequence, a part that's attacking, attached or a copy, parts for
  different players, which stay separate creations) → **none** (no card in scope: a text scan finds
  such a part only on The Companion of the Wilds and Saga of Krark Losing His Thumb, legal in no
  format, docs/DEFERRED.md, and by the item's own text search none of the ~20 cards with several
  kinds in one instruction has the first shape).
- "Done by gaps-fixes-2" → each fix under its source here (Wonderscape Sage under
  compile-manual-grammar, the loop fingerprint and the properties' sets under
  loop-watch-determinism, the Squirrel-Whackers and Liesa under the yield rows, Show and Tell under
  docs/MUTATION.md, GI17 and GI20 above).
- "Left for gaps-fixes-3" (gaps-fixes-2, Dec 3): 1, 4, 5 and 7 → as above (Lifeline, the loop
  fingerprint's remaining ids, the latent ones, Krenko's Buzzcrusher); 2 and 3 → as the
  compile-manual-rule-statics row below; 6 → as the cleanup list; 8, a colored symbol under a
  spend-as-any-type permission for one spell becoming generic mana that delve, improvise and
  convoke pay (CR 609.4b, 702.66a, 702.51a; North Star and Treasure Cruise cast by delve alone) →
  **gaps** (gaps-fixes-3's brief, step 1).
- "Readings": the first six were register-sweep-2's; the last two → Part 1, items 1 and 2
  (registered; the section now says so).
- Cleanup → **none** (dead code, after the triggers.rs half-2 mutation run).

### docs/agents/yield.tsv (14 rows, Dec 2 and 3)

Every row's note was read; each row's item is above, and these passages are only in the rows:

- register-sweep-2 → **none** (that item's own summary).
- compile-manual-rule-statics: `single-source-lethal-damage-from-this-turns-damage` "now states its
  regeneration approximation" → **cited** (provisional, the approximation disclosed in its
  Decision); `rule-condition-source-left-battlefield` and
  `as-though-infect-checked-once-for-simultaneous-damage` (provisional),
  `next-adapt-effects-all-used-by-that-adapt` (decided) → **cited**; "Left": Island Sanctuary's and
  Personal Decoy's player-level "can't be attacked" → **none** (no in-scope card's behavior
  differs: Island Sanctuary's is compiled as "creatures without flying or islandwalk can't attack
  you", which allows and forbids the same attacks, and Personal Decoy is legal in no format;
  engine-gaps.md, "Left for gaps-fixes-3", 2); resolved rules rendering only for "you" → **none**
  (wording; "Left for gaps-fixes-3", 3); several Vedalken Squirrel-Whackers' exchanges in source
  order, not the order the rolling player chooses (CR 616.1) → **fixed** by gaps-fixes-2
  (`f6594c8`); Liesa's tax paid in life as one payment → **fixed** by gaps-fixes-2 (`655f19e`:
  Ashiok, Wicked Manipulator and Font of Agonies see each payment of 2 life; registered as
  `commander-tax-in-life-separate-payments`, provisional).
- compile-manual-casting-costs: the review's fixes (Mana Maze's colors as announced, Temporal
  Aperture ended by a shuffle, "the last card exiled with ~" taking tokens, Don't Blink judging
  creatures as they'd enter, the suspend cast pattern) → **fixed** (the item); its register entries,
  `would-enter-checks-the-permanent-as-it-would-exist` (decided),
  `minimum-total-cost-counts-symbols-before-the-ways-are-applied`,
  `tap-rather-than-pay-covers-any-mana-of-the-total-cost` and `exiled-this-way-yours-missing`
  (provisional) → **cited**; Haakon's Knight permission rendered through a 113.6 equivalence →
  **none** (wording); "Left": Illusionary Mask → **none** (above); keyword-cost casts taking suspend
  only → **none** (a compile scope: The Face of Boe's pattern takes "a spell with suspend", its one
  ruling cited; widening it is gaps-fixes-3's brief, step 3); the two exact-wording patterns → Part 1.
- gaps-fixes-1: `one-spell-spend-permission`'s disclosed limitation removed (North Star's
  Phyrexian symbols) and the event feed's order of cards put into one library position (CR 401.4)
  → **fixed** (the item); `shuffle-into-owners-library-by-the-instructions-player` and
  `for-each-tokens-counters-life-one-event` extended → **cited**; "Left" → **gaps** (engine-gaps.md's
  "Left for gaps-fixes-2": partly fixed by gaps-fixes-2, the rest in "Left for gaps-fixes-3").
- gaps-inventory: Uphill Battle's provisional deviation (a spell taken with Aethersnatch) dropped,
  the caster now exact → **fixed** (the item).
- loop-watch-determinism: "Not counted (property tooling)" → **none**.
- compile-manual-triggers-memory: Equinox's modes, Grip of Chaos's ability copies, Homura's return →
  **fixed** (the item).
- gaps-fixes-2 (landed during this item): its engine bugs, compiler fixes, register entries and
  "Left" → as engine-gaps.md above (each fix under its source, the two provisional entries of its
  review, `unenterable-aura-not-chosen` and `create-verbs-of-one-sentence-separate-instructions`,
  and the list left for gaps-fixes-3); "Not counted": the properties' id-ordered sets → as
  loop-watch-determinism's (tooling).

## Summary

**Counts** (one outcome per tag in Parts 1 and 2; a tag may cover several behaviors of one passage,
as "C1–C3 and R1–R4 → fixed" does): 5 registered (the four new entries, and the review's for Part 1,
item 6), 26 cited, 31 fixed (3 here: CR 702.29c, CR 800.4i and the pool's payment under Celestial
Dawn; 28 by the items themselves or by later items, 7 of them by gaps-fixes-2, which landed during
this item), 10 already on a fix list (gaps), 39 not a difference; 111 outcomes. The register had 245
entries (31 provisional) at this item's base; compile-manual-triggers-memory added 4 (2
provisional), gaps-fixes-2 4 (all provisional) and this item 5 (all provisional): 258 entries (42
provisional).

**New register entries** (all provisional, each the engine's existing behavior; in full below):

- `shuffle-instead-shuffled-by-the-owner` (zones-objects): a stolen Darksteel Colossus's
  "reveal ~ and shuffle it into its owner's library instead" is shuffled in by its owner and
  revealed by its controller; the alternative has the effect's controller shuffle the owner's
  library (no "shuffles their library" trigger).
- `entering-counter-addition-goes-to-the-controllers-part` (replacement-prevention): Hardened
  Scales' one more counter goes to the controller's part of a tribute creature's counters; with P1's
  Vorinclex doubling the tribute part that's 4 counters, where the controller choosing the part
  could have 5.
- `only-as-colorless-before-other-spend-permissions` (stack-casting-costs): Celestial Dawn's "other
  mana only as though colorless" applies first: Quicksilver Elemental's permission for blue mana no
  longer reaches it, Mycosynth Lattice's for any mana does; the alternatives are 609.4a (both apply)
  and 101.2 (Celestial Dawn's restriction wins over both).
- `this-turn-delayed-triggers-end-with-until-end-of-turn-effects` (triggers-durations): Graceful
  Reprieve's "When target creature dies this turn" doesn't see a death in the cleanup step after
  514.2; the alternative lasts through the cleanup step.
- `modified-event-caused-only-by-a-resolving-spell-or-ability` (triggers-durations; the review's):
  only a spell or ability resolving as an event happens causes it, a replacement effect's modified
  event included; a cost, a state-based action and the replacement effect's own ability cause
  nothing. Darksteel Colossus sacrificed to Ashnod's Altar or dying with toughness 0, and Lich's
  Mirror replacing a loss for 0 life, are shuffled in with no Psychogenic Probe or Widespread Panic
  trigger; Kalitas's exile of a creature dying with toughness 0 gives Hero of Bretagard no counter.
  The alternatives: (A) a cost causes what paying it does (Firesong and Sunspeaker's ruling; Probe
  triggers after Ashnod's Altar), (B) the replacement effect's own ability causes it (609.1, Cosi's
  Trickster's ruling; every case above triggers).

Another, `enters-with-one-hexproof-counter-for-any-hexproof-ability` (Indominus Rex, Alpha's one
hexproof counter for any hexproof variant), was registered while gaps-fixes-2 hadn't landed and
dropped when it did: gaps-fixes-2 changed the engine to a counter of each variant and registered
that as `keyword-counter-of-each-variant` (Part 1, item 4).

**Judgment calls this item made**: the five entries (each registers what the engine does; none
changes behavior), the scope boundary (passages written by Dec 3 04:48 UTC, the landings of
compile-manual-triggers-memory and gaps-fixes-2 included), calling the two exact-wording patterns a
compile scope rather than a reading, and dropping its Indominus Rex entry for gaps-fixes-2's. The
review's: registering Part 1, item 6 rather than fixing it (it first read it as settled by 609.1 and
changed the engine, then found Felidar Umbra's ruling and reverted; "Review" below).

**Fixed here** (3, each with a regression test that fails with the fix reverted, checked in one
build for the last two):

- commit `61f6753`, CR 702.29c (latent): Abandoned Sarcophagus's "it wasn't cycled" counted a
  discard for any ability of the card; now only for its own cycling ability
  (`kw/cycled_event.rs`; `tests/cards/m_abandoned_sarcophagus.rs`,
  `a_card_discarded_to_pay_another_of_its_own_abilities_wasnt_cycled`).
- commit `2886e0c`, CR 800.4i (Avenge, verified): a departed player's "last turn" was found after
  their next turn would have begun (`DepartedPlayer::next_turn_would_have_begun`,
  `history_query::last_turn_findable`; `tests/cr/register_sweep_3.rs`,
  `a_departed_players_last_turn_can_be_found_only_until_their_next_turn_would_have_begun`). The
  brief of gaps-fixes-3, written after it, has it in its step 2; the brief now notes the fix.
- commit `2886e0c` (latent): the payment from the mana pool let a permission for the mana's own type
  reach mana spent only as though it were colorless, unlike the planner (`mana::matches_color`;
  `the_pool_payment_reads_mana_spent_only_as_colorless_as_the_planner_does`).

**Handed over**: nothing new to gaps-fixes-3: every other plain bug the passages name is on a list
already (gaps-fixes-3's brief and engine-gaps.md's "Left for gaps-fixes-3", item
`if-you-do-replaced-action`, compile-manual-triggers-memory-2; engine-gaps.md's "Handed over by
register-sweep-3" lists them). The one reading noticed outside the swept passages, while pinning
the shuffler entry (Psychogenic Probe and a replacement effect's shuffle), which the implementer
left there for the next register sweep, is registered by the review (Part 1, item 6); the section
now says so.

**Tests added**: `tests/cr/register_sweep_3.rs` (5: Celestial Dawn with Quicksilver Elemental and
Mycosynth Lattice, the pool's payment, Graceful Reprieve in the cleanup step, Hardened Scales with
tribute and Vorinclex, Avenge and a departed player), `tests/cards/register_sweep_3.rs` (2: the
stolen Darksteel Colossus, Círdan the Shipwright's players at once),
`tests/cards/m_abandoned_sarcophagus.rs` (1: the custom card with cycling and another discard
ability); `interp!("processes-of-several-players-one-after-another")` added to
`rootweaver_druid_each_opponent_splits_the_lands_they_find`. Each new entry's test passes on the
engine as it is and asserts against its alternative (Cosi's Trickster's counter, 3 counters with
Hardened Scales applied first, the Mox's {U} refused, the Bears in the graveyard); the two tests
pinning a cited reading's disclosed exceptions assert them (P1's life 21: Círdan's players at once;
P1 splitting its lands before P2 decides: Rootweaver Druid's opponents in turn). The review added
`a_replacement_effects_modified_event_is_caused_by_a_spell_or_ability_only_if_one_is_resolving`
(`tests/cards/register_sweep_3.rs`, pinning the fifth entry) and extended none of the others.

**Remaining**: Krenko's Buzzcrusher, where two entries conflict, and the provisional entries (45
after merging compile-manual-combat) and the deviations await the user. Five entries added since register-sweep-2's Part 2 name no
decider (docs/DECISIONS.md, "Naming no decider": `power-value-capped`,
`ability-damage-cant-be-prevented-while-it-resolves`, `state-trigger-for-each-object`,
`with-this-ability-is-this-objects-ability`, `shuffle-into-owners-library-by-the-instructions-player`),
for the next sweep (this item's brief has no deciders part).

**Checks**: see "Checks" below.

## Checks

Dec 3, in this worktree (branch wip/register-sweep-3, origin merged at `c4f7b72`: gaps-fixes-2 and
the brief of gaps-fixes-3 included), on the merged code:

- `cargo fmt --all -- --check`: clean; the touched test files (auto-included, which `cargo fmt`
  doesn't reach) checked with `rustfmt --edition 2021 --check`.
- `cargo build --workspace --all-targets`: no warnings.
- `cargo test --workspace`: passes. mtg-engine: cards 6,789, cr 3,189, rulings 22,061, keywords
  1,679, actions 259, properties 26, smoke 10, unit 162; mtg-api, mtg-data (the register's and the
  discrepancy log's checks), mtg-sim and mtg-tools.
- `mtg-tools interpretations --check`: 257 entries (41 provisional), 0 problems;
  docs/INTERPRETATIONS.md and docs/DECISIONS.md current.
- `mtg-tools rulings-coverage --check`: `rulings: texts=33955 cited=31884 exempt=200 open=7
  deferred=1864 excluded=45` (the new tests cite texts already cited).
- `mtg-tools manual-check`: 56 hand-written abilities, 0 problems.
- Each new entry's quotes checked by script against data/ (again after the merge): every CR quote
  a substring of its rule, and every ruling of every card an entry names present verbatim with its
  date (17, 13, 27 and 5 rulings).
- Deliberate breaks (two builds, before the merge): with the 800.4i fix, the pool payment's fix and
  the cleanup step's removal of "this turn" delayed abilities each reverted, their three tests
  fail; with `kw/cycled_event.rs` as before, the Abandoned Sarcophagus test fails (the custom card
  goes to the graveyard).

## Review (Dec 3)

What the review checked: the scope (`7374482` is the last first-parent commit before Dec 2 18:00,
at Nov 22 05:45, `ef540ad` at 18:01 the next; `git diff --stat 7374482` on the five sources lists the
22 files the report names); every new entry's CR quotes and every ruling of every card it names, by
script against data/ (all verbatim, with their dates: 17, 13, 27 and 5 rulings, and 71 for the
review's entry); whether a rule, a ruling or a standing policy settles any of them; every new and
changed test's citations; the three engine fixes against the CR text, and their tests by reverting
them; the report's counts (its 110 bold tags match its parts: 4, 26, 31, 10, 39); and a sample of
the "none" and "cited" outcomes against their passages:

- compile-manual-grammar, "defending player" in a continuous effect on an attacking creature
  (Snowblind) → none: CR 508.5 ("... or a spell or ability refers to both an attacking creature and a
  defending player, then unless otherwise specified, the defending player it’s referring to is the
  player that creature is attacking ...") settles it, and `Game::defending_player_for` reads the
  affected creature's. Holds.
- compile-manual-triggers-memory, Psychic Battle's own target changes reporting nothing → cited
  `choosing-targets-includes-changing-them`: the quiet changes skip only the "targets changed" report
  (`kw/put_onto_stack.rs`, `report_new_targets`); `target_rules::change_targets_among` emits
  `Event::BecameTarget` either way, so "becomes the target" abilities still see them. Holds.
- compile-manual-triggers-memory, Lodestone Bauble's default player → cited
  `player-chosen-before-targets` (decided; its Decision states the default; two tests in
  `tests/cards/m_lodestone_bauble.rs`). Holds.
- compile-manual-rule-statics, Island Sanctuary's "you can't be attacked except by creatures with
  flying and/or islandwalk" compiled as "creatures without flying or islandwalk can't attack you" →
  none: the same attacks are allowed (neither covers planeswalkers or battles). Holds.
- judge-audit-2, m-127 → none: The Book of Vile Darkness's Oracle text gives Vecna "all triggered
  abilities of the exiled cards", the Book's own included; its ruling "In the vast majority of
  cases, Vecna will gain the triggered ability printed on Hand of Vecna and the two triggered
  abilities printed on Eye of Vecna." names the usual cards' abilities, and the test asserts four.
  Holds (the audit's adjudication).
- docs/MUTATION.md, sba.rs "Also checked, no bug" and turn.rs "None is a judgment call" → none: the
  rules they name (303.4d, 704.5m–n; 500.7, 800.4c/k/m, 514.3a) settle them; turn.rs's "Not pursued"
  are the two this item took up (800.4i fixed, the cleanup step registered). Hold.
- docs/MUTATION.md, mana.rs `156:13` and `159:20` → none: {∞}, {H*} and {½} appear only on cards
  legal in no format (docs/DEFERRED.md). Holds.
- compile-manual-casting-costs, the two exact-wording patterns → none: a scan of the data finds
  "while you're searching your library" and "while an opponent is searching" only on Opposition
  Agent, Panglacial Wurm and Infernal Spawn of Infernal Spawn of Evil (legal in no format). Holds.
- engine-gaps.md, "Out of scope or not settable up" → none: Tenacious Pup (which the passage calls
  digital-only: it's a Mystery Booster 2 playtest card) and Grand Marshal Macie are legal in no
  format, Agent of Acquisitions is in docs/DEFERRED.md, and no game sets up Clown Car's or Attempted
  Murder's infinite X. Holds.
- compile-manual-triggers-memory, Lagrella, the Magpie's "this way" → gaps: listed, with a plan, in
  the item file's "Gaps in the compiled cards" for compile-manual-triggers-memory-2. Holds.
- Every cited entry (26) exists and is pinned by at least one `interp!` test (by script), and the
  14 commits named as gaps-fixes-2's fixes exist with matching subjects.

Found and changed (commit `f7ab266`):

1. **Part 1, item 6, left for the next sweep, is registered here** (the coordinator's point: every
   reading registered or fixed): `modified-event-caused-only-by-a-resolving-spell-or-ability`
   (triggers-durations, provisional), pinned by
   `a_replacement_effects_modified_event_is_caused_by_a_spell_or_ability_only_if_one_is_resolving`.
   The review first read it as settled: CR 609.1 ("Static abilities may create one or more continuous
   effects."), 603.7f (a static ability's replacement effect "causes" a delayed triggered ability,
   whose source is the object with that ability) and Cosi's Trickster's ruling ("instructed to do so
   by a spell or ability that specifically contains the word “shuffle” in its text") make Darksteel
   Colossus's own ability cause its shuffle. It changed the engine so (a shuffle event carrying the
   replacement effect's controller: Psychogenic Probe dealt 2 damage after Ashnod's Altar, after
   toughness 0 and after Lich's Mirror, and the three tests written for it failed without the
   change). Then it found Felidar Umbra's ruling (2024-06-07), which the engine already follows for
   destruction (`tests/rulings/gap_event_causes.rs`, on Penumbra Umbra's copy): "Umbra armor doesn't
   destroy the Aura; rather, it changes the effects of the spell or ability. On the other hand, if a
   spell or ability deals lethal damage to a creature enchanted with an Aura that has umbra armor,
   the game rules regarding lethal damage cause the Aura to be destroyed, not that spell or ability."
   Read generally, it is the engine's reading: a replacement effect's own ability doesn't cause its
   modified event. And on costs Firesong and Sunspeaker's ruling (2018-04-27: "A spell causes you to
   gain life if its cost or effect instructs you to gain life or if an instruction in its cost or
   effect is modified by a replacement effect and the modified event includes you gaining life.")
   and Guerrilla Tactics' and Psychic Purge's (2004-10-04: "Discarding as a cost to cast a spell will
   not trigger the ability. Only discarding as an effect will trigger the ability.") disagree. So it
   is a reading with three answers, not a plain bug: the change was reverted before it was committed,
   and the entry registers the engine's behavior with both alternatives, (A) a cost causes what paying
   it does, (B) the replacement effect's own ability causes it. Its test fails under either: 20 life
   after Ashnod's Altar (18 under both), after toughness 0 and after Lich's Mirror (18 under (B)), no
   Widespread Panic trigger for P0's Glimpse the Unthinkable milling P1's Colossus (one under (B)),
   and Hero of Bretagard's counter from Kalitas, Traitor of Ghet's exile only when P0's Murder
   destroyed the creature (also for toughness 0 under (B)); Cosi's Trickster, which asks no cause,
   triggers throughout. The same condition (`CAUSED_BY_YOURS`) makes Kalitas's or Rest in Peace's
   exile with Hero of Bretagard and Ranar the Ever-Watchful part of the entry, a commoner case than
   Psychogenic Probe's. `shuffle-instead-shuffled-by-the-owner`'s Affects and engine-gaps.md's
   hand-over now point to it. Every ruling of its 22 cards is quoted (Lich's Mirror's eighteen, Felidar
   Umbra's twelve and Firesong and Sunspeaker's eight included); none of Psychogenic Probe, Widespread
   Panic, the five cards that shuffle themselves in, Lich's Mirror, Kalitas, Rest in Peace, Hero of
   Bretagard, Ranar or Sacred Ground says which reading holds.
2. **`entering-counter-addition-goes-to-the-controllers-part`'s alternatives**: (B) "The other
   player's part" had no basis in a rule or ruling, and (C) (the parts added up first) was excluded
   by the rulings the entry itself quotes. The alternative is the controller choosing the part, 616.1
   (5 counters in the example); (C) is now a note that it isn't open.
3. **Deciders**: the four entries' Decision lines say the review accepted them.

Considered and left:

- `only-as-colorless-before-other-spend-permissions`: whether 101.2 with Celestial Dawn's 2006
  rulings ("any colored mana may be spent only on the colorless part of costs") and Mycosynth
  Lattice's ("it doesn’t remove restrictions on the mana") settle (B): none addresses another
  permission, Lattice's example is a restriction of the mana itself (106.6) where Celestial Dawn's
  is on the player's spending, and 609.4a's second sentence supports the engine's reading. Left
  provisional; the entry says the rulings lean to (B). Its first test's Celestial Dawn citation
  ("Mana produced by spells you control and nonland permanents you control isn't affected by
  Celestial Dawn.") is exercised (Mox Sapphire's mana stays blue: were it white, it would pay {R}
  without Mycosynth Lattice).
- `this-turn-delayed-triggers-end-with-until-end-of-turn-effects`: Ogre Geargrabber's ruling
  (2011-01-01: the control effect "ends during the cleanup step ... this causes the delayed
  triggered ability to trigger") is about an event of 514.2 itself, which both readings give, as
  Stolen Uniform's is; Runed Terror's (2024-11-08) and Y'shtola Rhul's (2025-06-06) are about
  effects, not delayed triggered abilities. Left provisional.
- `shuffle-instead-shuffled-by-the-owner`: no rule says who performs a static ability's modified
  event (608.2c is about resolving spells and abilities; 614 and 616 name only who chooses), and
  109.5's "you" of a static ability (its object's controller) supports (A), which the entry gives.
  Left provisional.
- `entering-counter-addition-goes-to-the-controllers-part`: Hardened Scales' and Vorinclex's
  rulings give the controller the order of the effects, not the part. Left provisional.
- The standing policies decide none of the five: no "an opponent chooses" (tribute's opponent is
  chosen by the creature's controller, 702.104a), no battle, no pre-Dominaria "a player" ruling, no
  ruling contradicting Oracle text.
- The fixes: CR 702.29c ("When you cycle this card" means "When you discard this card to pay an
  activation cost of a cycling ability."; the innermost ability being activated is the card's own
  ability named "Cycling", typecycling included, 702.29f), CR 800.4i (the flag is set where every
  other "would have begun" consequence of 800.4m is, normal, extra and team turns alike) and the
  pool's payment (`mana::matches_color` now widens as `mana_abilities::solve_payment` does) are
  correct.
- Test citations: each `cr!`/`ruling!` of the new and changed tests is exercised; 701.24a in the
  stolen-Colossus test is about randomizing, which the test doesn't assert, but it cites the shuffle
  the test turns on, as other shuffle tests do. The rustfmt-only changes in
  `tests/cards/cards6_per_player_results.rs` (the whole file formatted) were left.
- compile-manual-combat landed during the review (merged at `65281f6`, with its own register
  entries): its passages, written after this item's scope ended (Dec 3 04:48 UTC), are for the next
  sweep.

**Review checks** (Dec 3): one build with the four behaviors reverted at once (`kw/cycled_event.rs`'s
old condition, `mana::matches_color`'s old body, `history_query`'s `players_last_turn`, `turn.rs`'s
cleanup removal of "this turn" delayed triggers): the Abandoned Sarcophagus, 800.4i, pool-payment and
Graceful Reprieve tests fail, the others pass; restored. On the review's commit:
`tests/cards` (6,790) and `cargo test -p mtg-data` pass; `mtg-tools interpretations --check` (258
entries, 42 provisional, 0 problems; 263 and 45 after merging compile-manual-combat);
`rulings-coverage --check` (`texts=33955 cited=31884 exempt=200 open=7`, unchanged, also after the
merge); `manual-check` (56 hand-written abilities, 0 problems; 38 after the merge, compile-manual-combat
having compiled 18); `rustfmt --check` on the changed test file. The workspace build and
`cargo test --workspace` are run by scripts/land.sh at landing.

**Yield row**: units: 111 passage outcomes (the 5 known readings and the sweep) and, in the review,
133 rulings checked by script, 13 outcomes sampled, 1 engine change tried and reverted, 1 new test,
4 deliberate breaks in 1 build; engine bugs 3 (CR 800.4i on a verified card; CR 702.29c and the pool
payment, latent); compiler fixes 0; test errors 0.

## The new entries, in full (copied from the register)

All five are provisional, for the user. Each quotes its CR rules verbatim and every ruling of the
cards it involves, with dates (from data/: CR effective 2026-09-25, Scryfall rulings of
2026-09-24), and gives the alternatives. The fifth is the review's.

(`docs/interpretations/zones-objects.md`)

### shuffle-instead-shuffled-by-the-owner: A replacement effect's "reveal ~ and shuffle it into its owner's library instead" is shuffled in by the card's owner, and revealed by the player it's moving away from
- Kind: interpretation
- Status: provisional
- Rules: 614.1a "Effects that use the word “instead” are replacement effects. Most replacement effects use the word “instead” to indicate what events will be replaced with other events." / 614.6 "If an event is replaced, it never happens. A modified event occurs instead, which may in turn trigger abilities. Note that the modified event may contain instructions that can’t be carried out, in which case the impossible instruction is simply ignored." / 608.2c "The controller of the spell or ability follows its instructions in the order written. However, replacement effects may modify these actions. ..." / 109.5 "... For a static ability, this is the current controller of the object it’s on. ..." / 108.4a "If anything asks for the controller of a card that doesn’t have one (because it’s not a permanent or spell), use its owner instead." / 701.24a "To shuffle a library or a face-down pile of cards, randomize the cards within it so that no player knows their order." / Darksteel Colossus: "If Darksteel Colossus would be put into a graveyard from anywhere, reveal Darksteel Colossus and shuffle it into its owner's library instead." / Darksteel Colossus's ruling (2013-07-01): "Lethal damage, damage from a source with deathtouch, and effects that say "destroy" won't cause a creature with indestructible to be put into the graveyard. However, a creature with indestructible can be put into the graveyard for a number of reasons. The most likely reasons are if it's sacrificed or if its toughness is 0 or less. (In these cases, of course, Darksteel Colossus would be shuffled into its owner's library instead of being put into its owner's graveyard.)" / Blightsteel Colossus's rulings (2020-08-07): "Damage from a source with infect is damage in all respects. If the source with infect also has lifelink, damage dealt by that source also causes its controller to gain that much life. Damage from a source with infect can be prevented or redirected. Abilities that trigger on damage being dealt will trigger if a source with infect deals damage, if appropriate." "Damage that a creature with infect deals doesn't result in damage being marked on a creature or a player losing life. Instead, it results in that many -1/-1 counters being put on that creature or that many poison counters being given to that player. Damage dealt to planeswalkers still results in that planeswalker losing that many loyalty counters." "The -1/-1 counters remain on the creature indefinitely. They're not removed if the creature regenerates or the turn ends." "A player who has ten or more poison counters loses the game. This is a state-based action." / Progenitus's rulings (2009-02-01): ""Protection from everything" means the following: Progenitus can't be blocked, Progenitus can't be enchanted or equipped, Progenitus can't be the target of spells or abilities, and all damage that would be dealt to Progenitus is prevented." "Progenitus can still be affected by effects that don't target it or deal damage to it (such as Day of Judgment)." / Legacy Weapon has no rulings / Nexus of Fate's ruling (2018-07-13): "Nexus of Fate’s last ability applies if it would be put into a graveyard in any way, including while it’s resolving." / Cosi's Trickster: "Whenever an opponent shuffles their library, you may put a +1/+1 counter on this creature." / Cosi's Trickster's rulings (2009-10-01): "The cascade ability doesn’t cause a player to shuffle their library, even if that player revealed their entire library. The revealed cards are put on the bottom of their owner’s library in a random order, but they’re not “shuffled.”" "If an opponent’s library is empty or has just a single card in it when a spell or ability instructs that player to shuffle their library, Cosi’s Trickster’s ability will still trigger." "Cosi’s Trickster’s ability triggers when an opponent shuffles their library because that player was instructed to do so by a spell or ability that specifically contains the word “shuffle” in its text or (in the case of a keyword ability) in its rules." / Psychic Surgery: "Whenever an opponent shuffles their library, you may look at the top two cards of that library. You may exile one of those cards. Then put the rest on top of that library in any order." / Psychic Surgery's rulings (2011-06-01): "In most cases, Green Sun’s Zenith instructs you to shuffle your library twice. Although shuffling that library only once is an acceptable shortcut, Psychic Surgery’s ability will still trigger twice." "You look at the top two cards of that library as the triggered ability resolves. That happens after your opponent is done shuffling." "If your opponent’s library has one card in it and they are instructed to shuffle that library, Psychic Surgery will trigger. You may’ exile the one card in that library." / Psychogenic Probe: "Whenever a spell or ability causes a player to shuffle their library, this artifact deals 2 damage to that player." / Psychogenic Probe's ruling (2009-02-01): "This ability will trigger even if the player’s library is empty at the time they are supposed to shuffle it." / Widespread Panic: "Whenever a spell or ability causes its controller to shuffle their library, that player puts a card from their hand on top of their library." / Widespread Panic's ruling (2013-10-17): "Widespread Panic’s ability is put onto the stack after the library is shuffled." / Control Magic and Ashnod's Altar (the test's): Control Magic's ruling (2016-06-08): "Gaining control of a creature doesn't cause you to gain control of any Auras or Equipment attached to it."; Ashnod's Altar has no rulings.
- Question: Darksteel Colossus, Blightsteel Colossus, Progenitus, Legacy Weapon and Nexus of Fate replace a move to a graveyard with an instruction that names no player: "reveal [it] and shuffle it into its owner's library instead". When the card's controller isn't its owner (a Darksteel Colossus gained with Control Magic and then sacrificed, a Nexus of Fate another player controls when it's countered), who reveals it and who shuffles it into its owner's library? A "whenever [an opponent] shuffles their library" ability (Cosi's Trickster, Psychic Surgery, Psychogenic Probe, Widespread Panic) sees only a player shuffling their own library (`shuffle-into-owners-library-by-the-instructions-player`).
- Decision: Decided by the worker of item register-sweep-3 (Dec 3), accepted by its review, registering the engine's existing behavior. The card's owner shuffles it into their library, and the player it's moving away from reveals it (its controller on the battlefield or the stack, the player whose hand, library or graveyard it's in otherwise). The one exception is a spell's own move as it resolves, which its controller makes (as for an Omen spell, 720.3d): a Nexus of Fate resolving under another player's control is shuffled into its owner's library by that player (`shuffle-into-owners-library-by-the-instructions-player`). So P1's Darksteel Colossus, controlled by P0 through Control Magic and sacrificed by P0 to Ashnod's Altar, is revealed by P0 and shuffled into P1's library by P1: P0's Cosi's Trickster ("Whenever an opponent shuffles their library") gets its counter.
- Alternatives: (A) The replacement effect's controller performs the whole modified event: the controller of the card with the static ability (109.5; its owner when it has none, 108.4a), as `shuffle-into-owners-library-by-the-instructions-player` has the player who follows an instruction shuffle another player's library (608.2c's "The controller of the spell or ability follows its instructions"): P0 would reveal the stolen Colossus and shuffle it into P1's library, a shuffle of another player's library that no "shuffles their library" ability sees (Cosi's Trickster gets no counter); a card in a hand, library or graveyard and a resolving spell would be unchanged. (B) The owner performs the whole modified event, the reveal included, also for a resolving Nexus of Fate another player controls (the owner would shuffle it in, as the engine did before work item gaps-inventory, Dec 2, gave a resolving spell's own move to its controller).
- Why: No rule says who performs the modified event of a static ability's replacement effect (614.6), and none of these cards' rulings names a shuffler: Darksteel Colossus's says only that it "would be shuffled into its owner's library instead of being put into its owner's graveyard". 608.2c, the rule the decided `shuffle-into-owners-library-by-the-instructions-player` rests on, is about a resolving spell's or ability's instructions, and a static ability's replacement effect isn't followed by anyone; the card goes into its owner's library, and the owner shuffling it in, as for a shuffle into a library with no player named, keeps the shuffle with the library's player. (A), by analogy with 608.2c and 109.5, is as reasonable: a judge could have the player who controlled the Colossus shuffle the library, as the controller of Green Sun's Zenith does (its 2016-06-08 ruling). Found by work item gaps-inventory's review (Dec 2; docs/agents/engine-gaps.md, "Readings"); registered by work item register-sweep-3.
- Affects: Darksteel Colossus, Blightsteel Colossus, Progenitus, Legacy Weapon and Nexus of Fate put into a graveyard (sacrificed, destroyed, discarded, milled, countered) while another player controls them, with an ability that sees a player shuffle their library (Cosi's Trickster, Psychic Surgery; Psychogenic Probe and Widespread Panic only when a resolving spell or ability caused the move: the provisional `modified-event-caused-only-by-a-resolving-spell-or-ability`). Not a card in a hand, library or graveyard (no controller: its owner either way) or a resolving Nexus of Fate.
- Code: `crates/mtg-engine/src/replacement.rs` (`ReplacementAction::RevealAndMoveInstead`: who reveals), `crates/mtg-engine/src/actions.rs` (`shuffled_by`: the library's owner, or a resolving spell's controller).
- Tests: `tests/cards/register_sweep_3.rs` (`a_stolen_darksteel_colossus_is_shuffled_into_its_owners_library_by_its_owner`).

(`docs/interpretations/replacement-prevention.md`)

### entering-counter-addition-goes-to-the-controllers-part: When several players put counters of one kind on an entering permanent, "that many plus one" is added to the first part, its controller's
- Kind: interpretation
- Status: provisional
- Rules: 122.6a "If an object enters the battlefield with counters on it, the effect causing the object to be given counters may specify which player puts those counters on it. If the effect doesn’t specify a player, the object’s controller puts those counters on it." / 702.104a "Tribute is a static ability that functions as the creature with tribute is entering the battlefield. “Tribute N” means “As this creature enters, choose an opponent. That player may put an additional N +1/+1 counters on it as it enters.”" / 614.5 "A replacement effect doesn’t invoke itself repeatedly; it gets only one opportunity to affect an event or any modified events that may replace that event." / 616.1 "If two or more replacement and/or prevention effects are attempting to modify the way an event affects an object or player, the affected object’s controller (or its owner if it has no controller) or the affected player chooses one to apply, following the steps listed below. If two or more players have to make these choices at the same time, choices are made in APNAP order (see rule 101.4)." / 616.1e "Any of the applicable replacement and/or prevention effects may be chosen." / 616.1f "Once the chosen effect has been applied, this process is repeated (taking into account only replacement or prevention effects that would now be applicable) until there are no more left to apply." / Hardened Scales: "If one or more +1/+1 counters would be put on a creature you control, that many plus one +1/+1 counters are put on it instead." / Hardened Scales's rulings (2023-09-01): "Each additional Hardened Scales you control will increase the number of +1/+1 counters placed on a creature you control by one." "If a creature you control would enter the battlefield with a number of +1/+1 counters on it, it enters with that many plus one instead." "If two or more effects attempt to modify how many counters would be put on a creature you control, you choose the order to apply those effects, no matter who controls the sources of those effects." / Vorinclex, Monstrous Raider: "If you would put one or more counters on a permanent or player, put twice that many of each of those kinds of counters on that permanent or player instead. If an opponent would put one or more counters on a permanent or player, they put half that many of each of those kinds of counters on that permanent or player instead, rounded down." / Vorinclex, Monstrous Raider's rulings (2021-02-05): "If two or more effects attempt to modify how many counters would be put onto a permanent you control, you choose the order to apply those effects, no matter who controls the sources of those effects." "Unlike many similar effects, Vorinclex cares deeply about who is putting the counters on the permanent or player to determine which of its two last abilities applies." "If a permanent enters the battlefield with counters on it, the effect causing the permanent to be given counters may specify which player puts those counters on it. If the effect doesn’t specify a player, the object’s controller puts those counters on it." / Master Biomancer: "Each other creature you control enters with a number of additional +1/+1 counters on it equal to this creature's power and as a Mutant in addition to its other types." / Master Biomancer's ruling (2013-01-24): "To determine how many additional +1/+1 counters a creature enters with, use Master Biomancer's power as that creature is entering." / Fanatic of Xenagos: "Trample Tribute 1 (As this creature enters, an opponent of your choice may put a +1/+1 counter on it.) When this creature enters, if tribute wasn't paid, it gets +1/+1 and gains haste until end of turn." / Fanatic of Xenagos's rulings (2014-02-01): "The triggered ability will resolve even if the creature with tribute isn’t on the battlefield at that time." "If the triggered ability has a target, that target will not be known while the creature spell with tribute is on the stack." "If the opponent pays tribute, the creature will enter the battlefield with the specified number of +1/+1 counters on it. It won’t enter the battlefield and then have the +1/+1 counters placed on it." "Players can’t respond to the tribute decision before the creature enters the battlefield. That is, if the opponent doesn’t pay tribute, the triggered ability will trigger before any player has a chance to remove the creature." "The choice of whether to pay tribute is made as the creature with tribute is entering the battlefield. At that point, it’s too late to respond to the creature spell. For example, in a multiplayer game, opponents won’t know whether tribute will be paid or which opponent will be chosen to pay tribute or not when deciding whether to counter the creature spell."; (2017-04-18): "For effects that check which player put counters on the entering creature, the player chosen to pay tribute puts those counters on it, not the creature’s controller."
- Question: A creature with tribute whose tribute is paid enters with +1/+1 counters two players put: the opponent's (702.104a) and its controller's (an "enters with" effect such as Master Biomancer's). The engine replaces each player's part as its own counter event of the one entering event, so that the effects that depend on who puts the counters (Vorinclex, Monstrous Raider: halved for an opponent of its controller, doubled for its controller; Fanatic of Xenagos's 2017-04-18 ruling) see each part, and an effect that adds to the number ("that many plus one", Hardened Scales) applies once in all (614.5; `entering-counter-modifiers-after-enters-with`, `entering-counters-one-event`). To which part is the one more counter added?
- Decision: Decided by the worker of item register-sweep-3 (Dec 3), accepted by its review, registering the engine's existing behavior (work item gaps-inventory, Dec 2). To the first part proposed: the controller's counters if it puts any, otherwise the first other player's. The other parts are replaced without the effects that could apply to the first part and add a number (`Game::replace_later_entering_counters`). Within each part the controller orders the effects that apply (616.1; Hardened Scales' and Vorinclex's rulings). So with P1's Vorinclex, P0's Hardened Scales and Master Biomancer (power 2), and P1 paying tribute 1 for P0's Fanatic of Xenagos: P0's part is 2 halved, then one more (2), or 2 plus one, halved (1), and P1's part is 1 doubled (2): 4 or 3 counters.
- Alternatives: The controller chooses the part that gets the one more counter (616.1 has the affected object's controller choose how the replacement effects apply): in the example, P1's part, then doubled: 1 + 4 = 5 counters. (Applying the effects that modify the number to the whole entry once, the parts added up first, isn't open: Vorinclex's and Fanatic of Xenagos's rulings make who puts the counters matter, so each part is halved or doubled on its own.) With effects that add to or double every part alike (Doubling Season), every choice gives the same total; the part matters when an effect changes one player's part only (Vorinclex halving or doubling it), or when a player wants fewer counters.
- Why: 614.5 lets Hardened Scales modify the entering event once (gaps-inventory fixed it adding one to each part), but neither the CR nor any ruling of these cards says how an event whose parts different players put is modified once when the parts are modified differently; the first part is the one the engine proposes first. A reading inside the user's accepted deviation `entering-counter-modifiers-after-enters-with` (Nov 12; the parts and the one more counter were added to it by gaps-inventory on Dec 2, and its Decision records them), registered on its own so the user sees it: found by gaps-inventory (docs/agents/engine-gaps.md, "Readings"), registered by work item register-sweep-3.
- Affects: a tribute creature (CR 702.104a) entering with counters of its controller's too, with Hardened Scales (or another "that many plus one" effect) and Vorinclex, Monstrous Raider (or another effect that depends on who puts the counters), on either side.
- Code: `crates/mtg-engine/src/actions.rs` (`perform_move`: the parts, by kind and putter, the controller's first), `crates/mtg-engine/src/replacement.rs` (`Game::replace_later_entering_counters`).
- Tests: `tests/cr/register_sweep_3.rs` (`hardened_scales_adds_its_counter_to_the_controllers_part_when_vorinclex_doubles_the_tribute`).

(`docs/interpretations/stack-casting-costs.md`)

### only-as-colorless-before-other-spend-permissions: Mana that may be spent only as though it were colorless is colorless for the other permissions to spend mana as though it were another type
- Kind: interpretation
- Status: provisional
- Rules: 609.4 "Some effects state that a player may do something “as though” some condition were true or a creature can do something “as though” some condition were true. This applies only to the stated effect. For purposes of that effect, treat the game exactly as if the stated condition were true. For all other purposes, treat the game normally." / 609.4a "If two effects state that a player may (or a creature can) do the same thing “as though” different conditions were true, both conditions could apply. If one “as though” effect satisfies the requirements for another “as though” effect, then both effects will apply." with its example / 609.4b "If an effect allows a player to spend mana “as though it were mana of any [type or color],” this affects only how the player may pay a cost. It doesn’t change that cost, and it doesn’t change what mana was actually spent to pay that cost. The same is true for effects that say “mana of any type can be spent.”" / 101.2 "When a rule or effect allows or directs something to happen, and another effect states that it can’t happen, the “can’t” effect takes precedence." / Celestial Dawn: "You may spend white mana as though it were mana of any color. You may spend other mana only as though it were colorless mana." / Celestial Dawn's rulings (2004-10-04): "If you pay white mana to activate an ability that can only be activated by spending another color of mana, then any limitations on activating the ability (such as the number of times it can be activated each turn) still apply as if you spent the proper color." "The effect to turn all your non-land cards (including artifacts) white is the effect of a static ability. Thus, a color change on a permanent prior to Celestial Dawn entering the battlefield will be overridden by Celestial Dawn's effect." "You may use a different color mana than the color required for spells and abilities that require a specific color. If you do, and the spell or ability checks the actual color of the mana, it can tell the difference." "Celestial Dawn no longer changes mana symbols on cards." "Celestial Dawn does not change the type of lands which are not on the battlefield. Lands not on the battlefield are what they say they are." "Will not add or remove Snow Supertype from a land."; (2006-09-25): "Mana produced by spells you control and nonland permanents you control isn't affected by Celestial Dawn. Llanowar Elves will produce {G}, for example. However, any colored mana may be spent only on the colorless part of costs." "Land cards you own that aren't on the battlefield aren't changed to Plains." "If you have unspent nonwhite mana when Celestial Dawn enters, you still have that mana, but you can spend it only on the colorless part of costs." "If a permanent enters while Celestial Dawn is on the battlefield, and then Celestial Dawn leaves the battlefield, the permanent's color will revert to the colors in its mana cost." "If you use a text-changing effect such as Mind Bend on Celestial Dawn to change the word "Plains" to a different land type, your lands are all of that new land type, and they will produce mana of the appropriate color for that type."; (2017-09-29): "If a nonbasic land has an ability that causes it to enter the battlefield tapped, it will lose that ability before it applies. The same is also true of any other abilities that modify how a land enters the battlefield or apply "as" a land enters the battlefield, such as the first ability of Cavern of Souls." / Quicksilver Elemental: "You may spend blue mana as though it were mana of any color to pay the activation costs of this creature's abilities." / Quicksilver Elemental's rulings (2004-10-04): "If you make two copies of an ability that can be activated once a turn, you can activate each of them once a turn." "You can activate the ability more than once, collecting abilities from multiple creatures (or the same creature more than once)." "If you use this card to gain Wall of Deceit's ability to turn itself face down, you will not be able to turn this card face up because it will not have the Morph ability."; (2004-12-01): "Quicksilver Elemental can gain the activated abilities of any creature on the battlefield that you can target with its ability, even if you don't control that creature." "The granted abilities effectively use "this permanent," rather than "[that card's name]," so you treat the abilities as if they were printed on Quicksilver Elemental. For example, you treat an ability that says "Sacrifice a creature: Nantuko Husk gets +2/+2 until end of turn" as "Sacrifice a creature: Quicksilver Elemental gets +2/+2 until end of turn."" "Quicksilver Elemental gains only activated abilities. It doesn't gain keyword abilities (unless those keyword abilities are activated), triggered abilities, or static abilities." "Quicksilver Elemental has a rather tricky interaction with Leonin Bola. You can actually unattach your opponent's Bola as part of the cost of activating the Elemental-copied ability."; (2016-06-08): "Activated abilities contain a colon. They're generally written "[Cost]: [Effect]." Some keywords are activated abilities and will have colons in their reminder text." / Grell Philosopher: "Aberrant Tinkering — When this creature enters and at the beginning of your upkeep, each Horror you control gains all activated abilities of target artifact an opponent controls until end of turn. You may spend blue mana as though it were mana of any color to activate those abilities." / Grell Philosopher's rulings (2022-06-10): "Grell Philosopher causes Horrors to gain only activated abilities. They don't gain keyword abilities (unless those keyword abilities are activated), triggered abilities, or static abilities." "Activated abilities contain a colon. They're generally written “[Cost]: [Effect].” Some keywords are activated abilities and will have colons in their reminder text." "The granted abilities effectively use “this permanent” rather than “[that card's name],” so you treat the abilities as if they were printed on the creature that gained the ability. For example, say the artifact was Universal Solvent, which has the ability “{7}, {T}, Sacrifice Universal Solvent: Destroy target permanent.” If Grell Philosopher gained that ability, you'd treat it as though it said “{7}, {T}, Sacrifice Grell Philosopher: Destroy target permanent.”" / Mycosynth Lattice: "Players may spend mana as though it were mana of any color." / Mycosynth Lattice's rulings (2004-12-01): "The Lattice’s third ability lets players spend even colorless mana as though it had a color. However, it doesn’t remove restrictions on the mana. For example, Mycosynth Lattice doesn’t allow mana from Vedalken Engineer to be used to cast a nonartifact spell." "Mycosynth Lattice turns all permanents on the battlefield into artifacts. Spells on the stack and cards in other zones aren’t permanents, so those spells and cards don’t become artifacts." "Mycosynth Lattice’s second ability makes everything, in every zone of the game, colorless."; (2009-10-01): "The Lattice’s first ability causes Auras to become artifacts. Combined with March of the Machines from the Mirrodin set, this can then make those Auras become creatures. An Aura that’s also a creature can’t enchant anything. It’s unattached the next time state-based actions are checked, and then immediately put into its owner’s graveyard as a second state-based action." / Shivan Dragon, Mox Sapphire and Sol Ring (the test's) have no rulings.
- Question: Celestial Dawn's "You may spend other mana only as though it were colorless mana." meets a permission to spend mana as though it were mana of any color: Quicksilver Elemental's for blue mana and its own abilities' costs, Mycosynth Lattice's for any mana. With both, may blue mana pay the {R} of an ability Quicksilver Elemental gained? Are the two "as though" effects both usable (609.4a), or does Celestial Dawn's "only" restrict the other (101.2)?
- Decision: Decided by the worker of item register-sweep-3 (Dec 3), accepted by its review, registering the engine's existing behavior (the payment planner's) and making the pool's payment agree with it. Mana that may be spent only as though it were colorless is treated as colorless mana first, and the other permissions then apply to it as to colorless mana: one for mana of its own type ("blue mana", Quicksilver Elemental, Grell Philosopher) no longer reaches it, one for any mana (Mycosynth Lattice, Chromatic Orrery, Manascape Refractor, Oath of Nissa) does, since colorless mana is mana (Mycosynth Lattice's ruling: "even colorless mana"). So under Celestial Dawn, Mox Sapphire's blue mana can't pay the {R} of Shivan Dragon's ability on Quicksilver Elemental, and can with Mycosynth Lattice too. Until register-sweep-3 the payment from the mana pool (`mana::matches_color`) let a permission for the mana's own type reach it, but an activation is offered only when the planner (`mana_abilities::solve_payment`), which didn't, finds a payment, so no game reached the difference.
- Alternatives: (A) 609.4a: both "as though" effects are permissions the player may use, so blue mana may be spent as though it were any color for Quicksilver Elemental's abilities despite Celestial Dawn, and any mana under Mycosynth Lattice. (B) 101.2: Celestial Dawn's "only" says the other mana can't be spent as anything but colorless, which takes precedence over every permission, Mycosynth Lattice's included (Mycosynth Lattice's ruling: "it doesn’t remove restrictions on the mana", though its example is a restriction of the mana itself, 106.6). The engine's reading gives (B)'s answer for Quicksilver Elemental and (A)'s for Mycosynth Lattice.
- Why: 609.4 treats the game "exactly as if the stated condition were true" for that effect, and 609.4a's second sentence lets one "as though" effect satisfy another's requirements: once the mana is spent as though it were colorless, it satisfies a permission for mana (colorless mana is mana) but not one for blue mana. No ruling of these cards addresses two such effects together; Celestial Dawn's rulings ("any colored mana may be spent only on the colorless part of costs") and Mycosynth Lattice's ("doesn’t remove restrictions on the mana") lean toward (B), 609.4a's first sentence toward (A). Found by work item mutation-2's mana.rs review (Dec 2; docs/MUTATION.md, "mana.rs (fresh sample)", which said the pool's payment and the planner "would differ only for a type both spent only as colorless and spent as though it were a color, which no card makes": Celestial Dawn with Quicksilver Elemental makes it); registered by work item register-sweep-3.
- Affects: Celestial Dawn with Quicksilver Elemental or Grell Philosopher (blue mana as though any color); with a permission for any mana (Mycosynth Lattice, Chromatic Orrery, Manascape Refractor, Oath of Nissa, Agatha's Soul Cauldron, Opposition Agent's cards) it works as (A). The other "as though" rules (Sunglasses of Urza's and False Dawn's white mana, snow mana) aren't affected: white mana isn't Celestial Dawn's "other mana".
- Code: `crates/mtg-engine/src/mana_abilities.rs` (`solve_payment`: `colorless_only` types widened from colorless), `crates/mtg-engine/src/mana.rs` (`matches_color`).
- Tests: `tests/cr/register_sweep_3.rs` (`celestial_dawns_other_mana_is_colorless_for_a_permission_naming_its_type_not_for_one_naming_any_mana`, `the_pool_payment_reads_mana_spent_only_as_colorless_as_the_planner_does`).

(`docs/interpretations/triggers-durations.md`)

### this-turn-delayed-triggers-end-with-until-end-of-turn-effects: "This turn" delayed triggered abilities end in the cleanup step with the "until end of turn" effects, after the events of that moment
- Kind: interpretation
- Status: provisional
- Rules: 514.2 "Second, the following actions happen simultaneously: all damage marked on permanents (including phased-out permanents) is removed and all “until end of turn” and “this turn” effects end. This turn-based action doesn’t use the stack." / 514.3a "At this point, the game checks to see if any state-based actions would be performed and/or any triggered abilities are waiting to be put onto the stack (including those that trigger “at the beginning of the next cleanup step”). If so, those state-based actions are performed, then those triggered abilities are put on the stack, then the active player gets priority. Players may cast spells and activate abilities. Once the stack is empty and all players pass in succession, another cleanup step begins." / 603.7 "An effect may create a delayed triggered ability that can do something at a later time. ..." / 603.7b "A delayed triggered ability will trigger only once—the next time its trigger event occurs—unless it has a stated duration, such as “this turn.” If its trigger event occurs more than once simultaneously and the ability doesn’t have a stated duration, the controller of the delayed triggered ability chooses which event causes the ability to trigger." / Graceful Reprieve: "When target creature dies this turn, return that card to the battlefield under its owner's control." / Graceful Reprieve's rulings (2017-03-14): "Graceful Reprieve’s effect works only once. If the targeted creature leaves the battlefield and is then returned to the battlefield, it’s considered to be a new creature. If that new creature is put into a graveyard, it won’t come back a second time." "Graceful Reprieve can target a token creature, but since tokens cease to exist after they leave the battlefield, it won’t be returned to the battlefield." / Stolen Uniform: "Choose target creature you control and target Equipment. Gain control of that Equipment until end of turn. Attach it to the chosen creature. When you lose control of that Equipment this turn, if it's attached to a creature you control, unattach it." / Stolen Uniform's rulings (2025-06-06): "If the target creature is an illegal target, you'll still gain control of the target Equipment until end of turn, but you won't attach it to the chosen creature." "The reflexive triggered ability will trigger any time you lose control of that Equipment this turn, whether it's because the "until end of turn" duration ended or because someone else gained control of the Equipment with another effect." / Giant Growth and Grizzly Bears (the test's) have no rulings; Black Sun's Zenith's ruling (2011-06-01): "If this spell doesn't resolve, none of its effects occur. In particular, it will go to the graveyard rather than to its owner's library."
- Question: A delayed triggered ability with a stated duration of "this turn" (603.7b; "When target creature dies this turn, return that card to the battlefield", Graceful Reprieve) waits for its event. 514.2 ends "this turn" effects in the cleanup step, before 514.3a checks state-based actions there. Does the ability still trigger on an event of the cleanup step after 514.2, such as a creature dying because an "until end of turn" bonus ended?
- Decision: Decided by the worker of item register-sweep-3 (Dec 3), accepted by its review, registering the engine's existing behavior. No: as 514.2 ends the "until end of turn" effects, the engine checks the events of that moment for triggers (so a "this turn" delayed ability sees a control-changing effect end, as Stolen Uniform's ruling says) and then removes the "this turn" delayed triggered abilities of the turn. A creature that dies in the cleanup step's state-based actions (514.3a) doesn't trigger them: Grizzly Bears with two -1/-1 counters and Giant Growth, the target of Graceful Reprieve, die as Giant Growth ends and stay in the graveyard.
- Alternatives: The ability lasts until the turn ends, through every cleanup step (603.7b's "this turn" as a duration of the ability, which 514.2's "this turn" effects need not include): Graceful Reprieve would return the Bears, and its trigger would give priority in the cleanup step and another cleanup step after it (514.3a).
- Why: 514.2 ends "this turn" effects, and a delayed triggered ability is created by an effect with that duration (603.7); the events that happen as they end are seen (Stolen Uniform's ruling has the ability trigger when the "until end of turn" control effect ends). But a delayed triggered ability isn't itself called an effect, and its "this turn" can be read as lasting to the end of the turn, which the cleanup step is still part of; no rule or ruling covers an event after 514.2. Noted, not pursued, by the review of work item mutation-2's turn.rs fresh sample (Dec 3; docs/MUTATION.md: "whether a 'this turn' delayed triggered ability should see an event of the cleanup step after 514.2 (the engine ends them with the 'until end of turn' effects, as before this item)"); registered by work item register-sweep-3.
- Affects: "this turn" delayed triggered abilities (Graceful Reprieve, Fatal Fissure, Make Your Mark, Searing Blood, Kelsien, the Plague, Golden Guardian, and every "whenever ... this turn" delayed ability) whose event happens in the cleanup step after 514.2: a creature dying as an "until end of turn" bonus ends, an object an ending control effect exiles (800.4c), a trigger's result in a second cleanup step. Not events at 514.1 (discarding to hand size) or of 514.2 itself.
- Code: `crates/mtg-engine/src/turn.rs` (`cleanup_actions`: `flush_events`, then `delayed_triggers.retain`).
- Tests: `tests/cr/register_sweep_3.rs` (`a_this_turn_delayed_trigger_doesnt_see_a_creature_die_in_cleanup_once_its_pump_ends`).

(`docs/interpretations/triggers-durations.md`)

### modified-event-caused-only-by-a-resolving-spell-or-ability: An event is caused by a spell or ability only while one is resolving: a replacement effect's modified event keeps the cause of the event it replaced, and a cost, a state-based action or the replacement effect's own ability causes nothing
- Kind: interpretation
- Status: provisional
- Rules: 603.2 "Whenever a game event or game state matches a triggered ability’s trigger event, that ability automatically triggers. The ability doesn’t do anything at this point." / 609.1 "An effect is something that happens in the game as a result of a spell or ability. When a spell, activated ability, or triggered ability resolves, it may create one or more one-shot or continuous effects. Static abilities may create one or more continuous effects. Text itself is never an effect." / 614.1a "Effects that use the word “instead” are replacement effects. Most replacement effects use the word “instead” to indicate what events will be replaced with other events." / 614.6 "If an event is replaced, it never happens. A modified event occurs instead, which may in turn trigger abilities. Note that the modified event may contain instructions that can’t be carried out, in which case the impossible instruction is simply ignored." / 603.7f "If a static ability generates a replacement effect which causes a delayed triggered ability to be created, the source of that delayed triggered ability is the object with that static ability. The controller of that delayed triggered ability is the same as the controller of that object at the time the replacement effect was applied." / 118.1 "A cost is an action or payment necessary to take another action or to stop another action from taking place. To pay a cost, a player carries out the instructions specified by the spell, ability, or effect that contains that cost." / 704.1 "State-based actions are game actions that happen automatically whenever certain conditions (listed below) are met. State-based actions don’t use the stack." / Psychogenic Probe: "Whenever a spell or ability causes a player to shuffle their library, this artifact deals 2 damage to that player." / Psychogenic Probe's ruling (2009-02-01): "This ability will trigger even if the player’s library is empty at the time they are supposed to shuffle it." / Widespread Panic: "Whenever a spell or ability causes its controller to shuffle their library, that player puts a card from their hand on top of their library." / Widespread Panic's ruling (2013-10-17): "Widespread Panic’s ability is put onto the stack after the library is shuffled." / Darksteel Colossus: "If Darksteel Colossus would be put into a graveyard from anywhere, reveal Darksteel Colossus and shuffle it into its owner's library instead." / Darksteel Colossus's ruling (2013-07-01): "Lethal damage, damage from a source with deathtouch, and effects that say "destroy" won't cause a creature with indestructible to be put into the graveyard. However, a creature with indestructible can be put into the graveyard for a number of reasons. The most likely reasons are if it's sacrificed or if its toughness is 0 or less. (In these cases, of course, Darksteel Colossus would be shuffled into its owner's library instead of being put into its owner's graveyard.)" / Blightsteel Colossus: "If Blightsteel Colossus would be put into a graveyard from anywhere, reveal Blightsteel Colossus and shuffle it into its owner's library instead." / Blightsteel Colossus's rulings (2020-08-07): "Damage from a source with infect is damage in all respects. If the source with infect also has lifelink, damage dealt by that source also causes its controller to gain that much life. Damage from a source with infect can be prevented or redirected. Abilities that trigger on damage being dealt will trigger if a source with infect deals damage, if appropriate." "Damage that a creature with infect deals doesn't result in damage being marked on a creature or a player losing life. Instead, it results in that many -1/-1 counters being put on that creature or that many poison counters being given to that player. Damage dealt to planeswalkers still results in that planeswalker losing that many loyalty counters." "The -1/-1 counters remain on the creature indefinitely. They're not removed if the creature regenerates or the turn ends." "A player who has ten or more poison counters loses the game. This is a state-based action." / Progenitus: "If Progenitus would be put into a graveyard from anywhere, reveal Progenitus and shuffle it into its owner's library instead." / Progenitus's rulings (2009-02-01): ""Protection from everything" means the following: Progenitus can't be blocked, Progenitus can't be enchanted or equipped, Progenitus can't be the target of spells or abilities, and all damage that would be dealt to Progenitus is prevented." "Progenitus can still be affected by effects that don't target it or deal damage to it (such as Day of Judgment)." / Legacy Weapon: "If Legacy Weapon would be put into a graveyard from anywhere, reveal Legacy Weapon and shuffle it into its owner's library instead." (no rulings) / Nexus of Fate: "If Nexus of Fate would be put into a graveyard from anywhere, reveal Nexus of Fate and shuffle it into its owner's library instead." / Nexus of Fate's ruling (2018-07-13): "Nexus of Fate’s last ability applies if it would be put into a graveyard in any way, including while it’s resolving." / Lich's Mirror: "If you would lose the game, instead shuffle your hand, your graveyard, and all permanents you own into your library, then draw seven cards and your life total becomes 20." / Lich's Mirror's rulings (2008-10-01): "Lich's Mirror shuffles permanents you own into your library, regardless of who controls them." "As part of Lich's Mirror's effect, it typically shuffles itself into your library. If it does, that means that if you'd lose the game *again* immediately after its effect is finished, it can't help you a second time. This can occur in a few different ways. For example: -- You have ten or more poison counters. Lich's Mirror doesn't remove poison counters. If you'd lose the game this way, you'll do what Lich's Mirror says, then you'll lose the game the next time state-based actions are checked. -- Your life total is 0 or less and an effect says that you can't gain life. Since your life total can't be raised, it stays at whatever it is rather than becoming 20, and you'll lose the game the next time state-based actions are checked. -- The number of nontoken permanents you own plus the number of cards in your hand, graveyard, and library is less than seven. When you try to draw seven cards as part of Lich's Mirror's effect, you'll be unable to complete at least one of those draws and you'll lose the game the next time state-based actions are checked. -- You control *but don't own* a permanent such as Immortal Coil with a triggered ability that causes you to lose the game when a certain game state happens (also known as a "state trigger"), and the condition that causes the "lose the game" ability to trigger hasn't changed. If you owned the permanent, Lich's Mirror would shuffle it into your library. In this case, however, it remains on the battlefield and its ability will trigger again." "Lich's Mirror has no effect if a spell or ability (such as the one from Helix Pinnacle) states that a player "wins the game." If a player wins the game, the game ends immediately." "If, during a check of state-based actions, you'd lose the game at the same time a creature you own would be put into your graveyard (due to an Earthquake for 10 or combat damage dealt to both you and the creature, for example), that creature's controller has a choice to make. The state-based actions rule is trying to simultaneously (a) shuffle that creature card into your library (due to Lich's Mirror's replacement effect) and (b) put it into your graveyard. Only one of those things can happen. The creature's controller chooses which one. If the creature is put into your graveyard, it isn't shuffled into your library. Abilities that trigger when that creature is put into a graveyard will trigger only if that option is chosen." "Lich's Mirror shuffles tokens you own into your library, too. The tokens you own will leave play. However, there's no point to physically shuffling tokens into your library because you can't draw them as part of Lich's Mirror's effect and they'll cease to exist immediately afterwards." "For your life total to become 20, you actually gain or lose the necessary amount of life. Keep in mind that you may have a negative life total when this happens. For example, if your life total is -4 when you would lose the game, Lich's Mirror's effect will cause you to gain 24 life. Other cards that interact with life gain or life loss will interact with this effect accordingly." "Lich's Mirror doesn't affect spells on the stack, cards that have been exiled, or permanents you control but don't own. They'll stay where they are. Spells on the stack will then resolve as normal." "Lich's Mirror replaces the game-loss event if you would lose the game in the following ways: -- As a state-based action for having 0 or less life. -- As a state-based action for having tried to draw a card from an empty library since the last time state-based actions were checked. -- As a state-based action for having ten or more poison counters (though this isn't that helpful; see below). -- Because an ability (such as the one from Immortal Coil) states that you do so." "If all the players remaining in a game would lose simultaneously but one of them controls Lich's Mirror, that player does what Lich's Mirror says instead of losing, and everyone else loses. As a result, the controller of Lich's Mirror wins the game because all of their opponents have lost. (If Lich's Mirror weren't in the picture, then the game would be a draw.)" "Lich's Mirror has no effect if you concede the game. If you concede, you'll lose." "Although Lich's Mirror has you draw a hand of seven cards and sets your life total to 20, this isn't a game restart. You can't take a mulligan if you don't like your new hand of cards." "If you can't lose the game (for example, you control a Platinum Angel), Lich's Mirror won't do anything." "If a spell causes you to lose the game the next time state-based actions are checked (by dealing damage to you greater than your life total, for example), that spell will already be in the graveyard by the time Lich's Mirror's effect happens. If it's in your graveyard, it will be shuffled into your library." "If you control *but don't own* Lich's Mirror, Lich's Mirror itself will still be on the battlefield after its effect is finished. If you would lose the game again for any of the reasons above, Lich's Mirror has its effect again . . . and again . . . and again. An involuntary infinite loop will be created, and the game will end in a draw. (In the case of the triggered ability example given last in the list above, it's possible that a player could cause the loop to end while the ability is on the stack. None of the loops caused by state-based actions can be stopped at all.)" "Any abilities that trigger when the permanents leave the battlefield will be put on the stack after Lich's Mirror's entire effect has been applied." "If, during a check of state-based actions, you'd lose the game for multiple reasons (for example, if you were at 1 life and had one card in your library, then Night's Whisper caused you to draw two cards and lose 2 life), a single Lich's Mirror will replace all of them. You'll do what Lich's Mirror says just once."; (2009-10-01): "A token's owner is the player who created it."; (2010-06-15): "In a Two-Headed Giant game, if your team would lose the game and you control Lich's Mirror, your team won't lose. Instead, you'll do what Lich's Mirror says and your teammate won't do anything. This is true even if the reason your team would lose is because your teammate tried to draw a card with an empty library or was affected by an ability that said they lost the game. Your life total (which is the same as your team's life total) becomes 20. Your team's life total is adjusted by the amount of life you gain or lose as a result of this, which basically means your team's life total becomes 20." / Kalitas, Traitor of Ghet: "If a nontoken creature an opponent controls would die, instead exile that card and create a 2/2 black Zombie creature token." / Kalitas, Traitor of Ghet's rulings (2016-01-22): "Abilities that trigger whenever a creature an opponent controls dies won't trigger unless that creature is a token (see below)." "If a creature token an opponent controls dies, it goes to that player's graveyard as normal before ceasing to exist." "You can't sacrifice Kalitas to activate the last ability, even if it's somehow become a Zombie." "If Kalitas dies at the same time as creatures your opponents control, those creature cards will be exiled and you'll get that many Zombies." / Rest in Peace: "If a card or token would be put into a graveyard from anywhere, exile it instead." / Rest in Peace's rulings (2018-03-16): "While Rest in Peace is on the battlefield, abilities that trigger whenever a creature dies won't trigger because cards and tokens are never put into a player's graveyard." "If a card is discarded while Rest in Peace is on the battlefield, abilities that function when a card is discarded (such as madness) still work, even though that card never reaches a graveyard. In addition, spells or abilities that check the characteristics of a discarded card (such as Chandra Ablaze's first ability) can find that card in exile." "If Rest in Peace is destroyed by a spell, Rest in Peace will be exiled and then the spell will be put into its owner's graveyard." / Hero of Bretagard: "Whenever one or more cards are put into exile from your hand or a spell or ability you control exiles one or more permanents from the battlefield, put that many +1/+1 counters on this creature." / Hero of Bretagard's rulings (2021-06-18): "Neither the second nor the third ability of Hero of Bretagard refers to a specific kind of counter. Any counter that's on it will do." "Hero of Bretagard has recieved an update to its Oracle text. Specifically, its triggered ability doesn't care which player is exiling the cards and permanents. Cards put into exile from your hand for any reason, such as the foretell ability, cause the ability to trigger, and permanents exiled from the battlefield cause it to trigger if you controlled the spell or ability that exiled them." "Hero of Bretagard's triggered ability will trigger when a spell or ability you control exiles any permanent, including token permanents and permanents you don't control." "With ten or more counters on it, Hero of Bretagard will have flying and indestructible, and it will be an Angel and a God (and a Human and a Warrior, but those aren't as exciting)." / Ranar the Ever-Watchful: "Whenever one or more cards are put into exile from your hand or a spell or ability you control exiles one or more permanents from the battlefield, create a 1/1 white Spirit creature token with flying." / Ranar the Ever-Watchful's rulings (2021-06-18): ""The first card you foretell" refers to the first one you exile from your hand as part of the foretell special action. It doesn't refer to a foretold spell you cast from exile." "Ranar's triggered ability triggers only once for each time you exile cards from your hand or permanents from the battlefield, no matter how many objects were exiled at the same time." "Ranar's triggered ability will trigger when a spell or ability you control exiles any permanent, including token permanents and permanents you don't control." "Ranar has recieved an update to its Oracle text. Specifically, its triggered ability doesn't care which player is exiling cards and permanents. Cards put into exile from your hand for any reason, such as the foretell ability, cause the ability to trigger, and permanents exiled from the battlefield cause it to trigger if you controlled the spell or ability that exiled them." / Sacred Ground: "Whenever a spell or ability an opponent controls causes a land to be put into your graveyard from the battlefield, return that card to the battlefield." (no rulings) / Cosi's Trickster: "Whenever an opponent shuffles their library, you may put a +1/+1 counter on this creature." / Cosi's Trickster's rulings (2009-10-01): "The cascade ability doesn’t cause a player to shuffle their library, even if that player revealed their entire library. The revealed cards are put on the bottom of their owner’s library in a random order, but they’re not “shuffled.”" "If an opponent’s library is empty or has just a single card in it when a spell or ability instructs that player to shuffle their library, Cosi’s Trickster’s ability will still trigger." "Cosi’s Trickster’s ability triggers when an opponent shuffles their library because that player was instructed to do so by a spell or ability that specifically contains the word “shuffle” in its text or (in the case of a keyword ability) in its rules." / Felidar Umbra: "Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and destroy this Aura.)" / Felidar Umbra's rulings (2012-06-01): "If Felidar Umbra is enchanting a creature with first strike, you can activate its ability and attach it to a creature without first strike during the first combat damage step. Each of those creatures will have lifelink when dealing combat damage and you'll gain life accordingly." "It's not possible for Felidar Umbra to save two creatures that are being destroyed simultaneously."; (2024-06-07): "If a creature you control is enchanted with multiple Auras that have umbra armor, and the enchanted creature would be destroyed, one of those Auras is destroyed instead—but only one of them. You choose which one because you control the enchanted creature." "Umbra armor's effect is mandatory. If the enchanted creature would be destroyed, you must remove all damage from it (if it has any) and destroy the Aura that has umbra armor instead." "If a spell or ability would destroy both an Aura with umbra armor and the creature it's enchanting at the same time, umbra armor's effect will save the enchanted creature from being destroyed. Instead, the spell or ability will destroy the Aura in two different ways at the same time, but the result is the same as destroying it once." "Umbra armor's effect is applied no matter why the enchanted creature would be destroyed: because it's been dealt lethal damage, or because it's being affected by an effect that says to "destroy" it (such as Breathe Your Last). In either case, all damage is removed from the creature and the Aura is destroyed instead." "Umbra armor's effect is not regeneration. Specifically, if umbra armor's effect is applied, the enchanted creature does not become tapped and is not removed from combat as a result. Effects that say the enchanted creature can't be regenerated won't prevent umbra armor's effect from being applied." "If a spell or ability says that it would "destroy" a creature enchanted with an Aura that has umbra armor, that spell or ability is what causes the Aura to be destroyed instead. Umbra armor doesn't destroy the Aura; rather, it changes the effects of the spell or ability. On the other hand, if a spell or ability deals lethal damage to a creature enchanted with an Aura that has umbra armor, the game rules regarding lethal damage cause the Aura to be destroyed, not that spell or ability." "Umbra armor has no effect if the enchanted creature is put into a graveyard for any other reason, such as if it's sacrificed, if the "legend rule" applies to it, or if its toughness is 0 or less." "If a creature enchanted with an Aura that has umbra armor has indestructible, lethal damage and effects that try to destroy it simply have no effect. Umbra armor won't do anything because it won't have to." "If a creature enchanted with an Aura that has umbra armor would be destroyed by multiple state-based actions at the same time (most likely because a creature with deathtouch has dealt damage to that creature greater than or equal to its toughness), umbra armor's effect will replace all of them and save the creature." "Some printings of this card refer to the ability "totem armor". This ability's name has been replaced with "umbra armor". This change does not affect the gameplay function of this card." / Firesong and Sunspeaker: "Whenever a white instant or sorcery spell causes you to gain life, Firesong and Sunspeaker deals 3 damage to target creature or player." / Firesong and Sunspeaker's rulings (2018-04-27): "If a white instant or sorcery spell you don't control causes you to gain life, Firesong and Sunspeaker's last ability triggers." "A spell causes you to gain life if its cost or effect instructs you to gain life or if an instruction in its cost or effect is modified by a replacement effect and the modified event includes you gaining life. If a spell's cost or effect instructs a source with lifelink you control to deal damage, that spell causes that life gain as well." "If you gain an amount of life "for each" of something, that life is gained as one event and Firesong and Sunspeaker's last ability triggers only once." "If a source you control with lifelink deals damage to you, you gain and lose that much life simultaneously. Your life total doesn't change." "Firesong and Sunspeaker's last ability doesn't trigger if a triggered ability of a white instant or sorcery spell or card causes you to gain life, such as the triggered ability of Renewed Faith when it's cycled." "If a red and white spell you control deals damage and also instructs you to gain life, Firesong and Sunspeaker's last ability triggers twice." "If a red and white spell you control deals damage to multiple things using the word "deals" only once, Firesong and Sunspeaker's last ability triggers only once. Similarly, if a red and white spell's effect causes it to deal damage to one thing and then deal more damage with a second instance of the word "deals," Firesong and Sunspeaker's last ability triggers twice, and so on."; (2023-04-14): "The last ability of Firesong and Sunspeaker can't target a planeswalker or battle." / Guerrilla Tactics: "When a spell or ability an opponent controls causes you to discard this card, it deals 4 damage to any target." / Guerrilla Tactics's rulings (2004-10-04): "Discarding as a cost to cast a spell will not trigger the ability. Only discarding as an effect will trigger the ability." "If it is discarded, the damage done by it is done by this card due to an ability and not by a spell." "The second ability will trigger even on an optional discard caused by an opponent." / Psychic Purge: "When a spell or ability an opponent controls causes you to discard this card, that player loses 5 life." / Psychic Purge's rulings (2004-10-04): "The loss of life can't be prevented by any means. It is not damage." "Discarding as a cost to cast a spell will not trigger the ability. Only discarding as an effect will trigger the ability." / Ashnod's Altar has no rulings / Glimpse the Unthinkable has no rulings / Murder has no rulings / Grizzly Bears has no rulings
- Question: "Whenever a spell or ability causes a player to shuffle their library" (Psychogenic Probe), "causes its controller to shuffle their library" (Widespread Panic), "a spell or ability you control exiles one or more permanents from the battlefield" (Hero of Bretagard, Ranar the Ever-Watchful) and "a spell or ability an opponent controls causes a land to be put into your graveyard from the battlefield" (Sacred Ground) ask what caused an event. When a replacement effect makes the event (Darksteel Colossus's "reveal Darksteel Colossus and shuffle it into its owner's library instead", Lich's Mirror's "instead shuffle ... into your library", Kalitas, Traitor of Ghet's "instead exile that card") and the event it replaced was done by a cost (Ashnod's Altar's "Sacrifice a creature") or a state-based action (toughness 0, 0 life), did a spell or ability cause it: the ability whose cost was paid, or the ability generating the replacement effect?
- Decision: Decided in the review of item register-sweep-3 (Dec 3), registering the engine's existing behavior. Only a spell or ability resolving as the event happens causes it (`Game::resolving`): its instructions, and what replacement effects make of them, as Felidar Umbra's ruling has umbra armor's destruction of the Aura caused by the spell or ability that would have destroyed the creature. Paying a cost and a state-based action aren't a spell or ability causing anything, and the ability generating a replacement effect doesn't cause its modified event. So P0's Darksteel Colossus sacrificed to Ashnod's Altar, or put into a graveyard with toughness 0, is revealed and shuffled into P0's library with no Psychogenic Probe or Widespread Panic trigger (an opponent's Cosi's Trickster, which asks no cause, triggers); milled by Glimpse the Unthinkable, it's shuffled in because of Glimpse: Probe deals 2 damage to its owner, and Widespread Panic triggers when its owner cast Glimpse. Lich's Mirror replacing a loss for 0 life triggers neither. P1's creature exiled by P0's Kalitas instead of dying gives P0's Hero of Bretagard a counter when P0's Murder destroyed it, not when it had toughness 0. A resolving spell's own move as it finishes resolving (Nexus of Fate shuffled in instead) is that spell's doing. Disclosed: a mana ability activated to pay a cost while a spell or ability resolves (Ashnod's Altar sacrificing a Colossus to pay for "unless its controller pays") is counted as the resolving spell's or ability's doing.
- Alternatives: (A) A spell's or ability's cost causes what paying it does, with what replacement effects make of it, as Firesong and Sunspeaker's ruling has it for a spell ("A spell causes you to gain life if its cost or effect instructs you to gain life or if an instruction in its cost or effect is modified by a replacement effect and the modified event includes you gaining life."): the Colossus sacrificed to Ashnod's Altar is shuffled in because of the Altar's ability, so Probe deals 2 damage to P0 and Widespread Panic triggers for the Altar's controller when that player shuffles; a state-based action still causes nothing. Guerrilla Tactics' and Psychic Purge's rulings say the opposite of a discard ("Discarding as a cost to cast a spell will not trigger the ability. Only discarding as an effect will trigger the ability."). (B) The ability generating a replacement effect causes its modified event too (609.1: "Static abilities may create one or more continuous effects."; 603.7f has a static ability's replacement effect cause a delayed triggered ability, the object with the static ability its source; Cosi's Trickster's ruling counts a player "instructed to do so by a spell or ability that specifically contains the word “shuffle” in its text"): every Colossus shuffle and Lich's Mirror's trigger Probe, Widespread Panic triggers when the player controlling the replacement effect shuffles (the Colossus's controller, its owner if it was in a hand, library or graveyard; Lich's Mirror's controller; so also for P0's Glimpse milling P1's Colossus), and Kalitas's or Rest in Peace's exile is a spell or ability of its controller exiling a permanent (Hero of Bretagard, Ranar the Ever-Watchful), whatever made it die. (A) and (B) can be combined.
- Why: 614.6 says a modified event occurs instead, not what causes it. Felidar Umbra's ruling (2024-06-07) answers it for umbra armor: "Umbra armor doesn't destroy the Aura; rather, it changes the effects of the spell or ability. On the other hand, if a spell or ability deals lethal damage to a creature enchanted with an Aura that has umbra armor, the game rules regarding lethal damage cause the Aura to be destroyed, not that spell or ability." The engine reads every replacement effect so (`event_causes.rs`; `tests/rulings/gap_event_causes.rs` cites the same ruling on Penumbra Umbra), which excludes (B), and doesn't count costs, as Guerrilla Tactics' and Psychic Purge's rulings don't. But Firesong and Sunspeaker's ruling counts a spell's cost (A), and (B) is the plain reading of an ability whose own text says "shuffle" or "exile" (Cosi's Trickster's ruling; 609.1). No ruling of Psychogenic Probe, Widespread Panic, the five cards that shuffle themselves in, Lich's Mirror, Kalitas, Rest in Peace, Hero of Bretagard, Ranar or Sacred Ground says which. Found by work item register-sweep-3's implementer (Dec 3: 20 life after Ashnod's Altar, 18 after Glimpse; docs/agents/engine-gaps.md, "Handed over by register-sweep-3"), registered by its review, which first read it as (B) and found Felidar Umbra's ruling against that.
- Affects: Psychogenic Probe and Widespread Panic with Darksteel Colossus, Blightsteel Colossus, Progenitus, Legacy Weapon and Nexus of Fate put into a graveyard by a cost or a state-based action (and, for Widespread Panic under (B), by another player's spell or ability), and with Lich's Mirror replacing a loss by a state-based action; Hero of Bretagard and Ranar the Ever-Watchful with Kalitas, Traitor of Ghet or Rest in Peace exiling a permanent instead (a creature dying in combat or with toughness 0, a permanent sacrificed); Sacred Ground with a land a replacement effect puts into a graveyard. Not what a resolving spell's or ability's instructions do (every reading counts that spell or ability), nor "Whenever an opponent shuffles their library" (Cosi's Trickster, Psychic Surgery), which asks no cause.
- Code: `crates/mtg-engine/src/kw/trigger_events.rs` (`CAUSED_BY_SPELL_OR_ABILITY`, `CAUSED_BY_YOURS`, `CAUSED_BY_OPPONENTS`, `CAUSED_BY_EVENT_PLAYERS`: `Game::resolving`); `crates/mtg-engine/src/stack.rs` (`resolve_top`: `Game::resolving` set while the object resolves and its events are checked for triggers); `crates/mtg-engine/src/event_causes.rs` (destroying and countering: a replaced event's cause kept).
- Tests: `tests/cards/register_sweep_3.rs` (`a_replacement_effects_modified_event_is_caused_by_a_spell_or_ability_only_if_one_is_resolving`).

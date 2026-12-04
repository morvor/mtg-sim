# register-sweep-4: every behavioral difference written since Dec 3 04:48 registered or fixed

Work item `register-sweep-4` (docs/agents/items/register-sweep-4.md), Dec 4, 2026. Same method as
register-sweep-3 (docs/agents/items/register-sweep-3.md and its report).

## Scope and method

"Written since Dec 3 04:48" is measured against `c349223c` (the last first-parent commit before
2026-12-03 04:48 UTC, at 04:28:14, the merge that landed gaps-fixes-2; the next one, `3ff725a8` at
04:48:20, added the brief of gaps-fixes-3, which register-sweep-3 read). The clone is shallow but holds
that commit, so nothing had to be deepened. `git diff c349223c cdd015a7` (this item's base) on the five
sources the brief names, register-sweep-3's report and this item's brief left out:

- docs/agents/items: 12 files: compile-manual-combat (+165), compile-manual-procedures (+222),
  compile-manual-triggers-memory-2 (+159), the briefs of compile-manual-triggers-memory-3,
  decisions-brief-1, gaps-fixes-3, gaps-fixes-4, gaps-fixes-5 and triggers-fixes, mutation-2 (three
  progress bullets: the eval.rs and stack.rs samples and triggers.rs half 2), and MANUAL.texts.tsv
  (45 lines removed with the compiled cards);
- docs/agents/reports: decisions-brief-1.md (+3,005), the brief for the user of every open decision;
- docs/MUTATION.md: +705 lines, the fresh samples of eval.rs and stack.rs and triggers.rs half 2;
- docs/agents/engine-gaps.md: +297 lines (gaps-fixes-3's and gaps-fixes-4's marks, "Left for
  gaps-fixes-4", "Done by gaps-fixes-4", "Left for gaps-fixes-5", register-sweep-3's hand-over);
- docs/agents/yield.tsv: 10 rows (Dec 3).

Register-sweep-3's report was read for the five entries naming no decider (Part 1). Each added line
with "Remaining", "Left", "Not done", "unless noted", "deviation", "approximation", "reading", "we
chose", "engine limit", "equivalent", "today's cards", "Not pursued", "Noted", "not fixed",
"latent", "provisional", "judgment", "no card" or "in practice" (352 lines) was read in its passage,
and every block of a "REMAINING", "Left", "Review", "Not pursued", "Also checked", "Latent" or "Done
by" section, and every row of the compile items' construct tables (a passage need not use a keyword:
Vesuvan Doppelganger's row named a reading in "fixed as a `SetColors` as the copy effect is
created"). For each behavior a passage names, the register, the tests and the code were checked, and
where the passage didn't say what the engine does, a scratch probe (a test file not committed) ran it.
Outcomes, as register-sweep-3's:

- **registered**: a new register entry (provisional, CR quoted verbatim, every ruling of the cards
  involved quoted with its date, the alternatives), pinned by a test citing it;
- **cited**: an existing entry already registers the behavior and a test pins it (all 54 provisional
  entries are pinned by an `interp!` test, checked by script);
- **fixed**: a plain bug, fixed here with a regression test, or by the item itself or a later one;
- **gaps**: a plain bug (the CR, Oracle text or a ruling settles it) not fixed here because it is on a
  fix list already (triggers-fixes' or gaps-fixes-5's brief, engine-gaps.md's "Left for gaps-fixes-5")
  or held for the user;
- **none**: no difference: a plan or brief, wording or rendering, tooling, a compile scope, no card in
  scope, or a behavior the CR or a ruling settles and the engine follows (the reason is given).

## Part 1: known, not yet settled

1. **The five register entries naming no decider** (register-sweep-3's report; the decisions brief's
   row 52, which recommended confirming them with such a line). Each Decision line now opens with who
   decided it, as register-sweep-2 set them: from the commit that added the entry (`git log -S"## <id>:"`)
   and every later commit that changed its Decision line (each register file parsed in every commit
   that touched docs/interpretations/ and compared with its parents), with the session trailers and the
   items' review commits:
   - `power-value-capped` and `ability-damage-cant-be-prevented-while-it-resolves`: added by
     compile-manual-grammar's worker (`944e6db`, Dec 2 19:20); the item's review (`a458324`, "register
     entries checked") left both Decisions as they were and rewrote `power-value-capped`'s Why
     (replacement effects such as Hullbreacher's see each attempted draw). → "Decided by the worker of
     item compile-manual-grammar (Dec 2), accepted by its review".
   - `state-trigger-for-each-object` and `with-this-ability-is-this-objects-ability`: added by
     compile-manual-triggers-memory's worker (`710a730`, Dec 3 01:34); its review (`53dbced`) changed no
     Decision, corrected the 607.2c quote and strengthened the two-Kodama test ("it couldn't tell the
     per-object reading from a by-name one"). → "Decided by the worker of item
     compile-manual-triggers-memory (Dec 3), accepted by its review".
   - `shuffle-into-owners-library-by-the-instructions-player`: added by gaps-inventory's worker
     (`9e666d0`, Dec 2 18:44; extended by the worker to Void Stalker in `d2ad506`), revised by its review
     (`5f1dff8`: a resolving Omen spell shuffled in by its controller, 720.3d), extended by gaps-fixes-1's
     worker (`e33fb2f`: Teferi, Temporal Pilgrim's named player), which has review commits. → "Decided
     by the worker of item gaps-inventory (Dec 2), revised by its review ...; extended by item
     gaps-fixes-1 (Dec 2, accepted by its review) ...".
   None was decided by the user. docs/DECISIONS.md: "0 of them naming no decider" (commit `df1d957`).
2. **compile-manual-procedures' "Left"** (its review's list; its yield row): each probed, each a plain
   bug, each small, so each fixed here (commit `e2d0f96`) with a regression test in
   `tests/cards/register_sweep_4.rs` that fails with procedures.rs as before (checked in one build):
   - **The Mimeoplasm choosing itself as it enters from a graveyard.** Probed: Reanimate on The
     Mimeoplasm with Hill Giant in another graveyard: "Choose two cards" offered The Mimeoplasm and Hill
     Giant, the default answer exiled both, and it never entered. Not a reading: CR 614.13a ("While
     applying an effect that modifies how a permanent enters the battlefield, you may have to choose a
     number of objects that will also change zones. You can’t choose the object that will become that
     permanent or any other object entering the battlefield at the same time as that object."), as
     Sutured Ghoul's ruling of 2011-09-22 has it for its own wording ("You can't have Sutured Ghoul exile
     itself, even if it's entering from your graveyard."). The candidates now leave out
     `Game::entering`, as the engine's other "as enters" choices do. Test
     `the_mimeoplasm_entering_from_a_graveyard_cant_exile_itself` (with Hill Giant and Craw Wurm, it
     enters as a Hill Giant with six counters; before, it was exiled with the Giant). → **fixed**.
   - **Sylvan Library's put-back order.** Probed: the cards put back were moved one at a time in the
     order the answer to "Choose 2 cards drawn this turn" listed them, with no order question. A gap,
     not a reading: "For each of those cards, pay 4 life or put the card on top of your library." puts
     both back at once (CR 608.2f: "In most cases, each such action is processed simultaneously."; the
     card's ruling of 2022-12-08, "You don’t get to draw all the cards at once and then put them all back
     at once", contrasts two Libraries with one), and CR 401.4 then has their owner arrange them ("If an
     effect puts two or more cards in a specific position in a library at the same time, the owner of
     those cards may arrange them in any order."), as the engine asks for every other simultaneous move
     into one library position (`zones::order_simultaneous`). The cards now go in one `move_objects`
     call. The default order is unchanged (the order chosen). (Dutiful Knowledge Seeker's "Whenever one
     or more cards are put into a library" triggered once either way: the probe found the separate moves
     already one batch.) Test
     `sylvan_librarys_cards_are_put_back_at_once_in_the_order_their_owner_chooses`. → **fixed**.
   - **Ezuri's Predation with fewer Beasts than creatures.** Probed with a custom enchantment with
     Halving Season's first ability (an opponent's "create half that many ... tokens instead, rounded
     down"): one Beast for three creatures, and P0 was asked only "Choose what fights Grizzly Bears", the
     first creature counted. Settled by its ruling (2015-11-04): "You choose which Beast is fighting
     which creature an opponent controls." With fewer fighters, each fighter is now given its creature,
     so the controller chooses which creatures go unfought; otherwise (as many, or more with Doubling
     Season, whose extra tokens "won't fight any creature", its ruling) each creature is given its
     fighter, as before; the default pairing is unchanged. Latent for cards in scope: Halving Season is a
     playtest card legal in no format, and no other card in the data makes fewer tokens. Test
     `ezuris_predation_with_fewer_beasts_than_creatures_its_controller_chooses_their_creatures`.
     → **fixed**.
   None of the three was handed over: engine-gaps.md's "Handed over by register-sweep-4" says they're
   fixed here (landed early, see Summary).
3. **stack.rs' "you may choose two" default (Shadrix Silverquill).** Recorded as an extension of a
   decided policy: `default-first-listed-choice`'s Decision names it in its history ("and the "you may
   choose two" default, the engine's already, written down by mutation-2 (stack.rs, Dec 3)") and in its
   body ("for "you may choose two" (Shadrix Silverquill, the only card with an optional number of modes)
   it takes the available modes in order, ... a "you may" done at no cost as in `default-yes-no`"), and
   docs/MUTATION.md's stack.rs section says "No judgment call: the "you may choose two" default was the
   engine's before the item (only its description is new), and it follows `default-yes-no`'s rule".
   Both tests of `tests/cr/r700_002b_you_may_choose_two_by_default.rs` cite
   `default-first-listed-choice` (the first also `default-yes-no`). It needs no user confirmation: it is
   a default for an agent that gives no answer (like the other default-answer policies, decided by
   workers), it reads no rule or ruling, and it combines two decided policies' rules (first listed; a free "you may"
   done) without a choice between them. → **cited**.

## Part 2: the sweep

### docs/agents/items

- compile-manual-combat: the brief (scope, goal, recipe, rules notes, "strong rules judgment") →
  **none** (a plan). REMAINING's construct table → **none** (constructs; each card's behavior tested by
  its kept test; the readings are below). "Follow-ups for other items": `TurnHistory::tapped_for_costs`
  not recording mana abilities' sources → **none** (no card: Vodalian War Machine's two abilities aren't
  mana abilities, and a card that needs it would extend the recording); the wordings accepted as printed
  → **none** (a compile scope); `could-block-judged-as-the-exchange-happens` → **cited** (provisional).
  Its review: Season of the Witch counting a creature whose cost to attack couldn't be paid as able to
  attack → **fixed** (the review, CR 508.1), its reading → **cited**
  `could-attack-if-its-cost-to-attack-could-be-paid` (provisional); `tapped_for_costs` recording a tapped
  permanent a cost used otherwise → **fixed** (the review, latent); Arboria's "who put it there" → **none**
  (its text and its ruling of 2022-12-08: "It’s unusual for an ability to care who put a permanent onto
  the battlefield, as opposed to under whose control it entered."); Pygmy Hippo's "If you do" true for 0
  mana lost → **none** (CR 118.12: "regardless of what events actually occurred"); Camouflage's piles and
  the exchanges of blocks judged creature by creature (menace not applied) → **cited**
  `camouflage-piles-judged-creature-by-creature` and `could-block-judged-as-the-exchange-happens`
  (provisional).
- compile-manual-procedures: the brief → **none**. REMAINING's construct table: Celestial Convergence →
  **cited** `highest-life-total-tie-is-part-of-the-win` (provisional); Noxious Vapors' players discarding
  at the same time and Fatespinner's skippable main phases → **fixed** (the item); Memories Returning
  with five cards only → **none** (a compile scope); Time Vault's untap as the next turn's first thing →
  **none** (CR 614.10b, and its ruling of 2008-10-01, which the item checked); **Vesuvan Doppelganger's
  `KeepsOwnColor` "fixed as a `SetColors` as the copy effect is created"** → **registered**
  `copy-exception-color-fixed-as-the-copy-begins` (copy, provisional). Probed: P0's Doppelganger (a blue
  Grizzly Bears) is made a copy of the red Hill Giant by Cytoshape in response to its upkeep ability,
  which then makes it a copy of the white Serra Angel: it's a red Serra Angel, and stays red after
  Cytoshape's effect ends. The alternatives: (A) the color the earlier copy effects give it, worked out
  again in layer 1a (613.2a, 613.7), blue once Cytoshape ends, as Cytoshape's ruling has the creature
  revert ("At the end of the turn, the creature reverts to what it was before."), and Mirrorweave's
  too; (B) its own original color, blue throughout. 707.9c
  ("the affected objects instead retain their original values") doesn't say when the values are read,
  and 707.2b/707.2c fix the values a copy takes as it begins; no ruling covers it. The exception refused
  for token and spell copies → **none** (a compile scope). Vesuvan Shapeshifter's
  `CopyEffectLasts(until turned face down)` → **none** (the duration of the copy effect it enters with;
  its six rulings of 2021-03-19 checked, none about the duration). "Gaps a later item may take": the
  natural parameters only → **none** (a compile scope); `KeepsOwnColor` for several objects at once →
  **none** (no card). Its review's fixes (Sphinx Ambassador's search, Warp World's order, Raiding Party's
  and Noxious Vapors' sentences, Game of Chaos's overflow, the two grammar refusals, the citations) →
  **fixed** (the review); `life-totals-and-life-stakes-bounded` (deviation, decided by the review) and
  `one-of-each-quality-may-repeat-an-object` (decided by the review) → **cited**. "Left": The Mimeoplasm,
  Sylvan Library, Ezuri's Predation → Part 1, item 2 (fixed here, counted there); Spy Network and "look at"
  effects only logging what the controller sees → **none** (an agent-interface matter, no game state
  differs: engine-gaps.md's "Not engine rules gaps" gives hidden information, `LookAtHand` only logging
  included, to the agent-api item).
- compile-manual-triggers-memory-2: the brief (scope, recipe, policies, shared-file rules) → **none**. Its
  rules notes: the linked-object store → **none** (a construct); Lagrella, the Magpie's "this way" →
  **fixed** (the item; `delayed-this-way-triggers-once` updated, **cited**); lingering statics (Titania's
  Song) → **cited** `static-effect-continuing-after-its-source-leaves-keeps-its-objects` (provisional);
  The Book of Vile Darkness's "the exiled cards" including the Book → **cited**
  `cost-exiled-cards-include-the-source` (provisional); Duplicant's "last" → **none** (its ruling of
  2020-08-07: "Duplicant looks at the information of the one with the latest timestamp"); Curse of
  Leeches → **cited** `attach-as-it-transforms-to-a-legal-player` (decided). "Left for
  compile-manual-triggers-memory-3" (Tawnos's Coffin, Takklemaggot, Ertai's Meddling, Illusionary Mask)
  → **none** (constructs still to build; that item runs now; their tested behavior unchanged). Its
  review: `linked_notes::followed` following a noted object into any public zone → **fixed** (latent, CR
  400.7j); the grammar refusals → **fixed**; `player-chosen-before-targets`'s generalized default →
  **cited** (decided); "Not changed (checked)": `kw/counters_with_source.rs`'s records never cleared →
  **none** (keyed by the source object, a new object after a zone change, CR 400.7; Cyclopean Tomb only).
- The briefs of compile-manual-triggers-memory-3, decisions-brief-1, gaps-fixes-3, gaps-fixes-4,
  gaps-fixes-5 and triggers-fixes → **none** (plans; each gap they list is classified under its source
  here). gaps-fixes-4's "emerge for the keyword-cost instruction (no card prints it)" → **none** (no card:
  only The Face of Boe prints the instruction, with suspend).
- mutation-2: its three new progress bullets → as docs/MUTATION.md, below.
- MANUAL.texts.tsv → **none** (the generated list, 45 hand-written texts fewer).

### docs/agents/reports

- decisions-brief-1.md: rows 1–45 and 62 (the 46 provisional entries it briefs) → **cited** (each an
  entry pinned by an `interp!` test); row 37's "the entry names Oblivion Sower as an effect that would
  also trigger it, a known gap" → **fixed** (by compile-manual-triggers-memory-2: the entry now says
  another effect's return doesn't trigger it, tested); rows 46–51 and 53–61 → **none** here (questions
  held for the user or planning: `if-you-do-replaced-action`, the extension of
  `for-each-tokens-counters-life-one-event`, Krenko's Buzzcrusher, Thieves' Auction, ruling-conflicts-15,
  judge audit 3, C1, D3, D6, the four deviations, C6, the parked items, C5, D2, "Revisit later"; none
  names a behavior not already registered or listed); row 52 → Part 1, item 1; "The Rules fields
  corrected", the quote checks and the review → **none** (quotations completed; no reading changed).

### docs/MUTATION.md

- eval.rs (fresh sample): `890:54` and `2195:13` → **fixed** (missing tests); `826:37`, `984:56` and
  `2011:50` → **none** (equivalent, each by the code path); "Also checked" → **none**; R1 and R2 (CR
  603.10, 603.10a: a permanent leaving with its Aura or Equipment, a blocker that died) → **fixed** (the
  review); "No judgment call: 603.10 says which appearance the look-back uses" → **none**; "Not pursued:
  `Unblocked`, `AttackingPlayer` and `AttackingObject` keep no last known information" → **none** (no
  card: a search of the pool's leaves-the-battlefield and dies triggers finds none that asks for an
  unblocked creature or one attacking a player or a permanent).
- stack.rs (fresh sample): `110:13` and `1305:35` → **none** (equivalent); `425:50` → **none**
  (equivalent, checked against all 29 slots), and its "Not fixed, as no card shows it" (a required slot
  whose reference with no target matches something) → **none** (no card: Spawnbroker's slot is in a
  triggered ability without modes, never judged there); `252:63` → **fixed** (a missing test) and its
  default → Part 1, item 3; `1999:9`, Aang, Swift Savior airbending only spells (CR 115.1d, 701.65a) →
  **fixed** (the item), and the review's problem in the fix → **fixed**; `2044:9` → **fixed** (a missing
  test); "Also checked" → **none**; the dead resize branch of `divide_after_costs` → **none** (a guard).
- triggers.rs, half 2: the 34 (b) survivors and the review's `2323:25` → **fixed** (tests); D1–D5 (CR
  801.7, 801.2, 509.3c, 603.2c) → **fixed** (the item); their readings → **cited**
  `range-combat-conditions-combined` and `range-damage-received-events` (provisional); the equivalent
  survivors (38 in the end, `1583:25` and `2324:25` only since D2 and D4) → **none** (each by the code
  path; `1608:29` and `1618:29` "equivalent in practice" only with shared team turns under a limited
  range of influence, which no variant of CR 805–811 uses by default, and `2614:36` by the stable sort's
  ties); the review's Narci, Fable Singer bug ("that Saga's mana value" is 0 once the Saga went to a hand
  or library, CR 608.2h) → **gaps** (triggers-fixes' brief, step 1); its register corrections →
  **cited**; "Checked, no change" → **none**; `scripts/mutants.sh`'s matching → **none** (tooling).
  "Latent, not fixed": M1 (a dying creature's cause judged by its owner), M2 ("becomes unattached from a
  permanent" not requiring a permanent), M3 (delayed batch amounts of `Attacks`) and M5 (referents with
  no antecedent) → **none** (no card in scope: the report's own searches, Strict Proctor, Aboleth Spawn
  and Firebender Ascension name entering or attacking, only Equipment have M2's text, no delayed "attack
  ... that many" ability, no natural text uses M5's referents); M4 (Cryoshatter's "becomes tapped or is
  dealt damage" keeping the source) → **gaps** (triggers-fixes, step 5; the two entries state the limit);
  the dead code → **gaps** (triggers-fixes, step 6); the saved-diff note → **none** (tooling).

### docs/agents/engine-gaps.md

- GI14 → **fixed** (gaps-fixes-4, `89c9d9d`).
- GI16: L4, L6, L7 → **fixed** (gaps-fixes-4); L1 and L2 → **gaps** (gaps-fixes-5's brief, step 1); L3,
  a reading no rule or card settles → **gaps** (gaps-fixes-5's brief, step 1, registers it).
- GI17: the counters (gaps-fixes-2) → **fixed**; the other parts → **gaps** (gaps-fixes-5, step 3); the
  replacement step bound → **cited** `replacement-chain-step-bound` (deviation, provisional).
- GI18 → **fixed** (gaps-fixes-4, `5825c36`), its reading → **cited**
  `zone-change-to-battlefield-as-it-would-exist` (provisional).
- GI19 → **fixed** (gaps-fixes-4, `d174783`, and its review's sectors); battle protectors still chosen
  first → **none** (Invasion of Theros's and Invasion of Segovia's rulings have a protector chosen for a
  battle leaving in the same check).
- GI22: copies and Grand Melee → **fixed** (gaps-fixes-4); the trigger time of reflexive, delayed and
  state triggers → **gaps** (triggers-fixes, step 4); the recomputation-point check → **none** (no engine
  action changes and restores such a condition without a recomputation; gaps-fixes-5's brief leaves it
  out for that reason).
- GI23 → **fixed** (gaps-fixes-4, `59b3b1e`, and its review's nested instructions), its reading →
  **cited** `of-chosen-values-chosen-separately` (provisional).
- "Not swept here" update: the per-player required target → **fixed** (gaps-fixes-4, `cc30e34`); the
  delayed-trigger stamps → **gaps** (triggers-fixes, step 3).
- Delve, improvise and convoke under a spend-as-any-type permission, the {C} restriction and K'rrik's
  payment way → **fixed** (gaps-fixes-3 and its review).
- "Also fixed by gaps-fixes-3": a departed player's last turn and Grand Melee's turns passed over →
  **fixed**, `grand-melee-departed-turn-as-the-marker-passes` → **cited** (provisional; its 702.26n
  approximation removed by gaps-fixes-4); the keyword-cost instruction → **fixed**,
  `keyword-cost-instruction-casts-that-way` → **cited** (decided by the review); emerge's open cost →
  **none** (no card prints the instruction with emerge).
- "Left for gaps-fixes-4": item 1 (triggers.rs) → **gaps** (triggers-fixes); item 2 (Krenko's
  Buzzcrusher, Thieves' Auction, `if-you-do-replaced-action`) → **none** here (held for the user, the
  decisions brief's rows 46, 48 and 49); items 3–9 → as "Done by gaps-fixes-4".
- "Done by gaps-fixes-4": GI23's wider form, the per-player required target, the static permission's use
  (6a), GI16 L4 and L7, the loop fingerprint's ids (`mandatory-loop-detection` updated, **cited**), Grand
  Melee's phase-in, and the second round (GI14, GI16 L6, GI18, GI19, GI22, player-level "can't be
  attacked", `player-cant-be-attacked-at-declaration` **cited**, provisional) → **fixed**; 6(b), the
  mixed-group default already as documented → **none** (`permission-choice-always-asked`, decided by the
  user); 6(a)'s "No register entry: CR 607.2h settles the reading" → **none**.
- "Left for gaps-fixes-5": 1 → **gaps** (triggers-fixes); 2 → **none** here (held for the user); 3 → as
  GI16; 4 → as GI17; 5 → as GI22; 6, two static permissions of one source told apart only when the
  permission with the rider can take a new link → **gaps** (gaps-fixes-5, step 2).
- "Readings" (register-sweep-3's note that it registered the last two) → **none**.
- "Handed over by register-sweep-3": its one new reading → **cited**
  `modified-event-caused-only-by-a-resolving-spell-or-ability` (provisional).

### docs/agents/yield.tsv (10 rows, Dec 3)

Every row's note was read; each row's item is above, and these passages are only in the rows:

- compile-manual-combat: its compiler fixes ("this combat" prevention lasting until end of turn, CR
  511.2; three renders; the three-way payment's larger "only" payment) → **fixed** (the item);
  `could-attack-is-an-attack-option-as-attackers-are-declared` (decided by the worker),
  `default-yes-no`'s extension to "you may have [a player] ... If you do" (Tahngarth, Pygmy Hippo),
  `default-alternative-damage-assignment-declined` and `default-division`'s extension → **cited**; "Not
  judgment calls (probed and pinned)" → **none** (as its item above); "Left" → **none** (as its item).
- register-sweep-3 → **none** (that item's own summary).
- gaps-fixes-3 → as engine-gaps.md (its fixes, its two entries, "Left").
- mutation-2 (eval.rs, stack.rs, triggers.rs half 2) → as docs/MUTATION.md.
- decisions-brief-1 → **none** (the brief's own summary: 70 rulings added to Rules fields, no decision
  changed).
- compile-manual-procedures: "Checked as not judgment calls" (Gluntch with two players, 2022-06-10; The
  Mimeoplasm's exactly two, 2011-09-22; Retether's simultaneous return, 2007-02-01; Fatespinner's
  later-added phases, 2004-12-01; Time Vault's untap, 2008-10-01 and CR 614.10b) → **none** (each settled
  by the ruling named); the rest as its item.
- compile-manual-triggers-memory-2: Duplicant's link order and Lagrella → **fixed** (the item); "Not
  counted (tooling)" → **none**; the rest as its item.
- gaps-fixes-4: its fixes and entries as engine-gaps.md; "Recounted: Island Sanctuary's new compile is a
  refactor" → **none**.

## Summary

**Counts** (one outcome per tag in Parts 1 and 2; a tag may cover several behaviors of one passage,
as "D1–D5 → fixed" does): 1 registered, 23 cited, 33 fixed (3 here, Part 1's; 30 by the items themselves
or by later items), 11 on a fix list already (gaps: triggers-fixes' brief, gaps-fixes-5's brief), 53 not
a difference; 121 outcomes, besides the 5 deciders set (Part 1, item 1). By source: Part 1 4 (3 fixed,
1 cited); docs/agents/items 40 (1 registered, 10 cited, 7 fixed, 22 none); docs/agents/reports 4 (1
cited, 1 fixed, 2 none); docs/MUTATION.md 27 (2 cited, 8 fixed, 3 gaps, 14 none); docs/agents/engine-gaps.md
36 (8 cited, 12 fixed, 8 gaps, 8 none); docs/agents/yield.tsv 10 (1 cited, 2 fixed, 7 none). The register had 274 entries (53 provisional) at this
item's base and has 275 (54 provisional) now.

**New register entry** (provisional, the engine's existing behavior; in full below):

- `copy-exception-color-fixed-as-the-copy-begins` (copy): Vesuvan Doppelganger's "except it doesn't copy
  that creature's color" keeps the color its copiable values have as the copy effect begins: a
  Doppelganger Cytoshaped red before its upkeep copy stays a red Serra Angel after Cytoshape ends; the
  alternatives are (A) the earlier copy effects' color worked out again (blue then) and (B) its own
  original color (blue throughout). The standing policies decide none of it: no "an opponent chooses",
  no battle, no "a player" ruling older than Dominaria, no ruling contradicting its card's Oracle text
  (every ruling of the three cards, 26, quoted and checked).

**Changed entries**: the five decided entries naming no decider now name it (Part 1, item 1; no other
field changed).

**Fixed here** (3, compile-manual-procedures' "Left"; commit `e2d0f96`, `crates/mtg-engine/src/procedures.rs`;
each test fails with procedures.rs as before, checked in one build): The Mimeoplasm choosing itself as it
enters from a graveyard (CR 614.13a; The Mimeoplasm is verified); Sylvan Library's cards put back one at
a time with no order question (CR 608.2f, 401.4; verified); Ezuri's Predation pairing the Beasts with the
first creatures counted when fewer Beasts were created (its ruling; verified, the case latent). The
every-card sweep of the three and Vesuvan Doppelganger after the fixes: 8 games, 0 failures, each card
cast (no tier change).

**Judgment calls this item made**: the new entry (the engine's existing behavior, registered as it is);
calling Sylvan Library's put-back a gap rather than a reading (608.2f's "In most cases, each such action
is processed simultaneously" and the card's own ruling contrasting one Library with two); the scope
boundary (`c349223c`, the last first-parent commit before Dec 3 04:48 UTC); and classing M1–M3 and M5,
and the other "no card" latents, as no difference, as register-sweep-3 did for latents no card in scope
reaches.

**Tests added**: `tests/cards/register_sweep_4.rs` (4: The Mimeoplasm reanimated, Sylvan Library's order
question, Ezuri's Predation with a token-halving custom enchantment, Vesuvan Doppelganger with Cytoshape).

**Handed over**: nothing. engine-gaps.md's new section "Handed over by register-sweep-4" was landed
early (`7d82e24`, by scripts/land.sh, as the brief allowed: 34,490 tests passed) to tell gaps-fixes-5,
which runs at the same time, that the three Part 1 gaps are fixed here and not for it; its final wording
(`905811c`, not landed) says nothing was handed over. Every other plain gap the passages name is on
triggers-fixes' or gaps-fixes-5's brief already.

**Noticed while probing** (not in a swept passage): Reanimate making its caster lose no life when The
Mimeoplasm (or a creature exiled by Containment Priest, or kept in the graveyard by Grafdigger's Cage)
never arrives is the user's accepted edge case (b) of `returned-card-values-by-wording` (decided Nov 12,
on the "Revisit later" list); nothing to do.

**Remaining**: the provisional entries (54, the new one included) and the deviations await the user;
GI16 L3, a reading, is gaps-fixes-5's to register (its brief, step 1); triggers-fixes has Narci's 608.2h
bug, M4, the trigger times, the delayed-trigger stamps and the cleanup; M1–M3 and M5 stay recorded in
docs/MUTATION.md as latent with no card in scope.

## Checks

Dec 4, in this worktree (branch wip/register-sweep-4, based on `cdd015a7`; origin hadn't moved when
the early hand-over landed, `7d82e24`):

- The three fixes' tests fail with procedures.rs as at the base (one build: "P0 is asked the order
  once" 0 against 1, The Mimeoplasm offered, Serra Angel alive) and pass with the fixes; the related
  card tests (The Mimeoplasm, Sylvan Library, Ezuri's Predation, Vesuvan Doppelganger, the earlier
  register sweeps': 27) pass.
- scripts/land.sh at `7d82e24` (the early landing): `cargo build --workspace --all-targets` and `cargo
  test --workspace`, 34,490 tests passed, 0 failed; LANDED.
- The new entry's 32 quotations (6 CR, 26 rulings: Vesuvan Doppelganger 12, Cytoshape 8, Mirrorweave 6)
  checked by `scripts/check_brief_quotes.py quotes`, 0 problems; `rules-fields` finds every ruling of the
  three cards quoted (the other names it lists, Blinkmoth Nexus, Cemetery Puca, Mutavault, Giant Growth
  and the type Shapeshifter, are named inside those rulings' own examples).
- Every provisional entry (54) is pinned by an `interp!` test (by script); `mtg-tools interpretations
  --check`: 275 entries (54 provisional), 0 problems, docs/INTERPRETATIONS.md and docs/DECISIONS.md
  current ("0 of them naming no decider").
- `mtg-tools rulings-coverage --check`: `rulings: texts=33955 cited=31884 exempt=200 open=7
  deferred=1864 excluded=45` (unchanged: the new tests cite texts already cited).
- `mtg-tools manual-check`: 5 hand-written abilities, 0 problems.
- The every-card sweep (`--names`) of The Mimeoplasm, Sylvan Library, Ezuri's Predation and Vesuvan
  Doppelganger after the fixes: 8 games, 0 failures, each cast.
- `rustfmt --check` on the touched source and test files and `cargo fmt --all -- --check`: clean;
  `cargo build --workspace --all-targets`: no warnings.
- `cargo test --workspace` on the final code (the docs as committed): 34,490 tests passed, 0 failed
  (mtg-engine: cards 6,878 with the 4 new, cr 3,298, rulings 22,065, keywords 1,680, actions 259,
  properties 26; mtg-api, mtg-data with the register's and the discrepancy log's checks, mtg-sim,
  mtg-tools); `cargo test -p mtg-data` again after the last register edit: passes.

## The new entry, in full (copied from the register)

Provisional, for the user. It quotes its CR rules verbatim and every ruling of the cards it involves,
with dates (from data/: CR effective 2026-09-25, Scryfall rulings of 2026-09-24), and gives the
alternatives.

(`docs/interpretations/copy.md`)

### copy-exception-color-fixed-as-the-copy-begins: "Except it doesn't copy that creature's color" keeps the color the copy had as the copy effect began, also after an earlier copy effect that gave it that color ends
- Kind: interpretation
- Status: provisional
- Rules: 707.9c "Some copy effects specifically state that they don’t copy certain characteristics and the affected objects instead retain their original values. Copy effects may also simply state that certain characteristics are not copied." / 707.2b "Once an object has been copied, changing the copiable values of the original object won’t cause the copy to change." / 707.2c "If a static ability generates a continuous effect that’s a copy effect, the copiable values that effect grants are determined only at the time that effect first starts to apply." / 707.4 "Some effects cause a permanent that’s copying a permanent to copy a different object while remaining on the battlefield. ..." / 613.2a "Layer 1a: Copiable effects are applied. This includes copy effects (see rule 707, “Copying Objects”) ..." / 613.7 "Within a layer or sublayer, determining which order effects are applied in is usually done using a timestamp system. An effect with an earlier timestamp is applied before an effect with a later timestamp." / Vesuvan Doppelganger's rulings (2004-10-04) "When changing forms, any text changes that exist on the Doppelganger are applied to the new text, if appropriate." and "When it takes on the characteristics of the other card, it is no longer of creature type Shapeshifter." and "When the Doppelganger switches creatures, the creature it used to be is not considered to have left the battlefield. Such effects will consider the creature to have left the battlefield when the Doppelganger leaves the battlefield." and "Damage is not removed when it changes forms." and "Can switch to the same creature it is currently a copy of."; (2004-12-01) "If a Doppelganger is flipped, and it copies a flip card in any state, it will copy both "sides" of that card but use the flipped side. If a Doppelganger is unflipped, and it copies a flip card in any state, it will copy both "sides" of that card but use the unflipped side. In the second case, if it ever meets the flip conditions of its new ability, it will flip and used the flipped side of what it is copying."; (2007-09-16) "Although Vesuvan Doppelganger's triggered ability is targeted, its "as this creature enters" ability is not." and "When Vesuvan Doppelganger's triggered ability triggers, you must choose a target for it. You determine whether to have the Doppelganger become a copy of that target when the ability resolves." and "Vesuvan Doppelganger's triggered ability may cause it to become a copy of itself. A Vesuvan Doppelganger that becomes a copy of a Vesuvan Doppelganger (either itself or a different one) will gain another instance of its triggered ability. Each instance of that ability will trigger during its controller's upkeep. They'll all be put on the stack and resolve one at a time. The last one to resolve determines the Doppelganger's characteristics for the rest of the turn." and "Vesuvan Doppelganger copies a face-down creature, it becomes a face-up 2/2 blue creature with no name and no abilities other than the one it gives itself." and "Vesuvan Doppelganger copies the mana cost of the creature it's copying but doesn't copy its color." and "If another creature copies Vesuvan Doppelganger, the new creature will become a copy of whatever Vesuvan Doppelganger is copying except for its color, will copy Vesuvan Doppelganger's color, and will gain Vesuvan Doppelganger's triggered ability." / Cytoshape's rulings (2006-05-01) "This effect can cause the target to stop being a creature. For example, if it becomes a copy of an animated Blinkmoth Nexus, the printed wording will be copied and it will become an unanimated Blinkmoth Nexus." and "If the creature copies a creature that’s copying a creature, it will become whatever the chosen creature is copying." and "If the creature becomes a copy of a face-down creature, it will become a 2/2 creature with no name, creature type, abilities, mana cost, or color. It will not become face-down and thus can’t be turned face up." and "Only the creature that’s becoming a copy is targeted. The creature that it will copy isn’t chosen until Cytoshape resolves." and "A creature may become a copy of itself this way. This generally won’t have any visible effect." and "The creature copies the printed values of the chosen creature, plus any copy effects that have been applied to it. It won’t copy counters on that creature. It won’t copy effects that have changed the creature’s power, toughness, types, color, or so on." and "At the end of the turn, the creature reverts to what it was before. If two Cytoshapes affect the same creature on the same turn, they’ll both wear off at the same time." and "Effects that have already applied to the target creature will continue to apply to it. For example, if Giant Growth had given it +3/+3 earlier in the turn, then Cytoshape makes it a copy of Grizzly Bears, it will be a 5/5 Grizzly Bears." / Mirrorweave's rulings (2008-05-01) "Each other creature copies the printed values of the targeted creature, plus any copy effects that have been applied to that creature. They won’t copy other effects that have changed the targeted creature’s power, toughness, types, color, or so on. They also won’t copy counters on the targeted creature (they’ll each just retain the counters they already have)." and "If the targeted creature is a token, each other creature copies the original characteristics of that token as stated by the effect that put it onto the battlefield. Those creatures don’t become tokens." and "Noncopy effects that have already applied to the other creatures will continue to apply to them. For example, if Giant Growth had given one of them +3/+3 earlier in the turn, then Mirrorweave made it a copy of Grizzly Bears, it will be a 5/5 Grizzly Bears." and "As the turn ends, the other creatures revert to what they were before. If two Mirrorweaves are cast on the same turn, they’ll both wear off at the same time." and "If the targeted creature is itself copying a creature, each other creature will become whatever it’s copying, as modified by that copy effect. For example, if you target a Cemetery Puca that’s copying a Grizzly Bears (a 2/2 creature with no abilities), each other creature will become a Grizzly Bears with the Cemetery Puca ability." and "This effect can cause each other creature to stop being a creature. For example, if you target an animated Mutavault (a land with an activated ability that turns it into a creature), only the printed wording will be copied — the “becomes a creature” effect won’t. Each other creature will become an unanimated Mutavault." / Grizzly Bears, Hill Giant and Serra Angel (the test's other cards) have no rulings
- Question: Vesuvan Doppelganger: "You may have this creature enter as a copy of any creature on the battlefield, except it doesn't copy that creature's color and it has "At the beginning of your upkeep, you may have this creature become a copy of target creature, except it doesn't copy that creature's color and it has this ability."" Its upkeep ability resolves while an earlier copy effect with a duration applies to it (Cytoshape, cast in response, made it a copy of the red Hill Giant until end of turn), and it becomes a copy of the white Serra Angel. Which color does it keep, and which does it have once Cytoshape's effect has ended?
- Decision: Decided by the worker of item register-sweep-4 (Dec 4), registering the engine's existing behavior (compile-manual-procedures' compiled form, Dec 3). The color its copiable values have as the copy effect begins, for as long as that copy effect applies: the exception becomes a color-setting one when the effect is created (`Modification::KeepsOwnColor` turned into `SetColors` of the object's copiable colors then). In the example it's a red Serra Angel, and it stays red after Cytoshape's effect ends in the cleanup step. With no other copy effect applying to it, every reading gives the Doppelganger its own color, blue, as its rulings say; (A) below differs from the engine only once an earlier copy effect stops applying, (B) whenever another copy effect applies.
- Alternatives: (A) The color the earlier copy effects give it, worked out again whenever its characteristics are (613.2a and 613.7: layer 1a in timestamp order; 707.9c's "original values" read as the values the object has without this copy effect): red while Cytoshape's effect applies, blue once it has ended, as Cytoshape's ruling ("At the end of the turn, the creature reverts to what it was before.") and Mirrorweave's ("As the turn ends, the other creatures revert to what they were before.") have it. (B) The object's own original color, its printed one (for a token or a copy, the one the effect that made it gave it), whatever other copy effects apply: blue throughout, also while Cytoshape's effect applies.
- Why: 707.2b and 707.2c fix the values a copy takes as it begins; the engine reads the color a copy keeps as one of the values its copy effect grants, fixed then, so the Doppelganger's color never changes with what happens to an earlier effect. No rule says when "their original values" are read, and no ruling covers another copy effect applied before the exception's: the Doppelganger's rulings speak of its own color (and give a copy of it that color), Cytoshape's and Mirrorweave's of the creature reverting at the end of the turn, which (A) carries furthest. The case needs another copy effect applied to the Doppelganger before its upkeep ability resolves (in response to it, during the upkeep), and for (A) one that ends.
- Affects: Vesuvan Doppelganger (the only card with a "doesn't copy that creature's color" exception; the compiler refuses one for token and spell copies), with another copy effect applied to it before its upkeep ability resolves: Cytoshape, Mirrorweave or another one with a duration, which ends.
- Code: `crates/mtg-engine/src/copy.rs` (`KeepsOwnColor` turned into `SetColors` of the copiable colors as the copy effect is created); `crates/mtg-engine/src/resolve.rs` (`Effect::EnterCopyExceptions`, the same as it enters); `crates/mtg-engine/src/layers.rs` (`apply_copy_values`).
- Tests: `tests/cards/register_sweep_4.rs` (`vesuvan_doppelganger_keeps_the_color_it_had_as_it_became_a_copy`).

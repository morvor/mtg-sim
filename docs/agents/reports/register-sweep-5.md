# register-sweep-5: every behavioral difference written since Dec 4 09:51 registered or fixed

Work item `register-sweep-5` (docs/agents/items/register-sweep-5.md), Dec 4, 2026. Same method as
register-sweep-4 (docs/agents/items/register-sweep-4.md and its report).

## Scope and method

"Written since Dec 4 09:51" is measured against `cdd015a7`, the landing branch's commit at 09:49:42 UTC
(the briefs of triggers-fixes, compile-manual-triggers-memory-3, register-sweep-4 and gaps-fixes-5),
register-sweep-4's base; the next landed commit, triggers-fixes' `507bf348` at 09:56:25, is in the
window. (The first-parent chain from this item's base runs through mutation-2-resolve's commits, based
on `d4ef10b4` of Dec 3 21:27, the parent of `cdd015a7`, so "the last first-parent commit before the
time" isn't the landing branch's tip then; every commit of the window descends from `cdd015a7`, checked
with `git merge-base --is-ancestor`, and the resolve.rs sample's commits, from 13:42, are in it.) `git diff
cdd015a7 51ecd499` (this item's base) on the five sources the brief names, this item's brief left out:

- docs/agents/items: compile-manual-triggers-memory-3 (+64: its "Done" table and its review),
  compile-manual-procedures (one table row's note), mutation-2 (+78/−2: the progress bullets of the
  actions.rs and resolve.rs samples), the brief of triggers-fixes-2 (+40), and MANUAL.texts.tsv (11 lines
  removed: the list is empty);
- docs/agents/reports: register-sweep-4.md (+546), that item's own report, left out as register-sweep-4
  left out register-sweep-3's (the brief: register-sweep-4 "swept up to Dec 3 04:48 plus its own"); its
  "Remaining" was read, and Part 1 follows it up (GI16 L3 registered by gaps-fixes-5,
  `each-player-shared-damage-counted-once`; the triggers.rs list done by triggers-fixes and triggers-fixes-2;
  M1–M3 and M5 below);
- docs/MUTATION.md: +489/−5: the fresh samples of actions.rs and resolve.rs, and the marks of gaps-fixes-5,
  triggers-fixes and triggers-fixes-2 in the simultaneous.rs and triggers.rs sections;
- docs/agents/engine-gaps.md: +233/−8: the marks on GI13, GI15, GI16, GI17, GI22, the delayed-trigger
  stamps, Lifeline and the cleanup; "Done by gaps-fixes-5", "Done by triggers-fixes", "Done by
  triggers-fixes-2", "Handed over by register-sweep-4";
- docs/agents/yield.tsv: 7 rows (Dec 4).

The 912 added lines were read whole, and each line with "Remaining", "Left", "Not done", "Found, not
fixed", "not fixed", "unless noted", "deviation", "approximation", "reading", "we chose", "engine limit",
"conservative", "equivalent", "today's cards", "latent", "provisional", "judgment", "no card", "left as",
"stays" or "checked" (106 lines) was read again in its passage, with every block of a "Done", "Review",
"Left", "Checked, not changed", "Not fixed" or "Latent" section and every row of
compile-manual-triggers-memory-3's construct table. For each behavior a passage names, the register, the tests
and the code were checked, and where the passage didn't say what the engine does, a scratch probe ran it: a
test file not committed that compiles the 32,111 cards of docs/verified-cards.tsv and searches their abilities
(delayed abilities with a stated duration compiled to trigger once; restriction amounts `lock_filter_amounts`
leaves open; payments that do something and have an alternative), the compiled ASTs
(`mtg-tools roundtrip --card ... --ast`), and searches of the Oracle texts in data/oracle_cards.jsonl.gz.

Every register entry added or changed since `cdd015a7` was found by parsing each register file at
`cdd015a7` and at this item's base and comparing them entry by entry, field by field: 6 added, 13 changed
(Part 1, item 4).

Outcomes, as register-sweep-4's:

- **registered**: a new register entry (provisional, CR quoted verbatim, every ruling of the cards
  involved quoted with its date, the alternatives), pinned by a test citing it;
- **cited**: an existing entry already registers the behavior and a test pins it (all 58 provisional
  entries are pinned by an `interp!` test, checked by script);
- **fixed**: a plain bug, fixed here with a regression test, or by the item itself or a later one;
- **gaps**: a plain bug (the CR, Oracle text or a ruling settles it) not fixed here because it is on a list
  already or held for the user; unlike register-sweep-4, which counted a latent bug no card in scope
  reaches as "none", such a bug is counted here once confirmed listed in docs/agents/engine-gaps.md (the
  brief asks that of triggers-fixes-2's latent limits; engine-gaps.md's new section "Handed over by
  register-sweep-5" lists them all);
- **none**: no difference: a plan or brief, wording or rendering, tooling, a compile scope, no card that
  can reach it, or a behavior the CR or a ruling settles and the engine follows (the reason is given).

## Part 1: known, not yet settled

1. **Stolen Uniform's delayed ability** ("When you lose control of that Equipment this turn, if it's
   attached to a creature you control, unattach it."). A plain bug, as the brief says: CR 603.7b ("A
   delayed triggered ability will trigger only once—the next time its trigger event occurs—unless it has a
   stated duration, such as “this turn.”") and the card's ruling (2025-06-06: "The reflexive triggered
   ability will trigger any time you lose control of that Equipment this turn, whether it's because the
   "until end of turn" duration ended or because someone else gained control of the Equipment with another
   effect."). `lose_control_trigger` (`oracle/patterns/delayed_grammar.rs`) set `once: true` for every
   delayed "When you lose control of ..." ability; now only for one without "this turn" (Magus of the
   Unseen's "When you lose control of the artifact, tap it.", Ray of Command's "When you lose control of
   the creature, tap it." and Ogre Geargrabber's "When you lose control of that Equipment, unattach it."
   still trigger once, the next time, as 603.7b has it), as `referent_trigger` already did (`once:
   !this_turn`). Test `stolen_uniforms_delayed_ability_triggers_each_time_control_is_lost_this_turn`
   (`tests/cards/register_sweep_5.rs`): P1 takes the Bonesplitter back with Memnarch, the ability unattaches
   it; P0 takes it again with Hijack and equips the Bears, P1 takes it back again, and the ability triggers
   again. With the fix reverted (one build) the test fails at the second loss (the Bonesplitter still on
   P0's Bears under P1's control); the three earlier Stolen Uniform tests pass either way. The other "this
   turn" delayed abilities, by a compile of the pool: 59 delayed abilities have a stated duration and were
   compiled to trigger once, Stolen Uniform's and 58 on 55 other cards, and each of the 58 says "next": 43
   the next spell cast ("When you next cast an instant or sorcery spell this turn", Doublecast; "copy the
   next instant or sorcery spell with mana value 2 or less you cast this turn when you cast it", Sea Gate
   Stormcaller), 5 the next spell cast or ability activated (Magus Lucea Kane, Repeated Reverberation,
   Dynaheir, Invoker Adept, Jaya's Phoenix, Pit Automaton), 4 "At this turn's next end of combat" (Glyph of
   Doom, Gaze of the Gorgon, Venomous Breath, Triton Tactics), 1 the next combat phase (Feral Encounter), 4
   the next main phase ("at the beginning of your next main phase this turn", Pygmy Hippo, both faces of
   Conduit of Storms, Vivien's Stampede), 1 "When you next attack this turn" (All-Out Assault); each
   triggers once (603.7b: "the next time its trigger event occurs"). Of the 317 delayed abilities
   without a stated duration (all compiled once), none lost one: the cards among them with a "When" or
   "Whenever ... this turn" sentence without "next" (Dalkovan Encampment's "Whenever you attack this turn",
   Pure Intentions' "Whenever a spell or ability an opponent controls causes you to discard cards this
   turn") compile that sentence with its duration, repeating; their once-only abilities are others ("at
   the beginning of the next end step"). Stolen Uniform stays compiled (its round trip fails as before);
   the every-card sweep of it after the fix: 2 games, 0 failures, cast. → **fixed**.
2. **The conservative limits triggers-fixes-2 left** (engine-gaps.md, "Done by triggers-fixes-2", "Left").
   None is a reading. The first four fall short of what a rule or a registered reading says, in cases no
   card in scope reaches, and none is small; each was already named in engine-gaps.md's "Left" paragraphs and
   is now in the list of "Handed over by register-sweep-5" as a latent gap, with its rule. M5 is no gap:
   - M4's qualifier limit (CR 801.7: "A triggered ability doesn’t trigger unless its trigger event happens
     entirely within the range of influence of its source’s controller."): a combat condition under a
     qualifier other than the turn ones keeps every party of the event, where the provisional
     `range-combat-conditions-combined` has the parties the condition names (it states the limit). The pool's
     such qualifiers each name another party (triggers-fixes-2's scan: Infinite Authority, No Quarter,
     Seraphic Greatsword, Warrior's Resolve), and a creature's own "attacks while saddled" attacks only
     players within its controller's range (801.3). → **gaps**.
   - An alternative list inside an alternative, and a "one or more" batch whose events matched different
     alternatives of one condition ("one or more creatures fight or become blocked"): every party is kept
     unless each alternative names only its object (801.7; no card; the same entry states it). → **gaps**.
   - GI13's two forms (CR 603.2: "Whenever a game event or game state matches a triggered ability’s
     trigger event, that ability automatically triggers."): "the first time [A] or [one or more B] each
     turn" with a batched alternative that has a condition on its whole batch, or with two batched
     alternatives grouped differently, never triggers for its batched alternatives (`first_time_over_batched`
     returns `None`; no card). → **gaps**.
   - M3: a delayed "one or more creatures attack ... that many" ability would take each attack event's
     report of the whole declaration (`delayed_batches::triggered_by_batch` lacks `check_batch_triggers`' case
     for `Attacks` amounts); no card creates such a delayed ability. → **gaps**.
   - M5: `TriggerPlayer` as the player referent of "the final chapter ability of a Saga you control
     resolves" and of "[a permanent] entering causes a triggered ability to trigger": no natural text has a
     "that player" there, so no compiled card reaches it; a code note, not a rules gap. → **none**.
3. **The resolve.rs sample's "found, not fixed"** (docs/MUTATION.md, "resolve.rs (fresh sample)"):
   - L1: `lock_filter_amounts` fixes a restriction's amount as the effect begins only when the amount refers
     to the resolution (X, a stored value, a choice, a target's or the triggering object's power, toughness or
     mana value), so "the number of cards in your hand" or "this creature's power" is read again each time
     the restriction is checked. A plain bug, not a reading: CR 608.2h ("If an effect requires information
     from the game (such as the number of creatures on the battlefield), the answer is determined only once,
     when the effect is applied.") and 611.2d. Probed: a compile of the pool finds no restriction created by a
     resolving spell or ability whose power, toughness or mana-value amount is left open (the search's one
     hit, The Kingpin of Crime's "creatures you control with toughness greater than their power", is a
     `Filter::ValueCmp` comparing each creature with itself through `vars::TESTED`, as it should, not an
     amount `lock_filter_amounts` handles). Not small: the amounts that must stay open
     are those about the object checked, named by more than one variable (`vars::AFFECTED`, `vars::TESTED`),
     so locking every other amount needs each told apart, over restrictions of every kind. Listed (item 4 of
     "Handed over by register-sweep-5"). → **gaps**.
   - A payment that does something itself and also has an alternative is still counted as an optional action
     in a loop. Probed: a compile of the pool finds six such payments, on five cards: Rhystic Lightning
     ("deals 4 damage to any target unless that permanent's controller or that player pays {2}. If they do,
     ..."), Crooked Scales ("destroy target creature you control unless you pay {3} and repeat this process"),
     Imprison's two abilities and Transmute Artifact ("If you do, [C]. If you don't, [A]", compiled into one
     payment), and Winter's Chill ("may pay {1} or {2}. If that player doesn't, destroy that creature at end
     of combat. If that player pays only {1}, ..."). The first two say "unless" in so many words, so CR 732.6
     settles them ("If a loop contains an effect that says “[A] unless [B],” where [A] and [B] are each
     actions, no player can be forced to perform [B] to break the loop. If no player chooses to perform [B],
     the loop will continue as though [A] were mandatory."); the other three are "unless"s under the
     registered provisional reading `if-you-dont-pay-as-unless-in-loops`, whose Affects line now says the
     engine doesn't follow it for them. None can be part of a loop of mandatory actions: spells, an activated
     ability, and Imprison's abilities, triggered by an activation and by "declaration of attacking or
     blocking" (its ruling of 2004-10-04). Not small: `shortcuts::is_unless_payment` can't simply count every
     payment with an alternative, because the Adversaries' "you may pay {1}{G} any number of times" (Primal
     Adversary and its cycle) compiles to a payment whose alternative only records that the paying stopped
     (`StoreValue`), with no [A] (optional under every reading), and 17 chained payments (Torment of
     Hailfire's "unless that player sacrifices a nonland permanent of their choice or discards a card", 16
     cards) have the next payment as the first one's alternative, an "unless" decline today. Listed (item 5).
     → **gaps**; the Adversaries → **none**.
4. **Register entries added or changed since Dec 4 09:51** (each file parsed at `cdd015a7` and at the base;
   `git log` on docs/interpretations/ for who changed them). Added:
   `entering-counters-after-what-the-effect-says-it-is` and `each-player-shared-damage-counted-once`
   (gaps-fixes-5), `lookback-intervening-if-sees-the-board-before` (triggers-fixes; updated by
   triggers-fixes-2), `copy-exception-color-retained-from-earlier-copy-effects` (register-sweep-4's review),
   `if-you-dont-pay-as-unless-in-loops` (the resolve.rs sample's review), all provisional; and
   `put-onto-the-battlefield-flipped-any-card` (the actions.rs sample, decided). Changed:
   `entry-types-added-after-what-the-effect-says-it-is`, `range-combat-conditions-combined` and
   `range-damage-received-events` (provisional); `for-as-long-as-checked-continually-from-activation`,
   `mandatory-loop-detection`, `if-you-do-any-number-removed`, `reflexive-per-counters-put`,
   `reflexive-trigger-per-specified-token`, and the five whose Decision now names its decider (decided). The
   decided ones, checked:
   - `put-onto-the-battlefield-flipped-any-card`, the one decided entry a worker added (the actions.rs
     sample, Dec 4): a plain consequence of the CR. Every permanent has a flipped or unflipped status (110.5:
     "Each permanent always has one of these values for each of these categories."), permanents enter
     unflipped "unless a spell or ability says otherwise" (110.5b), a permanent "retains its status ... even
     if that status is not relevant to it" (110.5c, whose example has a creature that isn't a flip card
     flipped), the glossary calls flipped "A status a permanent may have.", and 730.2h has a merged
     permanent flipped whatever its components; where the CR limits such an instruction to some cards it says
     so (712.14a, for "transformed", because a card that isn't double-faced has no back face). Neither
     alternative the entry lists has a rule behind it. Its Decision now opens "Decided by the rules (110.5,
     110.5b and 110.5c), a plain consequence of the CR that leaves no choice", with the worker who wrote it
     down and this check; its Rules field quotes 730.2h and the glossary, its Why says why no reading is
     involved. docs/DECISIONS.md now lists it under "Decided by the sources". → **none**.
   - `for-as-long-as-checked-continually-from-activation` (decided by the WotC Seasinger ruling, applied
     generally by the coordinator, Nov 20): triggers-fixes replaced the Decision's note that delayed, state
     and reflexive triggered abilities started their period as they were put on the stack (the engine didn't
     record their trigger time) with the period starting as they trigger, which is the decided reading itself
     ("it starts as the ability becomes activated ... or as it triggers"); no decision changed (counted in
     Part 2, triggers-fixes' item 4).
   - The five Decision lines that now name their decider (`power-value-capped`,
     `ability-damage-cant-be-prevented-while-it-resolves`, `state-trigger-for-each-object`,
     `with-this-ability-is-this-objects-ability`, `shuffle-into-owners-library-by-the-instructions-player`):
     only the opening attribution was added (compared character by character), for decisions made Dec 2 and 3,
     before the window, and briefed to the user by decisions-brief-1 (its row 52). → **none**.
   - `mandatory-loop-detection` (decided by the worker of item interpretation-register, Oct 21, and later
     reviews), `if-you-do-any-number-removed` (the user, Nov 4), `reflexive-per-counters-put` (the user, Nov 5)
     and `reflexive-trigger-per-specified-token` (the user, Nov 12): only their Code and Tests lines changed;
     each new test is inside the decision as written (a loop with a declined payment that isn't an "unless" is
     no draw; "up to two" counters with none removed isn't "doing it"; counters on several objects trigger
     "When you do" once, the entry's own sentence; copies of Wild Nacatl made instead of a Cat Warrior aren't
     "as specified", the Ajani ruling's own case). Counted in Part 2 with their passages.

   The Rules fields of the window's provisional entries, checked with
   `scripts/check_brief_quotes.py rules-fields` (every ruling of the cards each names, all dates):
   `entering-counters-after-what-the-effect-says-it-is` and `each-player-shared-damage-counted-once` name
   cards with no rulings; `copy-exception-color-retained-from-earlier-copy-effects` quotes all 26 rulings of
   its three cards (the other names the script finds are inside those rulings' own examples, as
   register-sweep-4 found). Four lacked rulings and now quote every one, word for word with dates, each set
   after a marker "(Added by work item register-sweep-5, Dec 4, which found them missing here ...)":
   `if-you-dont-pay-as-unless-in-loops` (43 rulings of 12 cards: none speaks of a loop; Tidal Flats's and
   Knight of the Mists's describe paying as what keeps [A] from happening, which its Why now notes),
   `lookback-intervening-if-sees-the-board-before` (Vraska, Golgari Queen's 3, not about it; "Desert" there is
   the land type of Wretched Camel's text, not the card), `range-damage-received-events` (34 of 8 cards: the
   four it said "say the same" now quoted, with Grievous Wound's for a player) and
   `range-combat-conditions-combined` (47 of 17 cards: the six that mention a range of influence, summarized
   there, and the rest; the names the script then finds, Clockspinning and Excruciator, are inside those
   rulings' examples). No Decision or Status changed. These four and the two unchanged new ones are below in
   full; `copy-exception-color-retained-from-earlier-copy-effects` is in full in register-sweep-4's report,
   and `entry-types-added-after-what-the-effect-says-it-is` (its Code line only) in decisions-brief-1 (row 1).

## Part 2: the sweep

### docs/agents/items

- compile-manual-triggers-memory-3, "Done": the construct table (Tawnos's Coffin's noted counters as the
  creature last existed, CR 608.2h, entering with them, 122.6, its Auras attached as they enter, 303.4f;
  Takklemaggot's choice by "that creature's controller" and its non-Aura return, 611.2e; Ertai's Meddling's
  exile by the spell's controller and its rest-of-game delayed ability; Illusionary Mask's face-down cast) →
  **none** (each the CR's, and the cards' rulings agree: Tawnos's Coffin's of 2007-09-16 and 2008-04-01,
  Takklemaggot's of 2008-05-01 and 2009-10-01, Ertai's Meddling's ten, Illusionary Mask's twelve, all cited
  before). Its "Behaviour change": Ertai's Meddling's delay counter removed by the Meddling's controller, not
  by "that player" → **none** (CR 603.7d: "The controller of that delayed triggered ability is the player who
  controlled that spell as it resolved."; 608.2c: "The controller of the spell or ability follows its
  instructions in the order written."; "remove a delay counter from it" names no other player). "No register
  entries" → **none**.
- compile-manual-triggers-memory-3, review: noted counters matched through every later zone change of the
  noted object (CR 400.7) → **fixed** (the review); the test errors (a no-op unit test, grammar tests that only
  compiled, four citations) → **fixed** (the review); Tawnos's Coffin returning each Aura under its owner's
  control (its Oracle text: "under their owner's control") → **fixed** (the review). "Checked, not changed":
  Takklemaggot's "could enchant" judged for the card in the graveyard → **none** (CR 603.6e, and its ruling of
  2009-10-01: "only a creature that can be legally enchanted by Takklemaggot can be chosen, so a creature with
  protection from black, for example, can't be chosen"); Flickerform left to the earlier pattern and Illusionary
  Mask's logic unchanged → **none** (compile scope); the second paragraph's pattern compiling alone → **none**
  (no other card has the wording); Ertai's Meddling's ruling of 2004-10-04 ("If a copy of a spell (one that has
  no card representing it) is affected by Ertai's Meddling, the spell ceases to exist when exiled. It will not
  gain counters and will not be put back on the stack.") against the compiled exile, which puts the counters on
  the copy in exile before it ceases to exist at the next state-based action check (CR 704.5e) → **none**: no
  player gets priority in between and nothing reads them: counters "put" on an object are those on the
  battlefield (CR 122.6), no other instruction of the Meddling reads them, and an Oracle search finds no
  ability that triggers on counters put on a card in exile.
- compile-manual-procedures: Vesuvan Doppelganger's row note → **none** (register-sweep-4's review's change,
  counted there).
- mutation-2: the two progress bullets → as docs/MUTATION.md below.
- triggers-fixes-2's brief → **none** (a plan; each gap it lists is classified under engine-gaps.md below).
- MANUAL.texts.tsv → **none** (the generated list, now empty: no hand-written ability is left).

### docs/MUTATION.md

- The table's two new rows → **none** (counts).
- simultaneous.rs, L1–L3 marks (gaps-fixes-5) and "With no part setting it at all ... left as it is" → as
  engine-gaps.md, "Done by gaps-fixes-5".
- triggers.rs half 1: C1's `FirstTimeEachTurn` form and the dead code → as engine-gaps.md, "Done by
  triggers-fixes".
- triggers.rs half 2: Narci's 608.2h bug, M1, M2, M4's alternatives, the dead code → as engine-gaps.md;
  "The qualifier limit stays" → Part 1, item 2.
- actions.rs (fresh sample): `109:64`, Grafdigger's Cage's "can't enter" checked before Containment Priest's
  replacement effect (CR 614.17c) → **fixed** (a missing test); `193:39`, `229:24`, `570:40`, `1853:34`,
  `1924:19`, `2162:80` → **none** (equivalent: each by the code path, the two probes over the engine suite and
  random-deck games, and the review's Oracle searches); `644:76`, a card that isn't a flip card put onto the
  battlefield "flipped" entering unflipped (CR 110.5b, 110.5c, 707.3) → **fixed** (the item), its entry → Part
  1, item 4; the review's problem in the fix (the status dropped when the card also entered transformed) →
  **fixed**; its test error (110.5c cited without a retained status) → **fixed**; its engine bug, a prepared
  permanent's copy kept in exile while the permanent was phased out (CR 722.3c, 702.26b, 704.5e) → **fixed**;
  "Other consequences of a flipped permanent that isn't a flip card, checked" (copy values, `can_flip`, merge,
  the canonical print, the API view, new objects) → **none** (CR 110.5c, 710.4, 730.2h).
- resolve.rs (fresh sample): `306:30`, a declined payment that isn't an "unless" in a loop (CR 104.4b) →
  **fixed** (a missing test), with `mandatory-loop-detection` (decided) → **cited**; `942:55`, counters put on
  several creatures triggering "When you do" once → **fixed** (a missing test), with
  `reflexive-per-counters-put` (decided by the user, Nov 5: "An instruction putting counters on several
  objects triggers it once") → **cited**; `1008:43` and `1090:39`, "If you do" after removing up to two
  counters or putting the same counters → **fixed** (missing tests, both outcomes since the review), with
  `if-you-do-any-number-removed` (decided by the user, Nov 4) → **cited**; `1371:33`, copies of Wild Nacatl
  made instead of Ajani's Cat Warrior → **fixed** (a missing test), with
  `reflexive-trigger-per-specified-token` (decided by the user, Nov 12; Ajani, Nacatl Avenger's ruling of
  2024-06-07: "If a replacement effect causes you to create different tokens instead (for example, the effect
  of Divine Visitation), the creation of those tokens won't cause the reflexive ability to trigger.") →
  **cited**; `2566:31`, `2672:26`, `4658:20` → **none** (equivalent, by the code path; the review's pool
  compile for `2566:31`); `3411:66`, Excavator's landwalk of land types only (CR 205.3i, 702.14c) → **fixed**
  (a missing test); `3520:24`, a custom modification after "Add {R}" → **fixed** (a missing test); `4548:9`, X
  fixed as the untap restriction begins (CR 608.2h) → **fixed** (a missing test); "Six of them use custom
  cards with compiled text" and the pool counts under each → **none** (no card in scope has the wordings, so
  no card's behavior differs); L1 → Part 1, item 3; L2 → **fixed** (the review's R2: a declined "you may pay
  [B]. If you do, [C]" counted as an "unless" decline, so a loop with Erebos, Bleak-Hearted's ability declined
  each time around was a draw, CR 104.4b, 732.6), its reading of "If you don't" payments → **cited**
  `if-you-dont-pay-as-unless-in-loops` (provisional); R1, Captain Marvel, Apex Avenger or Bold Plagiarist
  given counters after leaving (CR 400.7) → **fixed** (the review); the test errors (a citation, two tests
  checking one outcome) → **fixed**; "Latent, not fixed: a payment that does something itself and has an
  alternative" → Part 1, item 3; "Checked, no change" (`mutants.sh`, every ruling of the tests' cards,
  Excavator's and Erebos's rulings) → **none**; `scripts/mutants.sh`'s `RESUME` of a sample → **none**
  (tooling).

### docs/agents/engine-gaps.md

- The marks on GI13, GI15, GI16, GI17, GI22, the delayed-trigger stamps, Lifeline and the cleanup → as the
  "Done by" sections below.
- "Done by gaps-fixes-5": 3., GI16 L1 and L2, an "each player" part setting "that many" to the value it had
  (CR 608.2c) → **fixed** (`a4046c62`); its sentence "An "each player" instruction no part of which sets the
  number ... leaves it as it was, as `Effect::If` does for one player" → **gaps**: by 608.2c ("read the whole
  text and apply the rules of English to the text") "the life lost this way" after an instruction that lost
  no life is 0, not the number from before; no card (gaps-fixes-5's scan: six cards read the number after an
  "each player" instruction, none with a number set before it); listed (item 6). L3, damage two parts deal to
  one recipient counted once (CR 608.2f, 120.10) → **fixed**, its reading → **cited**
  `each-player-shared-damage-counted-once` (provisional). 6., two static permissions sharing link 0 (CR
  607.2h) → **fixed** (latent: Galea, The Fourth Doctor and Share the Spoils have one permission each). 4.,
  GI17's timestamps and the face-down characteristics in layer 1b (CR 613.7c, 708.2), and the review's
  cloaked card entering without its ward (CR 701.58a) → **fixed**; the keyword counter's timestamp against the
  entering effect → **cited** `entering-counters-after-what-the-effect-says-it-is` (provisional); "The real entry
  already applied listed face-down characteristics in layer 1b" → **none** (no change needed); the replacement
  step bound → **cited** `replacement-chain-step-bound` (deviation, provisional). "Left": GI22's
  recomputation-point check → **none** (no engine action changes and restores such a condition without a
  recomputation, as register-sweep-4 found); the triggers.rs items → **fixed** (triggers-fixes, below); the held
  ones (Krenko's Buzzcrusher, Thieves' Auction, `if-you-do-replaced-action`) → **none** here (held for the user,
  the decisions brief's rows 46, 48 and 49).
- "Done by triggers-fixes": 1., Narci, Fable Singer's "that Saga's mana value" read from last known
  information (CR 608.2h, 113.7a) → **fixed**; 2., Lifeline's look-back intervening "if" (CR 603.10, 603.10a,
  603.4) → **fixed**, its reading → **cited** `lookback-intervening-if-sees-the-board-before` (provisional); 3.,
  GI13, GI15, the delayed-trigger stamps → **fixed**; 4., GI22's trigger time of delayed, state and reflexive
  triggers (CR 611.2b, 603.12) → **fixed**, with `for-as-long-as-checked-continually-from-activation` (decided by
  the sources; Part 1, item 4) → **cited**; 5., M4's alternatives (CR 801.7, Cryoshatter) → **fixed**, with
  `range-combat-conditions-combined` and `range-damage-received-events` (provisional) → **cited**; 6., the
  cleanup → **none** (dead code, no behavior). Its review: GI13's form qualified as a whole ("... for the first
  time each turn during your turn") never triggering → **fixed**; three test errors → **fixed**; the entry's
  rulings → **cited**. "Left" → each where it was taken up: M4's limits, the nested and mixed alternatives,
  GI13's two forms, M3 and M5 in Part 1, item 2; M1, M2, Drizzt's look-back and the delayed abilities'
  intervening "if" fixed by triggers-fixes-2 (below); GI22's recomputation point above.
- "Done by triggers-fixes-2": 1., Drizzt Do'Urden comparing a dying Elesh Norn's power with his own as they
  looked before the event (CR 603.10) → **fixed**, with the entry's update → **cited**; 2., a delayed ability's
  intervening "if" checked as it triggers (CR 603.4, 603.7; Fight for the Throne, Xira, the Golden Sting) →
  **fixed** (a compiler fix); Vigorous Charge's "if this spell was kicked" left in the body → **gaps** (the
  review's; the implementer had **none**: "whether the spell was kicked can't change between the trigger and the
  resolution, so both checks agree"): the check as it resolves agrees, but CR 603.4 makes the check as the event
  occurs decide whether the ability triggers at all ("The ability triggers only if it is; otherwise it does
  nothing."), and the review's probe cast Vigorous Charge unkicked: its delayed ability went on the stack when the
  creature dealt combat damage and did nothing as it resolved; only its presence differs (priority with it on
  the stack, a "counter target activated or triggered ability" spell able to target it), Vigorous Charge
  (compiled) is the only card, and the fix isn't small (`delayed_batches::triggered_by_batch` checking a `Where`
  condition per group, `referent_trigger` folding the "if" for batches); listed in "Handed over by
  register-sweep-5"; Yume,
  Chronicler of Valor → **none** (legal in no format, out of scope); 3., the keyword-built "When you do"
  triggers stamped (CR 603.2, 611.2b) → **fixed**; 4., `info_sel`'s routing and never-public fallback (CR
  608.2h, 400.2) → **fixed**; 5., M1 and M2 (CR 801.7a, 701.3d) → **fixed**. "Left": M4's qualifier limit, the
  nested and mixed alternatives, GI13's two forms, M3, M5 → Part 1, item 2; GI22's recomputation point →
  above; "Phasing in the same event as a look-back check isn't undone" → **fixed** (by the review, `49ee11a3`;
  the implementer had **none**: "no ability in the pool both phases permanents and moves one onto or off the
  battlefield in one resolution (an Oracle search: Divine Smite and Frenetic Efreet do one or the other), and
  the untap step's phasing (CR 502.1) comes with no zone change"): a permanent phased out "until" a permanent
  leaves the battlefield (Oubliette, The Moment, Out of Time) phases in immediately after that event (CR 610.4),
  which the engine does as the event is flushed (`until::check_untils`), before it looks for triggers, and the
  look-back battlefield didn't undo it; Lifeline, Oubliette and the only creature destroyed at once by Planar
  Cleansing (all four verified) made Lifeline trigger and return the creature (the review's probe and test; see
  Review). Its review: (1) Kraven the Hunter's trigger condition checked after the event (CR 603.10) →
  **fixed**; (2) the appearance kept too often and never for a delayed ability → **fixed**; (3) a revealed card
  not read (CR 701.20a) → **fixed**; the test changes and six citations → **fixed** (a test error); the entry's
  rulings and limits → **cited**. Its "Left": a look-back trigger condition comparing with permanents that
  stayed sees them as they look after the event unless an intervening "if" that can look back keeps their
  appearance → **gaps**: CR 603.10 settles it ("the appearance of objects immediately prior to the event"), and
  a pool card reaches it (Kraven the Hunter, compiled, with an opponent's lord that pumped only the surviving
  creature dying beside the creature), but the fix, keeping the appearance for every look-back ability, isn't
  small ("would clone the permanents at nearly every zone change"); listed there and in "Handed over by
  register-sweep-5", and stated in the entry's engine limits; a permanent that left in a later batch of the
  same events seen as it last existed then → **gaps** (latent, the same rule; listed likewise); "Seen in
  passing": Stolen Uniform → Part 1, item 1.
- "Handed over by register-sweep-4" → **none** (that item's own section; its fixes counted in its report).

### docs/agents/yield.tsv (7 rows, Dec 4)

Every row's note was read; each row's item is above, and these passages are only in the rows:

- gaps-fixes-5: "Ctx::prev_value is private (set_prev_value sets the flag)" → **none** (code hygiene); the rest
  as its section.
- register-sweep-4 → **none** (that item's own summary).
- mutation-2 (actions.rs): "Not fixed: designations::phased_in keeps an old copy still in exile if a permanent
  phased back in before state-based actions removed it (no real card can do that)." → **gaps**: CR 722.3c has
  a new copy created "As a permanent with a prepare spell gains the prepared designation or phases in
  prepared" and the old one kept only "for as long as the prepared permanent remains on the battlefield and
  has the prepared designation" (a phased-out permanent is treated as though it doesn't exist, 702.26b), so
  the old one ceases to exist at the next check (704.5e); latent: no card phases a
  permanent out and in again with no state-based action check in between (an Oracle search of the cards that
  phase permanents in: Time and Tide, The Pandorica, Oubliette, The Doctor's Childhood Barn, each in a
  resolution or turn-based action of its own); listed (item 7).
- mutation-2 (resolve.rs): the review's "Doc errors" → **none** (corrected in the report).
- compile-manual-triggers-memory-3, triggers-fixes, triggers-fixes-2 → as their sections.

## Summary

Final, after the review (see Review below; the implementer's figures before it: 40 fixed, 10 gaps, 32
none).

**Counts** (one outcome per tag in Parts 1 and 2; a tag may cover several behaviors of one passage, as
"`193:39`, ... `2162:80` → none" does): 0 registered, 14 cited, 41 fixed (2 here: Stolen Uniform, the
implementer's, and the look-back phasing, the review's; 39 by the items themselves), 11 gaps (8 latent and
confirmed listed: M4's qualifier limit, the nested and mixed alternatives, GI13's two forms, M3, L1, the
payments with an alternative, the "each player" number, the phased-in prepared copy; 2 look-back limits
listed by triggers-fixes-2, Kraven's appearance, reachable, and the later batch, latent; 1 found by the
review, Vigorous Charge's intervening "if" on a batch, reachable), 30 none; 96 outcomes. By source: Part 1 11
(1 fixed, 6 gaps, 4 none; the decided entries whose passages are in Part 2 counted there);
docs/agents/items 13 (3 fixed, 10 none); docs/MUTATION.md 27 (5 cited, 15 fixed, 7 none);
docs/agents/engine-gaps.md 41 (9 cited, 22 fixed, 4 gaps, 6 none); docs/agents/yield.tsv 4 (1 gaps, 3 none).
The register has 280 entries (58 provisional), as at this item's base: no entry added or removed.

**New register entries**: none. No passage named an unregistered reading: every behavior a reasonable judge
could read differently was registered by the item that wrote the passage (the five new provisional entries
of the window), and every other difference is a plain bug, fixed or listed (the review's two findings are
plain bugs too: CR 603.4 for Vigorous Charge, and CR 610.4 with 702.26b for the phasing, which no reading of
`lookback-intervening-if-sees-the-board-before` makes a permanent that was phased out exist then).

**Changed entries** (no Status changed; one Decision, the look-back entry's engine limits):

- `put-onto-the-battlefield-flipped-any-card` (decided): a plain consequence of CR 110.5, 110.5b and 110.5c,
  now "Decided by the rules"; its Rules field quotes 730.2h and the glossary, its Why says why no reading is
  involved (Part 1, item 4).
- `if-you-dont-pay-as-unless-in-loops` (provisional): its Rules field quotes every ruling of the cards it names
  (43), its Why notes that none speaks of a loop, and its Affects line names the payments the engine doesn't
  yet follow it for (Imprison, Transmute Artifact, Winter's Chill; listed in engine-gaps.md).
- `lookback-intervening-if-sees-the-board-before` (provisional): its Rules field quotes Vraska, Golgari Queen's
  3 rulings (the implementer) and 610.4, 702.26b, 702.26g and Oubliette's 9 rulings (the review); its Decision's
  last engine limit ("and phasing in the same event isn't undone") is replaced by the review's fix (phasing from
  the batch of the event on is undone too); its Tests line names the review's test. Its reading is unchanged.
- `range-damage-received-events` and `range-combat-conditions-combined` (provisional): their Rules fields
  quote every ruling of the cards they name (34 and 47 added).

**Fixed here** (2): Stolen Uniform's delayed ability triggering once (CR 603.7b; its ruling of 2025-06-06),
`dba7d95c` (`oracle/patterns/delayed_grammar.rs`, `lose_control_trigger`); compiled tier, unchanged; the
every-card sweep of it after the fix: 2 games, 0 failures, cast. The review's: a permanent that phased in as
the permanent it was phased out "until" left the battlefield was on the look-back battlefield of that event
(CR 603.10, 610.4, 702.26b), so Lifeline triggered when Planar Cleansing destroyed it, Oubliette and the only
creature (verified cards), `49ee11a3` (`triggers.rs`, `battlefield_before`).

**Judgment calls this item made**: calling `put-onto-the-battlefield-flipped-any-card` a plain consequence of
the CR (so decided by the sources, needing no decision of the user); calling L1, the payments with an
alternative (for the two cards that say "unless"), the "each player" number and the phased-in prepared copy
plain bugs rather than readings, and the Kraven look-back limit and the latent ones not small; counting latent
plain bugs as "gaps" once listed in engine-gaps.md where register-sweep-4 counted them as "none"; M5 as no
difference (no text can reach it); and the scope boundary (`cdd015a7`). The review's: the look-back phasing a
plain bug, small, fixed; Vigorous Charge's intervening "if" a plain bug (CR 603.4), not small, listed.

**Tests added**: `tests/cards/register_sweep_5.rs` (2: Stolen Uniform's delayed ability triggering at each of
two losses of control in a turn, with Memnarch and Hijack; the review's Lifeline, Oubliette and Planar
Cleansing, with one Hill Giant (no trigger) and with two (two triggers, both return)).

**Handed over**: nothing to a running item. engine-gaps.md's new section "Handed over by register-sweep-5"
names the two fixes and lists the latent gaps confirmed (seven: triggers-fixes-2's conservative limits, GI13's
two forms, M3, L1, the payments with an alternative, the "each player" number, the phased-in prepared copy),
the reachable look-back limit (Kraven), the reachable Vigorous Charge one (the review's) and what isn't a gap
(M5, GI22's recomputation point).

**Remaining**: the provisional entries (58) and the deviations await the user; the gaps listed in "Handed
over by register-sweep-5" await an item (Kraven's look-back appearance and Vigorous Charge's intervening "if"
are reached by cards in scope, the rest by none).

## Checks (the implementer's)

Dec 4, in this worktree (branch wip/register-sweep-5, based on `51ecd499`; origin hadn't moved when the
Stolen Uniform fix was made). The review's checks are in its section below:

- The Stolen Uniform test fails with the fix reverted (one build: the Bonesplitter still attached at the
  second loss of control) and passes with it; the three earlier Stolen Uniform tests pass.
- The register's quotations this item added (43 rulings in `if-you-dont-pay-as-unless-in-loops`, 3 in
  `lookback-intervening-if-sees-the-board-before`, 34 in `range-damage-received-events`, 47 in
  `range-combat-conditions-combined`, generated from data/rulings.jsonl.gz), checked by
  `scripts/check_brief_quotes.py rules-fields`: every ruling of the cards each entry names is quoted (but the
  land type "Desert" and the names inside rulings' own examples); the CR quotations of the eight entries this
  report names in full or changes (38), checked by script against data/comprehensive-rules.txt: verbatim; the
  quotations of this report, checked by `scripts/check_brief_quotes.py quotes` on an extract of them (the
  report has no ">" quotation lines, so the checker run on the report itself checks none; the review checked
  every quotation of the report again, see Review).
- Every provisional entry (58) is pinned by an `interp!` test (by script); `mtg-tools interpretations
  --check`: 280 entries (58 provisional), 0 problems; docs/INTERPRETATIONS.md and docs/DECISIONS.md
  regenerated ("280 register entries: 123 decided by the user, 10 by the sources, 89 by the coordinator or a
  worker (0 of them naming no decider), 58 provisional, 0 needing a source line").
- The every-card sweep (`--names`) of Stolen Uniform after the fix: 2 games, 0 failures, cast (it stays
  compiled: its round trip fails as before, `mtg-tools roundtrip --card "Stolen Uniform"`).
- `rustfmt --check` on the touched source and test files and `cargo fmt --all -- --check`: clean; `cargo build
  --workspace --all-targets`: no warnings (the scratch probe removed).
- `cargo test --workspace` on the final code (with the scratch probe, whose three tests return at once
  without its environment variable): 34,565 tests passed, 0 failed (mtg-engine: cards 6,895 with the new one,
  cr 3,352, rulings 22,066, keywords 1,680, actions 259, properties 26; mtg-api, mtg-data with the register's
  and the discrepancy log's checks, mtg-sim, mtg-tools); `cargo test -p mtg-data` is part of it; the edits after it
  (engine-gaps.md and this report) are to files no test reads.

## Review

Dec 4, by the reviewer of register-sweep-5, on the implementer's commits (`dba7d95c` to `1bbcdb2b`).

**Found and changed:**

1. **An engine bug the implementer counted as no difference: phasing undone by the look-back.**
   triggers-fixes-2 left "Phasing in the same event as a look-back check isn't undone", and the implementer
   called it none: "no ability in the pool both phases permanents and moves one onto or off the battlefield in
   one resolution". The cards that phase a permanent out "until" a permanent leaves the battlefield were
   missed (Oubliette and The Moment, verified; Out of Time): the permanent phases in "immediately after the
   specified event" (CR 610.4), which the engine does as the event is flushed (`until::check_untils`, first
   thing in `flush_events_now`), before it looks for triggers, and the look-back battlefield
   (`triggers::battlefield_before`) undid the zone changes of those events but not the phasing. Immediately
   before the event the permanent was phased out, "treated as though it does not exist" (CR 702.26b;
   Oubliette's ruling of 2020-08-07: "A creature phased out by Oubliette doesn't phase in during its
   controller's untap step as normal. Rather, it phases in immediately after Oubliette leaves the
   battlefield."). The review's probe (a scratch test, not committed): Lifeline, Out of Time with a Grizzly
   Bears phased out, and a Hill Giant that entered later; Planar Cleansing destroys Lifeline, Out of Time and
   the Giant at once: Lifeline's ability went on the stack and the Giant came back at the end step; with the
   Bears kept phased out (no "until" effect) it didn't trigger. Under the registered reading the engine
   follows (`lookback-intervening-if-sees-the-board-before`: the permanents immediately before the event) the
   Bears wasn't there, and under its alternative (the check made immediately after the event) it is phased in
   only by a one-shot effect created after the event (610.4), so this is a plain bug, not a reading; the fix is
   small: `battlefield_before` undoes phasing from the batch of the first move onto or off the
   battlefield on, as it undoes the moves (a permanent that phased in then is left out, with what is attached
   to it, which phased in along with it, CR 702.26g; one that phased out then is put back), `49ee11a3`. Test
   `a_creature_phasing_in_as_oubliette_leaves_wasnt_there_for_lifelines_look_back`
   (`tests/cards/register_sweep_5.rs`: Lifeline, Oubliette on P1's Bears, Planar Cleansing; one Hill Giant: no
   trigger, no return; two: two triggers, both return, as the Bears is on the battlefield when they resolve).
   With `battlefield_before` as before (one build) it fails (Lifeline's ability on the stack: 1, not 0); with
   the fix the cards (6,896) and cr (3,352) test binaries pass. The register entry's Decision loses that engine
   limit and says what is undone; its Rules field quotes 610.4, 702.26b, 702.26g and all nine of Oubliette's
   rulings (2020-08-07; Planar Cleansing has none, and the names `rules-fields` then finds, Awakener Druid and
   Kitesail Freebooter, are inside Oubliette's rulings); its Tests line names the test. engine-gaps.md says so
   under "Fixed by register-sweep-5's review". Counted as one engine bug.
2. **A plain bug the implementer counted as no difference: Vigorous Charge's intervening "if".**
   triggers-fixes-2 left Vigorous Charge's "if this spell was kicked" in the body of its delayed ability
   (a "one or more" batch), and the implementer agreed it "can't change". It can't between the trigger and the
   resolution, but CR 603.4 makes the check as the event occurs decide whether the ability triggers at all:
   "When the trigger event occurs, the ability checks whether the stated condition is true. The ability
   triggers only if it is; otherwise it does nothing." The review's probe cast it unkicked on an attacking
   Grizzly Bears: at the combat damage step its delayed ability was on the stack, and it resolved doing nothing
   (kicked: on the stack, 2 life). Only the ability's presence differs (priority with it on the stack, a
   "counter target activated or triggered ability" spell able to target it); Vigorous Charge (compiled) is the
   only card; the fix isn't small (`delayed_batches::triggered_by_batch` would check a `Where` condition for each
   group it triggers for, and `referent_trigger` would fold the "if" for batches). Now **gaps**, listed in
   engine-gaps.md ("Reachable, not small, found by the review"); not counted as a fixed bug.
3. **The report and engine-gaps.md.** Part 1, item 1 quoted Magus of the Unseen's and Ray of Command's delayed
   abilities as "When you lose control of that Equipment, unattach it", which is only Ogre Geargrabber's (theirs:
   "When you lose control of the artifact, tap it.", "When you lose control of the creature, tap it."); the
   implementer's Checks said the report's quotations were checked by `check_brief_quotes.py quotes`, which finds
   none in the report (it has no ">" lines; the review checked them, below); engine-gaps.md's item 7 had
   Oubliette phasing its creature in "in a resolution ... of its own" (it does so immediately after it leaves
   the battlefield). The Summary, the two outcomes above, engine-gaps.md's section and the look-back entry in
   full below follow the fixes.

**Checked, no change:**

- The Stolen Uniform fix: general (`lose_control_trigger` sets `once: !this_turn`, as `referent_trigger` does;
  no card name); CR 603.7b and the ruling of 2025-06-06 quoted verbatim; with `once: true` put back (one build)
  the new test fails at the second loss of control (the Bonesplitter still attached) after passing the first,
  and with the fix the cards binary's Stolen Uniform tests pass; the earlier tests cite the same ruling's
  "until end of turn" part (`c4_effect_triggers.rs`) and look back at the Equipment destroyed
  (`r603_trigger_event_infos.rs`). Of the pool's "When you lose control of" texts, only Stolen Uniform's has "this
  turn" (Oracle search: Duplicity, Gustha's Scepter and Khârn the Betrayer are printed triggers; Krovikan Vampire,
  Seraph, Ogre Geargrabber, Ray of Command and Magus of the Unseen trigger once).
- The search for other "this turn" delayed abilities compiled to trigger once, redone: the review's scratch test
  compiled every card `mtg-tools` counts (playable, legal somewhere) and dumped its 536 compiled
  `Effect::DelayedTrigger`s (on 519 cards). With the fix reverted, 59 have `ThisTurn` and `once: true` (Stolen
  Uniform's and 58 on 55 other cards, each card's Oracle text saying "next ... this turn": the implementer's
  list), none has `UntilYourNextTurn`, `ThisCombat`, `ForRestOfGame` or `ForAsLongAs` with `once: true`, and none
  has such a duration nested inside a once-only trigger. Of the 313 cards with a once-only delayed ability
  without a duration (319 abilities; the implementer, on the 32,111 cards of docs/verified-cards.tsv, counted
  317), the 20 whose Oracle text has a "when", "whenever" or "at" sentence with a duration word were read:
  each such sentence is a printed triggered ability, an "until end of turn" effect, or (Dalkovan Encampment,
  Pure Intentions) compiled with its duration, repeating. Complete.
- Part 1(d), from git: the register parsed at each of the 16 non-merge commits that touched
  docs/interpretations/ since `cdd015a7` and compared with its parent. The only decided entry added is
  `put-onto-the-battlefield-flipped-any-card`; the one entry added and removed in the window,
  `copy-exception-color-fixed-as-the-copy-begins` (register-sweep-4's, replaced by its review), was
  provisional; the decided entries changed are the five deciders' attribution, `for-as-long-as-checked-continually-from-activation` (its Decision now records the trigger time of delayed, state and reflexive
  abilities, the decided reading's "as it triggers"), and four whose Code or Tests lines alone changed. Agreed:
  the flipped entry is a plain consequence of 110.5, 110.5b and 110.5c (with its example), and of the glossary;
  no rule limits "flipped" as 712.14a limits "transformed"; Homura's one ruling (2005-06-01), Vesuvan
  Doppelganger's 12, Clone's 8, Tavern Ruffian's 9 and Dimir Doppelganger's 2 say nothing against it.
- Quotations, by script: every double-quoted fragment of this report of 25 characters or more (324) is found
  verbatim in the CR, a ruling, an Oracle text or the docs (but three phrases of the item brief's and this
  report's own); every quoted ruling of 45 characters or more (169) is a ruling of the date before it; every
  quoted CR rule (41) is in the rule it is attributed to; likewise for the seven entries this report changes or
  gives in full. `rules-fields`: every ruling of the cards each of them names is quoted (but names inside other
  rulings and the land type Desert). The six entries in full below are field by field the register's.
- Outcomes sampled against their passages and the data: the 36 test functions the swept passages name exist,
  once each; every entry cited is pinned by `interp!` tests (14 entries); Ertai's Meddling's ten rulings (the
  2013-04-15 one has the spell's controller put the spell back, and the delay counter's remover is the delayed
  ability's controller, CR 603.7d, 608.2c), Takklemaggot's four (CR 603.6e: the Aura card in the graveyard),
  Tawnos's Coffin's six; Yume, Chronicler of Valor has no legal format; the Oracle texts of the payments with an
  alternative (Rhystic Lightning, Crooked Scales, Imprison, Transmute Artifact, Winter's Chill): none can be part
  of a loop of mandatory actions; the "this way" readers after a conditional instruction (an Oracle search for
  the single-player form of the "each player" number: none reads a number an earlier instruction set); the CR
  rules quoted by engine-gaps.md's new section (603.7b, 801.7, 603.2, 608.2h, 611.2d, 732.6, 722.3c, 603.10,
  603.4, 610.4).
- The every-card sweep (`--names`) of Lifeline, Oubliette, The Moment, Out of Time and Planar Cleansing after the
  review's fix: 10 games, 0 failures, each cast (no tier change).
- `mtg-tools interpretations --check` (after the review's register edit; docs/INTERPRETATIONS.md regenerated,
  docs/DECISIONS.md unchanged): 280 entries (58 provisional), 0 problems. `rulings-coverage --check`: texts=33955
  cited=31884 exempt=200 open=7 (unchanged: the review's test cites an Oubliette ruling already cited).

## The new or changed provisional entries, in full (copied from the register)

For the user: the provisional entries this item changed, and those added in the window that no report has
given in full (`copy-exception-color-retained-from-earlier-copy-effects` is in full in register-sweep-4's
report; `entry-types-added-after-what-the-effect-says-it-is`, whose Code line alone changed, in
decisions-brief-1, row 1). Each quotes its CR rules verbatim and every ruling of the cards it names, with
dates (from data/: CR effective 2026-09-25, Scryfall rulings), and gives the alternatives. No Status changed
here, and no reading: the one Decision changed is `lookback-intervening-if-sees-the-board-before`'s, whose
last engine limit the review's fix removed.

(`docs/interpretations/game-end.md`; changed here: its Rules field (every ruling of the cards it names), its Why and its Affects line)

### if-you-dont-pay-as-unless-in-loops: Declining "you may pay [B]. If you don't, [A]" is declining the [B] of "[A] unless [B]" for the loop rules
- Kind: interpretation
- Status: provisional
- Rules: 732.6 "If a loop contains an effect that says “[A] unless [B],” where [A] and [B] are each actions, no player can be forced to perform [B] to break the loop. If no player chooses to perform [B], the loop will continue as though [A] were mandatory." / 104.4b "If a game that’s not using the limited range of influence option (including a two-player game) somehow enters a “loop” of mandatory actions, repeating a sequence of events with no way to stop, the game is a draw. Loops that contain an optional action don’t result in a draw." / 732.4 "If a loop contains only mandatory actions, the game is a draw. (See rules 104.4b and 104.4f.)" / (Added by work item register-sweep-5, Dec 4, which found them missing here: every ruling, of every date, of the cards this entry names; none speaks of a loop or of 732.6. Two describe the payment as the way to avoid [A]:) Tidal Flats's rulings (2004-10-04) "Can be used more than once in a turn. Each time, the opponent can pay to prevent giving first strike to a creature, but this payment only stops the current activation and not future activations of Tidal Flats." and "First Strike is granted to your creatures currently blocking non-Flyers when this effect resolves." and "The payment is made when the Tidal Flats effect resolves." / Knight of the Mists's rulings (2004-10-04) "Can destroy an opponent’s knight." and "If no other Knights are on the battlefield, pay the mana or destroy this card." / not about the question (the payment's timing, the cards' other abilities): Mox Diamond's rulings (2008-05-01) "If you don't discard a land card, Mox Diamond never enters. It won't trigger abilities that look for something entering, and you won't get the opportunity to tap it for mana." / Primordial Ooze's rulings (2004-10-04) "It becomes tapped even if the damage is prevented." / Smothering Tithe's rulings (2023-09-01) "If an opponent is instructed to draw multiple cards, that player draws all of them before deciding how many times to pay as the multiple triggered abilities from Smothering Tithe resolve." / Chaos Spewer's rulings (2025-11-17) "The creature you choose to put -1/-1 counters on doesn't have to have enough toughness to survive the process. For example, if you blight 2, you can choose to put the counters on a 1/1 creature you control." and "All of the -1/-1 counters must be put on a single creature. You can't choose to split them up between multiple creatures." and "If you can't place -1/-1 counters on any creatures you control (probably because you control no creatures), you can't choose to blight." and "If a creature that has +1/+1 counters on it receives enough -1/-1 counters to cause it to be destroyed by lethal damage or put into its owner's graveyard for having 0 or less toughness, effects that refer to the counters on that creature when it died will see all of those +1/+1 and -1/-1 counters." and "If a creature has +1/+1 counters and -1/-1 counters on it, state-based actions remove the same number of each so that it has only one kind of those counters on it. For example, if a creature has three +1/+1 counters on it and two -1/-1 counters are put on it, state-based actions will remove two of each of those kinds of counters, leaving the creature with just one +1/+1 counter." and "Once you've announced that you're casting a spell or activating an ability, players can't take actions until you've finished doing so. Notably, opponents can't try to destroy or otherwise remove your creatures to stop you from blighting as part of paying the cost of that spell or ability." / Temple of the Dragon Queen's rulings (2021-07-23) "A Dragon card is a card with the creature type Dragon in its type line. Similarly, a creature on the battlefield is a Dragon if it has the Dragon creature type. A card that has "Dragon" in the name (such as Temple of the Dragon Queen) isn't a Dragon card unless it also has the Dragon creature type." / Isu the Abominable's rulings (2022-12-02) "The top card of your library is still in your library and not in your hand. You can't discard cards from the top of your library or activate abilities of cards on top of your library that normally work in your hand." and "You must pay all costs and follow all timing rules for cards played from the top of your library this way. For example, you may play a snow land this way only while the stack is empty during one of your own main phases, and only if you haven't played a land yet this turn." / Erebos, Bleak-Hearted's rulings (2020-01-24) "Erebos’s last ability can target the creature you’ll sacrifice to pay its cost. In this case, the ability won’t resolve, but Erebos’s triggered ability will trigger." and "Counters put on a God remain on it while it’s not a creature, even if they have no effect." and "If one or more creatures you control die at the same time as Erebos, its triggered ability triggers for each of those creatures." and "Mana symbols in the text boxes of permanents you control don’t count toward your devotion to any color." and "If an effect causes a God to lose all abilities, its ability that causes it to stop being a creature still applies if appropriate." and "When a God enters the battlefield, your devotion to its color (including the mana symbols in the mana cost of the God itself) will determine if a creature entered the battlefield or not for abilities that trigger whenever a creature enters the battlefield." and "As a God enters the battlefield, your devotion to its color will determine whether any replacement effects that affect creatures entering the battlefield apply to that God. Because replacement effects are considered before the God is on the battlefield, the mana symbols in its mana cost won’t be counted when determining this." and "If you put an Aura on an opponent’s permanent, you still control the Aura, and mana symbols in its mana cost count towards your devotion." and "While resolving Erebos’s triggered ability, you can’t pay more than 2 life to draw more than one card." and "If a God stops being a creature, it loses the type creature and the creature type God. It continues to be a legendary enchantment." and "Colorless and generic mana symbols ({C}, {0}, {1}, {2}, {X}, and so on) in mana costs of permanents you control don’t count toward your devotion to any color." and "The abilities of Gods function as long as they’re on the battlefield, regardless of whether they’re creatures." and "If a God is attacking or blocking and it stops being a creature, it will be removed from combat. It won’t rejoin combat if it resumes being a creature later during that combat." and "If an activated ability or triggered ability has an effect that depends on your devotion to a color, you count the number of mana symbols of that color among the mana costs of permanents you control as the ability resolves. The permanent with that ability will be counted if it’s still on the battlefield at that time." and "Hybrid mana symbols, monocolored hybrid mana symbols, and Phyrexian mana symbols do count toward your devotion to their color(s)." and "The type-changing ability that can make a God not be a creature functions only on the battlefield. It’s always a creature card in other zones, regardless of your devotion to its color. It’s always a creature spell while it’s on the stack." / Emberwilde Djinn, Genesis, Mind Whip, Rent Is Due and Spitting Slug have no rulings. / the cards of the engine's limit named under Affects (added likewise; Imprison's first ruling and Winter's Chill's first say what triggers the abilities and which payments there are): Imprison's rulings (2004-10-04) "Both abilities are triggered abilities. The first one triggers on the activating of a creature ability, and the second triggers on declaration of attacking or blocking."; (2013-04-15) "A mana ability is an ability that (1) isn't a loyalty ability, (2) doesn't target, and (3) could add mana when it resolves." / Transmute Artifact's rulings (2004-10-04) "Because the "search" requires you to find a card with certain characteristics, you don't have to find the card if you don't want to." and "If the chosen artifact costs less than or the same as the sacrificed artifact, you simply put it onto the battlefield without paying any additional costs." and "You can't sacrifice more than one artifact to this spell." and "The one from the library enters when the spell is resolved, and this does not count as the casting of an artifact." and "Additional mana spent to cover the differences in mana costs is not part of the mana cost of this spell. It is spent during spell resolution."; (2011-01-01) "The sacrifice of an artifact is an effect of the spell, not a cost, which means it happens as the spell resolves. If Transmute Artifact is countered, you do not have to sacrifice an artifact." / Winter's Chill's rulings (2004-10-04) "The payments are made when the spell resolves. The three options are: pay {2} to let creature act as normal, pay {1} to have creature neither deal or receive damage, or pay nothing and the creature does deal and receive damage but it will be destroyed at end of combat."; (2013-09-20) "If a turn has multiple combat phases, this spell can be cast during any of them as long as it’s before the beginning of that phase’s Declare Blockers Step."
- Question: 732.6 names effects that say "[A] unless [B]". Is a payment worded "[player] may pay [B]. If [they] don't, [A]" (Chaos Spewer, Knight of the Mists, Mind Whip, Primordial Ooze, Smothering Tithe, Tidal Flats; the lands that enter tapped "if you don't" pay 2 life or reveal a card) one of them, so that declining it keeps a loop of otherwise mandatory actions going (a draw, 732.4), or is declining it an optional action that keeps the loop from being a draw (104.4b)?
- Decision: Decided by the reviewer of mutation-2's resolve.rs fresh sample (Dec 4), provisional; the engine's behavior before the review, now stated in its code. It is an "[A] unless [B]": a payment that does nothing either way is the [B] of one when the instruction after it does something only if no one paid ("If you don't, [A]"; "If you do, [C]. Otherwise, [A]", Spitting Slug, Mox Diamond, Rent Is Due; "enters tapped unless you revealed a Dragon card this way or you control a Dragon", Temple of the Dragon Queen), so declining it doesn't interrupt a stretch of mandatory actions (`mandatory-loop-detection`). Declining "you may pay [B]. If you do, [C]" alone (Erebos, Bleak-Hearted; Genesis; 178 cards in scope compile to that form) is an optional action, as is a decline that only offers the next of alternative payments ("pay {R}{R} or 2 life", Emberwilde Djinn; "pay {G}, {W}, or {U}", Isu the Abominable): until the review the engine counted every declined payment that does nothing of its own as an "unless", against `mandatory-loop-detection`.
- Alternatives: Read 732.6 by its words: only an effect that says "unless" (a payment compiled with an alternative, "[A] unless [B]") — declining an "If you don't" payment would be an optional action, and a loop with one would run to the action limit instead of being a draw.
- Why: "[A] unless [B]" and "you may [B]. If you don't, [A]" offer the same choice with the same results, and 732.6's reason (no player can be forced to perform [B] to break the loop, so the loop continues as though [A] were mandatory) holds for both. Provisional: the CR names only the "unless" wording, and no ruling speaks to it (every ruling of the cards named here read by work item register-sweep-5, Dec 4: none does, and Tidal Flats's and Knight of the Mists's describe paying as what keeps [A] from happening).
- Affects: in a loop, the 69 cards in scope with the form (most of them lands that enter tapped unless their controller pays life or reveals a card; Chaos Spewer, Knight of the Mists, Mind Whip, Mox Diamond, Primordial Ooze, Rent Is Due, Smothering Tithe, Spitting Slug, Tidal Flats, ...). Not yet followed by the engine (a latent gap, docs/agents/engine-gaps.md, "Handed over by register-sweep-5"): a payment that does something itself and also has an alternative is still an optional action, Imprison's two abilities and Transmute Artifact ("you may pay [B]. If you do, [C]. If you don't, [A]", compiled into one payment) and Winter's Chill's {1} ("may pay {1} or {2}. If that player doesn't, [A]. If that player pays only {1}, [C]"); none of them can be part of a loop of mandatory actions (spells, and Imprison's abilities triggered by an activation, an attack or a block).
- Code: `crates/mtg-engine/src/shortcuts.rs` (`unless_follows`, `is_unless_payment`, `UNLESS_FOLLOWS`, `mark_unless`); `crates/mtg-engine/src/resolve.rs` (`Effect::Seq`, `Effect::PayOptional`); `crates/mtg-engine/src/simultaneous.rs` (`run`, `plan`'s `Effect::PayOptional`).
- Tests: `tests/cr/r732_shortcuts.rs` (`a_loop_with_a_declined_if_you_dont_payment_is_a_draw`; the "If you do" side: `a_loop_with_a_declined_if_you_do_payment_isnt_a_draw`).

(`docs/interpretations/triggers-durations.md`; changed here: its Rules field (Vraska, Golgari Queen's rulings; the review: 610.4, 702.26b, 702.26g and Oubliette's rulings), its Decision's engine limits (the review: phasing undone) and its Tests line (the review's test))

### lookback-intervening-if-sees-the-board-before: The intervening "if" of an ability that looks back in time is checked, as it triggers, against the permanents immediately before the event
- Kind: interpretation
- Status: provisional
- Rules: 603.4 "A triggered ability may read “When/Whenever/At [trigger event], if [condition], [effect].” When the trigger event occurs, the ability checks whether the stated condition is true. The ability triggers only if it is; otherwise it does nothing. If the ability triggers, it checks the stated condition again as it resolves. ..." / 603.10 "Normally, objects that exist immediately after an event are checked to see if the event matched any trigger conditions, and continuous effects that exist at that time are used to determine what the trigger conditions are and what the objects involved in the event look like. However, some triggered abilities are exceptions to this rule; the game “looks back in time” to determine if those abilities trigger, using the existence of those abilities and the appearance of objects immediately prior to the event. ..." / 603.10a "Some zone-change triggers look back in time. These are leaves-the-battlefield abilities, abilities that trigger when a player sacrifices a permanent, abilities that trigger when a card leaves a graveyard, and abilities that trigger when an object that all players can see is put into a hand or library." / Lifeline's rulings: 2004-10-04 "It works for all players and has errata to remove the “your graveyard” text."; 2004-10-04 "It fails to bring the creature back if the creature is not still in the graveyard at the end of turn."; 2004-10-04 "The creature comes back even if Lifeline leaves the battlefield after triggering, but before it resolves."; 2004-10-04 "If multiple creatures are coming back, they come back one at a time, not all at once. This is because Lifeline triggered once for each creature and set up a separate “at end of turn” effect for each."; 2010-03-01 "If more than one creature is on the battlefield and all the creatures on the battlefield go to the graveyard at once, then none of them are returned at end of turn. This is because Lifeline’s ability has an intervening-if clause, which means that there must be at least one creature on the battlefield at the time the ability resolves." / Attendant of Vraska's rulings (2018-10-05): "The amount of life gained is equal to Attendant of Vraska’s power as it last existed on the battlefield."; "If you don’t control a Vraska planeswalker as Attendant of Vraska’s triggered ability resolves, possibly because Vraska left the battlefield at the same time as Attendant of Vraska, you won’t gain life."; "If Attendant of Vraska’s power was negative, you don’t lose or gain life." / Wretched Camel's rulings (2017-07-14): "For abilities that trigger only if you control a Desert or there is a Desert card in your graveyard, one condition must be true as the ability triggers and one must be true as the ability resolves. They don’t have to be the same condition, though. For example, you could sacrifice your only Desert after the ability triggers but before it has resolved."; "If an ability checks whether you control a Desert or there is a Desert card in your graveyard, having more than one doesn’t matter. Controlling one is the same as controlling five. There is also no extra bonus for both controlling one and having one in your graveyard." / Bridge from Below rulings (2018-12-07): "If Bridge from Below isn't in your graveyard immediately before a creature dies, its abilities won't trigger at all. If Bridge from Below isn't still in your graveyard as its first ability resolves, you won't create a token."; not about this: "While Bridge from Below is on the battlefield, it has no effect. It does something only if it's in a graveyard. Yes, this is a bit weird.", "If a nontoken creature you control and a creature an opponent controls die at the same time, you choose the order in which Bridge from Below's triggered abilities resolve. You can create a token before you exile Bridge from Below." and "Neither ability cares who controlled the creature that died, only which graveyard it was put into. This means that if an opponent controls a creature you own, its death causes Bridge from Below's first ability to trigger, not its second." / Kodama of the Center Tree rulings (2005-02-01): "Soulshift is a leaves the battlefield trigger, so the gamestate is referenced immediately before the Soulshift trigger to determine the value of X. Soulshift X includes Kodama of the Center Tree. So, X is always at least 1."; "Kodama of the Center Tree can return itself to its owner’s hand if you control five or more Spirits when it is put into a graveyard from the battlefield." / Drizzt Do'Urden ruling (2021-07-23), on "Whenever a creature dies, if it had power greater than Drizzt's power, ...": "Drizzt's last ability checks his power both at the time the creature dies and at the time the ability resolves. Notably, this means that if several creatures with power greater than Drizzt's die at the same time, Drizzt's ability will trigger that many times, but some of those abilities may not put counters on him as they resolve." / Xira, the Golden Sting ruling (2022-09-09), not about this: "The delayed triggered ability created as Xira's ability resolves will trigger even if Xira is no longer on the battlefield when that creature dies." / Elesh Norn, Grand Cenobite ruling (2017-11-17), not about this: "If a second Elesh Norn, Grand Cenobite comes under your control, you'll put one into its owner's graveyard due to the “legend rule” at the same time that any of your opponents' creatures getting -4/-4 are put into their owner's graveyard for having 0 or less toughness." / Wrath of God, Lightning Bolt, Planar Cleansing, Vraska, Golgari Queen, Murder, Grizzly Bears, Hill Giant, Gray Ogre and Llanowar Elves (the other cards of the tests) have no rulings on this; Fight for the Throne has none. / (Added by work item register-sweep-5, Dec 4, which found them missing here; not about this, they are about Vraska's own abilities:) Vraska, Golgari Queen's rulings (2018-10-05) "You choose whether to sacrifice a permanent (and which one to sacrifice) while Vraska's first ability is resolving. No player may take actions between the time you choose which permanent to sacrifice and the time you do so." and "If a permanent has {X} in its mana cost, X is considered to be 0." and "Tokens that aren't a copy of something else don't have a mana cost. Anything without a mana cost normally has a mana value of 0." / (Added by the review of work item register-sweep-5, Dec 4, for the phasing the look-back undoes:) 610.4 "Some one-shot effects cause a permanent to phase out “until” a specified event occurs. A second one-shot effect is created immediately after the specified event. This second one-shot effect causes the permanent to phase in." / 702.26b "If a permanent phases out, its status changes to “phased out.” Except for rules and effects that specifically mention phased-out permanents, a phased-out permanent is treated as though it does not exist. It can’t affect or be affected by anything else in the game. A permanent that phases out is removed from combat. (See rule 506.4.)" / 702.26g "When a permanent phases out, any Auras, Equipment, or Fortifications attached to that permanent phase out at the same time. This alternate way of phasing out is known as phasing out “indirectly.” An Aura, Equipment, or Fortification that phased out indirectly won’t phase in by itself, but instead phases in along with the permanent it’s attached to." / Oubliette's rulings (2020-08-07), all nine: "If Oubliette leaves the battlefield before its triggered ability resolves, the target creature won't be phased out or tapped." and "Abilities that trigger when a creature becomes tapped won't trigger when the creature phases in tapped." and "Choices made for permanents as they entered the battlefield are remembered when they phase in." and "Any one-shot effects that are waiting “until [this] leaves the battlefield,” such as that of Kitesail Freebooter, won't happen when a permanent phases out." and "While a permanent is phased out, it's treated as though it doesn't exist. It can't be the target of spells or abilities, its static abilities have no effect on the game, its triggered abilities can't trigger, it can't attack or block, and so on." and "A creature phased out by Oubliette doesn't phase in during its controller's untap step as normal. Rather, it phases in immediately after Oubliette leaves the battlefield." and "Phasing out doesn't cause any “leaves the battlefield” abilities to trigger. Similarly, phasing in won't cause any “enters the battlefield” abilities to trigger." and "Each Aura and Equipment attached to a permanent that's phasing out also phases out. They will phase in with that permanent and still be attached to it. Similarly, permanents that phase out with counters phase in with those counters." and "Any continuous effects with a “for as long as” duration such as that of Awakener Druid ignore phased-out objects. Any such effects will expire if their conditions are no longer met after ignoring the phased-out objects." / Planar Cleansing, the other card of the test, has no rulings.
- Question: Lifeline: "Whenever a creature dies, if another creature is on the battlefield, return the first card to the battlefield under its owner's control at the beginning of the next end step." Every creature dies at once. Does the ability trigger (the condition checked against the battlefield immediately before the event, as the look-back of 603.10 determines whether such abilities trigger) and then do nothing as it resolves, or not trigger at all (the condition checked immediately after the event)? The difference shows when a creature is put onto the battlefield while the abilities wait: then they return the creatures.
- Decision: Provisional (item triggers-fixes, Dec 4). For an ability that looks back in time (CR 603.10a), the trigger-time check of its intervening "if" sees the permanents as they were immediately before the event (those that left in the event as they last existed, without those that entered in it or later in the same flush of events), and the event's object as it was then (so the dying creature isn't "another creature"). Lifeline triggers for each creature when every creature dies at once and does nothing as it resolves unless a creature is on the battlefield then; the only creature dying alone doesn't trigger it. Conditions not about the battlefield (life totals, cards in hands, this turn's events) are read as before. Attendant of Vraska dying at the same time as the only Vraska planeswalker its controller controls triggers, and does nothing as it resolves unless a Vraska is on the battlefield under that player's control then (its ruling). The permanents that stayed are seen as they looked immediately before the event too (603.10: "the appearance of objects immediately prior to the event"; since item triggers-fixes-2, Dec 4): Drizzt Do'Urden's "if it had power greater than Drizzt's power", with Elesh Norn, Grand Cenobite (4/7, "Other creatures you control get +2/+2") dying, compares her 4 power with Drizzt's 5 before the event, so the ability doesn't trigger (before, his 3 after it, and he got a counter); as it resolves, Drizzt's ruling has the check made again against his power then. A delayed triggered ability's intervening "if" is an intervening "if" too (CR 603.4, 603.7): the compiler puts it in the trigger condition and the body (Fight for the Throne's "When the creature an opponent controls dies this turn, if you control your commander, you become the monarch.", before Dec 4 checked only as it resolved), and a delayed ability that looks back checks it against the game immediately before the event: Fight for the Throne's fight killing both the commander and the opponent's creature triggers the ability, which makes its controller the monarch only if they control their commander again as it resolves. The trigger condition of such an ability is checked against the same game, as CR 603.10 says outright (since the review of item triggers-fixes-2, Dec 4: Kraven the Hunter's "a creature an opponent controls with the greatest power among creatures that player controls dies" compares the creature with those dying with it). Engine limits: the permanents' appearance (`LookbackSnapshot::appearance`) is kept by a zone change that can be looked back at only while a triggered ability that can look back and has an intervening "if" functions, or a delayed one waits (`may_look_back`; since the review of item triggers-fixes-2, Dec 4: before, while any triggered ability with an intervening "if" functioned, and never for a delayed one); a batch's events use the appearance of its first zone change that kept one; a permanent that left in a later batch of the same events is seen as it last existed then. Phasing from the batch of the event on is undone too (since the review of item register-sweep-5, Dec 4; before, it wasn't): a permanent phased out "until" a permanent leaves the battlefield phases in immediately after that event (CR 610.4), and before it the permanent was treated as though it didn't exist (702.26b), so Lifeline doesn't trigger when Planar Cleansing destroys it, Oubliette and the only creature at once, though Oubliette's creature has phased in by the time the engine looks for triggers (Oubliette's ruling: "it phases in immediately after Oubliette leaves the battlefield"); what phased in with such a permanent, attached to it (702.26g), is left out with it, and a permanent that phased out in those events is seen as it was before.
- Alternatives: Check the condition immediately after the event, for every ability (the engine before Dec 4): Lifeline wouldn't trigger when every creature dies at once, so a creature put onto the battlefield in response couldn't bring them back; the same visible outcome as the ruling's in every game without such a response.
- Why: 603.10 makes the game look back "to determine if those abilities trigger", and the intervening "if" is part of whether an ability triggers (603.4: "The ability triggers only if it is"). Two rulings suppose the ability triggered when the permanents the condition is about left the battlefield at the same time as the event: Lifeline's 2010 ruling explains why nothing returns by the check "at the time the ability resolves" (under the other reading the explanation would be that it never triggers), and Attendant of Vraska's 2018 ruling speaks of the ability resolving when "Vraska left the battlefield at the same time as Attendant of Vraska", which only the check against the game immediately before the event lets it trigger for. Bridge from Below's ruling looks at the game "immediately before a creature dies" for whether its abilities (with their intervening "if" about the card itself) trigger, and Kodama of the Center Tree's has the game state "referenced immediately before" for a leaves-the-battlefield trigger's X. No rule says in so many words which moment the trigger-time check of a look-back ability uses, so the entry stays provisional.
- Affects: Lifeline, Attendant of Vraska, Drizzt Do'Urden (a creature that pumped him dying), Fight for the Throne and Xira, the Golden Sting (delayed abilities; Xira's ruling, 2022-09-09: "The delayed triggered ability created as Xira's ability resolves will trigger even if Xira is no longer on the battlefield when that creature dies.") and Wretched Camel ("if you control a Desert or there is a Desert card in your graveyard"), the compiled abilities with such a condition about the battlefield (the pool was searched for leaves-the-battlefield, dies, sacrifice, leaves-a-graveyard, put-into-a-hand-or-library, countered, unattached and loses-the-game triggers with an intervening "if" about permanents); every other look-back ability with an intervening "if" about the permanents on the battlefield, or about the event's object (Urza's Miter's "if it wasn't sacrificed" reads the same either way).
- Code: `crates/mtg-engine/src/triggers.rs` (`battlefield_before`, `appearance_before`, `Game::eval_intervening` and `Game::looking_back_at`, used by `detect_triggers`, the delayed triggers' detection with `delayed_intervening`, and `check_batch_triggers`; `Game::lookback_battlefield`, `Game::lookback_appearance`); `crates/mtg-engine/src/actions.rs` (`Game::lookback_snapshot`, `LookbackSnapshot::appearance`, kept while `triggers::may_look_back` finds an ability that needs it); `crates/mtg-engine/src/eval.rs` (`Ctx::battlefield_before`, read by `objects_matching_anywhere`); `crates/mtg-engine/src/oracle/patterns/delayed_grammar.rs` (`referent_trigger`: a delayed ability's intervening "if").
- Tests: `tests/cards/m_lifeline.rs` (`creatures_dying_all_at_once_trigger_it_and_return_if_a_creature_entered_in_response`, `the_only_creature_dying_doesnt_trigger_it`); `tests/cr/r603_010_lookback_intervening_if.rs` (`attendant_of_vraska_dying_with_vraska_triggers_and_does_nothing`, `drizzt_compares_a_dying_elesh_norns_power_with_his_own_before_she_left`, `fight_for_the_throne_looks_back_at_a_commander_dying_in_the_fight`, `the_appearance_is_kept_only_for_an_intervening_if_that_can_look_back`); `tests/cards/register_sweep_5.rs` (`a_creature_phasing_in_as_oubliette_leaves_wasnt_there_for_lifelines_look_back`).

(`docs/interpretations/players-multiplayer.md`; changed here: its Rules field (every ruling of the cards it names); changed in the window by triggers-fixes (Cryoshatter))

### range-damage-received-events: The event of "[a permanent] is dealt damage" is the permanent being dealt damage; the source isn't part of it (CR 801.7)
- Kind: interpretation
- Status: provisional
- Rules: 801.7 "A triggered ability doesn’t trigger unless its trigger event happens entirely within the range of influence of its source’s controller." and its example (quoted in `range-combat-conditions-combined`): "Whenever enchanted creature becomes blocked" triggers "because the entire event (Runeclaw Bear becomes blocked) happens within Rob’s range of influence", "Whenever enchanted creature becomes blocked by a creature" doesn't, "because that event includes the blocking creature, which is out of Rob’s range." / 120.1 "Objects can deal damage to battles, creatures, planeswalkers, and players. ... An object that deals damage is the source of that damage." / 801.13b "If a spell or ability creates an effect that prevents damage that would be dealt by a source, it can affect only sources within the spell or ability’s controller’s range of influence. If a spell or ability creates an effect that prevents damage that would be dealt to a permanent or player, it can affect only permanents and players within the spell or ability’s controller’s range of influence. If a spell or ability creates an effect that prevents damage, but neither the source nor the would-be recipient of the damage is specified, it prevents damage only if both the source and recipient of that damage are within the spell or ability’s controller’s range of influence." / Rulings that make the event the permanent being dealt damage, however many sources deal it: Pain for All (2025-07-25): "If the enchanted creature is dealt damage by multiple sources at once, such as by two creatures blocking it, Pain for All’s last ability triggers only once. ..."; Boros Reckoner (2017-03-14): "If Boros Reckoner is dealt damage by multiple sources at once, such as by two creatures blocking it, its ability triggers once and one target is dealt that much damage."; Volatile Rig (2012-10-01): "If Volatile Rig is dealt damage by multiple sources at the same time (for example, multiple blocking creatures), its first triggered ability will trigger only once."; Rite of Passage (2004-12-01): "If the creature is dealt damage by more than one source at the same time, it gets only one counter."; Flumph (2021-07-23), Wrathful Raptors (2023-11-10), Screaming Nemesis (2024-09-20) and Zalto, Fire Giant Duke (2021-07-23) say the same (quoted word for word by work item register-sweep-5, Dec 4, which found them missing here, with Grievous Wound's, for a player: Flumph (2021-07-23): "Flumph's ability only triggers once each time it is dealt damage, even if multiple sources are dealing damage to it at once."; Wrathful Raptors (2023-11-10): "If multiple sources deal damage to a Dinosaur you control while you control Wrathful Raptors, most likely because multiple creatures blocked that Dinosaur, Wrathful Raptors's last ability triggers only once."; Screaming Nemesis (2024-09-20): "If Screaming Nemesis is dealt damage by multiple sources at once, such as by two creatures blocking it, its last ability triggers once and one target is dealt that much damage."; Zalto, Fire Giant Duke (2021-07-23): "If Zalto is dealt damage by multiple sources at the same time (usually creatures blocking it), you will only venture into the dungeon once."; Grievous Wound (2024-09-20): "Grievous Wound's last ability triggers only once whenever enchanted player is dealt combat damage, no matter how many creatures deal combat damage to them at the same time."). Binding Agony, the card of the test, has no rulings; Cryoshatter's rulings (2025-07-25), none of which speaks of a range of influence: "If the enchanted creature is tapped as a cost to cast a spell or to activate an ability that’s not a mana ability, Cryoshatter’s last ability will go on the stack on top of that spell or activated ability. Cryoshatter’s last ability resolves first (destroying that creature), then the spell or activated ability resolves."; "Cryoshatter may target and may enchant a creature that’s already tapped. An ability that triggers when a creature “becomes tapped” won’t trigger until the creature changes from being untapped to being tapped."; "If the enchanted creature is tapped as a cost to activate a mana ability, the mana ability resolves immediately, then Cryoshatter’s last ability goes on the stack."; "When the enchanted creature becomes tapped or is dealt damage, Cryoshatter’s last ability triggers. That creature will be destroyed when the ability resolves, even if Cryoshatter has left the battlefield or is somehow enchanting a different creature by then."; "A creature with trample blocked by a creature enchanted with Cryoshatter still needs to assign damage equal to the enchanted creature’s toughness (minus any damage already marked on the enchanted creature) before trampling over to a player, planeswalker, or battle."; no ruling of the 74 pool cards with an "is dealt damage" trigger, and none in the data, speaks of a range of influence and damage. / (Added by work item register-sweep-5, Dec 4, which found them missing here: the other rulings of the cards this entry names, all dates; none speaks of a range of influence or of the source of the damage:) Boros Reckoner's rulings (2017-03-14) "Boros Reckoner's first ability will trigger even if it is dealt lethal damage. For example, if it blocks a 7/7 creature, its ability will trigger and Boros Reckoner will deal 7 damage to the target." and "Damage dealt by Boros Reckoner due to its first ability isn't combat damage, even if it was combat damage that caused that ability to trigger." / Pain for All's rulings (2025-07-25) "If lethal damage is dealt to the enchanted creature, Pain for All’s last ability still triggers." and "If the enchanted creature leaves the battlefield before Pain for All’s second ability resolves, use its power as it last existed on the battlefield to determine how much damage is dealt." / Rite of Passage's rulings (2004-12-01) "The creature doesn’t get a counter if all the damage that would be dealt to it is prevented." / Flumph's rulings (2021-07-23) "Flumph's ability will trigger even if it is dealt lethal damage." and "If the opponent is somehow an illegal target for Flumph's ability when it tries to resolve, neither player will draw a card." and "Flumph's triggered ability is not optional. You must target an opponent if able." / Wrathful Raptors's rulings (2023-11-10) "If Wrathful Raptors and one or more other Dinosaurs you control are dealt damage at the same time, Wrathful Raptors's ability triggers for itself and for each of those Dinosaurs, regardless of whether or not Wrathful Raptors was dealt lethal damage." and "If lethal damage is dealt to a Dinosaur you control while you control Wrathful Raptors, Wrathful Raptors's last ability still triggers." and ""Any target that isn't a Dinosaur" means any non-Dinosaur creature, any planeswalker or battle, or any player (no matter how old they are)." / Screaming Nemesis's rulings (2024-09-20) "If an effect says to set a player's life total to a number that's higher than their current life total while they're affected by Screaming Nemesis's last ability, their life total won't change." and "Spells and abilities that cause a player affected by Screaming Nemesis's last ability to gain life still resolve. That player won't gain life, but any other effects of that spell or ability will happen." and "Once Screaming Nemesis's last ability causes it to deal damage to a player, that player won't be able to gain life for the rest of the game. It doesn't matter if Screaming Nemesis remains on the battlefield or not." and "If lethal damage is dealt to Screaming Nemesis, its last ability still triggers." / Grievous Wound's rulings (2024-09-20) "If an effect says to set the enchanted player's life total to a number that's higher than their current life total, that player's life total won't change." and "Spells and abilities that cause the enchanted player to gain life still resolve while Grievous Wound is on the battlefield. The enchanted player won't gain life, but any other effects of that spell or ability will still happen." and "Grievous Wound's last ability triggers and resolves after the damage is dealt. For example, if the enchanted player has 10 life and is dealt 1 damage, that damage will reduce their life total to 9. Then Grievous Wound's ability will cause that player to lose 5 life, leaving their life total at 4." / Zalto, Fire Giant Duke's rulings (2021-07-23) "You can only move forward (well, downward) in a dungeon, never backwards or sideways." and "Moving into a dungeon room will cause its room ability to trigger." and "To venture into the dungeon, a player moves their venture marker into the next room of the dungeon they are currently in. If they aren't currently in a dungeon, that player instead chooses a dungeon card from outside the game, puts it into the command zone, and moves their venture marker onto the first room." and "Once you resolve the last room ability of a dungeon, that dungeon is now completed and is removed from the game." and "If Zalto is dealt lethal damage, you will still get to venture into the dungeon." and "If you somehow venture into the dungeon while a room's ability is on the stack, you will continue on in the dungeon. If you're already in the last room, complete that dungeon and start a new one." and "Dungeons are removed from the game as a state-based action." and "The player venturing into the dungeon chooses which dungeon they will venture into. They may choose a dungeon that they have already completed this game." and "Choosing the dungeon or room to venture into is part of resolving the venture into the dungeon keyword action. Once that choice is made, players may not respond until after the appropriate room ability has triggered." and "Dungeon cards are not part of a player's deck or sideboard. In both constructed and limited formats, players can use any dungeon card when they venture into the dungeon." and "A player may only have one dungeon in the command zone at a time."
- Question: With the limited range of influence option, is the source of the damage part of the trigger event "[a permanent] is dealt damage" (Binding Agony: "Whenever enchanted creature is dealt damage, this Aura deals that much damage to that creature's controller.")? If it is, a third player's creature dealing damage to the enchanted creature doesn't trigger the Aura when it's out of the Aura controller's range.
- Decision: No. The event is the permanent being dealt damage, and it happens within a player's range of influence if the permanent is within it, whatever dealt the damage. (No compiled wording names the source: "is dealt damage by a creature" isn't supported; a qualifier that may name it would keep it, as in `range-combat-conditions-combined`.) The same holds for "is dealt damage" as an alternative of another kind of event (Cryoshatter's "When enchanted creature becomes tapped or is dealt damage"): when the event matched it, the source isn't part of the event (since item triggers-fixes, Dec 4; before, the engine kept the source whichever alternative matched, `docs/MUTATION.md`, triggers.rs half 2, M4).
- Alternatives: The source is part of the event (the engine's behavior before this entry, which checked the first source of a "one or more" batch only): an ability about a permanent within range doesn't trigger when a source out of range damages it, as 801.13b keeps a prevention effect that names neither from preventing damage between a source and a recipient unless both are within range.
- Why: As in CR 801.7's example and `range-combat-trigger-events`, the event consists of what the trigger condition describes; "is dealt damage" names the recipient, not the source ("is dealt damage by a creature" would name both, like "becomes blocked by a creature"). The rulings above treat the damage from several sources at once as one event of the permanent being dealt damage, which wouldn't be the case if each source were a party to it. 801.13b is about prevention effects, which apply to damage events rather than triggering on them, and it distinguishes effects that specify the source or the recipient from those that specify neither; an "is dealt damage" trigger specifies the recipient. A reasonable judge could still count the source as part of "damage being dealt". Found by the triggers.rs mutation run (work item mutation-2, half 2): the survivor `1706:25` (the source of "is dealt damage") was the mutant that gave this result.
- Affects: games with the limited range of influence option only: "is dealt damage" abilities about a permanent within the controller's range damaged by a source out of it (Binding Agony, Pain for All, Grievous Wound, Mortal Wound and the other Auras; Cryoshatter; a permanent's own ability when a source out of its controller's range damages it).
- Code: `crates/mtg-engine/src/multiplayer/range.rs` (`trigger_in_range`, `names_only_its_object`); for an alternative, `EventInfo::alternative` (`crates/mtg-engine/src/object.rs`, recorded in `crates/mtg-engine/src/triggers.rs`).
- Tests: `tests/cr/r801_trigger_event_parties.rs` (`is_dealt_damage_ignores_a_source_out_of_range`, `an_alternative_that_matched_decides_the_parties_cryoshatter`).

(`docs/interpretations/players-multiplayer.md`; changed here: its Rules field (every ruling of the cards it names); changed in the window by triggers-fixes and triggers-fixes-2 (alternatives of another kind, the qualifier scan))

### range-combat-conditions-combined: "Attacks and isn't blocked", "attacks alone", alternatives of the combat conditions and turn qualifiers on them name the creature alone too (CR 801.7)
- Kind: interpretation
- Status: provisional
- Rules: 801.7 "A triggered ability doesn’t trigger unless its trigger event happens entirely within the range of influence of its source’s controller." and its example: "The ability of Rob’s first Aura triggers because the entire event (Runeclaw Bear becomes blocked) happens within Rob’s range of influence. The ability of Rob’s second Aura doesn’t trigger, however, because that event includes the blocking creature, which is out of Rob’s range." / 509.3g "An ability that reads “Whenever [a creature] attacks and isn’t blocked, . . .” triggers if no creatures are declared as blockers for that creature. ..." / 506.5 "A creature attacks alone if it’s the only creature declared as an attacker during the declare attackers step. ..." / Luminous Wake rulings (2010-06-15): "When the enchanted creature blocks, Luminous Wake’s ability triggers just once, even if that creature somehow blocked multiple attacking creatures." and "The controller of Luminous Wake (who is not necessarily the controller of the enchanted creature) controls the triggered ability and gains life when it resolves. ..." / Barreling Attack rulings (2004-10-04, 2012-05-01) and Cloak of Confusion's, Farrel's Mantle's, Bilbo's Ring's and the other named cards' rulings say nothing of a range of influence; no ruling in the data speaks of a range of influence and a combat trigger (the six that mention a range of influence are about winning the game, Blood Tyrant's and Withengar Unbound's, or a draw, Divine Intervention's, life totals, Arbiter of Knollridge's, "for each player", Benediction of Moons's, and Imperial Mask's tokens). / (Added by work item register-sweep-5, Dec 4, which found them missing here: every ruling of the cards this entry names, all dates, word for word. The six that mention a range of influence, summarized above:) Blood Tyrant's rulings (2009-02-01) "In a multiplayer game using the limited range of influence option (such as a Grand Melee game), if a spell or ability says that you win the game, it instead causes all of your opponents within your range of influence to lose the game. This is another way by which Blood Tyrant’s third ability can trigger." / Withengar Unbound's rulings (2011-01-22) "In a multiplayer game using the limited range of influence option (such as a Grand Melee game), if a spell or ability says that you win the game, it instead causes all of your opponents within your range of influence to lose the game. This is another way by which Withengar's ability can trigger." / Divine Intervention's rulings (2009-10-01) "In a multiplayer game played with the limited range of influence option, Divine Intervention won’t necessarily end the entire game when its third ability resolves. All players within range of Divine Intervention will leave the game. They’ll neither win nor lose; as far as they’re concerned, the result of the game is a draw. All other players will continue playing." / Arbiter of Knollridge's rulings (2007-10-01) "In other multiplayer formats, each player's life total is set to the highest life total within their range of influence. These changes happen at the same time. For example, if each player has a range of influence of one, and the players in the game are Alice (4 life), Barry (8 life), Carrie (11 life), and Doug (7 life), in that order, then Alice's life total will become 8 and Barry and Doug's life totals will each become 11." / Benediction of Moons's rulings (2006-02-01) ""For each player" means for each player currently in the game, which is normally two. A Two-Headed Giant game has four players. In a Free-for-All multiplayer game, players who have been eliminated or who are outside your range of influence don't count toward the total." / Imperial Mask's rulings (2007-05-01) "Only teammates within the range of influence of Imperial Mask's controller will get a token. Imperial Mask's controller doesn't get a token; that player just gets the Imperial Mask." / the others, none about a range of influence (Godsend's and Infinite Authority's count the triggers, Seraphic Greatsword's and Sigil of Valor's say what their conditions look at, Cloak of Confusion's and Farrel's Mantle's when "attacks and isn't blocked" triggers):) Barreling Attack's rulings (2004-10-04) "Both the +1/+1 and trample last only until end of turn."; (2012-05-01) "Upon resolution, this gives the targeted creature trample and creates a delayed-triggered ability that will trigger when the creature becomes blocked. The creature will get +1/+1 for each creature blocking it as that ability resolves. This means that if Barreling Attack is cast after blockers are declared, the targeted creature will gain trample but won’t be able to get +1/+1 because it’s too late for the ability to trigger (unless there is another combat phase in the turn)." / Cloak of Confusion's rulings (2013-04-15) "An ability that triggers when something “attacks and isn’t blocked” triggers in the declare blockers step after blockers are declared if (1) that creature is attacking and (2) no creatures are declared to block it. It will trigger even if that creature was put onto the battlefield attacking rather than having been declared as an attacker in the declare attackers step." / Farrel's Mantle's rulings (2004-10-04) "If you put this on your opponent’s creature, they decide whether or not to make their creature deal no damage to you."; (2008-10-01) "If the same creature is enchanted with more than one Farrel’s Mantle, they’ll each trigger if that creature attacks and isn’t blocked. The creature’s controller may have it deal damage multiple times. As long as the enchanted creature’s controller chooses to use Farrel’s Mantle’s ability at least once to deal damage, the enchanted creature will deal no combat damage." and "If the enchanted creature’s controller chooses to have it deal no combat damage, that combat damage is not prevented. It’s simply not dealt. A creature whose damage can’t be prevented (such as Excruciator) would deal no combat damage this way." and "This ability resolves during the declare blockers step. If the damage dealt this way is enough to destroy an attacking or blocking creature, that other creature won’t be around to deal its combat damage."; (2011-01-25) "The enchanted creature’s controller cannot choose to have the enchanted creature deal damage to itself. If there are no other creatures on the battlefield, then a legal target cannot be chosen so the ability does nothing."; (2013-04-15) "An ability that triggers when something “attacks and isn’t blocked” triggers in the declare blockers step after blockers are declared if (1) that creature is attacking and (2) no creatures are declared to block it. It will trigger even if that creature was put onto the battlefield attacking rather than having been declared as an attacker in the declare attackers step." / Reaper's Talisman's rulings (2021-07-23) "When the equipped creature attacks alone, it causes both abilities to trigger." / Sigil of Valor's rulings (2015-06-22) "Count the number of creatures you control other than the equipped creature as Sigil of Valor's ability resolves to determine the amount of the bonus. Once the ability resolves, the bonus won't change, even if the number of creatures you control does." and "A creature attacks alone if it's the only creature declared as an attacker during the declare attackers step (including creatures controlled by your teammates, if applicable). For example, Sigil of Valor's ability won't trigger if you attack with multiple creatures and all but one of them are removed from combat." / Godsend's rulings (2014-04-26) "If Godsend leaves the battlefield, and later another Godsend enters the battlefield, it is a new object (even if the two were represented by the same card). The new Godsend won't stop opponents from casting cards with the same name as cards exiled with the first one." and "Godsend's triggered ability doesn't target any creature. You could exile a creature with protection from white, for example. You choose which creature to exile when the ability resolves." and "Godsend's triggered ability will trigger only once no matter how many creatures the equipped creature blocks or becomes blocked by." and "If Godsend exiles a land card (perhaps because it was turned into a creature and then blocked or was blocked by the equipped creature), opponents can still play land cards with the same name as the exiled card. Godsend stops only the casting of spells." / Infinite Authority's rulings (2004-10-04) "The enchanted creature gets a +1/+1 counter for each creature that triggers the ability."; (2006-10-15) "Moving the enchantment after the ability triggers will not affect which creatures are affected." / Seraphic Greatsword's rulings (2020-11-10) "Seraphic Greatsword's triggered ability won't trigger if the equipped creature attacks a planeswalker controlled by the player with the most life." and "Once the triggered ability triggers, it doesn't matter what happens to players' life totals before the ability resolves. You'll create an Angel token even if the player the equipped creature attacked doesn't have the most life as the ability resolves." and "Although the Angel token created by the triggered ability is attacking, it was never declared as an attacking creature (for the purposes of abilities that trigger whenever a creature attacks, for example)." / Warrior's Resolve's rulings (2025-10-02) "A creature's training ability triggers only when both that creature and a creature with greater power are declared as attackers. Increasing a creature's power after attackers are declared won't cause a training ability to trigger." and "Once a creature's training ability has triggered, destroying the other attacking creature or reducing its power won't stop the creature with training from getting a +1/+1 counter." and "Warrior's Resolve's last ability checks at the moment it would trigger to see if any creatures you currently control with one or more +1/+1 counters on them attacked this turn. If none did, the ability won't trigger at all. It doesn't matter if the creatures had +1/+1 counters on them when they attacked." / Imprison's rulings (2004-10-04) "Both abilities are triggered abilities. The first one triggers on the activating of a creature ability, and the second triggers on declaration of attacking or blocking."; (2013-04-15) "A mana ability is an ability that (1) isn't a loyalty ability, (2) doesn't target, and (3) could add mana when it resolves." / Primal Cocoon's rulings (2010-08-15) "The counters are put on the creature, not on Primal Cocoon. They'll stay on the creature even after Primal Cocoon is sacrificed or otherwise stops enchanting that creature." and "Primal Cocoon's first triggered ability triggers at the beginning of the upkeep of Primal Cocoon's controller (who is not necessarily the enchanted creature's controller)." / Blood Tyrant's rulings (2009-02-01) "Blood Tyrant’s second ability causes each player to lose 1 life, including you. Blood Tyrant will count each player’s life loss, including yours, when determining how many +1/+1 counters it gets." and "Blood Tyrant’s third ability will trigger no matter how a player loses the game: due to a state-based action (as a result of having a life total of 0 or less, trying to draw a card from an empty library, or having ten poison counters), a spell or ability that says that player loses the game, a concession, or a game loss awarded by a judge." / Withengar Unbound's rulings (2011-01-22) "The "legend rule" checks only for permanents with exactly the same name. Elbrus, the Binding Blade and Withengar Unbound can be on the battlefield at the same time without either going to its owner's graveyard." and "Withengar's triggered ability will trigger no matter how a player loses the game: due to a state-based action (as a result of having a life total of 0 or less, trying to draw a card from an empty library, or having ten poison counters), a spell or ability that says that player loses the game, a concession, or a game loss awarded by a judge." and "Elbrus will transform even if you are unable to unattach it (most likely because the equipped creature died)." / Divine Intervention's rulings (2009-10-01) "Divine Intervention’s third ability triggers only if its controller removes the last intervention counter from it. It doesn’t matter how that happens. For example, if you control Divine Intervention and the last intervention counter is removed as a result of a Clockspinning you control, the ability will trigger. On the other hand, if the last intervention counter is removed as a result of a Clockspinning another player controls, the ability won’t trigger (and won’t ever be able to)." and "When Divine Intervention’s third ability resolves, the game ends immediately. The game is a draw, meaning neither player wins and neither player loses." / Arbiter of Knollridge's rulings (2007-10-01) "Abilities that trigger when a player gains life may trigger as a result of this ability."; (2010-06-15) "In a Two-Headed Giant game, each team chooses one person on that team to gain the appropriate amount of life. This basically means that the triggered ability will set the life total of each team to that of the team with the highest life total." / Imperial Mask's rulings (2007-05-01) "Each Imperial Mask permanent is independent and affects only its controller and the opponents of its controller." and "If Imperial Mask becomes a copy of something else after the ability triggers but before it resolves, the tokens will enter as copies of whatever the ex-Imperial Mask is now. If Imperial Mask became a copy of something else and then left the battlefield, the tokens will enter as copies of whatever it was copying when it last existed on the battlefield." and "This card creates tokens that enter as enchantments, not creatures." and "If Imperial Mask has left the battlefield by the time the triggered ability resolves, the tokens will still enter as copies of Imperial Mask."
- Question: `range-combat-trigger-events` (decided by the user, Oct 21) makes the event of "[a creature] attacks", "blocks", "becomes blocked" and "blocks or becomes blocked" the creature alone. Does the same hold for the other combat conditions that name no other party, "attacks and isn't blocked" (Cloak of Confusion, Farrel's Mantle) and "attacks alone" (Bilbo's Ring, Reaper's Talisman), for alternatives of such conditions ("Whenever enchanted creature attacks or blocks", Luminous Wake, Contaminated Bond, Nettling Curse, Imprison), and for them under a qualifier that names no other party either ("for the first time each turn", "during your turn", "this turn": Barreling Attack's "When that creature becomes blocked this turn")?
- Decision: Yes. The event of each of these is the creature attacking (without being blocked, or alone), blocking or becoming blocked, and it happens within a player's range of influence if the creature is within it: the player or planeswalker it attacks, the other attackers and the creatures it blocks or is blocked by aren't part of it. Alternatives each of which names the creature alone, and the qualifiers "for the first time each turn", "this turn", "this combat", "until your next turn", "during your turn" and "during an opponent's turn", keep that. A qualifier with any other condition may name another party and is treated as naming it: "blocks or becomes blocked by one or more creatures" (Godsend) and "attacks a player and isn't blocked" keep the blockers and the player in the event, as "becomes blocked by a creature" and "attacks a player" do under `range-combat-trigger-events`. Of an ability with alternatives of different kinds ("enters or attacks"), the alternative the event matched decides which parties are part of the event (since item triggers-fixes, Dec 4: the engine records it, `EventInfo::alternative`; before, every party was kept whichever alternative matched, `docs/MUTATION.md`, triggers.rs half 2, M4). Left conservative: an alternative list inside an alternative, and a "one or more" batch whose events matched different alternatives of one condition ("one or more creatures fight or become blocked"), keep every party unless each alternative names only its object. A combat condition under a qualifier other than the turn ones keeps every party too; no pool card shows the difference (item triggers-fixes-2's scan, Dec 4: the qualifiers on another object's combat condition, Infinite Authority's "blocks or becomes blocked by a creature with toughness 3 or less", No Quarter's "blocks a creature with lesser power", Seraphic Greatsword's "attacks the player with the most life or tied for most life", Warrior's Resolve's "attacks with another creature with greater power", each name another party, and a creature's own "attacks while saddled" attacks only players within its controller's range, CR 801.3).
- Alternatives: Apply the decided reading to the four bare conditions only (the engine's behavior before this entry): Luminous Wake on another player's creature then doesn't trigger when that creature blocks a creature of a player out of its controller's range, nor when it attacks such a player, though each alternative alone ("attacks", "blocks") would trigger; and "attacks and isn't blocked" counts the defending player. That makes "attacks or blocks" narrower than either of its halves, which no reading of 603.2 ("Whenever a game event or game state matches a triggered ability’s trigger event") supports.
- Why: The user's reason for `range-combat-trigger-events` is that "the event consists of what the trigger condition describes"; "attacks and isn't blocked" and "attacks alone" are worded like "attacks", without the defending player, and an ability with alternatives triggers on the event that matched one of them, which is that alternative's event. A turn qualifier describes when the event happens, not another party to it. Found by the triggers.rs mutation run (work item mutation-2, half 2): the survivors `1569:25` (the defending player of "attacks and isn't blocked") and `1583:25` (the creature a creature with "attacks or blocks" blocks) were the mutants that gave this result.
- Affects: games with the limited range of influence option only (CR 801; Emperor, Grand Melee): "attacks or blocks" Auras and Equipment (Luminous Wake, Contaminated Bond, Nettling Curse, Sinister Possession, Imprison, Primal Cocoon, Cunning, Super-Soldier Serum, Wand of Orcus), "attacks and isn't blocked" (Farrel's Mantle; not Cloak of Confusion, which enchants only a creature its controller controls, and such a creature attacks only players within that range, CR 801.3), "attacks alone" (Bilbo's Ring, Reaper's Talisman, Sigil of Valor, S.H.I.E.L.D. Spy Kit), Barreling Attack's delayed ability, on another player's creature fighting a player out of the ability's controller's range.
- Code: `crates/mtg-engine/src/multiplayer/range.rs` (`trigger_in_range`, `names_only_its_object`); the alternative that matched: `crates/mtg-engine/src/object.rs` (`EventInfo::alternative`), recorded by `crates/mtg-engine/src/triggers.rs` (the `AnyOf` arm of `trigger_event_infos`; `check_batch_triggers` for batched alternatives).
- Tests: `tests/cr/r801_trigger_event_parties.rs` (`attacks_and_isnt_blocked_and_attacks_alone_ignore_the_defending_player_out_of_range`, `attacks_or_blocks_ignores_the_other_party_out_of_range`, `a_qualifier_naming_the_blocking_creatures_keeps_them_in_the_event`, `barreling_attacks_delayed_ability_ignores_blockers_out_of_range`, `an_attack_matching_an_alternative_of_another_kind_ignores_the_defending_player`).

(`docs/interpretations/characteristics-layers.md`; new in the window (gaps-fixes-5), unchanged here)

### entering-counters-after-what-the-effect-says-it-is: The counters a permanent enters with are later than the effect saying what it "is" as it enters
- Kind: interpretation
- Status: provisional
- Rules: 611.2e "If a resolving spell or ability both puts a nontoken permanent onto the battlefield and creates a continuous effect stating that the permanent “is [characteristic],” that it “has [characteristic],” or that it doesn’t have a particular characteristic, that continuous effect applies simultaneously with the permanent entering the battlefield. ..." / 613.7b "A continuous effect generated by the resolution of a spell or ability receives a timestamp at the time it’s created." / 613.7c "Each counter receives a timestamp as it’s put on an object or player. ..." / 122.1b "A keyword counter on a permanent or on a card in a zone other than the battlefield causes that object to gain that keyword. ..." / 614.12 (the permanent as it would exist on the battlefield)
- Question: An effect puts a permanent onto the battlefield with a keyword counter and says what it is or doesn't have ("with a flying counter on it; it loses flying", a 611.2e effect). Both apply as it enters; no rule orders the effect's timestamp against the counter's (613.7m orders objects, 613.7n a static ability against the resolving effect). Which is later in layer 6?
- Decision: The counters it enters with are later (`perform_move` creates the 611.2e effect, then puts the counters on, each kind with its own timestamp), so the keyword counter's ability survives the effect; the permanent as it would exist on the battlefield (`with_hypothetical_entry`) has them in the same order, so replacement effects checking it see the same permanent (614.12).
- Alternatives: The effect later than the counters (it applies "simultaneously with the permanent entering", the counters are put "as it enters"): the permanent loses the counter's keyword.
- Why: The effect is created as the ability resolves, before the permanent and its counters arrive (613.7b), and the counters are put on the permanent once it's there to have them; a judge could treat both as simultaneous and order them otherwise, hence provisional. Before gaps-fixes-5 the real entry already did this, but the hypothetical permanent gave its counters the permanent's own timestamp (earlier than the effect), so it was a different permanent from the one that entered.
- Affects: effects that put a permanent onto the battlefield with a keyword counter and a 611.2e effect touching that keyword (none printed found; Ghost Vacuum's returned creatures get a flying counter and are "a 1/1 Spirit in addition to its other types", not a keyword change).
- Code: `crates/mtg-engine/src/actions.rs` (`perform_move_now`: `with_mods`, then the entering counters); `crates/mtg-engine/src/replacement.rs` (`with_hypothetical_entry`).
- Tests: `tests/cr/r614_012_hypothetical_entry_order.rs` (`a_keyword_counter_it_enters_with_is_later_than_the_effect_it_enters_with`).

(`docs/interpretations/players-multiplayer.md`; new in the window (gaps-fixes-5), unchanged here)

### each-player-shared-damage-counted-once: When parts of an "each player" instruction deal damage from the same source to the same recipient at once, the damage is shared out among them
- Kind: interpretation
- Status: provisional
- Rules: 608.2f "Some spells and abilities include actions taken on multiple players and/or objects. In most cases, each such action is processed simultaneously. ..." / 608.2c "The controller of the spell or ability follows its instructions in the order written. ... Don’t just apply effects step by step without thinking in these cases—read the whole text and apply the rules of English to the text." / 120.4b "Second, damage is dealt, as modified by replacement and prevention effects that interact with damage. ..." / 120.10 "Some triggered abilities check whether a permanent has been dealt excess damage. These abilities check after the permanent has been dealt damage by one or more sources. If those sources together dealt an amount of damage to a creature greater than lethal damage, excess damage equal to the difference was dealt to that creature. ..."
- Question: The damage of an "each player" instruction is dealt at once (608.2f), and each player's part reads what its own damage did ("that player gains life equal to the damage dealt this way") while a later instruction reads all of it. When several parts deal damage from the same source to the same recipient ("each player: ~ deals 1 damage to each creature"), the engine deals it as one damage event (`Game::deal_damage_batch` merges damage from one source to one recipient), which replacement and prevention effects may have changed: how much of it does each part count, and whose is the excess damage dealt to that recipient?
- Decision: The event's damage is shared out (`simultaneous::claim_damage`): each part that planned damage from that source to that recipient, in APNAP order, counts up to the damage it planned; damage a replacement effect added counts for the first of them, and damage prevented is taken from the last ones. The excess damage dealt to the recipient counts once, for the first part with damage counted to it. So three parts each dealing 1 damage to Craw Wurm each count 1 (3 in all), and three parts each dealing 3 to Grizzly Bears count 7 excess in all, not 7 each.
- Alternatives: (1) Each part counts the whole event (the engine before gaps-fixes-5: the "L3" latent of mutation-2's simultaneous.rs run): each part's own number is the damage of every part, and the total counts it once for each part (9 for the Craw Wurm, 21 excess for the Bears). (2) Give the whole event to the first part in APNAP order (the others count none). (3) Share prevented damage in proportion to what each part planned, or take it from the first parts.
- Why: No rule, example or ruling says which player's part damage dealt at once by several parts is; 608.2c asks that "the damage dealt this way" be the damage dealt, which (1) overcounts, and each part dealt what it planned unless something changed it. Which part an increase or a prevention falls on is arbitrary: APNAP order (101.4 orders the parts) is the engine's usual tie-break, and a judge could share it otherwise, hence provisional. No compiled card has two players' parts dealing damage from one source to one recipient and then reading it (gaps-fixes-5 scan, Dec 4).
- Affects: no compiled card in the pool (hand-built bodies in the tests).
- Code: `crates/mtg-engine/src/simultaneous.rs` (`claim_damage`, `perform_plans`, `record`'s `Plan::Damage`).
- Tests: `tests/cr/r608_002f_each_players_damage_this_way.rs` (`damage_two_parts_deal_to_the_same_recipient_is_counted_once`, `each_part_counts_the_damage_it_dealt_to_a_shared_recipient`, `excess_damage_to_a_shared_recipient_is_counted_once`).

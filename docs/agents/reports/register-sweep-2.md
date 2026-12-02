# register-sweep-2: every behavioral difference written since Nov 10 registered or fixed

Work item `register-sweep-2` (docs/agents/items/register-sweep-2.md), Dec 2026, with its review
("Review", below: what the review found and changed).

## Scope and method

"Written since Nov 10" is measured against `1f65b7e` (the last first-parent commit before
2026-11-10 00:00 UTC; the session's clone was shallow from Nov 12 and was deepened first).
The brief's "~263 files" was the shallow clone's root commit counting every item file as new:
`git log --since=2026-11-10 --name-only -- docs/agents/items` on the full history lists 39
item files, and `git diff 1f65b7e HEAD -- docs/agents/items` 47 (46 `.md`, one deleted
`.tsv`), about 3,400 added lines; register-sweep-1.md and register-sweep-2.md themselves were
left out. The other sources, the same way: docs/MUTATION.md (+1,859 lines: the "Second round,
Nov 2026" and the Nov 10–12 second runs of layers.rs, casting.rs, triggers.rs and zones.rs),
docs/ROUNDTRIP.md (regenerated tables; 2 new prose blocks), docs/PROPERTIES.md (3 rows, 1
note), docs/EVERY_CARD.md (the Nov 20 sweep), docs/agents/reports/*.md changed since Nov 10
(8 files) and the 98 docs/agents/yield.tsv rows dated Nov 10 to Nov 22.

Each passage containing "Remaining", "Not done", "unless noted", "deviation",
"approximation", "we chose", "reading", "equivalent", "today's cards", "in practice", "no
card", "latent", "left", "not fixed", "provisional", "judgment call" (and every block of a
"Remaining", "Left", "Not done", "Gaps", "Noticed, not investigated" section) was extracted
with its heading path and read; for each behavior it names, the register, the tests and the
code were checked. Outcomes, in register-sweep-1's terms:

- **registered as X**: a new register entry (provisional unless a source decides it);
- **cited X**: an existing entry already registers the behavior and a test pins it;
- **fixed in commit Y**: a plain bug, small, fixed here with a regression test;
- **handed to gaps-inventory**: a plain bug (the CR, Oracle text or a ruling settles it) not
  small enough to fix here, recorded in docs/agents/engine-gaps.md (or already in
  gaps-inventory's own sweep, which reads the same "Remaining"/"Latent" passages);
- **not a difference**: wording, a plan or brief, tooling, or a behavior the CR settles and
  the engine follows; the reason is given.

## Part 2: deciders of the entries that named none

docs/DECISIONS.md listed 73 entries (the brief said 68; five more landed since) under
"Naming no decider". Each now opens its Decision line with who decided it, from the commit
that added the entry (`git log -S"## <id>:"` on the full history) and every later commit that
changed its Decision line (each register file parsed before and after each of the 340
commits that touched docs/interpretations/):

- **Decided by the worker of item X, accepted by its review** where the entry came in an
  implementer's commit and the item has commits labelled review: 43 entries (22 of them the
  policies and defaults item interpretation-register registered on Oct 21 from the engine's
  existing behavior).
- **Decided by the worker of item X, revised (or narrowed) by its review**: 12 entries, where
  the review's commit changed the Decision line.
- **Decided in the review of item X**: 10 entries the review itself wrote (property-gaps-1,
  rulings-P003, rulings-P069, rulings-P088, rulings-P110, small-fixes-4 ×2, mutation-2's
  replacement.rs review ×3).
- **Decided by the worker of item X (unreviewed: no review of the item is on record)**: 8
  entries, from items whose history has no commit labelled review: cards2-open-issues
  (`unbounded-number-ceiling`, `rider-order`), property-tests-2
  (`deck-order-ids-before-shuffle`), cards4-costs-mana-replacements
  (`shared-color-source-locked`, `per-source-prevention-division`), rulings-P031
  (`cost-paid-reflexive-trigger`), rulings-P066 (`cast-order-as-chosen`), register-fixes-1
  (`choose-for-each-player-distinct-objects`).
- Later extensions are named after the decider ("extended by item p005-flagged-bugs (Nov 5)
  and in the review of rulings-P167 (Nov 19)"), and the 61 entries that existed before
  decision-audit-1 (Nov 20) say they were checked (or, for `cost-paid-reflexive-trigger` and
  `choose-for-each-player-distinct-objects`, reworded or corrected) by it.
- None was decided by the user: the five of the 73 that the user-decision items or the plan's
  decision lists mention
  (`default-first-listed-choice`, `default-order-as-listed`, `hidden-information`,
  `mill-until-stops-when-nothing-moves`, `mandatory-loop-detection`) are mentioned only as
  the default an answer falls back to or as related work, never as a decision of the entry.
  Entries resting on a ruling (decisions-log-1's "Left": `player-destroys-chosen-permanents`,
  `dice-highest-result-ties`, `shield-divided-among-recipients`, ...) keep the worker as the
  decider, as the brief asks; their Why lines name the ruling.

docs/DECISIONS.md now has "0 of them naming no decider"; `interpretations --check` passes.

## Part 1: the sweep

Outcome tags: **registered** (new entry), **cited** (existing entry, pinned), **fixed**,
**gaps** (handed to gaps-inventory), **none** (not a difference; the reason follows).

### docs/agents/items (44 files read: the 46 `.md` files changed, less register-sweep-1 and -2)

- **briefs and plans with no behavior**: cards-digital-alchemy (digital cards, out of the paper
  metric), data-refresh (a future CR/data refresh), decisions-log-1 (its leftovers are Part 2),
  finish-line-review-1, gaps-inventory, judge-audit-2 (not run yet), property-tests-3,
  roundtrip-probe-1, small-fixes-2 (brief; its result is in its yield row), small-fixes-8 (brief;
  result in its yield row and engine-gaps.md), verified-refresh-final, web-research-1 (its report,
  docs/agents/research/web-answers-nov20.md, read too: every verdict "confirmed", "still open" or
  "contradicted in its kind, not in the engine") → **none** (12 passages: plans and tooling).
- decision-audit-1, "Fixed (16 entries)": misquotes and false claims corrected in entries →
  **none** (documentation; no Decision changed).
- decision-audit-1, point 1a (Helm of Obedience ends on a Darksteel Colossus shuffled back) →
  **fixed** by small-fixes-3 (`kw/mill_until.rs`, landed Nov 20); point 1b (Helm against Wheel of
  Sun and Moon, a loop CR 104.4b makes a draw) → **cited** `mill-until-stops-when-nothing-moves`
  (a registered deviation pending the loops work, since small-fixes-3).
- decision-audit-1, point 2a (an effect whose source stays but loses its abilities) → **cited**
  `simultaneous-entries-ordered-by-controller` (decided by the user, Nov 20); point 2b (the add-back
  of a face-down source's effects) → **fixed** by user-decisions-nov20b (`Game::replace_rec`).
- decision-audit-1, point 3 (Seasinger's ruling answers the "for as long as you control" entry) →
  **cited** `for-as-long-as-checked-continually-from-activation` (decided by the ruling).
- decision-audit-1, point 4 (Kefnet's rulings) → **cited** `copy-of-a-card-that-left-is-made-where-it-was`.
- decision-audit-1, point 5 (answering rulings not quoted in six decided entries) → **none**: each
  ruling agrees with its entry's Decision (a quotation gap, not a behavior).
- decision-audit-1, point 6a (`choose-for-each-player-distinct-objects` fixes the order of one
  player's choices, which 101.4c leaves to the player) → **none**: the choices are made with full
  information and every order reaches the same sets of distinct objects, so no outcome differs (the
  audit says so too).
- decision-audit-1, point 6b (North Star doesn't let any mana pay a Phyrexian symbol, though 107.4f
  with 609.4b does) → **gaps** (engine-gaps.md, "Handed over by register-sweep-2"): the CR settles
  it, and the payment needs a symbol for "one mana of any type, or 2 life".
- decision-audit-1, point 6c (Vampire Nocturnus's condition on a new top card not yet revealed) →
  **registered** `top-card-conditions-read-an-unrevealed-card`.
- decision-audit-1, "Presentation risk" list → **none** (how entries quote their rulings).
- gaps-residual-2, parts 1–3 (G32's bits, hashed links, liveness assertions) → **fixed** by
  gaps-residual-2 (closed in engine-gaps.md); part 4 (Inquisitor Eisenhorn) → **fixed** by
  small-fixes-4, **cited** `reveal-as-drawn-chosen-when-revealed`, `reveal-as-drawn-for-each-ability`;
  "Found, not fixed" (seat-symmetry games 175 and 405) → **fixed** by small-fixes-6 (docs/PROPERTIES.md
  rows; **cited** `simultaneous-entries-listed-by-owner-then-creation`, `seeded-randomness`).
- mutation-2, progress notes: the entries they name → **cited** (`choices-for-each-player-made-in-turn`,
  `mixed-each-player-instruction`, `delayed-abilities-arent-abilities-of-permanents`,
  `entry-effects-of-a-leaving-source`, `face-down-entry-checked-as-the-face-down-card`,
  `entry-types-added-after-what-the-effect-says-it-is`, `deathtouch-lethal-for-excess-by-damage-dealt`,
  `leaving-the-stack-exile-among-other-replacements`, `copy-effect-doesnt-see-an-original-out-of-range`,
  `questions-only-for-a-choice`, `replacement-question-names-the-card-as-it-is`,
  `parts-of-one-modified-event-unordered`); "Latent, not fixed" → see docs/MUTATION.md below.
- roundtrip-pairs-6, "Remaining" (62 cards, "wording only unless noted"; the notes are wording:
  custom nodes not worded, one sentence as several abilities, the comparison's own reading,
  referents worded differently) → **none**: each was checked against the AST by the item and its
  review; the two behavioral finds (Rakdos, the Showstopper's destroys; Counterbalance on an empty
  library) → **fixed** by roundtrip-pairs-6. "Each other taken card ... checked against the AST"
  (Spider-Punk, Aura Graft, Galvanoth, Blinding Beam, Tinybones, Chain of Plasma, Timesifter, ...)
  → **none**: each plays as its text says (Blinding Beam's "Creatures don't untap during target
  player's next untap step" as that player's creatures is CR 502.3: only the active player's
  permanents untap).
- ruling-conflicts-5 (returned-card values; four questions) → **cited** `returned-card-values-by-wording`
  (decided by the user, Nov 12, with the three edge cases accepted and on the "Revisit later" list).
- ruling-conflicts-6 (Headliner Scarlett's look half) → **none**: CR 406.3 settles it and the engine
  follows it; the ruling's part is exempt by the user's decision (Nov 12).
- ruling-conflicts-7 (required per-player targets) → **cited** `per-player-required-targets`;
  "Remaining gaps": release notes unread → **none** (sources); a required per-player slot that must
  differ from another required slot isn't checked for castability (no card) → **gaps**; Mysterious
  Stranger's round trip → **none** (wording).
- ruling-conflicts-8 (Shahrazad's chooser) → **cited** `subgame-random-player-chooses-first`,
  `subgame-variants-dont-decide-who-goes-first`.
- ruling-conflicts-9 ("exactly N") → **cited** `exactly-n-cards-are-n-or-none` (the defaults for an
  invalid answer are in its Decision); its two engine defects → **fixed** by the item.
- ruling-conflicts-10 (Chaotic Transformation's order) → **cited** `per-object-actions-in-given-order`;
  "Noticed": two players' processes at once (608.2f, added 2020-11-20) against Divergent
  Transformations' rulings (2016-11-08, sequential, APNAP) → **registered**
  `processes-of-several-players-one-after-another`; where Kaboom!'s ruling first appeared → **none**.
- ruling-conflicts-11 (Twinning Staff) → **cited** `copy-for-each-one-copy-event`; "Noticed": tokens,
  counters and life → **cited** `for-each-tokens-counters-life-one-event` (since small-fixes-3);
  Siege of Towers' ruling → **none** (docs/RULING_DISCREPANCIES.md, a copying error since
  web-research-1); Tempt with Mayhem's copies "put on the stack one at a time ... Not checked
  against the engine" → **none**: checked here in a three-player game (P1's and P2's copies made
  first, in turn order, then the caster's three), the engine follows the ruling, now pinned
  (`tempt_with_mayhem_your_copies_resolve_first_then_the_opponents_last_made_first`, citing the
  ruling's second half, which no test had exercised); Wurmquake's tokens → **fixed** by small-fixes-3
  (G32).
- ruling-conflicts-12, question 1 → **cited** `first-time-is-about-the-trigger-event`; question 2 →
  **cited** `simultaneous-entries-ordered-by-controller` (its Decision and Alternatives already
  cover the "Remaining gaps": permanents ordered, not single effects; the order asked only when it
  can matter, by the kinds of effects; riot and tribute counted as acting; Ixidron turning a source
  face down); "Remaining": Stalwart Successor's round trip → **none** (wording; behavior is the
  entry's); the order of permanents whose would-be controller an effect changes (Gather Specimens)
  → **registered** `entry-order-chosen-before-control-changes`; delayed triggers not stamped (no
  card) → **gaps**; the stamp's batch part untested (no card can show it) → **none**; Alania's
  round trip → **none** (wording).
- ruling-conflicts-13 (Swift Reckoning) → **cited** `flash-permission-conditions-judged-as-casting-begins`;
  the self-granted flash in every zone → **fixed** by the item (6a11399); cascade → **cited**
  `self-granted-cascade-functions-on-the-stack`; the judge forum thread, tiers, untested permission
  sources → **none** (sources and tooling).
- ruling-research-1 → **cited** `for-as-long-as-checked-continually-from-activation`,
  `copied-ability-duration-starts-as-the-copy-is-created`, `phasing-out-ends-a-waiting-for-as-long-as-duration`,
  `duration-about-another-object-ends-while-the-ability-waits`,
  `duration-the-resolution-sets-up-is-checked-as-the-effect-begins`; "Remaining gaps": reflexive,
  delayed and state triggers' periods start as they're put on the stack → **cited** (disclosed in
  the first entry's Decision); recomputation checks and a condition restored during the resolution
  → **cited** (`duration-about-another-object-ends-while-the-ability-waits` discloses both); a copy's
  conditions about a new target → **cited** (`copied-ability-duration-starts-as-the-copy-is-created`);
  Grand Melee's simultaneous turns' event lists → **gaps** (with G26); Preacher's targeting ruling
  → **none** (a rulings batch question, not a duration reading); the Seasinger tsv row → **none**.
- ruling-research-2 → **cited** `that-opponent-fixed-as-it-triggers` (provisional, the user's).
- rulings-residue, "Open questions" (five) → **cited** `first-time-is-about-the-trigger-event`,
  `simultaneous-entries-ordered-by-controller`, `subtype-gained-only-if-it-corresponds-as-the-effect-begins`
  with `base-pt-set-on-a-noncreature-applies-once-it-is-a-creature`,
  `subtypes-removed-with-a-card-type-stay-removed-once-it-returns`, `pre-dominaria-player-target-rulings-give-way`,
  `flash-permission-conditions-judged-as-casting-begins` (each settled by a user decision or
  ruling-conflicts-13).
- small-fixes-1 → **cited** `foretell-reduced-cost-of-the-half-cast`,
  `ruling-contradicting-oracle-gives-way` (Heroes' Podium); Zevlor's copies → **fixed** by the item;
  "Out of scope": the shuffling player (Green Sun's Zenith with Knowledge Pool) and Word of Command's
  lands → **gaps** (gaps-inventory's own list).
- small-fixes-3 → **cited** `mill-until-stops-when-nothing-moves` (fix and deviation),
  `for-each-tokens-counters-life-one-event`.
- small-fixes-4 → **cited** `cast-if-able-hidden-cost-choice`, `reveal-as-drawn-*`; CR 113.11 for
  entering riders → **fixed** by the item; "Remaining": Kefnet's round trip → **fixed** by
  small-fixes-5.
- small-fixes-5 → **cited** `permission-choice-always-asked` (formerly `own-permission-first`), `until-another-per-ability-instance`,
  `default-first-listed-choice`; "Remaining": the hashed link of an ability gained from another
  object → **fixed** by gaps-residual-2.
- small-fixes-6 → **cited** `self-granted-cascade-functions-on-the-stack`,
  `simultaneous-entries-listed-by-owner-then-creation`, `seeded-randomness`; its review's compiler
  fix → **fixed**; "Remaining": the planar decks' seat test, a slow replay, a tier refresh → **none**
  (tooling).
- small-fixes-7 → **cited** `repeatable-mana-abilities-planned-per-activation`,
  `next-turns-upkeep-is-the-next-turns-first` (provisional, the user's).
- sweep-nov20 (the tier refresh; the planner bug it found) → **fixed** by small-fixes-7; the rest →
  **none** (tooling).
- user-decisions-nov10, -nov11, -nov12, -nov12b, -nov19, -nov19b, -nov19c, -nov20, -nov20b: the
  user's answers → **cited**: each answer is recorded in its entry as "Decided by the user,
  <date>" (docs/DECISIONS.md lists them by date, Nov 10 to Nov 20; the items name 55 register
  ids in all, decided ones and context); `kept-for-counters-none-able-all-sacrificed`,
  `that-opponent-fixed-as-it-triggers` and `next-turns-upkeep-is-the-next-turns-first` stay
  provisional, the user's.

### docs/MUTATION.md (the Nov 10–12 second runs and the "Second round, Nov 2026")

- The Nov 10–12 runs' "equivalent in practice / with today's cards" survivors (layers.rs `1749:5`;
  casting.rs `958:41`, `2689:30`, `3810:29`, `4278:81`, `4671:21`; zones.rs `164:26`, `335:36`,
  `922:76`; triggers.rs `877:40`) → **none**: each changes only a path no card reaches, and the
  unmutated code does what the rules say on it (a graveyard card giving itself flying; Ruthless
  Technomancer's X; the cost-exiled cards, consistent with `exiled-cards-copied-only-while-in-exile`).
- simultaneous.rs: C7 → **cited** `choices-for-each-player-made-in-turn`; the hand-built bodies'
  survivors → **none** (killed by tests); L5 → **fixed**; L1–L4, L6, L7 (no card) → **gaps**
  (gaps-inventory's sweep of "Latent, not fixed").
- permissions.rs: `permission-choice-always-asked` (formerly `own-permission-first`) → **cited**; `296:30`, `921:20`/`921:23`, `514:17`–`516:17`
  (no card has the shape) → **none** (dead or unreachable paths, the unmutated code the rules'
  reading); "Latent, no card" (a static permission identified by its source; the default of a mixed
  group) → **gaps**; Myr Welder with two Unstable Amulets → **gaps**; Omniscience with Rout →
  **fixed** by small-fixes-5.
- trigger_timing.rs: `123:13` (equivalent since L1's fix), `155:9` → **none**; L1 (a prevention
  follow-up inside a held batch) → **fixed** by the run (`rider-order` updated, **cited**).
- triggers.rs, half 1: the equivalent survivors (`601:44`, `909:40`, `1034:40`, `1117:32`,
  `1245:25`, `1412:21`, `1220:25`/`1269:25`) → **none** (unobservable); `162:9`, `1102:25`,
  `1103:25` → **none** (killed by tests); C1–C4, L2 → **fixed** by the run (C3 with
  `delayed-abilities-arent-abilities-of-permanents`, **cited**); L1 (an attachment phasing out with
  its permanent sees it phase out) → **registered** `phase-out-look-back-includes-attachments`
  (and the compiler's "enchanted creature phases out" **fixed** here, commit f1b2346); L3 (a battle
  entering under a limited range of influence) → **registered**
  `entering-event-includes-its-controller-for-range`; L4 (the combat exemption covers only bare
  conditions) → **gaps** (it contradicts the user's `range-combat-trigger-events` for wrapped
  conditions); L5 → **cited** `that-opponent-fixed-as-it-triggers`; C1's `FirstTimeEachTurn` form,
  C5's referenced records, dead code → **gaps**.
- replacement.rs: fixes 1–9 → **fixed** by the run; the four provisional and four decided entries
  → **cited**; `733:17`, `2475:28`/`2476:29`, `2885:9`/`2889:13` (the last **cited**
  `parts-of-one-modified-event-unordered`) → **none**; "the step bound itself" (a chain of more
  than 4,097 effects cut, against 616.1f) → **registered** `replacement-chain-step-bound` (a
  deviation: a safety net no game reaches); "Latent, no card (batch 4)" (a hypothetical entry's
  counters from the previous zone; face-down characteristics as a layer 4–7 effect; keyword
  counters' timestamp) → **gaps**.

### docs/ROUNDTRIP.md, docs/PROPERTIES.md, docs/EVERY_CARD.md

- docs/ROUNDTRIP.md: regenerated tables, the grandeur cost row (register-sweep-1's fix) and the
  Rakdos and Counterbalance rows → **none** (fixes already landed, wording); the "and" note →
  **none** (a limit of the comparison, recorded by register-sweep-1).
- docs/PROPERTIES.md: three seat-symmetry rows → **cited** `simultaneous-entries-listed-by-owner-then-creation`,
  `seeded-randomness` (decided); the links note → **fixed** (gaps-residual-2).
- docs/EVERY_CARD.md: the Nov 20 sweep (Aang and Avacyn, Hylda, twelve never-cast cards, Inspired
  Ultimatum's planner bug) → **fixed** (small-fixes-7) or **none** (deck composition).

### docs/agents/reports (8 files changed since Nov 10)

- finish-line-decisions.md: decision 1 (Share the Spoils) → **cited**
  `loses-the-game-trigger-leaves-with-the-loser` (user-decisions-nov10); decisions 5 and 9 (the
  verified metric) → **none** (tooling policy).
- finish-line-measurements.md, finish-line-review-1-measurements.md → **none** (numbers).
- finish-line-review-1.md: C8's "four deviations with no record of the user's review"
  (`default-card-name`, `unbounded-number-ceiling`, `concede-with-priority`,
  `division-after-cost-amount`) → **cited** (registered; their deciders set in Part 2; the user's
  reading of the deviations, D5, is still open); C9 items 1–7 → **fixed** (the planner, the next
  turn's upkeep) or **gaps** (gaps-inventory's own list: Uphill Battle, The Mimeoplasm, Hardened
  Scales with tribute, Thorn Elemental, Word of Command, Green Sun's Zenith); C9 "Possible": CR
  510.4 for a creature joining combat after the first-strike step, state-based actions before the
  check's zone changes → **gaps** (engine-gaps.md, "Handed over by register-sweep-2"); legends with
  several names grouped transitively → **registered** `legend-rule-groups-shared-names-transitively`.
- finish-line-risks.md (dated Nov 9, landed after the base): R14's Inquisitor Eisenhorn → **fixed**
  (small-fixes-4); the judge audit's cr-04 and rulings-18 → **cited** (register-sweep-1); R7's and
  R13's property coverage limits → **none** (tooling); the rest → **none** (risk ranking).
- ruling-discrepancies-review.md → **none** (the discrepancy log's review; no register matter).
- ruling-research-2.md → **cited** `that-opponent-fixed-as-it-triggers`.
- finish-line-rulings-pool.md (dated Nov 9, landed after the base; left out of the sweep's list,
  read by the review) → **none**: the open rulings pool's counts, the batches' order and a list
  of engine fixes that had landed.

### docs/agents/yield.tsv (98 rows, Nov 10 to Nov 22)

Every row's note was read for "Remaining", "Left", "latent", "not fixed", "provisional",
"judgment call", "unregistered", "possible" and "no card" sentences (211 sentences); the rows of
the items above give the same outcomes. Rows with passages of their own:

- rulings-P081, -P086, -P088, -P105, -P138, -P155, -P157, -P175, -P191, -P200, rulings-residue-*:
  the provisional entries they name → **cited** (`reflexive-trigger-per-specified-token`,
  `damage-counters-put-by-different-players-are-separate-events`,
  `infect-and-toxic-poison-counters-are-separate-events`, `simultaneous-damage-counters-one-event`,
  `thaumaturge-counts-each-targeted-creature-once`, `settle-loop-is-a-draw`,
  `block-count-triggers-at-the-nth-block`, `first-turn-skips-one-draw-step`,
  `opponent-with-several-votes-counts-both-ways`, `cast-if-able-mana-abilities-default`,
  `impossible-choice-options-not-offered`, `chosen-permanents-to-destroy-can-be-destroyed`,
  `looked-at-face-down-permanent-stays-seen`, all decided since); rulings-residue-copy-instant's
  "pre-existing and unpinned: ... Baron Helmut Zemo ... no ruling covers Zemo" → **registered**
  `exiled-cards-copied-only-while-in-exile`.
- engine-audit-1/layers, /casting-costs, /triggers, /zones-lki → **cited** (`star-without-defining-ability-is-zero`,
  `phyrexian-symbol-colored-reduction`, `keyword-cost-reduction-*`, `phased-out-source-still-acts`
  with its characteristics limitation on the "Revisit later" list); /triggers' Jailbreak limitation
  → **cited** `ability-triggered-cause-is-the-event` (disclosed); /replacement "Remaining": the
  Vorinclex deviation → **cited** `entering-counter-modifiers-after-enters-with`, Hardened Scales
  with tribute → **gaps** (gaps-inventory's list); /sba-copy "Remaining": state-based actions
  before the check's zone changes and destroy replacements → **gaps**, legends grouped transitively
  → **registered** (above), a copy keeping the zone its original was cast from → **none** (every
  reader checks it was cast); /combat "Remaining": the requirement search's budget → **cited**
  `requirement-search-budget`, CR 510.4 → **gaps**, Thorn Elemental → **gaps** (gaps-inventory's
  list).
- user-decisions-nov10's "two OfChosen values in one effect would share one choice (no such card)"
  → **gaps**.
- user-decisions-nov12's Torpor Orb and Panharmonicon question → **cited**
  `ability-triggered-cause-is-the-event` (decided by the user in user-decisions-nov12b).
- user-decisions-nov20b's "the tax payment tries two group orders only" → **cited**
  `each-attack-tax-is-its-own-cost` (its Decision discloses the two orders).
- small-fixes-3's "found and left": Sacred Boon's delayed triggers, Tempt with Bunnies' sequence →
  **gaps** (G32, gaps-inventory's list).
- small-fixes-8's and small-fixes-7's "Left" (planner gaps) → **gaps** (already in engine-gaps.md).
- decisions-log-1's "Left": entries resting on a ruling listed as naming no decider → Part 2 (each
  now names its decider; see there).
- web-research-1, finish-line-review-1, sweep-nov20, decision-audit-1 → as their items above.

## Summary

**Counts** (Part 1's outcome tags; a passage naming several behaviors has a tag for each): 9
registered (eight new entries; the legend rule came from two passages), 50 cited, 25 fixed (24 by
the items themselves or later items, 1 here), 20 handed to gaps-inventory, 38 not a difference
(one of them the review's: finish-line-rulings-pool.md); 142 outcomes.
The register goes from 217 entries (9 provisional) to 225 (17 provisional); Part 2 leaves no
entry naming no decider.

**New register entries** (all provisional; in full below):

- `processes-of-several-players-one-after-another` (players-multiplayer): different players'
  reveal-until processes "for each" object run one player after another in APNAP order
  (Divergent Transformations' 2016 rulings), not step by step for all the players at once as
  CR 608.2e's words have it (in the CR since 2009, so when those rulings were written; Warp
  World's rulings apply it) and 608.2f (2020) agrees; Chaotic Transformation, Chaos Mutation.
- `entering-event-includes-its-controller-for-range` (players-multiplayer): under a limited range
  of influence a battle's entering is seen only if its controller is within range, not through
  its protector (801.2d).
- `phase-out-look-back-includes-attachments` (triggers-durations): an Aura phasing out with its
  creature sees it phase out (603.10b); permanents merely phasing out together don't (The War
  Doctor's ruling).
- `top-card-conditions-read-an-unrevealed-card` (zones-objects): Vampire Nocturnus, Crown of
  Convergence and Mul Daya Channelers read the top card while it isn't revealed yet (401.5);
  Fling cast from the top of the library deals 5 with the Nocturnus sacrificed.
- `legend-rule-groups-shared-names-transitively` (zones-objects): permanents sharing names only
  through one with several names (Spy Kit, Leyline of Singularity) are one legend-rule group; the
  alternative keeps more.
- `exiled-cards-copied-only-while-in-exile` (copy): Baron Helmut Zemo's "Copy those exiled cards"
  skips a card that left exile (Isochron Scepter's ruling), not a copy from last known
  information (God-Eternal Kefnet's).
- `entry-order-chosen-before-control-changes` (replacement-prevention): permanents entering
  together are ordered by the player they'd enter under as the event is proposed, even when
  Gather Specimens then gives them to another player.
- `replacement-chain-step-bound` (replacement-prevention, deviation): one event's replacement
  chain is cut after 4,097 steps, a safety net against 616.1f no game reaches.

**Judgment calls this item made**: the eight entries above (each the engine's existing behavior
registered as it is, with the alternative for the user; none changes behavior). In Part 2: an
item counts as reviewed when its history has a commit labelled review; the decider sentences name
the item and date of the commit that wrote the entry and of later ones that changed its Decision.

**Fixed here** (1, compiler; commit f1b2346): "Whenever enchanted creature phases out" compiled as
any creature with an Aura attached (`trigger_grammar_4.rs`, `phase_out`, through the object-phrase
reading of "enchanted creature"); it now means the creature this Aura or Equipment is attached to
(CR 303.4b, 301.5a), as the other trigger conditions read it, and other "enchanted ..."/"equipped
..." subjects are left unsupported. No printed card has the text; pinned by
`an_aura_phasing_out_with_its_creature_sees_the_creature_phase_out` (which also checks the compiled
filter) and, from the review, `an_aura_doesnt_see_another_enchanted_creature_phase_out`; each fails
with the fix reverted (life 20 instead of 22, and 21 instead of 19). No engine behavior changed
otherwise.

**Handed to gaps-inventory** (docs/agents/engine-gaps.md, "Handed over by register-sweep-2"):
North Star and Phyrexian symbols (verified card; CR 107.4f, 609.4b); a per-player required target
against another required target (no card); CR 510.4 for a creature joining combat after the
first-strike step (no card); state-based actions and destroy replacements before the check's zone
changes (CR 704.3; no realistic case); delayed triggers not stamped for
`first-time-is-about-the-trigger-event` (no card); two chosen values sharing one choice (no card);
Grand Melee's event lists (G26); Myr Welder with two Unstable Amulets. The latent problems of
docs/MUTATION.md and the "Left" of the yield rows are in gaps-inventory's own sweep (listed there
by name, not repeated).

**Tests added**: `tests/cards/register_sweep_2.rs` (5: Tempt with Mayhem's copy order, Chaotic
Transformation's players in APNAP order, Vampire Nocturnus with Fling, Baron Helmut Zemo, the
legend rule with Spy Kit), `tests/cr/register_sweep_2.rs` (3: the phasing Aura, another enchanted
creature phasing out (the review's), the battle under a range of influence),
`tests/rulings/register_sweep_2.rs` (1: Gather Specimens and the entry order, both orders since
the review); `interp!("replacement-chain-step-bound")` added to
`three_hundred_hardened_scales_each_add_a_counter`. Each new entry's test passes on the engine as
it is and would fail under the entry's alternative (the alternative's outcome is the one each test
asserts against: 3 for Fling's damage, 6 copies, two creatures kept, P1 asked, the Hill Giant on
the battlefield, P0's life 21, life 20 for the Aura).

**Remaining**: gaps-inventory, running in parallel, hadn't landed when this was written; its
brief sends readings it finds ("a difference that is a reading rather than a settled rule") to
this item, so whatever it lists is for the next register sweep. The user's reading of the
deviations (D5: the four the finish-line review named, and now `replacement-chain-step-bound`)
and the 17 provisional entries await the user.

**Checks** (Dec 2, on the committed state): `cargo build --workspace --all-targets` with no
warnings; `cargo test --workspace` passes (cards 6,679, cr 3,099, rulings 22,037, keywords 1,678,
actions 259, properties 19, engine unit 158, and mtg-api, mtg-data, mtg-sim, mtg-tools);
`mtg-tools interpretations --check` (225 entries, 17 provisional, docs/INTERPRETATIONS.md and
docs/DECISIONS.md current); `rulings-coverage --check` (`rulings: texts=33955 cited=31880
exempt=200 open=11 deferred=1864 excluded=45`, unchanged); `roundtrip --check` (28,620 of 32,076
pass, unchanged: no printed card has the phase-out text the compiler fix touches).

**Review checks** (Dec 2, after the review's commit): the changed test binaries' register-sweep-2
tests (cards 5, cr 3, rulings 1) pass, and the two phasing tests fail with the compiler fix
reverted; `cargo test -p mtg-data` (the register and the discrepancy log) passes;
`mtg-tools interpretations --check` (225 entries, 17 provisional; docs/INTERPRETATIONS.md and
docs/DECISIONS.md current, unchanged by the review's edits); `rulings-coverage --check` (unchanged);
the workspace build and `cargo test --workspace` are run by scripts/land.sh at landing.

**Yield row**: units: 142 passage outcomes (44 item files, docs/MUTATION.md's Nov 10–22 runs, 8
reports, 98 yield rows, three docs) and 73 deciders; review: the 8 new entries' quotes re-checked
by script, 4 tests changed or added; engine bugs 0; compiler fixes 1 (latent: "Whenever enchanted
creature phases out"); test errors 3 (the review's: two citations the tests didn't exercise, and
the processes entry's missing CR 608.2e with its claim that the rulings predate the rule).

## Review (Dec 2)

What the review checked: every new entry's CR quotes and rulings, by script against data/ (all
verbatim; every ruling of every card an entry names, with its date); whether any of the eight is
settled plainly by the CR, and the user's standing policies; every new test's citations, and the
compiler fix by reverting it; the sweep by sample: the scope (`git log --since=2026-11-10` lists
39 item files, `git diff 1f65b7e HEAD` 47, as stated; the eight reports, one of which the list
left out), decision-audit-1's six points, ruling-conflicts-6, -10, -11 and -12, ruling-research-1's
Preacher ruling (since cited), docs/MUTATION.md's zones.rs and triggers.rs survivors and latent
notes, engine-audit-1's sba-copy and combat "Remaining", decision-audit-1's point 5 (the six entries
now quote the answering rulings); Part 2 by sample against git history (rulings-P086 "narrowed by
its review", rulings-P110 "decided in the review", small-fixes-6 "revised and kept as decided",
interpretation-register's review changing no Decision line; the "unreviewed" items rulings-P066,
cards2-open-issues, register-fixes-1 and property-tests-2 have no commit labelled review, the
brief's fallback), and by script that the 73 Decision lines only gained the decider sentence (no
other field of an existing entry changed); the engine-gaps.md entries' quotes (verbatim).

Found and fixed (commit 6ceaaae):

1. **`processes-of-several-players-one-after-another` left out CR 608.2e**, the rule most directly
   on point: "Some spells and abilities have multiple steps or actions, denoted by separate
   sentences or clauses, that involve multiple players. In these cases, the choices for the first
   action are made in APNAP order, and then the first action is processed simultaneously. Then the
   choices for the second action are made in APNAP order, and then that action is processed
   simultaneously, and so on. See rule 101.4." It said Divergent Transformations' rulings were
   "written under a CR with no such rule" and would be "outdated" under the alternative. The
   archived CRs (https://github.com/pit142857/mtg-cr, commit 8351b94f) have 608.2e in today's
   words in every CR since the one effective 2009-10-01, among them those effective 2016-09-30
   and 2016-11-11, in force when the rulings were written (release notes 2016-10-28) and
   published (2016-11-08); before that it was 607.2e (the CR effective 2009-07-11) and 413.2d
   (the archive's files from 2005-08-01, "that involve multiple players" from the file of
   2007-05-01). So for two players'
   creatures the rulings contradict a rule of their own time: under the alternative they would
   be inconsistent with the CR, not outdated. Warp World (verified), whose steps are each an "Each
   player ..." sentence, has rulings that apply 608.2e ("4) Each player puts all artifact, land,
   and creature cards revealed this way onto the battlefield. All of these cards enter at the same
   time.", 2009-10-01), and the engine follows them (`cards/warp_world.rs`). The entry now quotes
   608.2e with its history and all ten Warp World rulings, and its Alternatives and Why say this;
   the "Not yet investigated" note on Divergent Transformations in docs/RULING_DISCREPANCIES.md
   has the finding (not made an entry: by the log's process that is the coordinator's call). It
   stays provisional, the engine unchanged: the engine follows a card's rulings against the CR's
   words, as the user accepted for Chaotic Transformation's order (`per-object-actions-in-given-order`),
   and extends them by analogy to Chaotic Transformation and Chaos Mutation, which have no ruling
   on different players. The user should know that the alternative is the CR's own wording.
2. **Two citations the tests didn't exercise.** `baron_helmut_zemo_doesnt_copy_an_exiled_card_that_left_exile`
   cited 707.12 (a copy created in the object's zone and cast) without asserting it; it now cites
   400.7j (an ability's effects find the objects its cost moved) with 400.7, and the entry quotes
   400.7j. `entering_together_under_gather_specimens_the_first_would_be_controller_orders_them`
   cited Gather Specimens' ruling "The Gather Specimens replacement effect is applied before any
   other replacement effects that would also modify how the creature enters." while asserting
   only who ordered the permanents (and queued an answer for P0 that no question used); it now
   runs both orders, and with Sin first checks that Sin's choice of the permanents to remove
   counters from is P1's (Gather Specimens applied first) and that Sin takes the Bears' three
   counters (6 +1/+1 counters).
3. **The compiler fix had no test of the misreading it fixes.** The first test's life total does tell
   the readings apart (the old one doesn't trigger there: the Bears' only Aura phased out with
   them, so they weren't "enchanted" after the event), but the old reading's error, any creature
   with an Aura, shows only when another enchanted creature phases out: the review's
   `an_aura_doesnt_see_another_enchanted_creature_phase_out` (P1's Hill Giant phases out still
   enchanted by a Holy Strength that Spatial Binding keeps phased in; P0's Phasing Ward, on P0's
   Bears, doesn't trigger). With the fix reverted it gains P0 2 life, and the first test fails too.
4. `replacement-chain-step-bound`'s test pins only that the bound is far above any game's chain
   (300 effects applied in full); the entry now says the cut itself isn't tested (4,098 effects on
   one event would take minutes in a debug test).
5. docs/agents/engine-gaps.md: gaps-inventory's brief lists triggers.rs "L1/L3/L4" among the gaps
   to fix as time allows; the section now says L1 and L3 are registered readings that wait for
   the user, so their pinning tests aren't "fixed" away.

Considered and left as registered: `legend-rule-groups-shared-names-transitively` (201.2a read
strictly makes only the pairs "the same name", which favors the alternative, as the entry says,
but 704.5j doesn't say how overlapping groups are resolved, and the per-name reading would need a
new decision: a reading for the user); `entering-event-includes-its-controller-for-range` (the
user's reasoning for combat triggers, "the event consists of what the trigger condition
describes", points to the alternative, as the entry says, but the user decided combat triggers
only); `top-card-conditions-read-an-unrevealed-card` (Conspicuous Snoop's ruling is about
abilities taken from the card, extended by the user to Skill Borrower only); the standing
policies don't decide any of the eight (no battle ruling, no "an opponent chooses", no
pre-Dominaria "a player" ruling, no ruling contradicting Oracle text).

## The new entries, in full (copied from the register)

All eight are provisional, for the user. Each quotes its CR rules verbatim and every ruling of the cards it involves, with dates (from data/: CR effective 2026-09-25, Scryfall rulings of 2026-09-24), and gives the alternatives. Kind: seven interpretations and one deviation (`replacement-chain-step-bound`).

(`docs/interpretations/players-multiplayer.md`)

### processes-of-several-players-one-after-another: Processes of several steps that different players perform, one for each object, are performed one player after another, in APNAP order
- Kind: interpretation
- Status: provisional
- Rules: 608.2f "Some spells and abilities include actions taken on multiple players and/or objects. In most cases, each such action is processed simultaneously. If the action can’t be processed simultaneously, it’s instead processed considering each affected player or object individually. APNAP order is used to make the primary determination of the order of those actions. Secondarily, if the action is to be taken on both a player and an object they control or on multiple objects controlled by the same player, the player who controls the resolving spell or ability chooses the relative order of those actions." (first in the CR effective 2020-11-20; the CRs effective 2016-11-11 to 2020-09-25 have no such rule, their 608.2f being about paying mana and casting spells during a resolution, as the archived texts show: https://github.com/pit142857/mtg-cr, commit 8351b94f) / 608.2e "Some spells and abilities have multiple steps or actions, denoted by separate sentences or clauses, that involve multiple players. In these cases, the choices for the first action are made in APNAP order, and then the first action is processed simultaneously. Then the choices for the second action are made in APNAP order, and then that action is processed simultaneously, and so on. See rule 101.4." (in these words in every CR since the one effective 2009-10-01, among them those effective 2016-09-30 and 2016-11-11, in force as Divergent Transformations' rulings were written and published; before that 607.2e, in the same words, in the CR effective 2009-07-11, and 413.2d, in the archive's files from 2005-08-01, without "that involve multiple players" until the file of 2007-05-01; the same archived texts) / 101.4 "If multiple players would make choices and/or take actions at the same time, the active player (the player whose turn it is) makes any choices required, then the next player in turn order (usually the player seated to the active player’s left) makes any choices required, followed by the remaining nonactive players in turn order. Then the actions happen simultaneously. This rule is often referred to as the “Active Player, Nonactive Player (APNAP) order” rule." / 603.6a "... Each time an event puts one or more permanents onto the battlefield, all permanents on the battlefield (including the newcomers) are checked for any enters-the-battlefield triggers that match the event." / Divergent Transformations, "Undaunted (This spell costs {1} less to cast for each opponent.) Exile two target creatures. For each of those creatures, its controller reveals cards from the top of their library until they reveal a creature card, puts that card onto the battlefield, then shuffles the rest into their library."; Divergent Transformations rulings, every one: (2016-11-08) "The two creatures that are put onto the battlefield are put onto the battlefield sequentially. Triggered abilities of the second won't see the first enter the battlefield."; (2016-11-08) "Causing an opponent to lose the game after you've announced that you're casting a spell with undaunted and determined its total cost won't cause you to have to pay more mana."; (2016-11-08) "Effects that reduce what you pay to cast a spell don't affect its mana value."; (2016-11-08) "You can't cast Divergent Transformations without two target creatures. If a targeted creature becomes an illegal target for Divergent Transformations after it's been cast, its controller won't exile or replace that creature, but the other creature is still affected."; (2016-11-08) "If one player's creatures are exiled this way, that player repeats this process twice."; (2016-11-08) "Any abilities that trigger during the resolution of Divergent Transformations will wait to be put onto the stack until Divergent Transformations finishes resolving. An ability that triggers on the first creature entering the battlefield may target the second creature and vice versa."; (2016-11-08) "If the controller of a creature exiled this way has no creature cards left in their library, that player reveals the cards in their library, then shuffles it."; (2016-11-08) "If two players' creatures are exiled this way, start with the player whose turn it is. If that player controlled a creature exiled this way, that player follows the process on Divergent Transformations to replace it. If not, proceed to the next player in turn order. Repeat until the players who controlled the exiled creatures have each replaced those creatures." / Chaotic Transformation, "Exile up to one target artifact, up to one target creature, up to one target enchantment, up to one target planeswalker, and/or up to one target land. For each permanent exiled this way, its controller reveals cards from the top of their library until they reveal a card that shares a card type with it, puts that card onto the battlefield, then shuffles."; Chaotic Transformation rulings, every one: (2022-09-09) "The target permanents are exiled all at the same time."; (2022-09-09) "If a player controls multiple permanents that were exiled this way, that player first chooses which target they’re considering, then they reveal cards until they reveal a card that shares a type with that permanent as it last existed on the battlefield, then they put that card onto the battlefield and shuffle. They then repeat this process for the remaining targets they controlled." / Chaos Mutation, "Exile any number of target creatures controlled by different players. For each creature exiled this way, its controller reveals cards from the top of their library until they reveal a creature card, puts that card onto the battlefield, then puts the rest on the bottom of their library in a random order."; Chaos Mutation rulings, every one: (2022-10-07) "The phrase "target creatures controlled by different players" means that no two targets may be controlled by the same player." / Warp World, "Each player shuffles all permanents they own into their library, then reveals that many cards from the top of their library. Each player puts all artifact, creature, and land cards revealed this way onto the battlefield, then does the same for enchantment cards, then puts all cards revealed this way that weren't put onto the battlefield on the bottom of their library."; Warp World rulings, every one: (2006-10-15) "Anything that triggers during the resolution of this will wait to be put on the stack until everything is put onto the battlefield and resolution is complete. The player whose turn it is will put all of their triggered abilities on the stack in any order, then each other player in turn order will do the same. (The last ability put on the stack will be the first one that resolves.)"; (2009-10-01) "Taking it slowly, here's what happens when Warp World resolves:"; (2009-10-01) "1) Each player counts the number of permanents they own."; (2009-10-01) "2) Each player shuffles those permanents into their library."; (2009-10-01) "3) Each player reveals cards from the top of their library equal to the number that player counted."; (2009-10-01) "4) Each player puts all artifact, land, and creature cards revealed this way onto the battlefield. All of these cards enter at the same time."; (2009-10-01) "5) Each player puts all enchantment cards revealed this way onto the battlefield. An Aura put onto the battlefield this way can enchant an artifact, land, or creature that was already put onto the battlefield, but can't enchant an enchantment that's being put onto the battlefield at the same time as it. If multiple players have Auras to put onto the battlefield, the player whose turn it is announces what their Auras will enchant, then each other player in turn order does the same, then all enchantments (both Auras and non-Auras) enter at the same time."; (2009-10-01) "6) Each player puts all of their other revealed cards (instants, sorceries, planeswalkers, and Auras that can't enchant anything) on the bottom of their library in any order."; (2009-10-01) "Tokens are permanents but not cards. They'll count toward the number of permanents shuffled into your library, so you'll get a card back for each token you owned. But the tokens themselves should be ignored while you're revealing *cards* from your library. In practice, you shouldn't actually shuffle them into your library since they'll cease to exist as soon as Warp World finishes resolving. Note that a token's owner is the player under who created it."; (2019-05-03) "If a permanent leaves the battlefield this way but ends up in a zone other than a library (most likely because it's a player's commander in the Commander variant), it's still counted to determine how many cards to reveal." (the engine follows them: `cards/warp_world.rs`)
- Question: An instruction performed for each of several objects controlled by different players can have each object's controller perform a process of several steps on their own library ("For each of those creatures, its controller reveals cards from the top of their library until they reveal a creature card, puts that card onto the battlefield, then shuffles the rest into their library."). 608.2e processes the steps of an instruction that involves several players one at a time, each for all of them at once, and 608.2f processes an action simultaneously "in most cases", and individually only if it "can't be processed simultaneously". Are the players' processes performed at the same time (each player revealing from their own library, the revealed cards entering together), or one player after another?
- Decision: One player after another, in APNAP order, each process whole (its reveal, the card put onto the battlefield, the shuffle) before the next begins; one player's several processes in the order `per-object-actions-in-given-order` gives. The engine treats an instruction whose part for each object or player is a process of at least two actions that happen in the game as one that "can't be processed simultaneously" (`simultaneous::is_process`), whoever performs the parts. So a permanent an earlier process puts onto the battlefield is there for the later ones: its static abilities apply to them (Grafdigger's Cage, put onto the battlefield by the active player's process, stops the creature card the next player reveals), and the later creature's "whenever another creature enters" abilities don't see it enter. Divergent Transformations' rulings say so for its two players; the engine reads Chaotic Transformation and Chaos Mutation, printed after 608.2f and with no ruling on different players, the same way.
- Alternatives: (A) Step by step, each step for all the players at once, as 608.2e has it for "multiple steps or actions, denoted by separate sentences or clauses, that involve multiple players" (608.2f's "In most cases, each such action is processed simultaneously" agrees: the players reveal from separate libraries): the players reveal at the same time, the revealed cards enter together (one player's Grafdigger's Cage wouldn't stop the other's creature card, and the triggered abilities of each new permanent would see the others enter, 603.6a), then each shuffles; only one player's several processes, from one library, would be processed individually (608.2f). Warp World's rulings take an "each player" instruction's steps this way ("All of these cards enter at the same time."). Divergent Transformations' rulings would then be inconsistent with 608.2e, which was in the CR in these words when they were written, in their "sequentially", "Triggered abilities of the second won't see the first enter the battlefield" and "start with the player whose turn it is" parts (inconsistent, not outdated: 608.2f, added in 2020, changed nothing here). (B) The rulings for Divergent Transformations only, and (A) for Chaotic Transformation and Chaos Mutation, which have no ruling on different players.
- Why: Divergent Transformations' rulings, the only rulings on this wording ("for each [object], its controller [does several things]"), perform the players' processes one after another, starting with the player whose turn it is, which is 608.2f's own APNAP order for an action "processed considering each affected player or object individually"; a reveal-until is open-ended, and its result (the card put onto the battlefield) can change how a later process goes, as for one player's several processes. Against them, 608.2e's words have each step of an instruction that involves several players processed for all of them at once, and 608.2e was in the CR when those rulings were written (608.2f, added in 2020, doesn't settle it either way: its examples are Blatant Thievery's simultaneous control change and Soulfire Eruption's one library); Warp World's rulings (2009) apply 608.2e to an "each player" wording whose steps are separate sentences, and no ruling of the cards printed since Divergent Transformations speaks to different players. So the engine follows a card's rulings against the CR's words, as the user accepted for Chaotic Transformation's order (`per-object-actions-in-given-order`, Nov 19: "a legitimate inconsistency between the CR and the rulings"), and extends them by analogy to two cards with no such ruling: a call for the user. The user's decision on `mixed-each-player-instruction` (Nov 19) took as given that a process of several steps is processed individually, for its question about the other players' single actions; this entry is that premise, for processes of different players. Found in the "Noticed, not investigated" notes of work item ruling-conflicts-10 (Nov 18); registered by work item register-sweep-2, whose review added 608.2e and Warp World's rulings (the rulings' inconsistency with 608.2e is noted in docs/RULING_DISCREPANCIES.md, "Not yet investigated").
- Affects: Divergent Transformations, Chaotic Transformation and Chaos Mutation when permanents of two or more players are exiled; any "for each" or "each player" instruction whose parts are processes of several steps.
- Code: `crates/mtg-engine/src/simultaneous.rs` (`for_each_object`; `Frames::new`: the frames sorted by the APNAP position of each object's controller; `performed_individually`, `is_process`).
- Tests: `tests/cards/register_sweep_2.rs` (`chaotic_transformation_two_players_processes_one_after_the_other_in_apnap_order`); also `tests/cards/iteration_for_each.rs` (`divergent_transformations_the_active_player_replaces_first`) and `tests/rulings/r_p162_misc.rs` (`divergent_transformations_enters_sequentially_and_triggers_wait`), which cite the rulings.

(`docs/interpretations/players-multiplayer.md`)

### entering-event-includes-its-controller-for-range: A permanent's entering is within a player's range of influence only if the player it enters under is, so a battle isn't seen through its protector
- Kind: interpretation
- Status: provisional
- Rules: 801.7 "A triggered ability doesn’t trigger unless its trigger event happens entirely within the range of influence of its source’s controller." / 801.7a "If a trigger event includes an object moving out of or into a player’s range of influence, use the game state before or after the event as appropriate to determine whether the triggered ability will trigger. See rules 603.6 and 603.10." / 801.2d "An object is within a player’s range of influence if it’s controlled by that player or by another player within that many seats of that player. In addition, a battle is within a player’s range of influence if it’s protected by that player or by another player within that many seats of that player." / 310.9a "As a battle enters the battlefield, its controller chooses a player to be its protector. Which players may be chosen as its protector are determined by its battle type (see rule 310.12). If it has no battle types, only its controller can be its protector." / The battle of the test: Invasion of Belenon has no rulings. No ruling of any card speaks of a battle and a range of influence (no ruling in the data mentions a range of influence together with a battle or a protector).
- Question: With the limited range of influence option, when does the trigger event "a permanent enters" (or "another permanent enters") happen "entirely within the range of influence" of a player? The permanent is within range by 801.2d, a battle also through its protector. Is the player the permanent enters under (its controller) part of the event, so that a battle controlled by a player out of range but protected by one within it isn't seen?
- Decision: The player a permanent enters under is part of its entering event (`EventInfo::player`, the controller), as for every entering trigger: the event happens within a player's range only if that player and the permanent are both within it. For a creature or other permanent that isn't a battle the two are one check (801.2d judges it by its controller); for a battle, its controller must be within range too, so a battle that P0's range reaches only through its protector doesn't trigger P0's "Whenever another permanent enters".
- Alternatives: The event is what the trigger condition names, as the user decided for combat triggers (`range-combat-trigger-events`): "a permanent enters" names the permanent alone, which 801.2d puts within range through its protector, so the ability triggers; a condition that names the player ("enters under an opponent's control") would still include the player. This is the result of the mutant `1220:25` of triggers.rs (work item mutation-2, Nov 21), which that run called equivalent and noted as the result `range-combat-trigger-events`' reading of 801.7 points to.
- Why: The engine records the controller of an entering permanent as the event's player for every entering trigger, and 801.7 asks that the whole event happen within range; a judge could equally read the event as only the permanent named, which for a battle 801.2d places within range through its protector. No rule, example or ruling covers a battle entering in a game with a limited range of influence. The "L3" judgment call of work item mutation-2's triggers.rs run (Nov 21); registered by work item register-sweep-2.
- Affects: battles entering in games with the limited range of influence option (Grand Melee, Emperor and the other games of CR 801), when the battle's controller is out of a player's range and its protector within it and that player has an ability that triggers on a permanent entering; no other permanent.
- Code: `crates/mtg-engine/src/triggers.rs` (`trigger_event_infos`, the `TriggerCond::EntersBattlefield` arm: `player` is the entering permanent's controller); `crates/mtg-engine/src/multiplayer/range.rs` (`event_in_range`, `trigger_in_range`).
- Tests: `tests/cr/register_sweep_2.rs` (`a_battle_entering_under_an_out_of_range_controller_isnt_seen_though_its_protector_is_in_range`).

(`docs/interpretations/triggers-durations.md`)

### phase-out-look-back-includes-attachments: A phase-out ability looks back for the permanent phasing out and what's attached to it, not for other permanents phasing out at the same time
- Kind: interpretation
- Status: provisional
- Rules: 603.10 "Normally, objects that exist immediately after an event are checked to see if the event matched any trigger conditions, and continuous effects that exist at that time are used to determine what the trigger conditions are and what the objects involved in the event look like. However, some triggered abilities are exceptions to this rule; the game “looks back in time” to determine if those abilities trigger, using the existence of those abilities and the appearance of objects immediately prior to the event. The list of exceptions is as follows:" / 603.10b "Abilities that trigger when a permanent phases out look back in time." (in every CR since the one effective 2016-11-11, the archived texts show: https://github.com/pit142857/mtg-cr, commit 8351b94f) / 702.26b "If a permanent phases out, its status changes to “phased out.” Except for rules and effects that specifically mention phased-out permanents, a phased-out permanent is treated as though it does not exist. It can’t affect or be affected by anything else in the game. A permanent that phases out is removed from combat. (See rule 506.4.)" / 702.26g "When a permanent phases out, any Auras, Equipment, or Fortifications attached to that permanent phase out at the same time. This alternate way of phasing out is known as phasing out “indirectly.” An Aura, Equipment, or Fortification that phased out indirectly won’t phase in by itself, but instead phases in along with the permanent it’s attached to." / 303.4b "The object or player an Aura is attached to is called enchanted. The Aura is attached to, or “enchants,” that object or player." / The War Doctor, "Whenever one or more other permanents phase out and whenever one or more other cards are put into exile from anywhere, put a time counter on The War Doctor. Whenever The War Doctor attacks, it deals damage equal to the number of time counters on it to any target. If a creature dealt damage this way would die this turn, exile it instead."; The War Doctor rulings, every one: (2023-10-13) "You choose the target of the second ability as it attacks. The number of time counters is checked at the time the ability resolves. If The War Doctor has left the battlefield by that time, use the number of time counters it had on it the last time it was on the battlefield to determine how much damage it deals to that target."; (2023-10-13) "If The War Doctor phases out at the same time as any other permanents, its first ability won't trigger."; (2023-10-13) "Neither "Time" nor "Lord" are creature types. Some older cards were printed with the subtype "Lord," but all of those cards have updated Oracle card text that removed that type."; (2023-10-13) "If an effect instructs you to choose a creature type, you may choose Time Lord."; (2023-10-13) "Unlike other creature types in Magic that are each only one word, the two words "Time Lord" represent a single creature subtype. Time Lord is the only two-word creature type." / Teferi's Imp, "Flying Phasing (This phases in or out before you untap during each of your untap steps. While it's phased out, it's treated as though it doesn't exist.) Whenever this creature phases out, discard a card. Whenever this creature phases in, draw a card."; Teferi's Imp rulings, every one: (2004-10-04) "There is no negative effect if you can’t discard when it phases out. You still get to draw a card when it phases in." / Ertai's Familiar, "Phasing (This phases in or out before you untap during each of your untap steps. While it's phased out, it's treated as though it doesn't exist.) When this creature phases out or leaves the battlefield, mill three cards. {U}: Until your next upkeep, this creature can't phase out."; Ertai's Familiar rulings, every one: (2008-04-01) "Activating the activated ability will prevent Ertai’s Familiar from phasing out for any reason, not just due to its own phasing ability." / Spatial Binding, "Pay 1 life: Until your next upkeep, target permanent can't phase out."; Spatial Binding rulings, every one: (2012-07-01) "If used on an Aura and the permanent enchanted by that Aura phases out, the Aura will not phase out. It will stay on the battlefield and then immediately be put into the graveyard since the permanent it was enchanting is phased out."
- Question: 603.10b has abilities that trigger when a permanent phases out look back in time, so the abilities that existed immediately before the event count. When several permanents phase out at the same time, does each one's ability see the others phase out? The War Doctor's ruling says it doesn't ("If The War Doctor phases out at the same time as any other permanents, its first ability won't trigger."). And an Aura or Equipment that phases out indirectly with the permanent it's attached to (702.26g): does its "Whenever enchanted creature phases out" ability see that permanent phase out?
- Decision: The look-back covers the permanent phasing out and the permanents attached to it (which phase out with it, or stay phased in when they can't phase out): their phase-out abilities count as they existed immediately before the event. So a permanent's "When this phases out" triggers (Teferi's Imp), and an Aura's "Whenever enchanted creature phases out" triggers when it phases out with that creature. A permanent that phases out at the same time without being attached to it doesn't see it phase out (The War Doctor's ruling), nor does one that phased out earlier (702.26b).
- Alternatives: (A) The War Doctor's ruling applied to attachments too: an Aura phasing out with its creature is a permanent phasing out at the same time as another, so its ability doesn't trigger; only an attachment that stays phased in (one under Spatial Binding) sees the creature phase out. (B) 603.10b's look-back for every permanent: each permanent phasing out sees the others phase out, so The War Doctor would trigger, against its ruling (written under 603.10b: the rule is in every CR since 2016-11-11, the ruling is of 2023-10-13).
- Why: 603.10b's look-back makes the abilities that existed immediately before the event count, and an attachment's ability existed then and names the very permanent phasing out; The War Doctor's ruling is about permanents that merely phase out at the same time, which (A) would extend to attachments by analogy. No printed Aura, Equipment or Fortification has a phase-out trigger (in the Oracle data only The War Doctor, Teferi's Imp and Ertai's Familiar have one, the last two about themselves), so the call matters for no card today. The "L1" judgment call of work item mutation-2's triggers.rs run ("it needs a register entry if kept", Nov 21); registered by work item register-sweep-2, which also fixed the compiler's reading of "Whenever enchanted creature phases out" (any creature with an Aura, not the one this Aura enchants; CR 303.4b).
- Affects: no printed card (an Aura, Equipment or Fortification with a trigger on what it's attached to phasing out); The War Doctor, Teferi's Imp and Ertai's Familiar as their texts and rulings say.
- Code: `crates/mtg-engine/src/triggers.rs` (`Game::detect_triggers`: the phase-out look-back block adds the abilities of the permanent phasing out and of what's attached to it; `phase_out_trigger`); `crates/mtg-engine/src/kw/phasing.rs` (`phase_out`: direct and indirect phasing); `crates/mtg-engine/src/oracle/patterns/trigger_grammar_4.rs` (`phase_out`: "enchanted creature" is the one this permanent is attached to).
- Tests: `tests/cr/register_sweep_2.rs` (`an_aura_phasing_out_with_its_creature_sees_the_creature_phase_out`); also `tests/cr/r600_look_back.rs` (`an_aura_that_cant_phase_out_sees_its_creature_phase_out_once`) and `tests/rulings/c3_trigger_events.rs` (`war_doctor_phasing_and_exile`).

(`docs/interpretations/zones-objects.md`)

### top-card-conditions-read-an-unrevealed-card: A condition on the top card of a library reads it even while a new top card isn't revealed yet
- Kind: interpretation
- Status: provisional
- Rules: 401.5 "Some effects tell a player to play with the top card of their library revealed, or say that a player may look at the top card of their library. If the top card of the player’s library changes while a spell is being cast, the new top card won’t be revealed and can’t be looked at until the spell becomes cast (see rule 601.2i). The same is true with relation to an ability being activated. If the top card of the player’s library changes while a player is taking a special action (see rule 116, “Special Actions”), the new card won’t be revealed and can’t be looked at until the player has finished taking that special action." / 601.2a "To propose the casting of a spell, a player first moves that card (or that copy of a card) from where it is to the stack. ..." / 601.2h "The player pays the total cost. ..." / Vampire Nocturnus, "Play with the top card of your library revealed. As long as the top card of your library is black, this creature and other Vampire creatures you control get +2/+1 and have flying."; Vampire Nocturnus rulings, every one: (2009-10-01) "To work as an evasion ability, an attacking creature must already have flying when the declare blockers step begins. Once a creature has become blocked, giving it flying won't change that."; (2013-04-15) "When playing with the top card of your library revealed, if an effect tells you to draw several cards, reveal each one before you draw it."; (2013-04-15) "The top card of your library isn't in your hand, so you can't suspend it, cycle it, discard it, or activate any of its activated abilities."; (2013-04-15) "If the top card of your library changes while you're casting a spell, playing a land, or activating an ability, the new top card won't be revealed until you finish doing so."; (2013-07-01) "If the top card of your library is black, Vampire Nocturnus will give itself +2/+1 and flying even if it's somehow not a Vampire." / Crown of Convergence, "Play with the top card of your library revealed. As long as the top card of your library is a creature card, creatures you control that share a color with that card get +1/+1. {G}{W}: Put the top card of your library on the bottom of your library."; Crown of Convergence rulings, every one: (2005-10-01) "A colorless creature on top of your library never gives a bonus, and a colorless creature on the battlefield never gets a bonus."; (2013-04-15) "When playing with the top card of your library revealed, if an effect tells you to draw several cards, reveal each one before you draw it."; (2013-04-15) "If the top card of your library changes while you're casting a spell, playing a land, or activating an ability, the new top card won't be revealed until you finish doing so."; (2013-04-15) "The top card of your library isn't in your hand, so you can't suspend it, cycle it, discard it, or activate any of its activated abilities." / Mul Daya Channelers, "Play with the top card of your library revealed. As long as the top card of your library is a creature card, this creature gets +3/+3. As long as the top card of your library is a land card, this creature has "{T}: Add two mana of any one color.""; Mul Daya Channelers rulings, every one: (2010-06-15) "If the top card of your library is both a creature card and a land card (as Dryad Arbor is), Mul Daya Channelers gets both bonuses."; (2013-04-15) "When playing with the top card of your library revealed, if an effect tells you to draw several cards, reveal each one before you draw it."; (2013-04-15) "If the top card of your library changes while you're casting a spell, playing a land, or activating an ability, the new top card won't be revealed until you finish doing so."; (2013-04-15) "The top card of your library isn't in your hand, so you can't suspend it, cycle it, discard it, or activate any of its activated abilities." / Future Sight, "Play with the top card of your library revealed. You may play lands and cast spells from the top of your library."; Future Sight rulings, every one: (2019-06-14) "You must follow the normal timing permissions and restrictions for the top card of your library and pay its costs. If the card has alternative or additional costs, you may pay those. If the card has any mandatory additional costs, you must pay those."; (2019-06-14) "The top card of your library isn't in your hand, so you can't suspend it, cycle it, or activate any of its abilities."; (2019-06-14) "If the top card of your library changes while you're casting a spell, playing a land, or activating an ability (most likely because that top card is the card you're playing), the new top card won't be revealed until you finish doing so."; (2019-06-14) "If the top card of your library is a land, you may play that land only if you have any available land plays." / Fling, "As an additional cost to cast this spell, sacrifice a creature. Fling deals damage equal to the sacrificed creature's power to any target."; Fling rulings, every one: (2019-10-04) "Players can only respond once this spell has been cast and all its costs have been paid. No one can try to interfere with the creature you sacrificed to prevent you from casting this spell."; (2019-10-04) "You must sacrifice exactly one creature to cast this spell; you can't cast it without sacrificing a creature, and you can't sacrifice additional creatures."; (2024-04-12) "Use the sacrificed creature's power as it last existed on the battlefield to determine how much damage Fling deals." / Conspicuous Snoop's ruling, quoted in `unrevealed-top-card-grants-no-abilities`: "... While the top card isn't revealed, Conspicuous Snoop doesn't have any abilities of that card."
- Question: Vampire Nocturnus: "As long as the top card of your library is black, ...". While a spell is cast from the top of the library (with Future Sight), the new top card isn't revealed and can't be looked at until the spell becomes cast (401.5). Does the condition read that card meanwhile? Fling cast from the top of the library with a black card under it sacrifices Vampire Nocturnus as a cost while the black card is the top card, not yet revealed: is the Nocturnus a 5/4 or a 3/3 as it last existed (Fling deals 5 or 3)?
- Decision: The condition reads the card: it's the top card of the library, black or not, whether or not it's revealed (401.5 says only that it isn't revealed and can't be looked at). Fling deals 5. The same for Crown of Convergence's and Mul Daya Channelers' conditions (Mul Daya Channelers has its mana ability while a land card not yet revealed is on top).
- Alternatives: Read a top card that isn't revealed as no card for these conditions, as `unrevealed-top-card-grants-no-abilities` (decided by the user, Nov 20) does for the abilities Conspicuous Snoop and Skill Borrower get from the top card, following Snoop's ruling: Vampire Nocturnus would be a 3/3 until the spell is cast (Fling deals 3), and Mul Daya Channelers would have no mana ability to help pay for a spell cast from the top of the library with a land card under it.
- Why: 401.5 limits what players may see, not what the card is; a condition about the top card's characteristics is about the game state, which includes the hidden card. Conspicuous Snoop's ruling is about abilities taken from the card, which the user extended to Skill Borrower; decision-audit-1 (Nov 20) noted that this neighbouring case, a condition on the top card's characteristics while the new top card isn't revealed, "has no ruling either". Registered by work item register-sweep-2.
- Affects: Vampire Nocturnus, Crown of Convergence and Mul Daya Channelers, while a spell is cast, an ability activated or a special action taken that changes the top card of the library.
- Code: `crates/mtg-engine/src/eval.rs` (`Sel::TopOfLibrary`, read through `library::top_cards`: the actual top card); `crates/mtg-engine/src/zones.rs` (`revealed_top`, used only for abilities granted from the top card).
- Tests: `tests/cards/register_sweep_2.rs` (`vampire_nocturnus_counts_a_black_top_card_not_yet_revealed`).

(`docs/interpretations/zones-objects.md`)

### legend-rule-groups-shared-names-transitively: Legendary permanents that share names only through one with several names are one group for the legend rule
- Kind: interpretation
- Status: provisional
- Rules: 704.5j "If two or more legendary permanents with the same name are controlled by the same player, that player chooses one of them, and the rest are put into their owners’ graveyards. This is called the “legend rule.”" / 201.2a "Two or more objects have the same name if they have at least one name in common, even if one or more of those objects have additional names. An object with no name doesn’t have the same name as any other object, including another object with no name." / 704.3 "Whenever a player would get priority (see rule 117, “Timing and Priority”), the game checks for any of the listed conditions for state-based actions, then performs all applicable state-based actions simultaneously as a single event. ..." / 612.7 "One card (Spy Kit) states that an object has “all names of nonlegendary creature cards.” This changes the text that represents the object’s name. That object has the name of each nonlegendary creature card in the Oracle card reference. (See rule 108.1.)" / Spy Kit, "Equipped creature gets +1/+1 and has all names of nonlegendary creature cards in addition to its name. Equip {2}"; Spy Kit rulings, every one: (2016-08-23) "If you named any nonlegendary creature card for hidden agenda or draft abilities that refer to a creature on the battlefield, the equipped creature will have that name and will qualify for any relevant bonuses. For example, equipping Spy Kit to Noble Banneret will enable Noble Banneret's last ability (as long as you noted a nonlegendary card name for it)."; (2016-08-23) "The set of names the equipped creature has includes the names of all nonlegendary creature cards in the Oracle card reference, including the back faces of double-faced cards. Notably, the equipped creature won't gain the names of tokens, such as Zombie Token, Goblin Token, and similar. It also won't gain the names of noncreature cards that have become creatures, such as a Wandering Fumarole that has become a creature."; (2016-08-23) "Some creature cards have abilities that function during the draft and additional abilities that refer to cards you exiled or information you noted with "cards named [this card's name]." These abilities are linked, so equipping Spy Kit to such a creature won't affect the set of cards it exiled or the information you noted." / Leyline of Singularity, "If this card is in your opening hand, you may begin the game with it on the battlefield. All nonland permanents are legendary."; Leyline of Singularity rulings, every one: (2006-02-01) "Adding a supertype doesn't overwrite other supertypes. Each nonland permanent will be legendary in addition to its other supertypes."; (2013-07-01) "If the game starts with more than one Leyline of Singularity under a single player's control, all but one of them will be put into their owners' graveyards right after the upkeep of the first turn starts. If the game started with multiple copies of any other Leylines under a single player's control, that player will also put all but one of them into their graveyard at that time."; (2013-07-01) "The "legend rule" says that if a player controls two or more legendary permanents with the same name, that player chooses one of them and the rest are put into their owners' graveyards. Notably, if you control Leyline of Singularity and two or more creature tokens with the same name, only one of the tokens will be allowed to remain on the battlefield."; (2021-03-19) "A player's "opening hand" is the hand of cards the player has after all players have taken mulligans. If players have any cards in hand that allow actions to be taken with them from a player's opening hand, the starting player takes all such actions first in any order, followed by each other player in turn order. Then the first turn begins."
- Question: "The same name" (201.2a) isn't transitive once an object has several names: Memnite equipped with Spy Kit has the names of Grizzly Bears and of Hill Giant, which share no name with each other; under Leyline of Singularity all three are legendary. The legend rule applies to "two or more legendary permanents with the same name". Does their controller choose one of the three (one group), or one of each set of permanents that share a name (Memnite and the Bears; Memnite and the Giant), so that they may keep the Bears and the Giant and put only Memnite into the graveyard?
- Decision: One group: the engine joins a player's legendary permanents that share a name with any member of a group (transitively), and the player keeps one of the group; the rest are put into their owners' graveyards. With Memnite (and Spy Kit), Grizzly Bears and Hill Giant, one stays.
- Alternatives: By name: for each name two or more of the player's legendary permanents have, the player chooses one of them to keep, all at once (704.3), and a permanent not kept for every name it shares is put into the graveyard: here the player may keep the Bears and the Giant (Memnite goes) or Memnite (both others go). After Memnite goes no two of the remaining legendary permanents share a name, so the rule's purpose is met with two kept; the engine's one group makes the player lose more than this reading requires.
- Why: The rule's words speak of a set of permanents "with the same name", which reads naturally only when they all share one name; no rule or ruling addresses permanents that share names only through one with several names (the legend rule's rulings are about different names: Kamahl, Pit Fighter's, Pia Nalaar's, the Oaths'). The engine's grouping is the simplest that leaves no two of a player's legendary permanents sharing a name, but not the most the player can keep. Recorded as a remaining gap by work item engine-audit-1's sba-copy area (yield row of Nov 12: "three where one shares a name with each of the others keep one, where the rules may keep two"); registered by work item register-sweep-2. The by-name reading would need a decision choosing the permanents to keep, each removed one sharing a name with one kept.
- Affects: legendary permanents with several names: a creature equipped with Spy Kit that is legendary (a legendary creature, or under Leyline of Singularity), a Room with both doors unlocked (709.5) under Leyline of Singularity, objects with interchangeable names (201.3).
- Code: `crates/mtg-engine/src/sba.rs` (the legend rule, 704.5j: the `legends` groups joined by `shares_name_with`).
- Tests: `tests/cards/register_sweep_2.rs` (`legend_rule_groups_permanents_sharing_names_through_one_with_several_names`).

(`docs/interpretations/copy.md`)

### exiled-cards-copied-only-while-in-exile: "Copy those exiled cards" copies only the cards still in exile
- Kind: interpretation
- Status: provisional
- Rules: 707.12 "An effect that instructs a player to cast a copy of an object (and not just copy a spell) follows the rules for casting spells, except that the copy is created in the same zone the object is in and then cast while another spell or ability is resolving. ..." / 400.7 "An object that moves from one zone to another becomes a new object with no memory of, or relation to, its previous existence. This rule has the following exceptions." / 400.7j "If an effect causes an object to move to a public zone, other parts of that effect can find that object. If the cost of a spell or ability causes an object to move to a public zone, that spell or ability’s effects can find that object." / 608.2h "... If the effect requires information from a specific object, including the source of the ability itself, the effect uses the current information of that object if it’s in the public zone it was expected to be in; if it’s no longer in that zone, or if the effect has moved it from a public zone to a hidden zone, the effect uses the object’s last known information. ..." / Baron Helmut Zemo, "Whenever you cast a black spell from your hand, Baron Helmut Zemo connives. Boast — Exile any number of black cards from your graveyard with fifteen or more black mana symbols among their mana costs: Copy those exiled cards. You may cast up to three of the copies without paying their mana costs. (Activate only if this creature attacked this turn and only once each turn.)"; Baron Helmut Zemo has no rulings / Isochron Scepter, "Imprint — When this artifact enters, you may exile an instant card with mana value 2 or less from your hand. {2}, {T}: You may copy the exiled card. If you do, you may cast the copy without paying its mana cost."; Isochron Scepter rulings, every one: (2020-08-07) "You cast the copy while the ability is resolving and still on the stack. You can't wait to cast it later in the turn."; (2020-08-07) "If you don't want to cast the copy, you can choose not to; the copy ceases to exist the next time state-based actions are checked."; (2020-08-07) "If a spell has {X} in its mana cost, you must choose 0 as the value of X when casting it without paying its mana cost."; (2020-08-07) "If Isochron Scepter leaves the battlefield while the activated ability is on the stack, the ability can still make a copy. On the other hand, if the imprinted card leaves the exile zone while the activated ability is on the stack, the copy can't be made."; (2020-08-07) "If you cast a spell "without paying its mana cost," you can't choose to cast it for any alternative costs. You can, however, pay additional costs. If the card has any mandatory additional costs, those must be paid to cast the spell." / God-Eternal Kefnet's rulings (2019-05-03) quoted in `copy-of-a-card-that-left-is-made-where-it-was`: "If the card leaves your hand before Kefnet's triggered ability resolves, you'll copy it using its last known information." and "The copy is created in and cast from your hand." (its other sixteen rulings, of the same date, are about its other abilities and its draw trigger's choices).
- Question: Baron Helmut Zemo's boast: "Exile any number of black cards from your graveyard with fifteen or more black mana symbols among their mana costs: Copy those exiled cards. You may cast up to three of the copies without paying their mana costs." If one of the exiled cards leaves exile before the ability resolves (Pull from Eternity puts it into its owner's graveyard), is it still copied?
- Decision: No: "those exiled cards" are the cards the cost exiled that are still in exile as the ability resolves (the cost's exiled cards, live objects only); a card that has left exile is a new object elsewhere (400.7) and isn't copied, as Isochron Scepter's ruling has it for its imprinted card ("if the imprinted card leaves the exile zone while the activated ability is on the stack, the copy can't be made"). With six cards exiled and one gone, five copies are made.
- Alternatives: Copy it from its last known information (608.2h: it's no longer in the zone it was expected to be in), as God-Eternal Kefnet's ruling does for a card that left the hand ("you'll copy it using its last known information"; `copy-of-a-card-that-left-is-made-where-it-was`, decided by those rulings): the copy would be created in exile, where the card last was, and could be one of the three cast.
- Why: Zemo has no rulings. Isochron Scepter's ruling is the closest case: an ability that copies a card exiled earlier by its own source, and the copy isn't made once the card has left exile; "those exiled cards" names cards by where they are. Kefnet's ruling points the other way for a card an event named ("the card" revealed as it was drawn), which is why the call is provisional. The other abilities that copy "the exiled card" a permanent's ability exiled earlier (Spellbinder, Elite Arcanist, Saruman of Many Colors, Surge to Victory, Zethi, Arcane Blademaster) have no ruling on the card leaving exile either; Isochron Scepter's is the only one. Found in the yield row of work item rulings-residue-copy-instant (Nov 19: "pre-existing and unpinned ... no ruling covers Zemo"); registered by work item register-sweep-2.
- Affects: Baron Helmut Zemo (1 card).
- Code: `crates/mtg-engine/src/zones.rs` (the cost's exiled cards: `record_cost_moved`, `COST_EXILED`; "Copy those exiled cards." read by `cost_exiled_text`); `crates/mtg-engine/src/oracle/patterns/copies_7.rs`.
- Tests: `tests/cards/register_sweep_2.rs` (`baron_helmut_zemo_doesnt_copy_an_exiled_card_that_left_exile`).

(`docs/interpretations/replacement-prevention.md`)

### entry-order-chosen-before-control-changes: Permanents entering together are ordered by the player they would enter under as the event is proposed, even if an effect then changes that player
- Kind: interpretation
- Status: provisional
- Rules: 616.1 "If two or more replacement and/or prevention effects are attempting to modify the way an event affects an object or player, the affected object’s controller (or its owner if it has no controller) or the affected player chooses one to apply, following the steps listed below. If two or more players have to make these choices at the same time, choices are made in APNAP order (see rule 101.4)." / 616.1f "Once the chosen effect has been applied, this process is repeated (taking into account only replacement or prevention effects that would now be applicable) until there are no more left to apply." / 614.12 "... To determine which replacement effects apply and how they apply, check the characteristics of the permanent as it would exist on the battlefield, taking into account replacement effects that have already modified how it enters the battlefield (see rule 616.1), continuous effects from the permanent’s own static abilities that would apply to it once it’s on the battlefield, and continuous effects that already exist and would apply to the permanent." / Gather Specimens, "If a creature would enter the battlefield under an opponent's control this turn, it enters under your control instead."; Gather Specimens rulings, every one: (2008-10-01) "Gather Specimens won't retroactively change the control of creatures that have already entered that turn."; (2008-10-01) "Some effects that put creatures onto the battlefield continue to affect those creatures later on. Although Gather Specimens changes whose control the creature enters under, the rest of the effect works as normal. For example, if your opponent activates a creature card's unearth ability and you cast Gather Specimens, that creature enters under your control, but the rest of the unearth ability is unchanged. The creature has haste. It's exiled at the beginning of the end step. If it would leave the battlefield, it's exiled instead of being put anywhere else."; (2008-10-01) "If the effect that puts a creature onto the battlefield also creates a delayed triggered ability, Gather Specimens doesn't change who controls that ability. In the unearth example above, your opponent controls the ability that exiles the creature at the beginning of the end step. On the other hand, if the effect that puts a creature onto the battlefield grants a triggered ability to the creature (with "gains" or "has"), the player who controls the creature at the time the ability triggers will be the player who controls that ability. For example, if your opponent casts Makeshift Mannequin and you cast Gather Specimens in response, the creature will return to the battlefield under your control with a mannequin counter and it will have the ability "When this creature becomes the target of a spell or ability, sacrifice it." If the ability triggers, you'll control it, so you'll have to sacrifice the creature."; (2008-10-01) "The Gather Specimens replacement effect is applied before any other replacement effects that would also modify how the creature enters. These are usually worded "as [this creature] enters" or "[this creature] enters with." For example, if your Gather Specimens has resolved, then the following things are true: -- If a creature with devour would enter under an opponent's control, you choose and sacrifice your creatures as it enters under your control. -- If Voice of All would enter under an opponent's control, you choose a color as it enters under your control. -- If Clone would enter under an opponent's control, you choose which creature it copies as it enters under your control. -- If a Wizard would enter under an opponent's control and that player controls Sage of Fables, the Wizard will not enter with a +1/+1 counter on it as it enters under your control. -- If a Wizard would enter under an opponent's control and you control Sage of Fables, the Wizard will enter with a +1/+1 counter on it as it enters under your control."; (2008-10-01) "Gather Specimens isn't targeted. It affects creatures that would enter under any opponent's control."; (2008-10-01) "If two or more players have each cast Gather Specimens during the same turn and a creature would enter, the creature's would-be controller (the controller of the creature spell, for example) chooses one of the applicable Gather Specimens to apply. Then the new would-be controller of the creature repeats this process among the remaining Gather Specimens, and so on, until there are no more possible Gather Specimens effects to apply."; (2008-10-01) "If a creature spell controlled by an opponent would resolve, it resolves, but the creature enters under your control instead of the opponent's control. Choices made when casting that spell (such as whether it was kicked or the value of X in the spell's cost) are remembered. Any "enters" triggered abilities will trigger after the creature is on the battlefield under your control."; (2008-10-01) "Gather Specimens affects both token creatures and nontoken creatures. It affects creatures that would enter by any means. This includes, of course, creature spells that resolve. It also includes creatures put onto the battlefield as a result of a resolving spell (such as Call of the Herd or Zombify), resolving ability (such as Verdant Force's ability or Doomed Necromancer's ability), cost (such as Varchild's War-Riders's cumulative upkeep cost), replacement effect (such as the one created by Words of Wilding), or any other means."; (2008-10-01) "The above procedure means that if two opposing players have each cast Gather Specimens during the same turn and a creature would enter under the control of one of them, it really will enter under that player's control. (The creature would enter under player A's control, so player B's Gather Specimens affects it. Now that creature would enter under player B's control, so player A's Gather Specimens affects it. Each replacement effect has now been used, so the creature will enter under player A's control.)" / Thief of Blood, "Flying As this creature enters, remove all counters from all permanents. This creature enters with a +1/+1 counter on it for each counter removed this way."; Thief of Blood rulings, every one: (2015-11-04) "If more than one Thief of Blood enters the battlefield at the same time, you can apply the replacement effect of any of them. That one will enter with additional +1/+1 counters due to its own ability and the others will not."; (2015-11-04) "Experience counters aren't removed from players this way, but loyalty counters are removed from planeswalkers." / Sin, Unending Cataclysm, "Flying, trample As Sin enters, remove all counters from any number of artifacts, creatures, and enchantments. Sin enters with X +1/+1 counters on it, where X is twice the number of counters removed this way. When Sin dies, put its counters on target creature you control, then shuffle this card into its owner's library."; Sin, Unending Cataclysm rulings, every one: (2025-06-06) "If the target creature is an illegal target as Sin's last ability tries to resolve, it won't resolve and none of its effects will happen. Sin will remain in the zone it went to when it died (which is usually the graveyard)."; (2025-06-06) "Sin's last ability puts all counters that were on Sin onto the target creature, not just its +1/+1 counters."; (2025-06-06) "Sin's last ability doesn't cause you to move counters from Sin onto the target creature. Rather, you put the same number of each kind of counter Sin had when it died onto the target creature."; (2025-06-06) "In some unusual cases, you may end up putting the appropriate counters on more than one permanent. For example, if you control The Ozolith ("Whenever a creature you control leaves the battlefield, if it had counters on it, put those counters on The Ozolith.") when Sin's last ability resolves, you'll put the appropriate number of each kind of counter onto both The Ozolith and the target creature." / Rise of the Dark Realms, "Put all creature cards from all graveyards onto the battlefield under your control."; Rise of the Dark Realms has no rulings
- Question: When a player's permanents enter together and the order of their effects can matter, the player they would enter under chooses which comes next (`simultaneous-entries-ordered-by-controller`, `entering-would-be-controller-chooses`). If an effect changes that player while the effects are applied (Gather Specimens), who orders them?
- Decision: The player they would enter under as the event is proposed: the engine groups each player's entering permanents and asks the order of a group before any of its permanents' effects is applied (`EntryOrder::new`), so P0's Thief of Blood and Sin, Unending Cataclysm, put onto the battlefield by P0's Rise of the Dark Realms, are ordered by P0, though P1's Gather Specimens has both enter under P1's control. Each permanent's own effects (Gather Specimens first, by its ruling) are then applied with the 616.1 choices made by the player it would now enter under.
- Alternatives: The player they would enter under as each choice is made (the rule of `entering-would-be-controller-chooses` for a permanent's own effects, extended to the order across permanents): Gather Specimens is applied first to each permanent (its ruling), so applying it to all of them before the order is asked, P1 would order both.
- Why: 616.1 gives the choice to the affected object's controller (as it would enter, which `entering-would-be-controller-chooses` reads as the player the effects applied so far have it enter under); the order across permanents is asked before any effect applies, and no rule or ruling says who orders permanents whose would-be controller changes meanwhile. Found in the "Remaining gaps" of work item ruling-conflicts-12 (Nov 19: "chosen by the player they would have entered under the control of before"); registered by work item register-sweep-2.
- Affects: two or more creatures with entering effects that read or change the game, put onto the battlefield together under a player whose opponent cast Gather Specimens that turn (Crafty Cutpurse's tokens likewise).
- Code: `crates/mtg-engine/src/entry_replacement_order.rs` (`EntryOrder::new`, `EntryOrder::pick`); `crates/mtg-engine/src/actions.rs` (`Game::move_objects`).
- Tests: `tests/rulings/register_sweep_2.rs` (`entering_together_under_gather_specimens_the_first_would_be_controller_orders_them`).

(`docs/interpretations/replacement-prevention.md`)

### replacement-chain-step-bound: One event's chain of replacement effects is cut after 4,097 steps
- Kind: deviation
- Status: provisional
- Rules: 616.1f "Once the chosen effect has been applied, this process is repeated (taking into account only replacement or prevention effects that would now be applicable) until there are no more left to apply." / 614.5 "A replacement effect doesn’t invoke itself repeatedly; it gets only one opportunity to affect an event or any modified events that may replace that event." / Hardened Scales, "If one or more +1/+1 counters would be put on a creature you control, that many plus one +1/+1 counters are put on it instead."; Hardened Scales rulings, every one: (2023-09-01) "Each additional Hardened Scales you control will increase the number of +1/+1 counters placed on a creature you control by one."; (2023-09-01) "If a creature you control would enter the battlefield with a number of +1/+1 counters on it, it enters with that many plus one instead."; (2023-09-01) "If two or more effects attempt to modify how many counters would be put on a creature you control, you choose the order to apply those effects, no matter who controls the sources of those effects."
- Question: 616.1f repeats the process "until there are no more left to apply", however many effects there are. The engine bounds the loop against a defect that would make it endless. How long may a chain be?
- Decision: The engine applies (or declines) at most 4,097 effects to one event and the events it becomes (`MAX_REPLACEMENT_STEPS`, 4,096, counted from 0), then stops: an event with more applicable effects (4,098 Hardened Scales on one counter event) is cut, the later effects not applied. Each effect gets one opportunity (614.5), so a chain is as long as the number of effects that apply to it; the only effect that may apply again, the Attraction junkyard rule (717.6), ends in the command zone.
- Alternatives: No bound: exact, but a defect in the replacement machinery would hang the game instead of ending the chain. A bound tied to the effects that exist (each applies at most once): exact, at the cost of counting them for each event.
- Why: A safety net, as `unbounded-number-ceiling` is for numbers: no game reaches it without thousands of replacement effects applying to one event, which only a loop that grows the game could make (`growing-loops-run-to-the-limit`); 300 Hardened Scales, the longest chain tested, are applied in full. Recorded among the latent problems of work item mutation-2's replacement.rs run (Nov 22: "a chain of more than 4,097 effects on one event (4,098 Hardened Scales) would be cut, against CR 616.1f"); registered as a knowing deviation by work item register-sweep-2.
- Affects: no realistic game; a game in which a loop has made thousands of replacement effects that apply to one event.
- Code: `crates/mtg-engine/src/replacement.rs` (`MAX_REPLACEMENT_STEPS`, `Game::replace_rec`).
- Tests: `tests/cr/r616_001_long_replacement_chains.rs` (`three_hundred_hardened_scales_each_add_a_counter`: it pins that the bound is far above any chain a game makes, a chain of 300 applied in full; the cut itself isn't tested, as 4,098 effects on one event would take minutes in a debug test).

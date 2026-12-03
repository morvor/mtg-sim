# compile-manual-triggers-memory-2: the last G5 cards, Illusionary Mask, and a linked-object store replacing `CardState`

Written Dec 3, 2026 from `docs/agents/items/compile-manual-triggers-memory.md` ("Left for
compile-manual-triggers-memory-2") and `docs/agents/items/compile-manual-casting-costs.md` ("Left manual").
Read both sections first: they say per card what is missing. Runs in parallel with `compile-manual-combat`
(landing), `gaps-fixes-2` (landing), `register-sweep-3` and two mutation runs (`triggers.rs` half 2,
`eval.rs` sample): pull often and merge carefully in `ability.rs`, `game.rs`, `eval.rs`, `triggers.rs`
and the pattern files. If it can't all fit one session, land what is done with its tests and list the rest
for a `compile-manual-triggers-memory-3` item at the end of this file.

## SCOPE

1. **Ten hand-written cards** (file in `crates/mtg-engine/src/cards/`; exact blocks via
   `cargo run --release -q -p mtg-tools -- unsupported --card "Name" --raw`):
   Ertai's Meddling, Cyclopean Tomb, Duplicant, Titania's Song, Takklemaggot, Tawnos's Coffin,
   Curse of Leeches // Leeching Lurker, Magar of the Magic Strings, The Book of Vile Darkness, and
   Illusionary Mask (left manual by `compile-manual-casting-costs`).
2. **A general linked-object store** that replaces `CardState` (`cards/mod.rs`, field `Game::cards`) for
   every card still using it: today Arboria, Camouflage, Cyclopean Tomb, Ertai's Meddling, Fatespinner,
   Illusionary Mask, Magar of the Magic Strings, Peace Talks, Raging River, Season of the Witch,
   Vodalian War Machine, and `kw/game_rules_4.rs` (`MORE_LOYALTY_ROWS`). The store is keyed by the
   linked ability/effect (CR 607 linked abilities; extend `NoteLinked`/`Effect::Note`), holds objects
   (following them across zone changes where the rules say so, CR 400.7), players, numbers, names and
   noted counters, and has `Sel`/`Value` referents for the compiler. When no card uses `CardState`,
   delete it. Cards of other groups that use it only need migrating to the store, not compiling (but
   compile them if the store makes that straightforward). `compile-manual-combat` may be compiling
   Camouflage, Raging River or Vodalian War Machine: pull first and skip what it already removed.
3. **Review gaps in the compiled cards** (from the first item's review):
   - **Lagrella, the Magpie**: mark the moves of `check_untils`' returns (`until.rs`, `MoveCause::Return`)
     with the "until" effect's id (or source) and qualify the "this way" delayed trigger with it, so
     another effect putting one of those exiled cards onto the battlefield doesn't trigger it. Update
     register entry `delayed-this-way-triggers-once` (it names this gap) and add a test where another
     effect returns one of the exiled cards.
   - **Lodestone Bauble**: the default answer for the player chosen with the targets
     (`player_chosen_with_targets.rs`) should count the cards its targets' filter allows, not hard-code
     basic land cards.
   - **The Celestial Toymaker**, **Herald of Leshrac**: fix the renders so they round-trip ("Exile any
     number of them in a face-down pile and the rest in a face-up pile"; "each player gains control of
     each land they own that you control").

## PER-CARD RECIPE

Probe each text first (the compiler may already take parts). Compile it, one-offs included, as grammar
(CLAUDE.md "Compile first"); generalise each phrase over its natural parameters, but the parser must not
accept wordings the engine doesn't implement faithfully. Delete the card file, keep and strengthen
`tests/cards/m_<card>.rs` (keep their assertions unless they were wrong, and list every assertion changed
and why), `mtg-tools manual-check` reports nothing, the round trip renders it (no longer "manual"), then an
incremental every-card refresh for the compiled cards (CLAUDE.md "Incremental refresh", names file = the
compiled cards) and `verified --write` merges their tiers. Add grammar unit tests for new patterns on
neutral wordings.

If a card can't be compiled faithfully this session, leave it manual and list it under "Left for -3" below
with the reason.

## RULES AND POLICIES

- Titania's Song has a provisional register entry
  (`static-effect-continuing-after-its-source-leaves-keeps-its-objects`): keep its behavior.
- Every judgment call goes in the register (CLAUDE.md), even one that only extends an existing behavior by
  analogy. Before calling anything provisional because "no ruling covers it", check EVERY ruling of the
  cards involved, of every date, in `data/rulings.jsonl.gz`. Standing policies (user): "an opponent
  chooses" means the controller picks the opponent unless text/ruling/CR says otherwise; rulings that
  predate battles give way to the CR; pre-Dominaria "a player" rulings are outdated in that part; a ruling
  contradicting Oracle text with no dated change gives way to the Oracle text. Regenerate with
  `mtg-tools interpretations --write` (it also writes docs/DECISIONS.md).

## SHARED-FILE RULES

- Mutation run on `triggers.rs` (half 2): don't delete or move code in `triggers.rs` beyond what the cards
  need; list every change made there in the report.
- Mutation run sampling `eval.rs`: same for `eval.rs`.
- Pull `origin/claude/mtg-rules-engine-lkr27h` before large core edits and before landing.

## RULES NOTES

## Left for compile-manual-triggers-memory-3

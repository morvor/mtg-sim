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

- **Linked-object store** (`linked_notes.rs`, Dec 3): `LinkedNotes` keeps, besides the CR 607 notes of
  `Effect::NoteLinked`, typed **records** (`Vec<Noted>`: `Object`, `Player`, `Number`, `Turn`, `Name`,
  `Counters`) under a `LinkKey`: `Ability(source, link)` (an object's linked abilities, CR 607.1; carried with
  the notes as an object enters, `carry`) or `Rule(name)` (the memory of a rule implemented in code). API:
  `records`, `push`, `insert` (dedup), `retain`, `contains`, `all_records`; `followed(g, id)` finds the
  permanent a noted spell became as it resolved (CR 400.7a-d), the only zone change after which a noted
  object is still found (review: it also followed any move to a public zone, which CR 400.7j allows only to
  the effect that made the move; that branch had no user and was removed). `CardState` and `Game::cards` are deleted; every former user is migrated (Ertai's Meddling,
  Fatespinner, Illusionary Mask, Takklemaggot, Tawnos's Coffin, `kw/game_rules_4.rs`; Arboria, Camouflage,
  Peace Talks, Raging River, Season of the Witch and Vodalian War Machine were compiled upstream meanwhile).
  Compiled referents reading it: `Sel::NotedCard` ("the card with the noted name", rule `NOTED_CARDS`), the
  custom filter `kw/counters_with_source.rs` (counters a source's abilities put/removed), the custom filter
  `until::RETURNED_BY_UNTIL` (cards an "until" effect returned).
- **"This way" returns** (Lagrella): `until::check_untils` records each exiled card it returns
  (`[card in exile, until id, until source]`); the delayed trigger requires `Filter::Custom(RETURNED_BY_UNTIL)`
  on the trigger's LKI. Register `delayed-this-way-triggers-once` updated (gap closed).
- **"For the rest of the game"** delayed triggers: `TriggerCond::ForRestOfGame(inner)` in an
  `Effect::DelayedTrigger`; `resolve.rs` unwraps it and sets `DelayedTrigger::for_rest_of_game` (no change in
  `triggers.rs`).
- **Lingering static effects** (Titania's Song): `StaticAbility::lingers: Option<Duration>`; the rule is
  `kw/lingering_statics.rs` (the hand-written rule generalized; register
  `static-effect-continuing-after-its-source-leaves-keeps-its-objects`, provisional, kept). The pattern
  takes only an unconditional static ability of a permanent (review: the rule doesn't check a condition after
  the source leaves).
- **Tokens with abilities of the cards a cost exiled** (The Book of Vile Darkness): the token spec carries a
  static `AddAbilitiesOf` from the resolving effect's variables, which `tokens::token_characteristics_in`
  replaces with those abilities as the token is created (copiable values, CR 111.3; the Book's 2021-07-23
  rulings). "The exiled cards" includes the source when "Exile ~" is part of the cost (`COST_MOVED_SELF` in
  exile), as the hand-written version did (its test counts the Book's own trigger): register
  `cost-exiled-cards-include-the-source` (provisional, added by the review: the release notes' list of what
  Vecna gains leaves the Book's own ability out).
- **Duplicant**: "the last creature card exiled with it" is `Sel::Last` over `Sel::Linked`, which now lists the
  linked cards in timestamp order (`eval.rs`; CR 613.7d, 712.21b: the cards of a melded permanent exiled in the
  order its controller chose; `tests/cr/r712_examples.rs`). Settled by Duplicant's ruling (2020-08-07): "Duplicant
  looks at the information of the one with the latest timestamp" (cited there). The pattern takes "~ has the
  [power/toughness/creature types] of the last [card] exiled with it" only under "As long as a card exiled with ~
  is a [same card]": without one, power and toughness would be set from no card (0/0).
- **Curse of Leeches**: "attach it to a player" is `Effect::Attach { to: Sel::Players(EachPlayer) }`;
  `attach::choose_recipient` asks the controller only when more than one player is legal (register
  `attach-as-it-transforms-to-a-legal-player`, code reference updated).

## Left for compile-manual-triggers-memory-3

Four cards stay hand-written (Dec 3); their records are in the linked-object store now.

| Card | What's missing |
|---|---|
| Tawnos's Coffin | "Note the number and kind of counters that were on that creature" as an instruction noting `Noted::Counters` for the ability's link (the card file already records them in the store); a `Destination` whose counters come from a note ("tapped with the noted number and kind of counters on it"); "If you do, return the other exiled cards to the battlefield under their owner's control attached to that permanent" (a return of several linked exiled cards attached to the returned permanent, those that can't legally enchant it staying exiled, CR 303.4f) |
| Takklemaggot | unchanged from the previous item's table: a return with a choice by another player ("that creature's controller chooses a creature that ~ could enchant"), a return as a non-Aura enchantment (type change on entry) and a granted trigger aimed at a noted player (the player is now a store record, rule `PLAYERS`) |
| Ertai's Meddling | unchanged: exiling a spell "with X delay counters on it" and putting the card onto the stack "as a copy of the original spell" (its choices, CR 707.10) from a per-card delayed trigger; its records (exiled card, player, original spell, spliced cards) are typed store records |
| Illusionary Mask | unchanged (see compile-manual-casting-costs "Left manual"): a replacement of tapping/dealing/being dealt/assigning damage by a face-down object; the link from that replacement to "the creature that spell becomes" (now a store record followed with `linked_notes::followed`, CR 400.7a-d); the choice of a creature card "whose mana cost could be paid by some amount of, or all of, the mana you spent on {X}" and casting it face down from an ability's resolution |

## Review (Dec 3)

Fixed by the review:

- `linked_notes::followed` followed a noted object into any public zone it moved to; CR 400.7j
  lets only the effect that moved it find it there. It now follows only a noted spell to the
  permanent it became (CR 400.7a-d), the one case Illusionary Mask uses. Latent (no other user).
- Grammar refusing what the engine doesn't do: the lingering-static rider on a conditional (or
  characteristic-defining, cast-time, off-battlefield) static ability (the rule doesn't check a
  condition once the source has left); "~ has the [characteristics] of the last [card] exiled
  with it" without "As long as a card exiled with ~ is a [same card]" (power and toughness from
  no card: 0/0). The cost "Exile ~ and [plural noun] named A and B" keeps the names as printed
  and takes only names (capitalized), as the other "named" costs do.
- Register: `cost-exiled-cards-include-the-source` (new, provisional): Vecna gets the Book's own
  end-step ability (the Oracle text's "the exiled cards"; the release notes' list names only the
  Eye's and the Hand's), and the cost exiles one artifact of each name. Duplicant's "last" is the
  latest timestamp by its own ruling (2020-08-07), now cited where a test exiles a melded
  permanent (`r712_examples.rs`) and with Panharmonicon's linked-instances ruling in
  `m_duplicant.rs`. `player-chosen-before-targets` now states the generalized default;
  `static-effect-continuing-after-its-source-leaves-keeps-its-objects` its wider scope;
  `attach-as-it-transforms-to-a-legal-player` its one-player case.
- Tests: the grammar tests (`g5_memory_grammar.rs`) play their wordings out on custom cards
  (power and toughness without creature types, a sacrifice cost of named creatures, a token with
  the triggered abilities of a source and two named artifacts, an anthem that lingers, ice
  counters removed for the rest of the game); Curse of Leeches with three players is offered
  exactly the players it can enchant (the implementer's changed assertion no longer saw the
  prompt); Vecna makes the Book's Zombie, and a token copy of Vecna has the gained abilities;
  Lodestone's default test plays the default out and cites what it exercises; Magar's new test
  cited 607.2e (abilities printed on one object), now 707.14 alone.

Not changed (checked): `kw/counters_with_source.rs` records every counter a resolving ability
puts or removes, whatever its source (only the filter reads them; per game, never cleared).

# compile-manual-triggers-memory: compile the 37 hand-written G5 cards (triggers, history values, linked memory)

Written Dec 3, 2026 from `docs/agents/compile-manual-plan.md` (section 5, item 5; section 3 row G5; section 4 hook
inventory, rows `on_event`, `static_state_checks`, `card_revealed`/`after_draw`, `choose_with_targets`; section 6 card
table). Wave 2, in parallel with `compile-manual-casting-costs` and `compile-manual-combat`: all three may add
`GameRule` variants and AST nodes, so pull often and merge carefully in `ability.rs`, `game_rules.rs`, `eval.rs`,
`triggers.rs` and the pattern files. Sized L (the plan says 4–5 sessions): land what is done with its tests and list
the rest for a `compile-manual-triggers-memory-2` item at the end of this file.

## SCOPE

The 37 G5 cards (file in `crates/mtg-engine/src/cards/`; exact blocks in plan section 6 and
`cargo run --release -q -p mtg-tools -- unsupported --card "Name" --raw`):

Ertai's Meddling, Tyvar the Bellicose, Psychic Battle, Lagrella the Magpie, Dimensional Breach, The Temporal Anchor,
Skophos Maze-Warden, Booby Trap, Bomb Squad, Market Gnome, Kodama of the East Tree, Cyclopean Tomb, Duplicant,
Jandor's Ring, Suffocation, Minamo's Meddling, Musician, Soul Sculptor, Titania's Song, Oubliette, Undiscovered
Paradise, Bewitching Leechcraft, The Celestial Toymaker, Hedron Alignment, Equinox, Inferno of the Star Mounts,
Takklemaggot, Shambling Swarm, Tawnos's Coffin, Homura Human Ascendant, Curse of Leeches, Herald of Leshrac, Lodestone
Bauble, Goblin Welder, Magar of the Magic Strings, The Book of Vile Darkness, Mana Web.

Plus: Grip of Chaos (compiled by `compile-manual-grammar`) doesn't see copies of activated or triggered abilities put
onto the stack: `copy.rs` emits `SpellCopied` for spells only, no event marks an ability copy. Fix it with the "put
onto the stack" trigger work (an event for an ability, original or copy, being put onto the stack), with a test.

## GOAL (constructs, from the plan row)

1. **New `TriggerCond`s**: put onto the stack / targets chosen (Psychic Battle, Grip of Chaos copies); a mana ability
   resolved, with the amount produced (Tyvar); scry-bottom count (The Temporal Anchor); becomes the target of an
   ability of a land with a given name (Skophos Maze-Warden); an exiled card enters under your control "this way"
   (Lagrella); exiled while its controller activates a craft ability (Market Gnome); a state trigger per creature with
   N or more counters (Bomb Squad, CR 603.8; `TriggerCond::State` exists); the chosen player draws a card with the
   chosen name (Booby Trap); "when its power becomes 20 this way" (Inferno of the Star Mounts).
2. **History `Value`s/`Filter`s** in `eval.rs` backed by recorded game history (not per-card trackers): "the last card
   you drew this turn" (Jandor's Ring), "the last red instant or sorcery spell that dealt damage to you this turn"
   (Suffocation), "the last creature card exiled with ~" (Duplicant), "spells or abilities that caused players to
   guess or group into piles this turn" (The Celestial Toymaker), "cards spliced onto that spell" (Minamo's
   Meddling), "lands that could produce any type of mana that land could produce" (Mana Web).
3. **A general linked-object store** on the ability/effect, replacing `CardState` (`cards/mod.rs`) and the card
   trackers' `on_event` hooks (extend `NoteLinked`/`Effect::Note`), with `Sel` referents: "lands a mire counter was
   put onto with ~ (and not yet removed with ~)" (Cyclopean Tomb), "permanents put onto the battlefield with this
   ability" (Kodama), counters distributed per creature (Shambling Swarm), noted counters / noted name (Tawnos's
   Coffin, Magar), "cards exiled with ~ this way" (Dimensional Breach, Lagrella, Tawnos's Coffin), lands gained via
   cumulative upkeep (Herald of Leshrac), exiled cards' triggered abilities (The Book of Vile Darkness).
4. **Durations / zone-change riders**: "until a player casts a creature spell" (Soul Sculptor); "if ~ leaves the
   battlefield, this effect continues until end of turn" (Titania's Song; provisional register entry
   `static-effect-continuing-after-its-source-leaves-keeps-its-objects` exists); phase in tapped (Oubliette); return
   as you untap during your next untap step (Undiscovered Paradise); return flipped (Homura); return as a non-Aura
   aimed at a player (Takklemaggot); attach to a player as it transforms (Curse of Leeches).
5. **Conditions**: "if it doesn't have <quoted ability>" (Musician); "counter target spell if it would destroy a land
   you control" (Equinox); untap replacement that untaps only if a counter was removed (Bewitching Leechcraft); own a
   card named ~ in each of four zones (Hedron Alignment); delayed recast as a copy of the original spell (Ertai's
   Meddling); simultaneous sacrifice-and-return (Goblin Welder); a player chosen with the targets (Lodestone Bauble:
   `choose_with_targets` hook is general, the card impl becomes a pattern).

Build on wave 1's `StaticEffect::Rule(GameRule)` (its doc comment in `ability.rs` has a recipe for wave 2) rather than
adding card-specific hooks. A construct two or more cards share must be compiled; one-offs are compiled too, as
grammar (CLAUDE.md "Compile first"). Generalise each phrase over its natural parameters, but the parser must not
accept wordings the engine doesn't implement faithfully.

## PER-CARD RECIPE (plan "Waves" paragraph)

Probe each text first (`mtg-tools unsupported --card "Name" --raw`: the compiler may already take parts). Compile
it, delete the card file, keep and strengthen `tests/cards/m_<card>.rs` (keep their assertions unless they were
wrong, and list every assertion changed and why), `mtg-tools manual-check` reports nothing, the round trip renders it
(no longer "manual"), then an incremental every-card refresh for the compiled cards (CLAUDE.md "Incremental
refresh", names file = the compiled cards) and `verified --write` merges their tiers. Add grammar unit tests for
new patterns on neutral wordings.

If a card can't be compiled faithfully this session, leave it manual and list it under "Left for -2" below with
the reason.

## SHARED-FILE RULES

- A mutation run is working on `triggers.rs` (half 2): don't delete or move code in `triggers.rs` beyond what the
  cards need, and list every change made there in the report.
- Another mutation run samples `sba.rs`.
- Pull `origin/claude/mtg-rules-engine-lkr27h` before large core edits and before landing.

## RULES NOTES

CR 603 (triggered abilities; 603.8 state triggers; 603.10 look-back; 603.7 delayed), 601.2c (choosing targets),
115.7 (changing targets), 605 (mana abilities), 701.22 (scry), 702.47 (splice), 702.24 (cumulative upkeep),
702.167 (craft), 610.3 (effects until), 611.2 (continuous effects from resolving / statics), 702.26 (phasing),
710 (flip), 303.4 (Auras attached to players), 707.10 (copies of spells), 708 (face down), 122 (counters),
406 / 607 (linked abilities, "exiled with"), 700.3 (piles). Read the actual text (`grep -n "^603.8" data/comprehensive-rules.txt`).

Judgment calls go in the register (`docs/interpretations/`), cited with `interp!`; regenerate with
`mtg-tools interpretations --write`. Before calling anything provisional because no ruling covers it, check every
ruling of the cards involved, of every date, in `data/rulings.jsonl.gz`.

## DONE

Every G5 card compiled with faithful tested behaviour (or listed below with reasons), Grip of Chaos sees ability
copies, `manual-check` clean, `cargo test --workspace` green, round trip renders them, tiers refreshed, yield row
written.

## Left for compile-manual-triggers-memory-2

(filled in by the session that lands this item)

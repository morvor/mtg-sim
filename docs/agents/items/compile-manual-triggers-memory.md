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

## Done in this item (Dec 3)

28 of the 37 cards compiled (their `src/cards/` files deleted, `tests/cards/m_<card>.rs` kept and
strengthened), and Grip of Chaos sees copies of abilities (`copy.rs` reports `ABILITY_COPIED`):
Jandor's Ring, Suffocation (`Sel::Last` over this turn's events, `history_last.rs`), The Celestial
Toymaker (`history_piles_guesses.rs`), The Temporal Anchor (`scry_bottom.rs`), Tyvar the Bellicose
(`TriggerCond::ManaAbilityResolves`), Inferno of the Star Mounts (`power_becomes_this_way.rs`),
Kodama of the East Tree (`with_this_ability.rs`: the ability's own link, `Effect::NoteLinked`),
Market Gnome (`while_activating_craft.rs`), Mana Web (`Filter::CouldProduceManaTypeOf`), Hedron
Alignment (`own_named_in_zones.rs`), Musician (`Filter::HasAbilityText`), Soul Sculptor
(`Duration::UntilSpellCast`, `kw/until_spell_cast.rs`), Homura (`Destination::flipped`), Oubliette
(`Effect::PhaseOutUntil` `tapped`), Bewitching Leechcraft (`untap_instead_if_you_do.rs`), Booby Trap
(`GameRule::RevealsDrawnCards`, `chosen_player_draws.rs`), Bomb Squad (`TriggerCond::StateOf`),
Skophos Maze-Warden (`target_of_ability_of.rs`), Psychic Battle (`put_onto_stack.rs`
`TARGETS_CHOSEN`, `change_chosen_targets.rs`; target changes by effects report `TARGETS_CHANGED`),
Minamo's Meddling (`Sel::SplicedOnto`), Shambling Swarm (Bounty of the Hunt's followup at the end
step), Lagrella (`enters_this_way.rs`), Undiscovered Paradise (`NextTurnPart::UntapStep`), Lodestone
Bauble (`player_chosen_with_targets.rs`), Goblin Welder (`swap_artifact_with_card.rs`), Herald of
Leshrac (`gain_control_of_one.rs`, a scaled cumulative upkeep action cost), Dimensional Breach
(`remain_exiled_upkeeps.rs`), Equinox (`counter_if_it_would_destroy.rs`). Renderer support is in
`oracle/render/triggers_memory.rs` and next to the constructs; neutral-wording tests in
`tests/cr/r603_triggers_memory_grammar.rs`.

## Left for compile-manual-triggers-memory-2

Nine cards stay hand-written. `CardState` (`cards/mod.rs`) stays too: Cyclopean Tomb, Ertai's
Meddling and Magar here, and thirteen cards of other groups (Arboria, Camouflage, Fatespinner, Firestorm
Phoenix, Ice Cauldron, Illusionary Mask, Irencrag Feat, Mana Maze, Peace Talks, Piracy, Raging River,
Season of the Witch, Vodalian War Machine) still use it.

| Card | What's missing |
|---|---|
| Ertai's Meddling | exiling a spell "with X delay counters on it" and, at each of that player's upkeeps, removing one and putting the card onto the stack "as a copy of the original spell" (the original's choices kept with the exiled card, CR 707.10): a per-card delayed trigger and a recast-as-copy instruction |
| Cyclopean Tomb | "a land that a mire counter was put onto with ~ but that a mire counter has not been removed from with ~", read after the Tomb has died, by a delayed triggered ability for the rest of the game: counters put and removed by the Tomb's abilities (across its zone change) as linked memory; the first ability (compiled) would have to note the lands |
| Duplicant | the imprint exile isn't linked to "a card exiled with this creature" (the condition doesn't parse), and "the power, toughness, and creature types of the last creature card exiled with it" needs `Sel::Last` over the linked cards in exile order, `SetPT` from it and a layer-4 "creature types of [object]" modification (no AST node yet) |
| Titania's Song | "Each noncreature artifact loses all abilities and becomes an artifact creature with power and toughness each equal to its mana value" doesn't parse as one static ability, and "If ~ leaves the battlefield, this effect continues until end of turn" needs a rider turning a static ability's effect into a resolved effect for the objects it affected as its source leaves (register entry `static-effect-continuing-after-its-source-leaves-keeps-its-objects`, provisional) |
| Takklemaggot | "that creature's controller chooses a creature that ~ could enchant ... return ~ attached to that creature ... If they don't, return ~ as a non-Aura enchantment. It loses \"enchant creature\" and gains \"At the beginning of that player's upkeep, ...\"": a return with a choice by another player, a return as a non-Aura (type change on entry) and a granted trigger aimed at a noted player |
| Tawnos's Coffin | "Note the number and kind of counters that were on that creature" and returning it tapped with them, then its exiled Auras attached to it, when ~ leaves the battlefield or becomes untapped: noted counters, a linked return of several exiled cards with attachments |
| Curse of Leeches // Leeching Lurker | "As ~ transforms into ~, attach it to a player": a choice made as a permanent transforms into an Aura (an as-transforms replacement attaching to a player, CR 303.4, 712) |
| Magar of the Magic Strings | a face-down permanent made from a graveyard card whose name is noted, with granted abilities ("create a copy of the card with the noted name", "If ~ would leave the battlefield, exile it instead"): a noted-name store and face-down characteristics with abilities (CR 708) |
| The Book of Vile Darkness | a token "with indestructible and all triggered abilities of the exiled cards", the cards exiled by the activation's cost: the cost's exiled cards linked to the ability and a token definition gaining abilities of objects |

Gaps in the compiled cards, found by the review (Dec 3):

- **Lagrella, the Magpie**: "When an exiled card enters under your control this way" triggers for any of
  the cards its first sentence exiled entering the battlefield from exile under your control. Its ruling
  limits "this way" to the cards returning because Lagrella left; the engine can't tell the "until" return
  (`until.rs`, `MoveCause::Return`, no source on the event) from another effect putting one of those cards
  onto the battlefield from exile (an effect putting another player's exiled card onto the battlefield
  under your control, like Oblivion Sower's). Fix: mark the moves of `check_untils`' returns with the
  "until" effect's id (or source) and qualify the delayed trigger with it. Register
  `delayed-this-way-triggers-once` (provisional) names the gap.
- **The Celestial Toymaker**, **Herald of Leshrac**: compiled, not round-trip, for their other abilities'
  renders: "Exile any number of them in a face-down pile and the rest in a face-up pile" renders as
  "separate it into two piles ..." (piles renderer); "each player gains control of each land they own
  that you control" renders the filter order "each land you control [that player] owns".
- **Suffocation**: round-trip, not verified: the every-card sweep never casts it (it needs damage dealt to
  its caster by a red instant or sorcery spell that turn).
- **Lodestone Bauble**: the default answer for the player chosen with the targets
  (`player_chosen_with_targets.rs`) prefers the player with the most basic land cards in their graveyard,
  Lodestone Bauble's own filter; a second card with "target [cards] from a player's graveyard ... That
  player" would need the default to count the cards its targets' filter allows.
- **Psychic Battle**: "Changing targets this way doesn't trigger abilities of permanents named ~" is
  compiled as its own target changes reporting no "targets chosen" event at all; the two readings differ
  only for a permanent not named Psychic Battle that triggers on a player choosing targets, of which there
  is none (register `choosing-targets-includes-changing-them`).


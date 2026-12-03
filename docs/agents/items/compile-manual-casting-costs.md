# compile-manual-casting-costs: compile the 20 hand-written casting / playing / paying cards (G3)

Written Dec 2, 2026 from `docs/agents/compile-manual-plan.md` (section 5, item 3; section 3 row G3; section 2
data check; section 4 hook inventory; section 6 card table). Wave 2, in parallel with `compile-manual-combat` and
`compile-manual-triggers-memory` (both may add `GameRule` variants and patterns too: pull often and merge carefully in
`ability.rs`, `game_rules.rs` and the pattern files). Builds on wave 1's `StaticEffect::Rule(GameRule)` (read its doc
comment in `ability.rs`, the "how to add a variant" recipe there, and `docs/agents/items/compile-manual-rule-statics.md`)
rather than adding card-specific hooks. Size L, **strong rules judgment** (CR 118, 601.2f, 609.4, 614).

## SCOPE

The 20 G3 cards (file in `crates/mtg-engine/src/cards/`; exact hand-written block in plan section 6 and
`mtg-tools unsupported --card "Name" --raw`):

| Card | File | Block | Today's reason |
|---|---|---|---|
| Abandoned Sarcophagus | abandoned_sarcophagus.rs | If a card that has a cycling ability would be put into your graveyard from anywhere and it wasn't cycled, exile it instead. | exiles cards with cycling unless they were cycled (needs the discard's cause): only this card |
| Damping Engine | damping_engine.rs | A player who controls more permanents than each other player can't play lands or cast artifact, creature, or enchantment spells. That player may sacrifice a permanent of their choice for that player to ignore this effect until end of turn. | the player with the most permanents can't play lands or cast permanent spells unless they sacrifice: unique |
| Don't Blink | dont_blink.rs | Until end of turn, if one or more creatures would enter from exile or after being cast from exile, their owners shuffle them into their libraries instead. | creatures entering from exile or after being cast from exile are shuffled into their owners' libraries: only this card |
| Firestorm Phoenix | firestorm_phoenix.rs | If ~ would die, return it to its owner's hand instead. Until that player's next turn, that player plays with that card revealed in their hand and can't play it. | tracks the one card it returned to hand: revealed and unplayable until its owner's next turn |
| Gale, Waterdeep Prodigy | gale_waterdeep_prodigy.rs | Whenever you cast an instant or sorcery spell from your hand, you may cast up to one target card of the other type from your graveyard. If a spell cast from your graveyard this way would be put into your graveyard, exile it instead. | "a card of the other type" (instant or sorcery, relative to the spell that triggered it): only this card |
| Haakon, Stromgald Scourge | haakon_stromgald_scourge.rs | You may cast ~ from your graveyard, but not from anywhere else. | may be cast from your graveyard and from no other zone: only this card |
| Heirloom Epic | heirloom_epic.rs | {4}, {T}: Draw a card. For each mana in this ability's activation cost, you may tap an untapped creature you control rather than pay that mana. Activate only as a sorcery. | creatures tapped rather than paying mana in an ability's activation cost: only this card |
| Ice Cauldron | ice_cauldron.rs | {T}, Remove a charge counter from ~: Add ~'s last noted type and amount of mana. Spend this mana only to cast the last card exiled with ~. | mana spendable only on the last card its source exiled: no other card restricts mana to one exiled card |
| Illusionary Mask | illusionary_mask.rs | {X}: You may choose a creature card in your hand whose mana cost could be paid by some amount of, or all of, the mana you spent on {X}. If you do, you may cast that card face down as a 2/2 creature spell without paying its mana cost. If the creature that spell becomes as it resolves has not been turned face up and would assign or deal damage, be dealt damage, or become tapped, instead it's turned face up and assigns or deals damage, is dealt damage, or becomes tapped. Activate only as a sorcery. | casts a creature card face down from an ability, chosen by the mana spent on {X}, and turns it face up by replacement: only this card |
| Irencrag Feat | irencrag_feat.rs | Add seven {R}. You can cast only one more spell this turn. | "you can cast only one more spell this turn": a limit counted from when it resolves; only this card |
| Mana Maze | mana_maze.rs | Players can't cast spells that share a color with the spell most recently cast this turn. | can't cast spells sharing a color with the spell most recently cast this turn: unique |
| North Star | north_star.rs | {4}, {T}: For one spell this turn, you may spend mana as though it were mana of any type to pay that spell's mana cost. | a use-once permission to spend mana as though any type for one spell of its controller's choice this turn: the only such card |
| Opposition Agent | opposition_agent.rs | While an opponent is searching their library, they exile each card they find. You may play those cards for as long as they remain exiled, and you may spend mana as though it were mana of any color to cast them. | opponents exile the cards they find while searching and you may play them: unique search replacement |
| Panglacial Wurm | panglacial_wurm.rs | While you're searching your library, you may cast ~ from your library. | may be cast from your library in the middle of a search: only this card |
| Piracy | piracy.rs | Until end of turn, you may tap lands you don't control for mana. Spend this mana only to cast spells. | tapping other players' lands for mana: only this card |
| Temporal Aperture | temporal_aperture.rs | {5}, {T}: Shuffle your library, then reveal the top card. Until end of turn, for as long as that card remains on top of your library, play with the top card of your library revealed and you may play that card without paying its mana cost. | a free-play permission for the revealed card for as long as it stays on top this turn: only this card |
| The Face of Boe | the_face_of_boe.rs | {T}: You may cast a spell with suspend from your hand. If you do, pay its suspend cost rather than its mana cost. Activate only as a sorcery. | casts a spell with suspend from hand for its suspend cost: only this card |
| Trinisphere | trinisphere.rs | As long as ~ is untapped, each spell that would cost less than three mana to cast costs three mana to cast. | a minimum total cost of three mana for every spell (CR 601.2f, after reductions): unique cost rule |
| Triple Triad | triple_triad.rs | At the beginning of your upkeep, each player exiles the top card of their library. Until end of turn, you may play the card you own exiled this way and each other card exiled this way with lesser mana value than it without paying their mana costs. | free plays of your exiled card and the others with lesser mana value: only this card |
| Unbound Flourishing | unbound_flourishing.rs | Whenever you cast a permanent spell with a mana cost that contains {X}, double the value of X. | doubles the value of X of a spell on the stack: the only legal card that changes a spell's X. Judge audit 2: no ruling and the CR is silent on whether the doubled X counts in the spell's mana value on the stack; provisional register entry `changed-x-on-the-stack-counts-in-mana-value` |

## CONSTRUCTS (plan row; use what fits, generalise over natural parameters)

- `CostModifier::Floor` — a minimum total cost applied after reductions (CR 601.2f): Trinisphere ("as long as ~ is
  untapped" is a `Condition`).
- `Cost::PayOtherwise` — "for each mana in this ability's activation cost, you may tap an untapped creature you
  control rather than pay that mana" (Heirloom Epic). The data check (plan section 2) shows the spell form is shared
  by Ramosian Rally, Angelic Favor, Orim's Cure, Lashknife, Sivvi's Valor: reuse / extend the existing pay-otherwise
  term for spells to activation costs rather than a parallel one.
- `Restriction::CantCast` / `CantPlayLands` with new predicates, replacing the `cast_prohibited` /
  `land_play_prohibited` card impls: most-recent-spell colour (Mana Maze), "only one more spell this turn" counted
  from resolution (Irencrag Feat), most-permanents player + a special action to ignore it until end of turn
  (Damping Engine; CR 116), cast only from graveyard (Haakon), revealed-and-unplayable card (Firestorm Phoenix).
- Cast-from-zone grants (`CastGrant` / `PlayPermission` terms; `GrantPlayPermission`, `WithPlayTerms` exist):
  from library during a search (Panglacial Wurm), from graveyard of "the other type" (Gale), suspend cost from hand
  (The Face of Boe), face down as a 2/2 from an ability with the turn-up replacement (Illusionary Mask; `facedown.rs`).
- Play permissions with scope: one spell of the controller's choice, spend as any type (North Star;
  `Effect::SpendAnyTypeMana` exists, Outrageous Robbery shares the phrase); while it stays on top (Temporal
  Aperture); lesser mana value than a linked card (Triple Triad); mana spendable only on a linked exiled card
  (Ice Cauldron); tapping lands you don't control + spend restriction (Piracy).
- Replacements: search-found cards exiled + play permission (Opposition Agent; `ReplacementEvent::Search`);
  zone change with cause filters: "wasn't cycled" (discard cause, Abandoned Sarcophagus), "enter from exile or after
  being cast from exile" (Don't Blink).
- Double X of a spell on the stack (Unbound Flourishing; existing provisional register entry
  `changed-x-on-the-stack-counts-in-mana-value`).

Hooks to retire where only these cards use them (plan section 4): `cast_prohibited`, `land_play_prohibited` (check
`aftermath` and other non-card implementors first), `global_spell_cost`, `activation_payable_otherwise` /
`pay_activation_otherwise`, `may_activate_others_mana_ability`, `added_mana_restriction` (check `player_control`),
and any `card:<Name>:...` custom names these files register. A hook another non-card module implements stays as
the engine-side entry.

## PER-CARD RECIPE (plan "Waves" paragraph)

Probe each text first (`cargo run --release -q -p mtg-tools -- unsupported --card "Name" --raw`): the compiler may
already take parts. Compile it (one-offs included, as grammar: CLAUDE.md "Compile first"), delete the card file,
keep the `tests/cards/m_<card>.rs` test (keep their assertions unless they were wrong, and list every assertion you
change and why; strengthen where the compiled form adds behaviour), `mtg-tools manual-check` reports nothing, the
round trip renders it, then an incremental every-card refresh for the compiled cards (CLAUDE.md "Incremental
refresh", names file = the compiled cards) and `verified --write` merges their tiers. Add grammar unit tests for the
new patterns on neutral wordings. The parser must not accept wordings the engine doesn't implement faithfully.

If a card genuinely can't be compiled faithfully in this item, leave it manual with the reason in the report (and
in this file's "Left manual" section) so a later session can take it.

## RULES NOTES

CR 601.2f (cost determination, minimums after reductions), 118 (costs; 118.9 alternative costs), 116 (special
actions), 609.4 (as-though effects; spend mana as though any type), 614 (replacements; 614.1c/d entering), 701.23
(search), 702.29 (cycling), 702.62 (suspend), 708 (face-down), 107.3 (X), 202.3 (mana value on the stack),
305 (land play), 400.7. Read the actual text (`grep -n "^601.2f" data/comprehensive-rules.txt`).

Judgment calls go in the interpretation register (`docs/interpretations/`), cited with `interp!`, even one that only
extends an existing behaviour by analogy; regenerate with `mtg-tools interpretations --write` (also writes
docs/DECISIONS.md). Before calling anything provisional because no ruling covers it, check EVERY ruling of the cards
involved, of every date, in `data/rulings.jsonl.gz`. Standing policies (user): "an opponent chooses" means the
controller picks the opponent unless text/ruling/CR says otherwise; rulings that predate battles give way to the
CR; pre-Dominaria "a player" rulings are outdated in that part; a ruling contradicting Oracle text with no dated
change gives way to the Oracle text.

## FILES THIS ITEM OWNS

`casting.rs`, `spell_costs.rs`, `cost_rules.rs`, `next_spell.rs`, `mana.rs`, `mana_abilities.rs`, `search_rules.rs`,
`facedown.rs`, new `oracle/patterns/cast_*.rs` (and additions to `game_rules*.rs` patterns), the 20 files in
`src/cards/` (deleted) and their `tests/cards/m_*.rs`.

## DONE

All 20 compile with faithful tested behaviour (or are listed with reasons), `manual-check` clean,
`cargo test --workspace` green, round trip renders them, tiers refreshed, yield row written.

## Left manual

- **Illusionary Mask** (`src/cards/illusionary_mask.rs`, Dec 3): compiling it needs three constructs
  beyond this item's other ones, none of which another card shares yet: (1) a replacement of an
  object's tapping, dealing damage, being dealt damage and assigning combat damage ("would assign or
  deal damage, be dealt damage, or become tapped, instead it's turned face up and ...", today the
  `before_tap` / `before_damage` / `before_combat_damage_assignment` hooks only this card implements;
  the plan's `ReplacementEvent::Action` on face-down objects); (2) a link from that replacement to "the
  creature that spell becomes as it resolves" that follows the spell across its zone change (CR 400.7)
  and survives the Mask leaving (rulings), today the card's `CardState` rows; (3) the choice of a creature
  card "whose mana cost could be paid by some amount of, or all of, the mana you spent on {X}" (amount and
  types, ruling) and casting it face down as a 2/2 from an ability's resolution without a keyword. A
  later item (G5's linked-object store, or a follow-up to this one) should take it.

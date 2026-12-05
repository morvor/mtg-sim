# compile-manual-procedures: compile the 26 hand-written procedure, copy and game-state cards (G6 + G7 + G8)

Written Dec 3, 2026 from `docs/agents/compile-manual-plan.md` (section 5, item 6; section 3 rows G6, G7, G8; section 4
hook inventory; section 6 card table). Wave 3. Builds on waves 1 and 2: `StaticEffect::Rule(GameRule)` /
`Effect::CreateRule` and the recipe in `GameRule`'s doc comment (`ability.rs`); the combat, cast-rules and
triggers-memory constructs; `docs/agents/items/compile-manual-*.md` (read their REMAINING sections). Runs in parallel
with `compile-manual-triggers-memory-2` (a linked-object store replacing `CardState`: pull often, merge carefully in
`ability.rs`, `game_rules.rs`, `cards/mod.rs` and the pattern files), and with mutation runs on `triggers.rs` (half 2:
touch `triggers.rs` only as far as these cards need, and record what changed) and `eval.rs`. Plan size: L (about 3
sessions; may split into 6a procedures / 6b copies + game state). Judgment: routine for most; **strong** for Warp World,
Time Vault, Aeon Engine, Fatespinner.

## SCOPE

The 26 cards (file in `crates/mtg-engine/src/cards/`), with the hand-written block (plan section 6) and why it was
manual:

| Card | File | Group | Block | Why manual |
|---|---|---|---|---|
| Aeon Engine | aeon_engine.rs | G8 | {T}, Exile ~: Reverse the game's turn order. | reverses the game's turn order: the only legal card that does |
| Celestial Convergence | celestial_convergence.rs | G8 | At the beginning of your upkeep, remove an omen counter from ~. If there are no omen counters on ~, the player with the highest life total wins the game. If two or more players are tied for highest life total, the game is a draw. | the player with the highest life total wins (a draw on a tie): unique |
| Ezuri's Predation | ezuris_predation.rs | G6 | For each creature your opponents control, create a 4/4 green Phyrexian Beast creature token. Each of those tokens fights a different one of those creatures. | each created token fights a different one of the creatures counted: only this card |
| Fatespinner | fatespinner.rs | G8 | At the beginning of each opponent's upkeep, that player chooses draw step, main phase, or combat phase. The player skips each instance of the chosen step or phase this turn. | an opponent chooses a step or phase to skip each instance of this turn: unique |
| Flaming Gambit | flaming_gambit.rs | G6 | ~ deals X damage to target player or planeswalker. That player or that planeswalker's controller may choose a creature they control and have ~ deal that damage to it instead. | the damaged player may have the damage dealt to a creature they control instead: only this card |
| Game of Chaos | game_of_chaos.rs | G6 | Flip a coin. If you win the flip, you gain 1 life and target opponent loses 1 life, and you decide whether to flip again. If you lose the flip, you lose 1 life and that opponent gains 1 life, and that player decides whether to flip again. Double the life stakes with each flip. | repeated coin flips with doubling life stakes, the winner deciding whether to go on: only this card |
| Gluntch, the Bestower | gluntch_the_bestower.rs | G6 | At the beginning of your end step, choose a player. They put two +1/+1 counters on a creature they control. Choose a second player to draw a card. Then choose a third player to create two Treasure tokens. | three successive choices of different players for three different effects: only this card |
| Memories Returning | memories_returning.rs | G6 | Reveal the top five cards of your library. Put one of them into your hand. Then choose an opponent. They put one on the bottom of your library. Then you put one into your hand. Then they put one on the bottom of your library. Put the other into your hand. | alternating picks from the revealed cards between you and a chosen opponent: only this card |
| Niv-Mizzet Reborn | niv_mizzet_reborn.rs | G6 | When ~ enters, reveal the top ten cards of your library. For each color pair, choose a card that's exactly those colors from among them. Put the chosen cards into your hand and the rest on the bottom of your library in a random order. | a card of each two-color pair from the revealed cards: only this card |
| Noxious Vapors | noxious_vapors.rs | G6 | Each player reveals their hand, chooses one card of each color from it, then discards all other nonland cards. | each player keeps one card of each color and discards the other nonland cards: unique |
| Raiding Party | raiding_party.rs | G6 | Sacrifice an Orc: Each player may tap any number of untapped white creatures they control. For each creature tapped this way, that player chooses up to two Plains. Then destroy all Plains that weren't chosen this way by any player. | players tap white creatures to save up to two Plains each; the rest are destroyed: only this card |
| Retether | retether.rs | G6 | Return each Aura card from your graveyard to the battlefield. Only creatures can be enchanted this way. | returns Auras only onto creatures; an Aura that can't enchant one stays (CR 303.4f-g): only this card |
| Sands of Time | sands_of_time.rs | G6 | At the beginning of each player's upkeep, that player simultaneously untaps each tapped artifact, creature, and land they control and taps each untapped artifact, creature, and land they control. | simultaneously untaps the tapped and taps the untapped permanents: unique |
| Soulfire Eruption | soulfire_eruption.rs | G6 | Choose any number of target creatures, planeswalkers, and/or players. For each of them, exile the top card of your library, then ~ deals damage equal to that card's mana value to that permanent or player. You may play the exiled cards until the end of your next turn. | for each target in turn, exile the top card of your library and deal damage equal to its mana value to that target: unique |
| Sphinx Ambassador | sphinx_ambassador.rs | G6 | Whenever ~ deals combat damage to a player, search that player's library for a card, then that player chooses a card name. If you searched for a creature card that doesn't have that name, you may put it onto the battlefield under your control. Then that player shuffles. | a hidden search checked against a card name the opponent chooses afterwards: only this card |
| Spy Network | spy_network.rs | G6 | Look at target player's hand, the top card of that player's library, and any face-down creatures they control. Look at the top four cards of your library, then put them back in any order. | looks at a player's hand, top card of library and face-down creatures: unique combination |
| Starlight Spectacular | starlight_spectacular.rs | G6 | Parade! — At the beginning of combat on your turn, choose creatures you control one at a time until each creature you control has been chosen. Each of those creatures gets +1/+1 until end of turn for each creature chosen before it. | creatures chosen one at a time, each pumped by the number chosen before it: only this card |
| Susan Foreman | susan_foreman.rs | G8 | If you would planeswalk, instead look at the top two cards of your planar deck, put one on the bottom of your planar deck and the other on top, then planeswalk. | a replacement of planeswalking: only this card |
| Swirl the Mists | swirl_the_mists.rs | G7 | As ~ enters, choose a color word. | choosing a color word for a text change: only this card |
| Swirl the Mists | swirl_the_mists.rs | G7 | All instances of color words in the text of spells and permanents are changed to the chosen color word. | a text change of every color word to a word chosen as it entered: only this card |
| Sylvan Library | sylvan_library.rs | G6 | At the beginning of your draw step, you may draw two additional cards. If you do, choose two cards in your hand drawn this turn. For each of those cards, pay 4 life or put the card on top of your library. | chooses cards in hand drawn this turn, each paid for with 4 life or put back: only this card |
| The Mimeoplasm | the_mimeoplasm.rs | G7 | As ~ enters, you may exile two creature cards from graveyards. If you do, it enters as a copy of one of those cards with a number of additional +1/+1 counters on it equal to the power of the other card. | enters as a copy of one exiled card with counters equal to the other's power: only this card |
| Time and Tide | time_and_tide.rs | G6 | Simultaneously, all phased-out creatures phase in and all creatures with phasing phase out. | simultaneous phasing in and out of different groups: unique |
| Time Vault | time_vault.rs | G8 | If you would begin your turn while ~ is tapped, you may skip that turn instead. If you do, untap ~. | replaces beginning a turn (CR 614.10): the only card that does |
| Vesuvan Doppelganger | vesuvan_doppelganger.rs | G7 | You may have ~ enter as a copy of any creature on the battlefield, except it doesn't copy that creature's color and it has "At the beginning of your upkeep, you may have ~ become a copy of target creature, except it doesn't copy that creature's color and it has this ability." | copies that don't copy the creature's color (keeping the Doppelganger's own): unique |
| Vesuvan Shapeshifter | vesuvan_shapeshifter.rs | G7 | As ~ enters or is turned face up, you may choose another creature on the battlefield. If you do, until ~ is turned face down, it becomes a copy of that creature, except it has "At the beginning of your upkeep, you may turn ~ face down." | a copy chosen as it enters or is turned face up that lasts until it's turned face down: only this card |
| Warp World | warp_world.rs | G6 | Each player shuffles all permanents they own into their library, then reveals that many cards from the top of their library. Each player puts all artifact, creature, and land cards revealed this way onto the battlefield, then does the same for enchantment cards, then puts all cards revealed this way that weren't put onto the battlefield on the bottom of their library. | re-dealing every player's permanents from their libraries: only this card |

Hooks these cards use today (plan section 4): `replace_turn_begin` (Time Vault; one-off: a `GameRule`/replacement),
`skips_step` (Fatespinner; `Effect::Skip` exists, needs "each instance of a chosen step"), `custom_*` dispatch
(Swirl the Mists, among others), plus whatever each file implements (read each). A hook only these cards use is
removed; a hook other modules implement stays as the engine-side entry, and the card's impl is replaced by a compiled
construct the engine reads (as waves 1 and 2 did).

## GOAL

1. Constructs (plan row): choice grammar on the existing `RepeatProcess` / `ChooseForEachPlayer` / `InTurnOrder` /
   `Piles`: stakes that double and a decider that switches (Game of Chaos); successive choices of different players
   (Gluntch); alternating picks (Memories Returning); one card per color pair / per color (Niv-Mizzet Reborn, Noxious
   Vapors); one at a time with the count of earlier picks (Starlight Spectacular); one-to-one pairing, "a different
   one" (Ezuri's Predation); per-tap quota (Raiding Party); per-target exile-then-damage (Soulfire Eruption);
   pay-life-or-put-back per card (Sylvan Library); return only onto a filter (Retether); hidden search vs. a name
   chosen afterwards (Sphinx Ambassador); look at several things (Spy Network); re-deal permanents from libraries
   (Warp World); `Exchange`-style simultaneous two-group untap/tap and phase in/out (Sands of Time, Time and Tide);
   damaged player redirects to their own creature (Flaming Gambit). Copies and characteristics (G7): copy of one
   exiled card with counters = the other's power (The Mimeoplasm); copy exceptions "doesn't copy its color" (Vesuvan
   Doppelganger) and "until it's turned face down" (Vesuvan Shapeshifter); a chosen color word as a text change on
   every object (Swirl the Mists; `text_change.rs`). Game state and turn structure (G8): reverse turn order (Aeon
   Engine), highest life wins / draw (Celestial Convergence; `game_end.rs`), planeswalk replacement (Susan Foreman;
   `planechase.rs`), begin-turn replacement (Time Vault; CR 614.10, `replace_turn_begin`, `skip.rs`), an
   opponent-chosen step or phase skipped each instance this turn (Fatespinner; `Effect::Skip`,
   `ReplacementEvent::SkipStep`). Prefer `GameRule` variants for rule-modifying statics and effects with durations,
   `ReplacementDef`s for replacements, and `Effect` variants (or compositions of existing ones) for one-shot
   procedures. Generalise each over its natural parameters; don't accept wordings the engine doesn't implement
   faithfully. No card-name special cases.
2. Grammar: patterns in new files under `oracle/patterns/` (e.g. `procedures.rs`, `copy_exceptions.rs`,
   `turn_order.rs`), one per wording.
3. Delete each compiled card file and its `KeywordRules` impl; remove hooks only these cards used and any doc comment
   naming them.
4. Renderer: the round-trip renderer renders each new construct.
5. Tests: keep `tests/cards/m_<card>.rs` for every card (keep their assertions unless they were wrong, and list every
   assertion changed and why); strengthen where the compiled form adds behaviour (multiplayer, copies, durations).
   Add grammar unit tests on neutral wordings.

## PER-CARD RECIPE

Probe each text first (`cargo run --release -q -p mtg-tools -- unsupported --card "Name" --raw`). Compile, delete the
file, keep the test, `mtg-tools manual-check` reports nothing, round trip renders it, then the incremental every-card
refresh for the compiled cards (CLAUDE.md "Incremental refresh", names file = the compiled cards) and `verified
--write` merges their tiers.

Land what is done and faithful; if a card can't be compiled faithfully in this session, leave it manual and record it
below under "REMAINING" with what's missing, so a `compile-manual-procedures-2` session can continue from this file.

## RULES NOTES

CR 101.4 (APNAP), 115 (targets), 400.7 (new objects), 406 (exile), 502 (untap), 505 (main phase), 614.10 (skipping;
begin-turn replacement), 614.12, 701.21 (fight), 701.23 (search), 702.26 (phasing), 707 (copies; 707.9 exceptions),
708 (face-down), 612 (text-changing effects), 104.2a/104.4 (win / draw), 901 (planechase: 901.9 planeswalk), 103 / 500
(turn order: read 101.4 and 500 for "reverse"), 705 (coin flips), 117 (decisions), 303.4 (Auras returned to the
battlefield). Read the actual text (`grep -n "^614.10" data/comprehensive-rules.txt`).

Every judgment call (incl. ones that only extend an existing behaviour by analogy) goes in the register
(`docs/interpretations/`), cited with `interp!`; regenerate with `mtg-tools interpretations --write`. Before calling
anything provisional because no ruling covers it, check EVERY ruling of the cards involved, of every date, in
`data/rulings.jsonl.gz`. Standing policies: "an opponent chooses" = the controller picks the opponent unless
text/ruling/CR says otherwise; rulings predating battles give way to the CR; pre-Dominaria "a player" rulings are
outdated in that part; a ruling contradicting Oracle text with no dated change gives way to Oracle.

## FILES THIS ITEM OWNS

The 26 files in `src/cards/` and their `tests/cards/m_*.rs`; `copy_rules.rs`, `copy.rs`, `text_change.rs`,
`skip.rs`, `game_end.rs`, `planechase.rs`, `turn.rs` (turn order), new `oracle/patterns/*.rs` and
`oracle/render/*.rs` files; small additions in `ability.rs`, `game_rules.rs`, `resolve.rs`, `eval.rs`, `triggers.rs`
(shared: keep edits localized).

## DONE

All 26 compile with faithful tested behaviour (or are listed under REMAINING with reasons), `manual-check` clean,
`cargo test --workspace` green, round trip renders them, tiers refreshed, yield row written.

## REMAINING

Written Dec 3, 2026 by the session that worked the item (branch `wip/compile-manual-procedures`).

All 26 cards are compiled; none is left manual (their `src/cards/` files are deleted, their
`tests/cards/m_<card>.rs` kept). Constructs: `Effect::Procedure(Box<procedures::Procedure>)`
(`src/procedures.rs`), grammar in `oracle/patterns/procedures.rs`, wordings in
`oracle/render/procedures.rs`; neutral wordings in `tests/cr/r608_procedure_grammar.rs`.

| Card | Construct |
|---|---|
| Time and Tide | `Procedure::PhaseInAndOut { kind }` |
| Sands of Time | `Procedure::ToggleTapped { who, kinds }` |
| Starlight Spectacular | `Procedure::OneAtATime { chooser, what, each }` (`procedures::CHOSEN_BEFORE`) |
| Raiding Party | `Procedure::TapToSave { tap, per, save }` |
| Noxious Vapors | `Procedure::KeepOneOfEachColor { discard }` (the players now discard at the same time) |
| Spy Network | `Procedure::LookAtHandTopAndFaceDown { who }` |
| Flaming Gambit | `Procedure::DamageTheyMayRedirect { amount }` (a followup to the damage sentence) |
| Game of Chaos | `Procedure::DoublingCoinFlips { opponent, stake }` |
| Gluntch, the Bestower | `Procedure::DifferentPlayers(steps)` (each step a compiled instruction) |
| Memories Returning | `Procedure::AlternatingPicks { n }` (only n = 5) |
| Niv-Mizzet Reborn | `Procedure::ColorPairPicks { n }` |
| Retether | `Procedure::ReturnAurasOnto { onto }` |
| Sylvan Library | `Procedure::PayLifeOrPutBack { n, life }` after "If you do," |
| Ezuri's Predation | `Procedure::CreateThenFightDifferent { create, prey }` (a followup to the token sentence) |
| Soulfire Eruption | `Procedure::ExileTopThenDamageEach` ("the exiled cards" after it: `Procedure::moved_cards`) |
| Sphinx Ambassador | `Procedure::SearchThenTheyName { who }` |
| Warp World | `Procedure::Redeal { first, then }` |
| Aeon Engine | `Procedure::ReverseTurnOrder` |
| Celestial Convergence | `Procedure::HighestLifeTotalWins { tie_is_draw }` (register `highest-life-total-tie-is-part-of-the-win`, provisional) |
| Fatespinner | `Effect::ChooseOne` whose options are one-shot `SkipStep` replacements for the turn (`AddReplacement`, unlimited uses); main phases can now be skipped (`turn.rs`) |
| Susan Foreman | `ReplaceableAction::Planeswalk` (`planechase.rs` proposes planeswalking to replacement effects) + `Procedure::PlanarTopTwo` |
| Time Vault | "If you would begin your turn while ~ is tapped, you may skip that turn instead. If you do, untap ~." — a `SkipStep { Turn }` replacement under `ReplacementEvent::Where` (`replacement_grammar_scopes.rs`), applied as a turn would begin (`skip::turn_begin_replaced`); the untap happens as the next turn's first step begins (CR 614.10b) |
| Swirl the Mists | "choose a color word" (`ChoiceKind::OneOf(text_change::color_words())`) + `Modification::ColorWordsToChosen` |
| The Mimeoplasm | `Procedure::EnterAsCopyOfOneExiled { what, counter }` (ordered with the copy effects: `Procedure::enters_as_copy`) |
| Vesuvan Doppelganger | the copy exception `Modification::KeepsOwnColor` (fixed as a `SetColors` as the copy effect is created; refused for token and spell copies; since register-sweep-4's review, Dec 4, worked out in layer 1a instead: `copy-exception-color-retained-from-earlier-copy-effects`) |
| Vesuvan Shapeshifter | the enter-as-copy replacement it amounts to + `Procedure::CopyEffectLasts(until turned face down)` as a copy exception's additional part (`copy_rules::apply_copy_extras`) + a turned-face-up `BecomeCopyExcept`; rendered as one line (`copy_until_face_down_group`) |

Hooks removed (only these cards used them): `KeywordRules::replace_turn_begin`, `skips_step`,
`before_planeswalk`, `custom_effect_enters_as_copy`.

Nothing is left for a `compile-manual-procedures-2` session. Gaps a later item may take:

- The wordings are accepted with their natural parameters only (see each pattern); other
  subjects ("each opponent simultaneously untaps ..."), Memories Returning with another
  number of cards, and a token or spell copy that "doesn't copy that creature's color" stay
  unsupported.
- `Modification::KeepsOwnColor` for several objects becoming copies at once gives each its own
  copy effect (no card does that).


### Review (Dec 3)

Fixed by the review:

- Sphinx Ambassador searched the whole library itself and accepted finding nothing: the search
  is for "a card", so a card is found if there is one (CR 701.23d), and it now goes through
  `library::search` (a player who can't search finds nothing; Aven Mindcensor's top four, CR
  701.23f). Engine bug, carried over from the hand-written card.
- Warp World put the revealed cards that stay in the library on the bottom in the order they
  were revealed; its owner now orders them (CR 401.4; its ruling's "in any order"). Engine bug,
  carried over.
- Raiding Party had each player tap and then choose Plains before the next player tapped, and
  Noxious Vapors had each player reveal and choose before the next revealed: each sentence is
  an action of its own (CR 608.2e), so all the players choose what to tap (reveal) before any
  chooses Plains (cards). Engine bugs, carried over.
- Game of Chaos, flipped thirty-odd times, overflowed a 32-bit life total (a panic in a debug
  build, a negative life total in a release build): life gains and losses now stop at the
  largest and smallest 32-bit numbers (`actions.rs`), and the stakes' cap of 2^30 the
  hand-written card had is registered with it (`life-totals-and-life-stakes-bounded`,
  deviation). Engine bug, carried over.
- Grammar: Gluntch's "choose a player. They [A]" read an instruction that speaks of "you" (the
  ability's controller) as said by the chosen player; Flaming Gambit's followup accepted any
  target ("any target", "target creature or planeswalker"). Both refused now
  (`r608_procedure_grammar.rs`, `wordings_the_engine_doesnt_implement_stay_unsupported`).
- Citations: the draw of Celestial Convergence is CR 104.4c ("An effect may state that the game
  is a draw."), not 104.4a (all players losing), in its tests and in the register entry; a
  sorcery's grammar test cited 603.2 (now 608.2c); three grammar tests checked only the AST and
  the wording (phasing, the re-deal, color pairs) and now play them out; Time Vault's
  extra-turn test said the second extra turn "begins with it untapped" (the vault untaps as the
  first thing in that turn, CR 614.10b; a new test pins that P0 may skip both extra turns).
- `card_tiers`' hand-written round-trip test no longer names cards (the compile-manual items
  compile them): it takes the hand-written cards that remain.
- Register: `one-of-each-quality-may-repeat-an-object` (new, decided by the review: a
  multicolored card may be the one Noxious Vapors keeps for each of its colors, as Cataclysm's,
  Cataclysmic Gearhulk's and Tragic Arrogance's rulings have it for types);
  `life-totals-and-life-stakes-bounded` (new deviation, decided by the review);
  `highest-life-total-tie-is-part-of-the-win` (the worker's, provisional) now quotes 104.4c.

Left (not fixed, for a later item):

- The Mimeoplasm offers every creature card in a graveyard, itself included when it's being
  put onto the battlefield from a graveyard (Reanimate): chosen (the default answer takes the
  first two cards, so it can be), it's exiled and doesn't enter (probed by the review: no
  panic). Whether the entering card may be chosen needs a reading (the hand-written card did
  the same).
- Sylvan Library puts the cards it puts back on top in the order they were chosen (no separate
  order question).
- Spy Network and "look at" effects only log what the controller sees (as `LookAtHand` does).
- Ezuri's Predation pairs each noted creature, in order, with a token its controller chooses:
  with fewer tokens than creatures (a replacement effect creating fewer), the controller can't
  choose which creatures go unfought.

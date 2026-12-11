# referent-sweep-1: who acts, who chooses, who pays, and from which zone

Item: `docs/agents/items/referent-sweep-1.md`. Background: `docs/agents/reports/forge-compare-2.md`
(four referent or zone misreadings found by comparing with Forge: Say Its Name, Zenith Chronicler,
Oft-Nabbed Goat, Elesh Norn // The Argent Etchings; all fixed there).

Result in one line: the trigger grammar's "no single player" mark now has its own value
(`PlayerRef::NoSinglePlayer`) and can't reach a compiled ability; a static sweep of every
player and zone referent of all 32,076 compiled cards (13,848 phrase rows) found **no further
misreading**: every flagged row (270) was read and is correct, as are the 336 unflagged rows
read (samples of at least 30 per class, and all rows of the small classes).

## How to run

```sh
export CARGO_BUILD_JOBS=2
cargo run --release -p mtg-tools -- referent-sweep --summary                     # per class: rows, flagged, flags
cargo run --release -p mtg-tools -- referent-sweep --report target/rs/sweep.tsv  # every row (about 20 s)
cargo run --release -p mtg-tools -- referent-sweep --card "Elesh Norn // The Argent Etchings"
cargo run --release -p mtg-tools -- referent-sweep --dump-ast target/rs/ast.jsonl  # whole-pool AST dump (about 2 min)
```

`--dump-ast` writes every card's compiled abilities as JSON, one line per face (41,401 faces of
38,186 cards: the whole data, supported or not), with the process-wide ability uids left out, so
two dumps diff line by line (`diff before.jsonl after.jsonl`); two dumps of one build are
byte-identical. It is the dump the forge-compare-2 reviewer wrote by hand.

## 1. `PlayerRef::NoSinglePlayer`

The trigger grammar marked a trigger condition naming no single player (several events with
different players: "Whenever a source an opponent controls deals damage to you or a permanent
you control"; alternatives merged by `any_of`; "one or more players"; "a creature deals damage to
a creature") with `PlayerRef::Iterated`, the value the for-each loop uses for its player. Outside
a loop `Iterated` names no one, so a pronoun bound to the mark compiled and silently did nothing
(Elesh Norn's payer), and nothing downstream could tell the two meanings apart.

* `ability.rs`: new variant `PlayerRef::NoSinglePlayer` (documented as a parser's working value
  that never appears in a compiled ability). `eval.rs` evaluates it to no player;
  `oracle/render/players.rs` renders it "no single player" (both unreachable for compiled
  abilities; the two matches without a wildcard).
* Producers (every place a trigger condition returned `Iterated` as its player):
  `trigger_grammar_combat_cast.rs` (14), `triggers.rs` (3), `trigger_grammar_players.rs`,
  `trigger_event_lists.rs`, `trigger_either_event.rs`, `triggers_attacks.rs`. The `Iterated`
  values in loop constructs of those files (`Value::OverPlayers(.., LifeTotal(Iterated))`, the
  "does the same" `ForEachPlayer`, `history_conditions`' "a player [did]" loop) are unchanged.
* Consumers: the checks that refused a pronoun after the mark now test the new value
  (`oracle/triggers.rs` twice, `triggers_referents.rs`); those shared with loop bodies test both
  (`triggers_effects.rs` twice, `triggers_mana.rs`, `basic_effects_targets.rs`, `dig_grammar.rs`,
  `each_other_player_of_trigger.rs`, `unless_grammar.rs::subject_player`).
* Rejection: `oracle_hardening_referents::has_no_referent`, applied to every compiled block by
  `oracle::compile` (and by the re-reading patterns), also rejects an ability holding
  `NoSinglePlayer`: such a block stays unsupported (CR 608.2c: the text names no player for the
  pronoun to be). That is the structural guard the forge-compare-2 review asked for: whatever
  pattern copies the trigger's player into a body, the ability can't compile with it.
* `is_no_player_referent` (the spell's "no antecedent" test, which some patterns use to choose
  another reading rather than refuse) is deliberately not extended: the final rejection covers
  every path, and extending it would change readings in patterns that never saw the mark.

**Whole-pool AST diff** (dump at 2693f21, dump with the change, same base; repeated on the branch
merged with origin at e9da20d, with and without the change's engine edits): **0 faces change; no
card's compiled abilities change and no card becomes unsupported.** After the Elesh Norn fix of
forge-compare-2 no compiled ability held the mark any more; the change closes the class for
future patterns rather than fixing a current card. (The sweep's `iterated` check confirms it: no
`Iterated` outside a construct that iterates over players, in any of the 32,076 compiled cards.)

**Test** `tests/cr/r608_002c_trigger_with_no_single_player.rs` (cites 608.2c, 118.12a; custom
texts, since no real card has the shape any more):
* nine bodies after "Whenever a source an opponent controls deals damage to you or a permanent
  you control, " whose pronoun has no antecedent ("you draw a card unless they pay {1}", "that
  player loses 2 life", "they lose 2 life", "look at the top card of that player's library", ...)
  stay unsupported;
* three that name their player compile (Elesh Norn's "that source's controller ... unless they
  pay {1}", a loop's "each player discards a card unless they pay {1}", "any player may pay
  {2}");
* `has_no_referent` flags an ability holding `NoSinglePlayer`, not one holding `Iterated` or
  `TriggerPlayer`.

Before the change (the producers reverted, the rest kept):

```
test r608_002c_trigger_with_no_single_player::a_pronoun_after_a_trigger_naming_no_single_player_isnt_understood ... FAILED
assertion `left == right` failed: Whenever a source an opponent controls deals damage to you or a permanent you control, you draw a card unless they pay {1}.
  left: 0
 right: 1
```

("you draw a card unless they pay {1}" compiled to a payment offered to the loop's player outside
any loop: to no one, Elesh Norn's bug on another wording.)

## 2. The sweep

`crates/mtg-tools/src/referent_sweep.rs` (`mtg-tools referent-sweep`). For every card
`card-coverage` counts whose abilities all compiled (32,076), each ability text block (the
abilities one block compiled to taken together) is matched against the Oracle phrases of five
classes; each row holds the phrase, the nearest antecedent noun phrase, the compiled referents
the check looked at (each `PlayerRef`, `PlayerRel` and `PlayerFilter` with its AST path, written
compactly; a "you" inside `Effect::AsPlayer { who: X }` is shown as `You[as X]`, since that
instruction is performed by X), and the failed check, if any. The AST is walked through
`forge_compare::tree` (every enum keeps its type name, so a `PlayerRef::Each` can't be confused
with another `Each`).

Mechanical checks, by class:

* **other** ("each other player", "each other opponent", "other players", "each player other
  than X", "another player"): the excluded player against the nearest player noun phrase before
  the phrase (after it for "other than X"; the trigger condition's when the sentence has none;
  for "each other opponent" the nearest opponent), "you" in "you control/own" not counting as
  one: antecedent "you" must compile to a form excluding you (`EachOtherPlayer`, `NotYou`,
  `Not(Ref(You))`), any other single player to `Not(Ref(that player))`; no excluding form at all
  is flagged too. Comparatives ("more ... than each other player") and filters ("a creature
  another player controls") are only sampled.
* **anaphor** ("that player", "that opponent", "they [verb]", "their [hand, library, ...]", "its
  controller", "its owner", "[that object]'s controller/owner", "defending player", "the chosen
  player", "target player's"): a referent of the right kind exists (controller, owner,
  defending player, chosen player, target); a pronoun that is the subject of an instruction is
  performed by some player other than you; `Iterated` only inside a construct iterating over
  players (`ForEachPlayer`, `OverPlayers`, votes, searches, villainous choices, per-player target
  slots, an instruction performed by several players); and the lookup time: a trigger's "that
  player"/"that opponent" of "[an object] an opponent controls" is fixed as it triggered
  (`ControllerAsTriggered`, the trigger's player, or the controller of the object's last known
  information), "its controller" is read as the ability resolves (register
  `that-opponent-fixed-as-it-triggers`).
* **payer** ("unless [X] pays / sacrifices / discards / ...", "[X] may", "[X] chooses", X any
  player phrase including "you"): the payer or chooser fields (`PayOptional.who`, `May.who`,
  `chooser`, `Choose.who`) against X: "you" must be you (not another player's "you" inside
  `AsPlayer`); another single player must not be you or all players; "an opponent chooses"
  compiled to each opponent is flagged for reading (policy: the controller picks the opponent).
* **activator** (abilities any player, only opponents, or a named player may activate): the
  `any_player`/`only_opponents`/`activator` fields against the text; "you" in the effect is the
  activating player (CR 109.5), "its controller"/"~'s controller" the permanent's: a `You` without
  "you" in the text, or `ControllerOf(This)`/`Owner` without "controller"/"owner", is flagged.
* **zone** (every activated, mana, triggered and static ability not functioning on the
  battlefield, and every one whose text names a zone for the object itself): the function zone
  against the text's zone phrases ("~ is in your graveyard", "~ from your graveyard", "discard
  ~", "exile ~ from your hand", "~ is exiled", "when you cast ~", "~ is in the command zone",
  ...; CR 113.6b, 113.6m, 113.6k); a zone the text doesn't name is accepted only for the kinds
  of abilities CR 113.6 itself sends elsewhere (113.6a characteristic-defining, 113.6d/e casting
  and cost, 113.6g can't be countered/copied, 113.6n deck construction and game start; "from
  anywhere").

### Counts

| class | rows | flagged | read | of which sampled unflagged | verdicts |
|---|---:|---:|---:|---:|---|
| other | 85 | 17 | 85 (all) | 68 | 85 correct |
| anaphor | 5,523 | 41 | 81 | 40 | 81 correct |
| payer | 6,021 | 61 | 203 | 142: a sample of 40, a sample of 30 "you may/you choose" rows, and every "unless they / that player" row (78, 74 of them unflagged, each read clause against payer) | 203 correct |
| activator | 53 | 7 | 53 (all) | 46 | 53 correct |
| zone | 2,166 | 144 | 184 | 40 | 184 correct |
| iterated (loop player outside a loop) | 0 | 0 | 0 | | |
| **total** | **13,848** | **270** | **606** | | **0 misreadings** |

Besides the rows of the final checks, the looser first versions of the checks flagged about 900
more rows (232 "pronoun bound to you", 206 "its controller's", 66 `Iterated` in per-player target
slots and player instructions, 1,345 + 108 zone rows of casting statics and "can't be
countered", 282 zone rows from "reveal it"); I scanned those listings, read the ASTs where a
row wasn't plainly explained, and refined the checks so that what remained flagged was a real
question. Also read in full, outside the classes: every "player/opponent other than X" phrase of
the pool (8 cards), every trigger about a player whose body loops over players and then says
"that player" (6 cards: the loop never captured the trigger's player), every "When [object]
dies/leaves the battlefield, its controller / that creature's controller" (25 rows: all the
controller of the last known information or of the enchanted permanent), and every activated
ability whose cost names ~ and a zone (285 abilities: each functions from the zone its cost moves
it out of, CR 113.6m and 113.6j).

### Flagged rows and their verdicts (all correct)

**other (17)**
* Untap during each other player's untap step (Seedborn Muse, Prophet of Kruphix, Drumbellower,
  Ivorytusk Fortress, Unwinding Clock, Murkfiend Liege, Dazzling Theater, Quest for Renewal,
  Ohabi Caleria, Bender's Waterskin, Endbringer, Thousand Moons Infantry, Victory Chimes, Urban
  Burgeoning's granted ability): `Restriction::UntapDuringOthersUntapSteps`, a construct whose
  "other" is other than the controller, the antecedent "you". Correct.
* Guardian Beast ("other players can't gain control of them"): `CantBe { action:
  ControlGainedByOthers }`. Correct.
* Hive Mind: named behavior, checked by the forge-compare-2 review. Correct.
* Zevlor, Elturel Exile ("for each other opponent"): `Each(And(Opponent, History(not the player
  that spell targets)))`, other than the targeted opponent. Correct.

**anaphor (41)**
* no-controller-referent (15): attack/block taxes paid by the creature's controller by rule
  (Brainwash, Cowed by Wisdom, Oppressive Rays, Whipgrass Entangler, Nils; CR 508.1d/509.1d);
  "sacrificed by its controller" (Golgothian Sylex, Tide of War: `SacrificeObjects`); cost
  modifiers whose "its controller" is the caster (Hum of the Radix, Dream Halls); Rain of Gore
  (a custom event condition on the spell's controller), Selective Obliteration and Mages'
  Contest (custom), Indomitable Might (`AssignAsThoughUnblocked { may }` decided by the
  creature's controller), Flaming Gambit (`DamageTheyMayRedirect` procedure). Correct.
* no-defending-player (9): combat constructs and customs (Awesome Presence's block cost,
  Butcher Orgg, Cunning Giant, Camouflage, Raging River, Stand or Fall, Graxiplon, Marvo's clash,
  Gaea's Liege's CDA). Correct.
* no-target-player (7): "look at the top N cards of target player's library" and "a card at
  random in target player's hand" compile to customs naming `{"Target":0}` (Architects of Will,
  Elemental Augury, Second Sight, Tahngarth's Glare, Thoughtpicker Witch, Urza's Bauble, Word of
  Command). Correct.
* no-chosen-player (4): Call to Arms (custom condition on the chosen player), Haunt the Network
  and The Lord of Pain ("the chosen player" is the target), Zevlor. Correct.
* pronoun-subject-performed-by-you (6): Call for Aid (the restriction's defender is the
  target), Emrakul, the Promised End (custom), Great Train Heist (delayed trigger on the
  target), Mogg Assassin (the second target is chosen by `ControllerOf(Target(0))`), Ursine
  Monstrosity (the random opponent's variable), Sauron's Ransom (`Dig.who` is whose library; the
  chosen opponent separates the piles, as its ruling says only that opponent looks). Correct.

**payer (61)**
* an opponent chooses → each opponent (10: Steam Augury, Truth or Tale, Epiphany at the
  Drownyard, Abstract Performance, Split the Spoils, Riddles in the Dark, Curator of Destinies,
  Hostile Negotiations, Intrude on the Mind, Burning-Rune Demon): `piles::one_player` and
  `dig_steps::take` reduce the chooser's players to one picked by the controller through
  `choosing_opponent::pick` (register `controller-picks-the-choosing-opponent`, the standing
  policy). Correct.
* no-payer-node (40): costs to attack or block (Hipparion, Myr Prototype, Qal Sisma Behemoth,
  Phyrexian Marauder, Leviathan, Exalted Dragon, Floodtide Serpent, Hollow Warrior, Brainwash,
  ...) paid by the creature's controller by rule; "unless you have/an opponent has" conditions
  (the "two or more opponents" lands, Hazoret, Kefnet, Relic Golem, Bloodcrazed Goblin, Vampire
  Lacerator, Ravenous Necrotitan, Skullcage, Tragedy Feaster, Bombur, Wayward Swordtooth,
  Vantress Gargoyle); Glass Asp and Nafs Asp (`OfferSpecialAction` to the damaged player, "before
  that step"); Rottenmouth Viper (its loop performs as each opponent). Correct.
* chooses-they-but-you (3): Spectral Searchlight and Stadium Vendors (the color is chosen by the
  player adding the mana, `add_mana_with` asks the `AddMana.who` player; the flagged `Choose` is
  "choose a player", yours), Trade Secrets (the number is yours, "you draw up to four"; the
  repeat is `May { who: Target(0) }`). Correct.
* may-*-but-* (9): Lightning Storm ("you may choose a new target": the activator, CR 109.5),
  Swindler's Scheme ("that opponent may cast": `CastCard { who: TriggerPlayer, optional }`),
  Chancellor of the Annex, Aether Spike, Mystic Confluence, Tempt with Mayhem, Wheel of
  Potential, Will of the Jeskai (their "you may" is a mode choice, a permission or an amount,
  and the flagged node belongs to another instruction of the same block). Correct.

**activator (7, and the other 46 read)**: "you" in an ability any player may activate is the
activating player (Mana Cache's mana, Saproling Cluster's token, Well of Knowledge's and
Excavation's draw); Endbringer's Revel and Quicksilver Wall say "its owner's hand" (a card goes
to its owner's zone anyway), Wishmonger's "its controller's choice" is `ControllerOf(Target(0))`.
The rest: Xantcha's "~'s controller loses 2 life and you draw" is `AsPlayer(ControllerOf(This))`
and the activator; Soul Ransom's "~'s controller sacrifices it, then draws" is
`ControllerOf(This)`; Personal Incarnation, Merseine and Capricopian name their activator;
Oft-Nabbed Goat's draw and control change are the activating opponent's. Correct.

**zone (144)**: haunt's second condition (Absolver Thrull and the other haunt cards) is a
separate ability functioning from exile; Quakebringer's graveyard half is separate; the Aura
"When enchanted [permanent] is put into a graveyard, return ~ from your graveyard" and "When ~
dies, ... exile ~ from your graveyard" function on the battlefield (CR 113.6m's exceptions);
"if ~ is in the command zone or on the battlefield" (the eminence cards) and "if ~ is in your
graveyard or on the battlefield" are `Anywhere` with that intervening condition; "When a spell
or ability an opponent controls causes you to discard ~" and "When you cycle ~" trigger from
wherever the card goes (CR 702.29c, 113.6k); draft-matters, "Spend only ... mana on X", "X can't
be 0", "~ is also a Cleric, ..." and "Counters remain on ~" function everywhere; the rest are
granted abilities or other cards' zones the text names ("You may cast ~ from your graveyard"
granted by Kethis, Case of the Uneaten Feast; Stillness in Motion exiles itself from the
battlefield). Correct. (Squee's "from your graveyard or from exile" compiles to one permission
per zone; Hundred-Battle Veteran's permission is a separate graveyard ability.)

## 3. Misreadings and fixes

None found beyond the class closed in step 1, so no compiler fix, no regression test of a card,
no register entry. The four forge-compare-2 bugs' classes are clean over the whole pool: no
"each other player" excludes you where the text's antecedent is another player, no payer of
"unless they / that player" is you or all players where the clause names someone else, no loop
player outside a loop, no ability any player may activate reads "you" as the permanent's
controller, and no ability functions from a zone its text doesn't put it in.

## Cards whose compiled abilities changed

None (whole-pool AST diff of the step 1 change: 0 of 41,401 faces). No card became unsupported.
The tool changes no card. `target/names.txt` for the re-sweep would be empty.

## Tier changes

_(For the reviewer.)_

## Remaining gaps

* The phrase classes see referents only where the compiled ability holds a player node. A
  player supplied by a named construct (a `Custom` string, a `Procedure`, a restriction's own
  rule) is read, not checked: such rows are accepted on the construct's name and tests, which is
  how the flagged rows above were judged.
* Rows are per text block, not per phrase-to-node alignment: when one block holds two player
  phrases, a check sees both nodes and can miss a swap between them. The swaps that matter
  (Elesh Norn's "that source's controller ... unless they", the Goat's "its owner ... and each
  other player") are covered by dedicated checks; a general aligner would need the renderer's
  phrase-to-node map.
* Only player and function-zone referents are swept. Object referents ("it", "that creature",
  "the exiled card") and the zone of instructions (where a card is put) are out of this item's
  scope.

## Phase 2 (dynamic Forge comparison)

Not now. The static passes have converged for referents: forge-compare-2 found 4 misreadings in
662 rows, this sweep 0 in 13,848 rows (270 flagged, 606 read) over the same classes, so another
static or dynamic pass over referents would mostly re-read correct rows. What static comparison
can't see is still unswept: the order of replacement effects (616.1), the order of simultaneous
triggers (603.3b) and layer dependencies (613.8). Of those, layers now have a clean-room
reference (nversion-layers-2) and replacements one in progress (nversion-replacement-2); a narrow
dynamic Forge comparison would be worth it only for what neither reference covers, mainly the
APNAP and controller-chosen order of simultaneous triggers in multiplayer, and only scripted on a
few dozen interaction boards, not over the pool.

## Build and tests

`cargo build --workspace --all-targets`: no warnings. `cargo test --workspace` on the branch merged
with origin at e9da20d: 35,301 passed, 0 failed. `mtg-tools` unit tests: 2 new
(`nearest_player_skips_you_as_a_relation`, `rows_of_real_cards`: Zenith Chronicler's "each other
player", Say Its Name's graveyard zone and Elesh Norn's payer are read as correct).

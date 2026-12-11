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

**Test** `tests/cr/r608_002c_trigger_with_no_single_player.rs` (cites 608.2c; the payer test
also 118.12 and 118.12a; custom texts, since no real card has the shape any more):
* nine bodies after "Whenever a source an opponent controls deals damage to you or a permanent
  you control, " whose pronoun has no antecedent ("you draw a card unless they pay {1}", "that
  player loses 2 life", "they lose 2 life", "look at the top card of that player's library", ...)
  stay unsupported;
* three that name their player compile, and the payment is offered to the player they name
  (Elesh Norn's "that source's controller ... unless they pay {1}": that source's controller; a
  loop's "each player discards a card unless they pay {1}": each player in turn; "any player may
  pay {2}": every player) (the payer assertions added by the review);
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

None (review). The whole-pool AST is byte-identical with and without the step 1 change (see
Review), so no card's compiled abilities changed; the new and changed tests compile custom
texts and call `has_no_referent` directly, playing no game, so they exercise no card's
structure. No `--names` re-sweep was needed (`target/names.txt` would be empty), and
`docs/verified-cards.tsv` and `docs/CARD_COVERAGE.md` were left as they are.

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

## Review (reviewer, Dec 11)

### What was checked

* **The engine change.** Every producer switched to `NoSinglePlayer` read in context: each is the
  player member of a trigger condition with two or more events naming different players, or
  none (`any_of`, `merge`, the either-event and event-list grammars, "becomes tapped or
  activates", "creatures attack a player / one of your opponents or a planeswalker they
  control", the lesser-power and "one or more creatures block" blocks, "deals damage" to
  several recipients or to an object, "is dealt damage", "a player attacks"). Every
  `PlayerRef::Iterated` left in the ten files that build trigger conditions (`Parsed`) and in
  `oracle/*.rs` read: each is a loop's player (an `OverPlayers` life total, "did ... during
  their last turn", "that player chose [word]", a coin flipped for each opponent), none a mark.
  The consumers that test both values serve loop bodies too; the three that test only the new
  value refused the mark before. The guard: `oracle::compile`'s `understood` filter applies
  `has_no_referent` to every block not written by hand, so no pattern can bring the mark into a
  compiled ability; the runtime matches with a wildcard (`prevention.rs`, `control_change.rs`)
  never see it.
* **Whole-pool AST diff, rebuilt here.** Release `mtg-tools` built with the branch's engine
  edits reversed (`git diff 2b953bf HEAD -- crates/mtg-engine/src`, applied in reverse), dumped
  with `--dump-ast`; edits restored, rebuilt, dumped again. The two dumps (41,401 faces of
  38,186 cards: compiled abilities and unsupported reasons) are byte-identical (sha256
  3e62044916ecee80...) and identical to the implementer's `ast-merged.jsonl`; neither holds
  `NoSinglePlayer`. No card's abilities change and none becomes unsupported.
* **The sweep** re-run with the HEAD build: identical to the implementer's (13,848 rows, 270
  flagged).
* **The test.** Citations read against the rules (608.2c, 118.12, 118.12a). The producers
  reverted to `Iterated` (the rest kept): the first test fails ("you draw a card unless they pay
  {1}." compiles: left 0, right 1). `unless_grammar::subject_player` made to answer "you": the
  implementer's second test still passed (see Test errors); the strengthened one fails (left
  `"You"`, right `{"ControllerOf":"TriggerOtherObject"}`). The third test calls
  `has_no_referent` directly.

### The 270 flagged rows: all confirmed correct

Every flagged row was read against its compiled AST; where the AST names a construct rather
than a player, the construct's engine code was read.

* **other (17):** the 14 "untap during each other player's untap step" rows
  (`untap_choice.rs` untaps a permanent whose controller isn't the active player when its
  controller's own restriction says so: other than you, the antecedent); Guardian Beast
  (`CantBe { ControlGainedByOthers }`); Hive Mind (named behaviour); Zevlor ("each other
  opponent": `choices5:not the player that spell targets` excludes the targeted player and a
  targeted permanent's controller, `kw/choices_5_filters.rs`).
* **anaphor (41):** the attack and block taxes (Brainwash, Cowed by Wisdom, Oppressive Rays,
  Whipgrass Entangler's granted ones, Nils, Awesome Presence) are paid by the creature's
  controller by rule and their amounts are read from the restriction's controller
  (`combat.rs::attack_costs`: Cowed by Wisdom's "your hand" is the Aura controller's); Hum of
  the Radix's `TriggerPlayer` is the caster in a spell cost change
  (`spell_cost_grammar::spell_and_caster`; pinned by its test); the "target player's" customs
  name target 0 (Tahngarth's Glare's second look has target 0 looking at your library); Sauron's
  Ransom: the chosen opponent separates, you choose the pile, and the `Dig` before takes no card,
  so you aren't shown the cards (its ruling of 2023-06-16: "You choose just one opponent to look
  at the top four cards of your library and put them into piles. Other players can't look, ...");
  Mogg Assassin's second target `chosen_by: ControllerOf(Target(0))`; the rest as the
  implementer says.
* **payer (61):** the 10 "an opponent chooses" piles and cards reach `choosing_opponent::pick`
  (`piles::one_player`, `dig_steps::take`): the controller picks the opponent (policy); the
  40 no-payer-node rows are attack/block costs, Glass Asp's and Nafs Asp's
  `OfferSpecialAction` to the damaged player, Rottenmouth Viper's loop, and "unless an opponent
  has / you have" conditions, where `Condition::PlayerMatches` means "some player of the
  reference" (`eval.rs`), so "unless an opponent has 10 or less life" is "if no opponent has";
  Spectral Searchlight's and Stadium Vendors' color is chosen by the `AddMana.who` player.
* **activator (7, and the other 46):** an activation's context is the activator's
  (`casting.rs::activate_inner`, `Ctx::new(Some(src), p)`), so the costs ("Sacrifice a land",
  "Discard a card") and "you" are the activator's (CR 109.5); Mercenaries' shield is stored with
  `controller: ctx.controller` and matched with it (`replacement.rs`), so "damage to you" is the
  activator's; Capricopian's `DefendingPlayer` is the player it attacks
  (`defending_player_for`, from the source).
* **zone (144):** haunt's second condition is a separate exile ability (Absolver Thrull and the
  others); Cosima's and Uvilda's granted abilities function in exile; Quakebringer has a
  battlefield ability and a graveyard one conditioned on a Giant; Hundred-Battle Veteran's
  permission functions in the graveyard and its finality counter as it enters (113.6h); Astral
  Drift's second trigger condition carries `SelMatches(This, Permanent)` ("while ~ is on the
  battlefield", 113.6k); the eminence and "in your graveyard or on the battlefield" abilities
  are `Anywhere` with that condition; discard and cycle triggers, the Aura returns (113.6m) and
  Aether Vial (a false positive of "~ from your hand") as the implementer says.

### Independent samples and scans

None of the sampled rows is among the implementer's 150 sampled rows.

* **other:** all 85 rows re-read, and the phrasings the class's pattern misses (11 abilities):
  "each of your other opponents" (Feed the Machine, The Fate of the Flammable, May Civilization
  Collapse, Surrender Your Thoughts: `Each(And(Opponent, Not(Ref(Target(0)))))`), "another
  opponent" (Suppressor Skyguard: opponents of the attacking player but you; Exterminator
  Magmarch: other than the targeted permanent's controller), "the other player" (Parker Luck,
  Keen Duelist: the crossed life losses), "any other player" (Ice Cave, Zur's Weirding:
  `Each(Not(Ref(TriggerPlayer)))`), "target players other than that player" (Curse of
  Surveillance). Read to the engine: Mob Verdict's vote "for another player" (`kwa/vote.rs`:
  other than the voter); Spikeshell Harrier's "that opponent" after the bounce (`Sel::Target`
  keeps the old object, whose last known controller is read); the comparatives (Damping Engine,
  Advice from the Fae, Peer Pressure, Battle Angels of Tyr, Rivalry, Greener Pastures:
  `Not(PlayerMatches(Each(Not(Ref(X))), ... Ge ...))`); Stardew Valley and Discerning Financier
  (a player chosen among `NotYou`); Confusion in the Ranks (`chosen_by:
  ControllerOf(TriggerObject)`). All correct.
* **anaphor:** 80 random unflagged rows (two draws), all correct. Every triggered ability whose
  effect says "that player", "that opponent", "they", "their" or "them" (1,721 abilities) grouped by its
  trigger event and compiled referent (285 groups) and each group's binding checked against the
  event's player (`EventInfo.player`; e.g. a "becomes the target" trigger's is the targeting
  spell's controller); every such trigger on "[object] an opponent controls / owns" (36): the
  player fixed as it triggered (`ControllerAsTriggered`, the last known controller, the owner)
  or the trigger's player. Every delayed trigger whose body refers to its event (137): each
  means the delayed trigger's own event, as its text does (Nuka-Nuke Launcher's "whenever they
  cast a spell" is locked to the defending player through a variable). A stricter scan for the
  loop's player outside a loop than the tool's (whose loop test counts any node with a `who`
  field): every `Iterated` of every compiled ability sits under a construct that binds
  `ctx.iter_player` (`ForEachPlayer`, `OverPlayers`, `PlayerFilter::History`, `InTurnOrder`,
  villainous choices and votes, searches, per-player target slots, a sacrifice's per-player
  filter, `XOneOf`, coin flips, ...): none outside.
* **payer:** every row whose subject isn't "you" (713): 141 "counter target spell unless its
  controller pays" rows compiled to `ControllerOf(Target(0))` checked by pattern (the two modal
  ones, Decisive Denial and Temur Charm, number targets per mode), the other 572 read row by
  row ("unless they / that player" 80, other "unless [player]" 42, "[a single player] may" 160,
  "any / each player / opponent may" 149, "[player] chooses" 141), plus 40 random unflagged
  rows. Scarwood Bandits' "Unless an opponent pays {2}" offers every opponent the payment, as
  the decided entry `unless-any-player-pays-offers-everyone` (the user, Nov 19) says for that
  wording; Infernal Denizen's "an opponent may gain control" goes through the controller's pick
  (`controller-picks-the-choosing-opponent`).
* **activator:** all 53 rows, and Martyrdom, the one activation permission outside the class
  (a granted ability whose "Only you may activate" is fixed as the spell resolves,
  `granted_captures::CAPTURED_YOU`).
* **zone:** 40 random unflagged rows, and every non-battlefield row accepted only because
  `zone_explained` matched a keyword (250), read for a false match: none (casting statics,
  CDAs, "from anywhere" replacements, suspend, haunt and plot triggers in exile, draft and
  game-start abilities).

### Bugs, fixes, corrected counts

No misreading in any class: the implementer's result stands. Counts unchanged: 13,848 rows,
270 flagged, all correct; misreadings 0. Rows read: the implementer's 606; by the review the
270 flagged rows and all other and activator rows again, and about 980 rows the implementer
hadn't read (613 payer, 141 of them checked by pattern; 80 anaphor; 290 zone), besides the
whole-pool scans above. No compiler fix, no card test, no register entry; tiers unchanged.

### Test errors (1)

`a_player_the_text_names_after_such_a_trigger_is_understood` cited 118.12a but only checked
that the three texts compile, so it passed with the payer wrong (shown above), and the first
test cited 118.12a while checking only that a pronoun with no antecedent isn't understood. The
second test (renamed `..._is_the_one_offered_the_payment`) now reads the player offered each
payment through `AsPlayer` and `ForEachPlayer` and asserts it; 118.12 and 118.12a are cited
there only.

### Remaining gaps (review)

* "That player" read as the loop's player is a fixed mapping in a few general patterns
  (`choice_grammar_per_player::chose_condition`, "that player chose [word]"); no card uses one
  outside a loop (the strict scan above), but nothing at compile time rejects `Iterated`
  outside a loop: only the sweep's check, whose loop test is loose. A compile-time guard like
  `has_no_referent` would need the binder list above.
* The sweep's anaphor flags check that a referent of the right kind exists, not that it is the
  antecedent; the trigger-event grouping and the delayed-trigger scan of this review are what
  checked the antecedent of "that player", and they are scratch scripts, not part of the tool.

### Phase 2 (the reviewer's view)

Not now, and not against Forge. Static passes over referents have converged (forge-compare-2's
4 in 662 rows, then 0 in 13,848 with the antecedent scans above). Of the three dynamic topics,
layer dependencies already have a clean-room reference compared on 128,699 states
(nversion-layers-2, one engine bug) and replacement ordering one under way
(nversion-replacement-1/2); a Forge comparison would add Forge's own readings to triage
(forge-compare-2 found 15 Forge deviations among 32,121 cards) for less than those references
give. Simultaneous-trigger order (603.3b, APNAP 101.4) is the one gap without a reference; it is
better served the same way, by a small clean-room reference of trigger collection and ordering
compared on scripted multiplayer boards, than by driving Forge's engine.

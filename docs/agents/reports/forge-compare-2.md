# forge-compare-2: the static Forge comparison, second pass (amounts, players, restrictions, created objects, zones)

Item: `docs/agents/items/forge-compare-2.md`. Previous pass: `docs/agents/reports/forge-compare-1.md`
(the tool, its method, the triage classes and the representation rules are described there and
not repeated). This pass adds the fields that report listed as blind spots, sweeps the zone class
over the whole pool, triages every row of the new fields, and fixes the three bugs of ours they
found.

Forge checkout compared: Card-Forge/forge at `7218d755` (the same as forge-compare-1), read at
run time from `/root/forge-src/forge`. Nothing of Forge's is in this repository: the tool reads
its card scripts and token scripts from the path on the command line; this report contains card
names, our own summaries, classifications and a few short parameter fragments of single script
lines (Forge is GPL-3.0, this repository MIT).

## How to run

```sh
export CARGO_BUILD_JOBS=2
cargo run --release -p mtg-tools -- forge-compare --forge <forge checkout> --summary
cargo run --release -p mtg-tools -- forge-compare --forge <forge checkout> --card "Zenith Chronicler" --dump
cargo run --release -p mtg-tools -- forge-compare --forge <forge checkout> --examples player:40
cargo run --release -p mtg-tools -- forge-compare --forge <forge checkout> --without trigger-player-family --report target/fc-wo.tsv
```

`--forge` also loads `forge-gui/res/tokenscripts` (864 token scripts) for the created tokens'
summaries. A full run with `--summary` (including one re-diff per rule for the absorption
counts) takes about 25 seconds.

## What was added

Summary fields (`summary.rs`), filled on both sides (`forge.rs`, `ours.rs`), translated in
`mapping.rs` and diffed in `diff.rs` as eight new classes:

| class | what is compared | ours | Forge |
|---|---|---|---|
| `cost-amount` | the amount and kind of each cost part both sides have: `sac#2 creature`, `life#3`, `counters-#1 p1p1`, `exile#1 card@graveyard`, `discard#1 random`, `tapcreatures#2 creature` | `CostPart` counts (`Value`: literal, `X`, or `var`), filters' card types, counter kinds, exile zones; `AnyNumberOf`/`Repeated` as `X` | `Sac<n/Type>`, `PayLife<n>`, `SubCounter<n/TYPE>`, `ExileFromGrave<..>`, `tapXType<..>`, ...; an SVar amount is `X` when it counts `xPaid`, else `var` |
| `player` | which player acts (`draw@each-opp`, `sacrifice@target`, `token@target-controller`, `gaincontrol@chosen`, `search@<whose library>`), who chooses when it isn't the controller (`choose@opp`), who decides an optional action or payment (`unless@target-controller`), pile separators and choosers | `who`/`controller`/`whose`/`chooser` of each effect, through `ForEachPlayer` (`Iterated`), `AsPlayer` ("you" is that player), `Procedure::DifferentPlayers`, modal `ModeChooser::Opponent` | `Defined$`, `TokenOwner$`, `Controller$` (copies), `NewController$`, `DefinedPlayer$`, `Chooser$`, `AlternativeDecider$`, the choice APIs' `Defined$`, `UnlessCost$`/`UnlessPayer$` (default `TargetedController`), `OptionalDecider$`, `RepeatEach | RepeatPlayers$` (`Remembered`) |
| `loses` | keywords removed (separated from `grants`) | `RemoveKeyword`, `LoseKeyword(WithQuality)`, `CantHaveKeyword`, `RemoveAllAbilities` | `Debuff`'s `Keywords$`, `RemoveKeyword(s)$`, `RemoveAllAbilities$` |
| `restriction` | "can't" restrictions and requirements: `cant:attack`, `cant:block`, `cant:beblocked(by)`, `cant:becountered`, `cant:untap`, `must:attack`, `must:beblocked`, ... | `Restriction` variants (statics and `AddRestriction`), `CantBe { action }`, `CastOnlyIf` | static modes (`CantAttack`, `CantBlockBy` with the blocker/attacker sides, `CantBeCast`, ...), hidden text keywords, `Effect` objects' statics and `Untap`/`Counter` replacements, `MustBlock`, `NoPrevention$` |
| `token` | each created token: `token:P/T keywords [kinds of its other abilities]` | `TokenSpec` (with `CreateTokenWithPT` values) | the token script named by `TokenScript$` (`PT:`, `K:`, `A:`/`T:`/`S:`), `TokenPower$`/`TokenToughness$` |
| `copy-exception` | exceptions of copy effects: `copy:pt`, `copy:types`, `copy:kw:haste`, `copy:nonlegendary`, `copy:abilities`, `copy:color`, `copy:name` | `CreateTokenCopy.mods`, `BecomeCopyExcept`, `EnterCopyExceptions`, `EnterCopyExtra`, `CopySpellExcept` | `CopyPermanent`/`Clone`/`CopySpellAbility` parameters (`AddKeywords$`, `SetPower$`, `AddTypes$`, `NonLegendary$`, `AddTriggers$`, `AtEOTTrig$`, ...) |
| `created-trigger` | the events of created delayed triggers (`delayed:endstep`, `delayed:upkeep`, `delayed:endcombat`, `delayed:losecontrol`, ...) and reflexive triggers | `DelayedTrigger`, `AtNext`, `Reflexive` | `DelayedTrigger`, `ImmediateTrigger`, `AtEOT$` (with its `Combat`/`Upkeep` variants), `Effect`'s `Triggers$` |
| `cda` | whether a static is characteristic-defining (CR 604.3) | `StaticAbility::is_cda` | `CharacteristicDefining$` |

The `zone` class was extended: replacement effects' zones are now compared on both sides (ours
dropped them; Forge's `ActiveZones$`), Forge's `Forecast$`, `AdditionalActivationZone$` and
`K:ETBReplacement`'s zone parameter are read, and zone lists are normalized (`Graveyard,Exile` is
our `graveyardorexile`, `All` is `anywhere`).

## Counts

Cards: Forge 34,480 scripts; ours 32,159; 32,121 matched by name, 32,966 faces compared (as
forge-compare-1). 26,726 matched cards have no difference.

Differences: **24,449 raw → 7,604 remaining** (68.9% absorbed). The 14 classes of forge-compare-1
went from 7,102 to 6,983 remaining (vocabulary fixes of this pass and the branch's merge: `zone`
92 → 41, `grants` 311 → 272 with lost keywords moved to `loses`, `effect-kinds` 2,264 → 2,244,
`cost` 180 → 178, `trigger-event` 391 → 386); the new classes add 901 raw and 621 remaining.

| field class | raw | remaining | examined | (a) ours | (b) Forge | (c) representation | (d) |
|---|---|---|---|---|---|---|---|
| zone (extended) | 88 | 41 | all 41, the 44 the new zone rule absorbs, and an Oracle-text sweep of every face (below) | 1 | 6 | 30 | 4 (existing entry) |
| player | 653 | 413 | all 413 (in 295 groups), and ~55 rows absorbed by the new player rules | 2 | 2 | 409 | 0 |
| cost-amount | 37 | 39 | all 39 | 0 | 0 | 39 | 0 |
| restriction | 156 | 117 | all 117 (in 73 groups) | 0 | 0 | 117 | 0 |
| loses | 11 | 11 | all | 0 | 0 | 11 | 0 |
| token | 4 | 3 | all | 0 | 0 | 3 | 0 |
| copy-exception | 11 | 15 | all | 0 | 1 | 14 | 0 |
| created-trigger | 14 | 16 | all | 0 | 1 | 15 | 0 |
| cda | 15 | 7 | all | 0 | 1 | 2 | 4 (existing entry) |
| grants (changed) | 593 | 272 | 20 sampled (Python `random.seed(2)`) | 0 | 0 | 20 | 0 |

(The "(d) existing entry" rows are Gaea's Liege's and Angry Mob's: see (d) below.)

**Zone sweep of the whole pool.** Besides the comparison (every matched face), an Oracle-text
audit over all 32,966 faces' compiled abilities (`target/fc-dump.txt`, a script over `--dump`)
flagged every ability whose text says the object moves from or is in a zone ("~ from your
graveyard", "discard ~", "reveal ~ from your hand", "~ from exile", "command zone", ...) and whose
zone is the battlefield or the stack: 55 flags, 54 of them correct (the zone phrase is about
another object: "a card named ~", "your commander", "enchanted land is put into a graveyard"
with an Aura's look-back, CR 113.6m's Aura clause) and one bug, the same as the comparison's (Say
Its Name).

## (a) Bugs of ours, fixed

Each with a regression test on the real card that fails before the fix (output quoted) and passes
after; each card was re-swept with `--every-card --names` (see "Re-sweep").

### 1. Say Its Name: an activated ability that exiles the card from the graveyard functioned only on the battlefield

Oracle: "Mill three cards. Then you may return a creature or land card from your graveyard to your
hand. / Exile this card and two other cards named Say Its Name from your graveyard: Search your
graveyard, hand, and/or library for a card named Altanak, the Thrice-Called and put it onto the
battlefield. If you search your library this way, shuffle. Activate only as a sorcery."

CR 113.6m: "An ability whose cost or effect specifies that it moves the object it's on out of a
particular zone functions only in that zone, unless its trigger condition or a previous part of
its cost or effect specifies that the object is put into that zone or, if the object is an Aura,
that the object it enchants leaves the battlefield. ..."

Rulings: none (the card has no Scryfall rulings).

Found by: `zone` class, ours `-` (battlefield) vs Forge `graveyard`. Cause: `activated_zone`
(`oracle/mod.rs`) looks for "~ from your graveyard" and skips "named ~ from your graveyard" (a
name, not the object), so "Exile ~ and two other cards named ~ from your graveyard" matched
nothing and the ability was a battlefield ability of a sorcery: it could never be activated.
Fix: a cost part that begins "exile ~ and ..." and ends "from your graveyard" names the object at
the head of the list the part exiles from that zone (5 lines in `activated_zone`; the only such
cost in the pool besides The Book of Vile Darkness's, which has no zone phrase and stays a
battlefield ability). Test: `tests/cr/r113_6m_self_exiled_among_others.rs` (the compiled zone; an
activation from the graveyard that exiles the three copies and puts Altanak onto the battlefield;
not activatable with one other copy). Before the fix:

```
test r113_6m_self_exiled_among_others::say_its_name_functions_in_the_graveyard ... FAILED
  left: [Battlefield]
 right: [Graveyard]
test r113_6m_self_exiled_among_others::say_its_name_is_activated_from_the_graveyard_and_finds_altanak ... FAILED
```

### 2. Zenith Chronicler: "each other player" of a triggering player meant "each player other than you"

Oracle: "Whenever a player casts their first multicolored spell each turn, each other player
draws a card."

CR 109.5: "The words “you” and “your” on an object refer to the object’s controller, ... For a
triggered ability, this is the controller of the object when the ability triggered, ..." — "each
other player" here contrasts with the player the sentence is about (the caster), not with "you".

Rulings: none.

Found by: `player` class (ours `draw@each-other`, Forge `NonTriggeredCardController`). Cause: the
draw compiled to `PlayerRef::EachOtherPlayer`, which the engine evaluates as every player except
the ability's controller (`eval.rs`): when an opponent cast the spell, the caster drew and
Zenith Chronicler's controller didn't. Fix: `oracle/patterns/each_other_player_of_trigger.rs`
(`rewrite`, one call in `triggers::parse_triggered_at`): in a triggered ability whose trigger
condition is about "a player" / "an opponent" / "another player", "each other player" is
`Each(Not(Ref(TriggerPlayer)))`. Over the 67 cards with "each other player", only Zenith
Chronicler's compiled ability changes (Savra's and Tember City's triggers aren't about a player
and keep `EachOtherPlayer`; Curse of Echoes already had the right players). Test:
`tests/cr/r109_005_each_other_player_of_a_triggering_player.rs` (opponent casts: the controller
draws, the caster doesn't; controller casts: the opponent draws; three players). Before the fix:

```
test ...::zenith_chronicler_an_opponent_casts_the_others_draw ... FAILED
assertion `left == right` failed: Zenith Chronicler's controller draws
  left: 0
 right: 1
test ...::zenith_chronicler_in_multiplayer_everyone_but_the_caster_draws ... FAILED
```

### 3. Oft-Nabbed Goat: "its owner draws ... and each other player loses ..." meant "each player other than you"

Oracle: "{1}: Draw a card. Gain control of this creature and put a -1/-1 counter on it. Only your
opponents may activate this ability and only as a sorcery. / When this creature dies, if it had
one or more -1/-1 counters on it, its owner draws that many cards and each other player loses
that much life."

CR 109.5 (as above) and 603.3a ("... the player who controlled its source when it triggered").
The Goat's point is to be stolen: when it dies under the thief's control, the dies trigger's
controller ("you") is the thief, and "each other player" is each player other than its owner, so
the thief loses life and the owner doesn't.

Rulings (every ruling of the card): 2025-11-17 "Only the opponents of Oft-Nabbed Goat's
controller can activate its first ability. For the purposes of the first ability, it doesn't
matter who owns Oft-Nabbed Goat."

Found by: reading the `player` row (ours `loselife@each-other`, Forge `NonTriggeredCardOwner`).
Cause: the second half of the clause compiled to `EachOtherPlayer` (other than the ability's
controller): the owner lost life and the thief didn't. Fix: `other_than_first` in the same file,
one call in `effects::parse_clause`: "[player] [does A] and each other player [does B]" reads
"each other player" as each player other than the one the first half names, when that is a single
player other than you (`OwnerOf(This)` here). Over the 67 "each other player" cards, only the
Goat's compiled ability changes. Test:
`r109_005_each_other_player_of_a_triggering_player.rs::oft_nabbed_goat_each_player_other_than_its_owner_loses_life`
(P0 nabs P1's Goat and kills it: P1 draws 1, P0 loses 1). Before the fix:

```
test ...::oft_nabbed_goat_each_player_other_than_its_owner_loses_life ... FAILED
assertion `left == right` failed
  left: 20
 right: 19
```

Places that first looked like bugs of ours and aren't (read against the AST): Standstill's and
Heartwood Storyteller's "each of that player's opponents" are `AsPlayer(TriggerPlayer, ...EachOpponent)`
(the opponents of the caster); Xantcha's and Soul Ransom's "~'s controller" are
`AsPlayer(ControllerOf(This), ...)`/`ControllerOf(This)`, not the activating player; Gluntch's
three instructions run as `Procedure::DifferentPlayers` (each by a chosen player); Guided
Passage's "An opponent chooses" is `AsPlayer(ChosenOpponent, DigStep::Take { chooser: You })`;
Jace, Architect of Thought's −8 searches each player's library (`whose: Iterated` inside
`ForEachPlayer`); Rottenmouth Viper's "unless that player sacrifices ... or discards" is the
opponent's own choice of up to N objects; Angel of Destiny, Depopulate and Fade from History check
their condition per player (`If` inside `ForEachPlayer`); Enthralling Hold's and Dream Leash's
casting restriction (battlefield zone in the summary) is enforced as the spell is cast
(`tests/cards/targets_grammar_2.rs::aura_target_restriction_only_as_cast_enthralling_hold`);
Squee's "from your graveyard or from exile" is two statics, both tested
(`cast_permissions_targets_and_mana.rs::squee_can_be_cast_from_your_graveyard_or_from_exile`).

## (b) Forge deviations (report only)

Each checked against the Oracle text, the CR and every ruling of the card. Our side pinned by a
test where noted (`tests/rulings/r_forge_compare_2.rs`, or an existing test).

1. **Lukka, Wayward Bonder's −2 exiles at the next end step.** Oracle: "−2: Return target creature
   card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of your
   next upkeep." Forge: `AtEOT$ Exile` on the haste effect (exiled at the beginning of the next end
   step). CR 603.7a, 603.7c. Rulings of the card (2021-04-16), none about this: "When Mila’s first
   ability resolves, you will put a loyalty counter on all planeswalkers you control, even ones
   that aren’t being attacked.", "Mila’s second ability will resolve before the spell or ability
   that caused it to trigger.", "Mila’s first ability triggers only once no matter how many
   creatures are attacking or how many planeswalkers are being attacked." Test:
   `r_forge_compare_2.rs::lukka_exiles_the_returned_creature_at_the_beginning_of_your_next_upkeep`.
2. **"~ has flash as long as ..." functions in every zone.** Colossal Rattlewurm, Crashing Tide,
   Take for a Ride, Supernatural Rescue, Mutual Destruction, Graveyard Shift: Forge's statics are
   `CharacteristicDefining$` (every zone); CR 113.6e: "... An object’s ability that grants it
   another ability that restricts or modifies how that particular object can be played or cast
   functions only on the stack." Observable with Colossal Rattlewurm on the battlefield, which in
   Forge has flash (a "permanent with flash" for Mutual Destruction). Rulings: Colossal Rattlewurm
   (2024-04-12) "The game checks whether it is legal to cast a spell before costs are determined
   or mana abilities are activated while casting it. If you no longer control a Desert after that
   point, ... this won't affect whether you can legally cast Colossal Rattlewurm."; Mutual
   Destruction's three (2020-04-17) and Crashing Tide's two (2018-01-19) are about casting with or
   losing flash during casting, Graveyard Shift's seven (2022-04-29) and Take for a Ride's seven
   (2024-04-12) about mana values and crimes; Supernatural Rescue has none. None says where the
   ability functions. Ours: `tests/cr/r113_6e_self_granted_flash.rs` (existing).
3. **Fallaji Wayfarer's "~ is all colors" isn't characteristic-defining** (`CharacteristicDefining$
   False`, `EffectZone$ All`). CR 604.3a's five criteria hold (it defines colors, is printed on
   the card, affects nothing else, isn't granted to itself, isn't conditional), so it applies
   before other color-setting effects in layer 5 (CR 613.3); in Forge it applies in timestamp
   order. Rulings: 2022-09-09 "Fallaji Wayfarer's color identity is green. ..." and "The first
   ability of Fallaji Wayfarer functions in all zones. ..."; the six of 2024-01-12 are about
   convoke. Test:
   `r_forge_compare_2.rs::fallaji_wayfarers_all_colors_applies_before_an_earlier_color_setting_effect`
   (Darkest Hour first: ours is black).
4. **Rampage of the Valkyries: "each other player" is each opponent** (`Defined$ Opponent`): a
   teammate in a team game (Two-Headed Giant) doesn't sacrifice. Rulings (2021-02-05): "The last
   ability of Rampage of the Valkyries will trigger whenever any Angel you control dies, not just
   the one created by the first ability." and "As the last ability resolves, if it’s not your
   turn, the first player to choose a creature they control is the player whose turn it is. If it
   is your turn, the next player in turn order chooses first. In either case, each other player
   in turn order then chooses a creature they control, ..." Not pinned (ours is `EachOtherPlayer`).
5. **Questing Phelddagrif's {G}: "Target opponent creates a 1/1 green Hippo creature token."**
   Forge's token line has `TokenOwner$ Opponent` (every opponent) beside its target: in a
   multiplayer game each opponent gets a Hippo. No rulings. Not pinned.
6. **March from Velis Vel's haste is a copy exception** (`AddKeywords$ Haste` on the `Clone`
   line). Oracle: "... becomes a copy of target creature you control until end of turn and gains
   haste until end of turn." — gaining haste isn't part of the copy effect, so a later copy of one
   of those lands doesn't have haste (CR 707.2, 707.9b); in Forge it does. Rulings (ten of
   2024-06-07) about flashback and what the lands copy, none about haste. Not pinned.

## (c) Representation: mapping rules and vocabulary

New representation rules (each switchable with `--without`; absorption = rows that reappear
without the rule):

| rule | absorbed | class | what |
|---|---|---|---|
| `self-trigger-controller` | 102 | player | Forge's `TriggeredCardController` of a trigger on the source itself is the ability's controller (CR 603.3a); ours says you |
| `implicit-chooser` | 63 (115 rows changed) | player | a player who sacrifices, discards, searches or exiles from their own zone chooses what (CR 701.21a, 701.9a, 701.23a); one side names that chooser, the other leaves it implicit |
| `hidden-zone-choice-other` | 21 | player | "Its controller may search ...": our optional action by that player, Forge's hidden-zone search that player may fail (CR 701.23b) |
| `trigger-player-family` | 82 (120 rows changed) | player | "that player" of a triggered ability: the triggering player, the triggering object's controller, the active player of "each player's upkeep", the enchanted permanent's controller on that player's step |
| `forge-self-move-zones` | 44 | zone | a trigger or replacement on the object's own move from a non-battlefield zone: ours states the zone (CR 113.6k, 603.6, 603.10), Forge derives it from the event |
| `forge-cda-flag` | 8 | cda | Forge marks "~ has flash as long as ..." and "if kicked, it has split second" `CharacteristicDefining$` to make them work in every zone; CR 604.3a's CDAs define colors, subtypes, P/T |

Every row these rules absorb was read for `forge-self-move-zones` (all 44: "If ~ would be put into
a graveyard from anywhere" replacements with our `anywhere`, "When ~ is put into a graveyard
from anywhere" and "from your library" triggers with our `graveyard`); for the player rules
samples of 12–15 rows each (seed 2): all as described.

Vocabulary and tool fixes (the unit tests in `forge_compare/mod.rs` pin them):
`forge_compare_2_fields_from_a_script`, `cant_be_countered_functions_on_the_stack_only_for_the_spell_itself`,
`ours_forge_compare_2_fields_of_real_cards`:

* `forge-cant-happen-replacements` put every "can't be countered" replacement on the stack;
  only "this spell can't be countered" functions there (CR 113.6g), "Spells you control can't be
  countered" is a permanent's (22 false `zone` rows).
* A `Debuff`'s `Keywords$` were read as granted keywords (they're lost); our "loses flying"
  (`RemoveKeyword(KeywordKind)`, `LoseKeywordWithQuality`) wasn't recognized as a keyword at all.
* Forge's `AtEOT$` variants (`SacrificeCombat`, `YourExileUpkeep`, `YourSacrificeUpkeep`,
  `SacrificeCtrl`) were untranslated effects (`forge:AtEOT:...`); now the action plus the delayed
  trigger's event (end of combat, your next upkeep).
* Forge's `Forecast$ True`, `AdditionalActivationZone$`, `K:ETBReplacement`'s zone parameter and
  zone lists weren't read; our replacement effects' zones weren't compared.
* Cost parts now carry amounts (`sac#2 creature`): `cost` compares the parts without amounts as
  before, `cost-amount` the amounts of the parts both sides have.
* Alignment: equal costs including amounts, and equal zone and CDA flag, break ties (Thaumatog's
  two "Sacrifice a land/an enchantment" abilities and Master of Etherium's two statics were
  crossed).

The main remaining representation patterns, by class:

* `player` (413): Forge models "each player may [act]" with `RepeatEach`/`ChooseCard` and
  remembered players, ours with stored player sets (`unless@each-player, draw@chosen` vs
  `draw@each-player`); villainous choices, votes, secret choices and "for each player who ..."
  sets are `each:filtered` or `chosen` on one side and a Forge `Remembered`/`NonRemembered...`
  variable on the other; Forge's reveal/discard APIs embed the revealing player's choice that ours
  writes as `Sel::Choose`; "an opponent chooses" is ours `ChosenOpponent` (the controller picks
  the opponent, as the user's standing policy says, and as Forge's `Chooser$ Opponent` does via
  `chooseSingleEntityForEffect` by the activator) vs Forge `opp`; card-owner vs card-controller
  for cards in graveyards; seat directions; Forge's `Defined$` naming cards (`Remembered`) where
  ours names a player.
* `restriction` (117): untap limits (Static Orb, Winter Orb; Forge's mode not translated),
  "can be attached only to", Forge splitting "can't attack or block" with "can't crew", our
  custom behaviors (Serra Bestiary's tap abilities), "can block only creatures with flying"
  (ours `CanBlockOnly`, Forge `CantBlockBy` with the enchanted creature as blocker), alignment of
  two-sentence statics.
* `cost-amount` (39): "Remove all/one or more counters" and "any number of" (ours `X` with a
  condition, Forge a counting SVar), "Tap enchanted creature/land" (ours an attached-to filter,
  Forge its type), Forge's `LastDrawn`/`SameColor`/`Card.namedX` qualifiers.
* `copy-exception`, `created-trigger`, `token`, `loses`, `cda`: Forge's "becomes your choice of a
  3/3 or ..." as clone exceptions (Primal Clay family; ours `EnterAs`), Forge's extra
  leaves-the-battlefield cleanup triggers, keyword names ("bands with other"), changeling's and
  vanishing's expanded abilities on our tokens.

## (d) Judgment calls

None new. The comparison met one existing, decided entry: Gaea's Liege and Angry Mob
(`cda` 4 rows, `zone` 4 rows: Forge's statics are characteristic-defining and function in every
zone), which the register settles the other way: `conditional-pt-setting-not-cda`
(`docs/interpretations/characteristics-layers.md`, decided by the user, Nov 4: conditional
setting effects in layer 7b, battlefield only). Grist, the Hunger Tide ("As long as ~ isn't on the
battlefield, it's a 1/1 Insect creature ...") and Grand Master of Flowers are likewise conditional
(CR 604.3a(5)), not characteristic-defining in ours, characteristic-defining in Forge; both
engines apply Grist's ability outside the battlefield (ours `AnywhereExcept(Battlefield)`, as
its ruling of 2021-06-18 says: "Anywhere but on the battlefield, Grist is a Legendary
Planeswalker Creature — Grist Insect."), so the difference is only CR 613.3's ordering against
other type-changing effects outside the battlefield.

## Re-sweep

After a full `cargo test --workspace` with `MTG_STRUCTURE_LOG` (35,049 tests, all passing), Say
Its Name, Zenith Chronicler and Oft-Nabbed Goat were re-swept with `mtg-sim --every-card
--threads 2 --names target/names.txt` (all three cast, no failed games) and
`docs/verified-cards.tsv` was rewritten with `mtg-tools verified --logs target/structlog
--fuzz-from docs/verified-cards.tsv --report target/every-card-partial.tsv --write`. Changes:
Zenith Chronicler round-trip → **verified**; Say Its Name and Oft-Nabbed Goat stay compiled but
lose their "structure unexercised" check (only the round-trip check remains); Mila, Crafty
Companion // Lukka, Wayward Bonder: one fewer unexercised structure (the new pin test).

## Noise rates

| field | raw | after rules | absorbed | examined | ours bugs | Forge deviations | representation / tool |
|---|---|---|---|---|---|---|---|
| zone | 88 | 41 | 47 (53%) | 41 + 44 + whole-pool audit | 1 | 6 rows (1 pattern) | 30 (+4 decided entry) |
| player | 653 | 413 | 240 (37%) | 413 | 2 | 2 | 409 |
| cost-amount | 37 | 39 | -2 | 39 | 0 | 0 | 39 |
| restriction | 156 | 117 | 39 (25%) | 117 | 0 | 0 | 117 |
| copy-exception | 11 | 15 | -4 | 15 | 0 | 1 | 14 |
| created-trigger | 14 | 16 | -2 | 16 | 0 | 1 | 15 |
| cda | 15 | 7 | 8 | 7 | 0 | 1 | 2 (+4 decided entry) |
| loses, token | 15 | 14 | 1 | 14 | 0 | 0 | 14 |

(Negative absorption: some rules reshape abilities so that more pairs align and get compared —
e.g. `additional-cost` moves Forge's spell `Cost$` parts into the static that ours has.)

Over the new fields: 662 rows examined after rules, 3 bugs of ours (all in the "who" and "where"
fields: 1 per ~220 rows), 11 Forge deviations in 6 patterns (1 per ~60 rows), the rest
representation. forge-compare-1 found 1 bug of ours in ~4,000 examined rows of the coarse
fields; the finer static fields are ~20 times more productive, and every bug they found was a
misreading of the Oracle text visible in the compiled AST (a referent or a zone), the kind a
static comparison can see.

## Blind spots that remain

* Our named custom behaviors and procedures are opaque (they're not walked for players or
  restrictions); Forge's `Defined$` sometimes names cards, not players (manifest, cloak, connive,
  explore are excluded from `player` for that reason).
* Players chosen or filtered at resolution ("each player who ...", votes, villainous choices) are
  `each:filtered`/`chosen` on our side and a Forge variable on the other: the comparison can't
  tell whether the right players are in the set.
* Implicit choosers (a player choosing what they sacrifice or discard) aren't recorded on either
  side; an ability that wrongly made you choose an opponent's sacrifice would not show.
* Amounts are literal, `X` or `var`: what a variable amount counts is the `number-kind` class's
  (unchanged, 1,391 rows, mostly representation per forge-compare-1).
* Granted non-keyword abilities and the content of created triggers beyond their event are
  compared only through effect kinds.

## Phase 2 recommendation

**Not yet; one more static session first.** The scenarios proposed for Phase 2 (durations with no
stated end, "for as long as", requirement durations, mana-ability status, intervening ifs,
replacement/batching) were each checked statically by forge-compare-1 and this pass, and every
Forge deviation found there is pinned on our side by a test. A dynamic run of 30–50 scenarios
would mostly re-find those deviations and add AI- and choice-order noise to adjudicate, for 4–6
sessions. The static fields, by contrast, are still finding bugs of ours at about one per 220
rows, all of them referent or zone misreadings that are cheap to find in the compiled AST. A
better next step (one session): a referent sweep driven by the Oracle text and the AST, without
Forge — every "other" / "that player" / "its controller" / "each of those players" referent
whose antecedent isn't "you" (the class of both "each other player" bugs), every `AsPlayer` and
`ControllerOf(This)` in abilities any player may activate, and every implicit chooser — plus the
`player` class with filtered player sets expanded. If the coordinator still wants Phase 2 after
that, keep it to scenarios where a rule decides and the static summary is blind: replacement
ordering (CR 616.1), simultaneous triggers' APNAP order, and layer dependencies.

## Build and tests

`cargo build --workspace --all-targets` (no new warnings) and `cargo test --workspace` pass on the
branch (run with `MTG_STRUCTURE_LOG` for the re-sweep).

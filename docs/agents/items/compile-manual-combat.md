# compile-manual-combat: compile the 18 hand-written combat-procedure cards (G4)

Written Dec 2, 2026 from `docs/agents/compile-manual-plan.md` (section 5, item 4; section 3 row G4; section 4 hook
inventory; section 6 card table). Wave 2, parallel with `compile-manual-casting-costs` (both may add `GameRule`
variants: pull often and merge carefully in `ability.rs`, `game_rules.rs` and the pattern files). Builds on wave 1's
`StaticEffect::Rule(GameRule)` / `Effect::CreateRule`: read `GameRule`'s doc comment in `ability.rs` (the wave-2
recipe) and `docs/agents/items/compile-manual-rule-statics.md`. Plan size: L (3–4 sessions); **strong rules
judgment** (CR 506–511).

## SCOPE

The 18 G4 cards (file in `crates/mtg-engine/src/cards/`), with the hand-written block (plan section 6) and why it
was manual:

| Card | File | Block | Why manual |
|---|---|---|---|
| Arboria | arboria.rs | Creatures can't attack a player unless that player cast a spell or put a nontoken permanent onto the battlefield during their last turn. | can't attack a player who didn't cast a spell or put a nontoken permanent onto the battlefield during their last turn: unique |
| Become the Pilot | become_the_pilot.rs | Enchanted creature gets +2/+2 and can't be blocked unless it's attacking its owner or a permanent its owner controls. | can't be blocked unless attacking its owner or a permanent its owner controls: only this card |
| Butcher Orgg | butcher_orgg.rs | You may assign ~'s combat damage divided as you choose among defending player and/or any number of creatures they control. | divides its combat damage among defending player and their creatures (CR 510.1 exception): unique |
| Camouflage | camouflage.rs | This turn, instead of declaring blockers, each defending player chooses any number of creatures they control and divides them into a number of piles equal to the number of attacking creatures for whom that player is the defending player. Creatures those players control that can block additional creatures may likewise be put into additional piles. Assign each pile to a different one of those attacking creatures at random. Each creature in a pile that can block the creature that pile is assigned to does so. | replaces the declaration of blockers with piles assigned to attackers at random: only this card |
| Canal Courier | canal_courier.rs | Whenever ~ and another creature attack different players, ~ can't be blocked this combat. | triggers when it and another creature attack different players: only this card |
| Cunning Giant | cunning_giant.rs | If ~ is unblocked, you may have it assign its combat damage to a creature defending player controls. | an unblocked attacker may assign its combat damage to a creature defending player controls: only this card |
| Defensive Formation | defensive_formation.rs | Rather than the attacking player, you assign the combat damage of each creature attacking you. You can divide that creature's combat damage as you choose among any of the creatures blocking it. | the defending player assigns attacking creatures' combat damage: unique |
| General Jarkeld | general_jarkeld.rs | {T}: Choose two target blocked attacking creatures. If each of those creatures could be blocked by all creatures that the other is blocked by, each creature that's blocking exactly one of those attacking creatures stops blocking it and is blocking the other attacking creature. Activate only during the declare blockers step. | switches the blockers of two blocked attackers if each could be blocked by the other's: only this card |
| Master of the Wild Hunt | master_of_the_wild_hunt.rs | {T}: Tap all untapped Wolf creatures you control. Each Wolf tapped this way deals damage equal to its power to target creature. That creature deals damage equal to its power divided as its controller chooses among any number of those Wolves. | Wolves tapped by the effect damage the target, which divides its damage back among them: only this card |
| Peace Talks | peace_talks.rs | This turn and next turn, creatures can't attack, and players and permanents can't be the targets of spells or activated abilities. | two-turn duration ('this turn and next turn') for attack and targeting bans: unique |
| Pygmy Hippo | pygmy_hippo.rs | Whenever ~ attacks and isn't blocked, you may have defending player activate a mana ability of each land they control and lose all unspent mana. If you do, ~ assigns no combat damage this turn and at the beginning of your next main phase this turn, you add an amount of {C} equal to the amount of mana that player lost this way. | drains the defending player's lands and gives you the mana lost at your next main phase: only this card |
| Raging River | raging_river.rs | Whenever one or more creatures you control attack, each defending player divides all creatures without flying they control into a "left" pile and a "right" pile. Then, for each attacking creature you control, choose "left" or "right." That creature can't be blocked this combat except by creatures with flying and creatures in a pile with the chosen label. | defenders split into left and right piles; each attacker can be blocked only from its chosen side: only this card |
| Season of the Witch | season_of_the_witch.rs | At the beginning of the end step, destroy all untapped creatures that didn't attack this turn, except for creatures that couldn't attack. | "except for creatures that couldn't attack": needs which creatures could have been declared as attackers; only this card |
| Sorrow's Path | sorrows_path.rs | {T}: Choose two target blocking creatures controlled by the same opponent. If each of those creatures could block all creatures that the other is blocking, remove both of them from combat. Each one then blocks all creatures the other was blocking. | swaps what two blockers block: only this card |
| Suppressor Skyguard | suppressor_skyguard.rs | Whenever a player attacks you, if that player has another opponent who isn't being attacked, prevent all combat damage that would be dealt to you this combat. | an intervening "if" on an opponent of the attacking player not being attacked: only this card |
| Tahngarth, First Mate | tahngarth_first_mate.rs | Whenever an opponent attacks with one or more creatures, if ~ is tapped, you may have that opponent gain control of ~ until end of combat. If you do, choose a player or planeswalker that opponent is attacking. ~ is attacking that player or planeswalker. | joins the attacking opponent's side and attack: only this card |
| Vodalian War Machine | vodalian_war_machine.rs | When ~ dies, destroy all Merfolk tapped this turn to pay for its abilities. | destroys the Merfolk tapped this turn to pay for its own abilities: only this card |
| Winter's Chill | winters_chill.rs | Choose X target attacking creatures. For each of those creatures, its controller may pay {1} or {2}. If that player doesn't, destroy that creature at end of combat. If that player pays only {1}, prevent all combat damage that would be dealt to and dealt by that creature this combat. | a choice of three payments per creature with different outcomes: only this card |

Hooks these cards use today (plan section 4): `block_allowed` (Become the Pilot, Raging River; also used by
space_sculptor, shadow), `attack_declaration_ok` (Arboria, Peace Talks; also combat_limits, combat_requirements_2),
`combat_damage_assigner` (Defensive Formation; also banding), `assign_combat_damage` (Cunning Giant, Butcher Orgg),
`blocks_instead` (one card), plus whatever the other files implement (read each). A hook only these cards use is
removed; a hook other modules implement stays as the engine-side entry and the card's impl is replaced by a
compiled construct the engine reads (as wave 1 did).

## GOAL

1. Constructs (plan row): block declaration replaced by piles (Camouflage; `Effect::Piles` exists) and the
   left/right side restriction (Raging River); damage assignment among a chosen set (`AssignDamageAmong(Sel)`-style:
   Cunning Giant, Butcher Orgg); the defending player as assigner (Defensive Formation); swapping blockers
   (`ExchangeBlocks`-style: General Jarkeld, Sorrow's Path); damage divided back among a set (Master of the Wild
   Hunt); control change + joins the attack (Tahngarth); "attack different players" trigger (Canal Courier);
   "couldn't attack" predicate (Season of the Witch); "another opponent who isn't being attacked" condition
   (Suppressor Skyguard); can't-be-blocked-unless-attacking-owner (Become the Pilot); can't-attack-a-player-unless
   history (Arboria); "this turn and next turn" duration (Peace Talks); drain lands + assigns no combat damage +
   deferred mana (Pygmy Hippo); "Merfolk tapped this turn to pay for its abilities" (Vodalian War Machine; overlaps
   item 5's "tapped to pay for ~'s abilities" history value: build it here generally, item 5 reuses it); three-way
   payment per creature (Winter's Chill). Prefer `GameRule` variants for rule-modifying statics and effects with
   durations, `Restriction`s for attack/block restrictions, `TriggerCond`/`Condition`/`Filter`/`Value` additions for
   predicates, and `Effect` variants for one-shot procedures. Generalise each over its natural parameters; don't
   accept wordings the engine doesn't implement faithfully. No card-name special cases.
2. Grammar: patterns in new files under `oracle/patterns/` (e.g. `combat_procedures.rs`), one per wording.
3. Delete each compiled card file and its `KeywordRules` impl; remove hooks only these cards used and any doc
   comment naming them.
4. Renderer: the round-trip renderer renders each new construct.
5. Tests: keep `tests/cards/m_<card>.rs` for every card (keep their assertions unless they were wrong, and list
   every assertion changed and why); strengthen where the compiled form adds behaviour (multiplayer scopes, the
   two-turn duration ending at the right time, control returning at end of combat, etc.). Add grammar unit tests on
   neutral wordings.

## PER-CARD RECIPE

Probe each text first (`cargo run --release -q -p mtg-tools -- unsupported --card "Name" --raw`). Compile, delete the
file, keep the test, `mtg-tools manual-check` reports nothing, round trip renders it, then the incremental every-card
refresh for the compiled cards (CLAUDE.md "Incremental refresh", names file = the compiled cards) and `verified
--write` merges their tiers.

Size: the plan estimates 3–4 sessions. Land what is done and faithful; if a card can't be compiled faithfully in
this session, leave it manual and record it below under "REMAINING" with what's missing, so a successor session can
continue from this file.

## RULES NOTES

CR 506 (combat), 508 (declare attackers: 508.1, 508.1c–d requirements/restrictions, 508.4 put onto the battlefield
attacking / attacking without being declared), 509 (declare blockers, 509.1b–c), 510 (combat damage: 510.1a–d,
divide freely — no damage assignment order any more), 506.4 (removed from combat), 611.2 (durations), 613/800.4
(control change; 506.4 when control changes, the creature is removed from combat unless an effect says otherwise),
702.22 (banding: "rather than the attacking player" assignments), 605 (mana abilities), 106.4 (mana emptying),
802 (attacking multiple players). Read the actual text (`grep -n "^510.1" data/comprehensive-rules.txt`).

Every judgment call (incl. ones that only extend an existing behaviour by analogy) goes in the register
(`docs/interpretations/`), cited with `interp!`; regenerate with `mtg-tools interpretations --write`. Before
calling anything provisional because no ruling covers it, check EVERY ruling of the cards involved, of every
date, in `data/rulings.jsonl.gz`. Standing policies: "an opponent chooses" = the controller picks the opponent
unless text/ruling/CR says otherwise; rulings predating battles give way to the CR; pre-Dominaria "a player"
rulings are outdated in that part; a ruling contradicting Oracle text with no dated change gives way to Oracle.

## FILES THIS ITEM OWNS

`combat.rs`, `turn.rs` (duration), `until.rs`, `kw/mod.rs` (hook removals), new `oracle/patterns/combat_*.rs`, the
18 files in `src/cards/` and their `tests/cards/m_*.rs`; small additions in `ability.rs`, `game_rules.rs`,
`eval.rs`, `triggers.rs` (shared with wave-2 siblings: keep edits localized).

## DONE

All 18 compile with faithful tested behaviour (or are listed under REMAINING with reasons), `manual-check` clean,
`cargo test --workspace` green, round trip renders them, tiers refreshed, yield row written.

## REMAINING

Written Dec 3, 2026 by the session that compiled the item (branch `wip/compile-manual-combat`).

All 18 cards are compiled; none is left manual. Constructs (grammar in
`oracle/patterns/combat_procedures.rs`, wordings in `oracle/render/combat_procedures.rs`):

| Card | Construct |
|---|---|
| Become the Pilot | `Filter::AttackingOwner`; "[gets ...] and can't be blocked unless [condition]" (`unless_grammar.rs`: the condition on the last part only) |
| Arboria | `Restriction::CantAttackPlayer` with `PlayerFilter::Not(History(..))` over `HistoryWindow::PlayersLastTurn`; `TriggerCond::PutOntoBattlefield` (who put it there) |
| Peace Talks | `Duration::ThisTurnAndNextTurn` (becomes `EndOfTurn` as the next turn begins, `turn.rs`); `TargetRestriction::SpellsOrActivatedAbilities` |
| Canal Courier | `TriggerCond::AttackDifferentPlayers` |
| Suppressor Skyguard | intervening "if" `PlayerMatches(Each(other opponents not attacked))`; "this combat" prevention now lasts until end of combat (`replacement_grammar.rs`) |
| Season of the Witch | `Filter::CouldAttackThisTurn` (`TurnHistory::could_attack`, recorded as each declare attackers step begins) |
| Defensive Formation | `GameRule::AssignsCombatDamageOf` (read by `kw::combat_damage_assigner` before banding's hook) |
| Cunning Giant, Butcher Orgg | `GameRule::AssignsCombatDamageAmong` (the kw `assign_combat_damage` hook is removed) |
| Camouflage | `GameRule::BlockersByRandomPiles` for this turn (the kw `blocks_instead` hook is removed) |
| General Jarkeld, Sorrow's Path | `Effect::SwapBlocks` |
| Tahngarth, First Mate | `Effect::ChooseAttackedBy`, `Effect::BecomeAttacking` (after the compiled "you may have that opponent gain control of ~ until end of combat") |
| Vodalian War Machine | `Filter::TappedToPayForAbilitiesOf` (`TurnHistory::tapped_for_costs`, recorded as activated abilities' costs are paid in `casting.rs`) |
| Winter's Chill | an `AbilityPattern` for "For each of those creatures, its controller may pay {A} or {B}. If that player doesn't, [X]. If that player pays only {A}, [Y]." (nested `PayOptional`) |
| Pygmy Hippo | "you may have defending player activate a mana ability of each land they control and lose all unspent mana"; `vars::MANA_LOST` ("the amount of mana that player lost this way") |
| Master of the Wild Hunt | `Effect::DealDamageDividedAmong` (a followup to the Wolves' damage) |
| Raging River | `Effect::LeftRightPiles` |

Follow-ups for other items:

- `TurnHistory::tapped_for_costs` records permanents tapped to pay the costs of activated
  abilities activated through `casting.rs` (not mana abilities): item 5's "tapped to pay
  for ~'s abilities" value can read it, and extend the recording to mana abilities if a
  card needs it.
- The wordings are accepted as printed (and the neutral variants in
  `tests/cr/r506_combat_procedure_grammar.rs`); other subjects ("another Human") stay
  unsupported until a card needs them.
- Provisional register entry `could-block-judged-as-the-exchange-happens` (General
  Jarkeld judged like Sorrow's Path's rulings) awaits a decision.

Review (Dec 3):

- Season of the Witch's "couldn't attack" now also counts a creature whose cost to attack
  couldn't be paid as attackers were declared (CR 508.1); one whose cost could be paid
  could attack. Provisional entry `could-attack-if-its-cost-to-attack-could-be-paid`
  (the alternatives: every creature with a cost to attack couldn't, by 508.1d's analogy;
  or every one could, the hand-written reading) awaits a decision.
- `TurnHistory::tapped_for_costs` records only the permanents the costs tapped (untapped
  before the payment, tapped after it, including "tap rather than pay" ones), not a
  tapped permanent a cost used otherwise ("Remove two +1/+1 counters from a Soldier you
  control").
- Arboria's "who put it there" is the player the zone change records: who cast it,
  played it (CR 305.1) or performed the instruction that put it there, whoever controls
  that instruction (Oath of Druids' "that player puts", Second Sunrise's "each player
  returns", Show and Tell's "each player may put"; probed, Oath of Druids tested): the
  ruling's reading, not a judgment call. Pygmy Hippo's "If you do" after "you may have defending player ..." is
  true when you choose to, whatever was lost (CR 118.12), so the delayed mana ability is
  created for 0 mana too: the rule's reading.
  (Corrected Dec 24, judge-audit-3: that holds for a defending player who controls no lands. If they control lands and none
  can activate a mana ability, every one of them tapped for example, the drain can't be chosen at all: CR 118.3, 608.2d.)
- Blocks made by Camouflage's piles and by the exchanges of blocks are judged creature
  by creature (`can_block`), so the limits on how many creatures block an attacker
  (menace) aren't applied: provisional entries `camouflage-piles-judged-creature-by-creature`
  and (extended) `could-block-judged-as-the-exchange-happens` await a decision.

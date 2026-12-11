# nversion-combat-1: a clean-room reference implementation of combat

New crate `crates/mtg-combat-ref` (no dependency on `mtg-engine`; `mtg-data` only as a
dev-dependency for the citation macros), written from `data/comprehensive-rules.txt`, Oracle
text and Scryfall rulings alone. Clean room: nothing under `crates/mtg-engine`,
`crates/mtg-layers-ref`, `crates/mtg-replace-ref`, `crates/mtg-api`, `crates/mtg-sim`,
`crates/mtg-tools`, `docs/interpretations`, `docs/INTERPRETATIONS.md`,
`docs/agents/engine-gaps.md` or any combat report/item other than this item's file was read.

The crate's `README.md` is the full description: scope, JSON input format, API, decisions
and policies, and the readings taken. This report summarizes it.

## What it covers

- `check_attackers(state, decl)` (CR 508.1): 508.1a–c restrictions, 508.1b targets (players,
  planeswalkers, battles by protector; 310.9b; range of influence 801.3; attack multiple
  players 802; shared team turns 805.10), 508.1d requirements maximized by explicit search
  over every restriction-respecting, cost-free alternative (witness returned), bands
  (508.1e, 702.22c–d), costs (508.1h) against `max_payable`.
- `check_blockers(state, combat, decl)` (CR 509.1): who blocks what (509.1a, 310.9c, 802.4,
  805.10d), capacity ("an additional N", "any number"), every evasion keyword (flying/reach,
  shadow, horsemanship, fear, intimidate, skulk, landwalk, protection), filter-based "can't be
  blocked (except) by", menace and other blocker counts, Tromokratis, "can block only",
  "can't block (alone)", "no more than N can block", requirements (blocks if able, blocks X
  if able, Lure, must be blocked) maximized by explicit search, costs (509.1d).
- `Combat`: from declarations, band propagation (702.22h), blocked status (509.1h), removal
  from combat derived from the state (506.4).
- Combat damage: `has_first_strike_step` (510.4), `participants` per step (702.4c–d,
  702.7c), per-player `AssignmentRequest`s with each creature's options (510.1a–d, trample
  702.19b–f with damage already marked and other creatures' damage, deathtouch 702.2c,
  banding 702.22j–k, as-though-unblocked), `validate` (510.1e), `legal_assignments`
  (enumeration), results (120.3; lifelink one event per source 702.15e; infect, wither,
  toxic, loyalty, defense, deathtouch marks), `apply_step`, `run_combat_damage` with a
  callback between the two steps.
- `Policy`: `FirstLegal` (always-legal default) and `Scripted` (replays answers, validated;
  an illegal one is `CombatError::IllegalAnswer`).

## What it doesn't

State-based actions, triggered abilities, replacement/prevention effects (damage is
reported as assigned), effects that put creatures onto the battlefield attacking/blocking or
make creatures blocked (model them as a `Combat`), phasing/regeneration/"remove from combat"
effects (use `Combat::remove`), goad and "attacks [player] if able", last strike, 506.4d,
optional attack costs (508.1g), non-mana costs, Two-Headed Giant shared life.

## Readings

Nineteen, listed with rule numbers in the README's "Readings" section. The ones a
comparison is most likely to hit:

1. Costs vs requirements (508.1d/509.1c): the maximum is over restriction-respecting
   declarations that need no cost paid; paying never raises the bar.
2. Each requirement instance counts; Lure is one requirement per potential blocker; "must be
   blocked" one per instance.
3. Band evasion is checked on the declared pairs only; blocks then spread to the band.
4. Deathtouch damage from *any* source makes a blocker "assigned lethal damage" for another
   creature's trample.
5. Trample's "damage from other creatures being assigned" counts the same and earlier
   announcements in the step (APNAP; one announcement per player).
6. When banding makes the defending player assign an attacker's damage, it goes only among
   the blockers (no trample), and they decide "as though it weren't blocked".
7. Under shared team turns any defending team member may block creatures attacking a
   teammate's battle (805.10d over 310.9c).
8. "Can't attack alone" looks at the whole attacking team's declaration; "can't block alone"
   at the declaring player's.

## Tests

`cargo test -p mtg-combat-ref`: 103 tests in one binary (`tests/combat/`).

- CR examples: 12 `cr_example!` citations covering every example of 508.1c, 508.1d, 509.1b,
  509.1c, 510.1c, 702.14d, 702.15e, 702.19b (2), 702.19c, 702.22h, 702.164b. Not covered:
  508.2a, 509.3f (trigger timing, out of scope).
- Rules: 101 distinct rules cited with `cr!`/`cr_example!` (506–511, 120.3, 302.6, 306.8, 310.5–310.12a,
  702 combat keywords, 801.3, 802, 805.10).
- Rulings: 63 `ruling!` citations over 43 cards. Item-listed cards cited: Lure, Gaea's
  Protector, Propaganda, Ghostly Prison, Master of Cruelties, Archangel of Tithes, Crashing
  Boars, Crawlspace, Odric, Tromokratis, Ensnaring Bridge, Two-Headed Sliver, Goblin War
  Drums, Brave the Sands, Mirri the Cursed, Benalish Hero, Shelkin Brownie. Modeled without
  rulings (none about combat): Silent Arbiter, Guardian of the Gateless, Hundred-Handed One,
  Palace Guard, Mammoth Spider. Not used (no rulings in scope: prevention, triggers,
  counters): Kami of False Hope, Brothers of Fire, Varchild's War-Riders, Bloodcrazed
  Hoplite, Huatli's Raptor, Phage the Untouchable. Added: Thrasta, Domri Rade, Temur Battle
  Rage, Kor Blademaster, Kwende, Zacama, Rules Lawyer, Fog Bank, Divine Verdict, Engulfing
  Slagwurm, Choking Vines, Thorn Elemental, Archangel of Thune, Goldenhide Ox, Satyr Piper,
  Raging Kronch, Mogg Flunkies, Jackal Familiar, Gilt-Leaf Winnower, Thraben Foulbloods, Full
  Steam Ahead, Guul Draz Vampire, Farbog Revenant, Wei Strike Force, Merfolk Spy, Invasion of
  Azgol.
- A JSON round trip (state, declarations, combat, results, answers) and the README's
  examples parse.
- Mutation spot check: disabling the trample lethal-damage gate fails 8 tests; ignoring
  block costs in the requirement search fails 4.

## What nversion-combat-2 (the comparison harness) needs

1. **State export** from the engine, at declare-attackers, declare-blockers and the start of
   each combat damage step, into the README's `State` JSON: players (seat order, team,
   life, poison, range of influence), every permanent's computed characteristics (types,
   subtypes, supertypes, colors, P/T, loyalty, defense, marked damage, tapped,
   "controlled since the turn began", protector), and its combat-relevant abilities mapped
   to `Ability` values (incl. granted ones). Abilities with conditions (Hundred-Handed One's
   while monstrous, Archangel of Tithes's while untapped/attacking, Ensnaring Bridge's hand
   size) are exported as their current effect: an `Ability` on the creature or an `Effect`
   (`cant_attack` with `power_greater_than: hand size`, `attack_cost`, `block_cost`, ...).
   Abilities the model lacks should make the harness skip that state (or extend the model).
2. **Combat export**: attackers with target, defending player, `attacked_planeswalker`,
   blocked status; blockers with what they block; bands.
3. **Declarations**: compare the engine's legal-option generation (or a proposed
   declaration's acceptance) with `check_attackers`/`check_blockers` — both legality and, for
   illegal ones, that some violation exists; for requirement maximization, compare
   `max_obeyable` and use `witness` to show a better declaration. Keep states small: the
   search is capped at 2^22 alternatives.
4. **Damage**: at each step compare `has_first_strike_step`/`participants`, then replay the
   engine's assignments with `Scripted` (group the engine's per-creature choices by the
   player who made them, one `Assignment` per player per step in APNAP order; forced
   sources may be omitted). An `IllegalAnswer` means the engine allowed an illegal
   assignment; also check the engine's offered options against `legal_assignments` on small
   cases. Compare `StepResult.events`/`life_gained` (or `apply_step`'s state) with the
   engine's damage events before prevention/replacement — turn those off or skip states
   with them. Between steps, re-export the engine's state (it has performed SBAs) rather
   than using `run_combat_damage`'s callback.
5. **Readings** to reconcile with the engine's interpretation register: README readings 1–19.

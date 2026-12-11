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
  over every restriction-respecting alternative that pays no cost the declaration doesn't
  pay (witness returned), bands (508.1e, 702.22c–d), costs (508.1h) against `max_payable`.
- `check_blockers(state, combat, decl)` (CR 509.1): who blocks what (509.1a, 310.9c, 802.4,
  805.10d), capacity ("an additional N", "any number"), every evasion keyword (flying/reach,
  shadow, horsemanship, fear, intimidate, skulk, landwalk, protection), filter-based "can't be
  blocked (except) by", menace and other blocker counts, Tromokratis, "can block only",
  "can't block (alone)", "no more than N can block", requirements (blocks if able, blocks X
  if able, Lure, must be blocked) maximized by explicit search, costs (509.1d).
- `Combat`: from declarations, band propagation (702.22h), blocked status (509.1h), removal
  from combat derived from the state (506.4).
- Combat damage: `has_first_strike_step` (510.4), `participants` per step (702.4c–d,
  702.7c), per-player (under shared team turns per-team, 805.10f) `AssignmentRequest`s with
  each creature's options (510.1a–d, trample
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
   declarations that pay no cost the checked declaration doesn't pay; a player is never
   obliged to pay, but a creature whose cost is paid must still obey its requirements (a
   paid blocker must block a Lure creature). (Changed in review: the implementer's maximum
   over cost-free declarations let a paid creature ignore its requirements.)
2. Each requirement instance counts; Lure is one requirement per potential blocker; "must be
   blocked" one per instance.
3. Band evasion and requirements are checked on the declared pairs only; blocks then
   spread to the band.
4. Deathtouch damage from *any* source makes a blocker "assigned lethal damage" for another
   creature's trample.
5. Trample's "damage from other creatures being assigned" counts the same and earlier
   announcements in the step (APNAP; one announcement per player, or per team under shared
   team turns, 805.10f).
6. When banding makes the defending player assign an attacker's damage, it goes only among
   the blockers (no trample), and they decide "as though it weren't blocked".
7. Under shared team turns any defending team member may block creatures attacking a
   teammate's battle (805.10d over 310.9c).
8. "Can't attack alone" looks at the whole attacking team's declaration; "can't block alone"
   at the declaring player's.

## Tests

`cargo test -p mtg-combat-ref`: 111 tests in one binary (`tests/combat/`; 103 by the
implementer, 8 added in review).

- CR examples: 12 `cr_example!` citations covering every example of 508.1c, 508.1d, 509.1b,
  509.1c, 510.1c, 702.14d, 702.15e, 702.19b (2), 702.19c, 702.22h, 702.164b. Not covered:
  508.2a, 509.3f (trigger timing, out of scope).
- Rules: 103 distinct rules cited with `cr!`/`cr_example!` (506–511, 120.3, 302.6, 306.5c,
  306.8, 310.4c–310.9c, 702 combat keywords, 801.3, 802, 805.10).
- Rulings: 70 `ruling!` citations over 44 cards (63 over 43 before the review). Item-listed cards cited: Lure, Gaea's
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
  Azgol, Banding Sliver (review).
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
   `target_controller` (the attacked planeswalker's or battle's controller as attackers were
   declared), blocked status; blockers with what they block; bands.
3. **Declarations**: compare the engine's legal-option generation (or a proposed
   declaration's acceptance) with `check_attackers`/`check_blockers` — both legality and, for
   illegal ones, that some violation exists; for requirement maximization, compare
   `max_obeyable` and use `witness` to show a better declaration. Keep states small: the
   search is capped at 2^22 alternatives. It runs only when a requirement is in effect, so
   boards without requirements are never too large; with one, 23 potential attackers or
   about seven blockers facing eight attackers are, and such states should be skipped.
4. **Damage**: at each step compare `has_first_strike_step`/`participants`, then replay the
   engine's assignments with `Scripted` (group the engine's per-creature choices by the
   player who made them, one `Assignment` per player per step in APNAP order, or per team
   under shared team turns; forced sources may be omitted). An `IllegalAnswer` means the engine allowed an illegal
   assignment; also check the engine's offered options against `legal_assignments` on small
   cases. Compare `StepResult.events`/`life_gained` (or `apply_step`'s state) with the
   engine's damage events before prevention/replacement — turn those off or skip states
   with them. Between steps, re-export the engine's state (it has performed SBAs) rather
   than using `run_combat_damage`'s callback.
5. **Readings** to reconcile with the engine's interpretation register: README readings 1–19.

## Review

**Clean room: compliant.** The implementer's five commits touch only
`crates/mtg-combat-ref/**`, the root `Cargo.toml` (one workspace member added), `Cargo.lock`
(the new package only) and this report; the review added the yield row and the item file's
STATUS paragraph. The crate depends on `serde`
and `serde_json`, with `mtg-data` as a dev-dependency for the citation macros; nothing
imports `mtg-engine`, `mtg-layers-ref`, `mtg-replace-ref` or `mtg-api`. No identifier,
comment or file name refers to engine types, files or functions; the names `Decision`,
`Answer`, `Policy`, `FirstLegal` and `Scripted` come from the item file and CLAUDE.md. The
review read only the data files, `crates/mtg-data` (the citation macros) and the crate.

**Reference bugs found and fixed (5; not engine bugs, nothing was compared with the
engine):**

1. Costs and requirements (508.1d, 509.1c): the requirement maximum was computed over
   cost-free declarations only, so a creature whose cost was paid escaped its requirements:
   a blocker paying a block tax could block another attacker instead of a Lure creature, and
   paying for a creature to attack didn't make a must-attack creature that can't attack
   alone join it. The CR exempts a player from *paying*; it doesn't excuse a creature whose
   cost is paid. Now the maximum is over declarations that pay no cost (cost by cost, per
   creature) the checked declaration doesn't pay. README reading 1 rewritten.
2. The requirement search ran even with no requirement in effect, so any board of 23
   potential attackers, or about seven blockers facing eight attackers, failed with
   `SearchTooLarge` although there was nothing to obey. Now it returns 0 at once.
3. An attacked battle whose controller changed stayed in combat (506.4: "if its controller
   or protector changes"; Invasion of Azgol ruling): only the protector was compared. The
   combat now records `target_controller` as attackers are declared.
4. `apply_step` took loyalty and defense below 0 (306.5c, 310.4c: they count counters).
5. Under shared team turns each player announced combat damage separately, against 805.10f
   ("the active team announces how each attacking creature will assign its combat
   damage"), so a team's legal assignment (a trampler relying on the damage a teammate's
   creature assigns to the same blocker) was rejected. Now one decision per team
   (`AssignmentRequest.players`); README reading 19 rewritten. APNAP order also put the
   active player's teammates first without shared team turns (101.4; not observable).
   702.22j's chooser is now the attacking creature's defending player (508.5, 805.10e;
   reading 8), the banding blocker's controller outside shared team turns.

**Test errors (9):** rules cited that the tests didn't exercise: 702.111b (menace, in a
test of "except by three or more"), 702.90c (infect damage to a creature: now added),
802.4b (battle blocks), 508.4/508.4c (creatures put onto the battlefield attacking, not
modeled; now 506.4a and 510.1b), 310.12a (choosing a Siege's protector), 702.22j in Benalish
Hero's test (a banding blocker now added), 508.1 and 506.4c/509.1h in two JSON parsing
tests (citations removed); Shelkin Brownie's test passed whether or not losing "bands with
other" changed anything (rewritten: a Wolves band legal only with it).

**Mutants (25):** each of the five fixes reverted (six mutants: costs for attacks and for
blocks separately), each failing its new tests; 19 mutants of the implementer's logic
(shadow one way, deathtouch lethal off, 702.19c loyalty gate off, banding swap off, second
step ignoring who had first strike, block capacity 1, landwalk ignoring its land filter,
menace needing 1, band propagation off, skulk >=, intimidate without the artifact
exception, Tromokratis counting untapped creatures only, 702.19e off, lifelink per event,
blocked status not frozen, lethal ignoring marked damage, "as though unblocked" split,
trample to the player under 702.22j, `prior` not counted): 16 caught by the implementer's
tests, 2 (blocked status not frozen for a combat written without it; a split "as though
unblocked" answer) caught after the review added tests, 1 equivalent (`prior`: no later
announcement carries a trample or loyalty check, since 702.22j's attackers assign only to
blockers; it changes only the default answer).

**Readings changed or added:** 1 (costs, above), 4 (requirements are judged on the
declared pairs too, with a pinning test; Banding Sliver ruling added), 6 and 19 (team
announcements), 8 (defending player per 508.5/805.10e), 11 (controller change of an attacked
permanent), 12 ("no more than N can block" per declaring player, 802.4b). Checked and kept:
2, 5, 7 and 9 are real ambiguities with defensible readings (7 is the literal text of
702.22j; 9 takes the specific 805.10d over 310.9c); 3, 10 and 11 are implementation notes;
13 (the glossary's "lethal damage" and the Rules Lawyer ruling), 14 (Tromokratis ruling),
15 (508.5), 16 (702.22c), 17 (120.3g; Archangel of Thune ruling) and 18 (510.1a) apply the
text as written. Debatable, a reasonable judge could go the other way: 1 (a cost that is
paid), 4 (requirements on declared pairs), 5, 7.

**Tests added (8) and citations:** paid costs and requirements (attack; the Lure test
extended for blocks), no-requirement boards for attacks and blocks, requirements on
declared pairs in a band, battle and planeswalker removal on a controller change (Invasion
of Azgol), loyalty/defense floor, team announcements, Banding Sliver (two rulings); Thorn
Elemental's "can't split" ruling, two Divine Verdict rulings (a blocking/attacking creature
stays one when what it blocked or attacked leaves) and Invasion of Azgol's defense ruling
cited by tests that now assert them. Clippy's two warnings fixed.

**Remaining gaps:** the requirement search is exponential (see above); requirements and
restrictions about a specific player or attacker ("attacks [player] if able", goad,
attacker-specific block costs as in Nessian Boar's ruling) aren't modeled; 506.4d; whether a
block that spreads through a band obeys a requirement about the bandmate is a reading
(4), not settled by the CR. Banding Sliver's ruling on "damage assignment order" is outdated
(510.1c–d) and stays uncited; it isn't listed in docs/RULING_DISCREPANCIES.md (outside this
item's files).

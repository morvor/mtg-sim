# mtg-combat-ref — a clean-room reference implementation of combat

A small, explicit model of Magic combat (CR 506–511 and the combat keywords of CR 702),
written from the Comprehensive Rules text in `data/comprehensive-rules.txt` (effective
2026-11-06; see "Rules version"), card Oracle text and Scryfall rulings alone, without
looking at the engine.
It is an oracle for differential testing: a harness (nversion-combat-2) extracts states
from `crates/mtg-engine`, feeds them here as JSON, and compares the results.

It prefers obviously-correct over fast: requirement maximization (508.1d, 509.1c) is an
explicit search over every alternative declaration, and damage assignments can be
enumerated outright and checked one by one.

## Rules version

The crate was written from the CR effective 2026-09-25 and compared with the one effective
2026-11-06 on 2026-12-23. No rule the crate cites was renumbered, and none changed in
substance: 508.1, 509.1 and 510.1e now refer to rule 734, "Handling Illegal Actions" (it was
733), and the others are word for word the same. The one new combat rule, 508.4e (several
effects putting one creature onto the battlefield attacking), is about a step the crate
leaves to its caller (see "Out of scope"). No behaviour changed.

## Scope

Covered:

- **Declare attackers (508.1)**: who can attack (508.1a: untapped, not a battle, haste or
  continuous control since the turn began, 302.6), what can be attacked (506.2, 508.1b:
  defending players, planeswalkers they control, battles they protect; 310.9b; 801.3 range
  of influence; 802 attack multiple players; 803 attack left and attack right, so Grand
  Melee's combats (807.2: range of influence 1 and attack left; each turn marker's combat is
  a state of its own); 809.3c Emperor's "only an opponent seated immediately next to them";
  805.10 shared team turns), restrictions
  (defender, "can't attack", "can't attack alone", "can only attack alone", "no more than N
  creatures can attack (you)", can't-attack effects with a filter such as Ensnaring Bridge),
  requirements ("attacks each combat if able", every instance counted; requirements about a
  specific player or permanent: "attacks [that player / you / Gideon Jura] if able", "attacks
  a player other than [X] if able", goad by one or several players (701.15), and the
  player-level "[player] must attack [you or a planeswalker you control] with at least one
  creature") maximized without violating restrictions or paying a cost the declaration
  doesn't pay, requirements whose condition is another creature attacking ("if a creature
  you control attacks, this creature also attacks if able", "if this creature attacks, all
  creatures you control attack if able"), restrictions needing others to attack ("can't
  attack unless [N] other [filter] creature(s) also attack"), restrictions on what a creature may attack ("can't attack [you / its owner /
  planeswalkers you control]", "can attack only [X]", "creatures [with a filter] can't attack
  [player]", "[player or permanent] can't be attacked", "no more than N creatures can attack
  [a planeswalker / you]", "can't attack a player it has already attacked this turn"), bands (508.1e,
  702.22c–d), and costs to attack (508.1h: per-creature costs and taxes such as
  Propaganda, Archangel of Tithes, Norn's Annex, War Tax, Flooded Woodlands; generic,
  colored and Phyrexian mana, life, sacrifices, taps, discards and opaque "other" costs; a
  cost of {0} is a cost) with the costs listed per creature, the total, and whether each
  player can pay their share (a maximum of mana, or the mana sources, hand and other
  payments the declaration lists).
- **Declare blockers (509.1)**: who can block what (509.1a, 310.9c, 802.4, 805.10d), how
  many creatures a creature can block ("an additional N", cumulative; "any number"),
  evasion (flying/reach, shadow, horsemanship, fear, intimidate, skulk, landwalk with a land
  filter, protection incl. from everything and from a player), exceptions to evasion for a
  blocker or for all blockers ("can block [attackers] as though they didn't have [ability]",
  "can block [attackers] as though it had [ability]", Quagmire's "creatures with swampwalk can
  be blocked as though they didn't have swampwalk", 609.4), "can block as though it were
  untapped", "can't be blocked (except) by [filter]", "can't be blocked", menace and "except by N or more", "by more than N",
  Tromokratis's "unless all creatures defending player controls block it", "can block only
  creatures with [filter]", "can't block", "can't block alone", "can't block unless [N] other [filter]
  creature(s) also block", "no more than N can block",
  requirements ("blocks each combat if able", "blocks [creature] if able", Lure's "all
  creatures able to block it do so", "must be blocked if able", "must be blocked by [a
  creature with a quality / two or more creatures / exactly one creature] if able")
  maximized, and costs to
  block (509.1d) as for attacks, including costs keyed to the attacker blocked (Hipparion's
  "can't block creatures with power 3 or greater unless you pay {1}", Awesome Presence's
  "can't be blocked unless defending player pays {3} for each creature blocking it", Heat
  Wave's tax on nonblue creatures blocking your creatures).
- **The combat**: attacking/blocking creatures, blocked status that survives the loss of
  all blockers (509.1h), band propagation of blocks (702.22h), removal from combat derived
  from the state (506.4, 506.4c, 506.4e, 702.22f), including an attacked planeswalker or
  battle whose controller changes.
- **Combat damage (510)**: whether there is a first-strike step (510.4), which creatures
  assign damage in each step (incl. gaining/losing first strike or double strike between
  steps, 702.4c–d, 702.7c), each creature's assignment options (510.1a–d: divide freely,
  no damage assignment order), trample (702.19b, lethal damage counting damage already
  marked and damage assigned by other creatures in the same step), deathtouch making 1
  lethal (702.2c), trample over planeswalkers (702.19c, e, f), blocked creatures with no
  blockers (510.1c, 702.19d), "assigns damage equal to its toughness", "assigns no combat
  damage", "as though it weren't blocked" (optional, per creature, or mandatory as with
  Outmaneuver), Cunning Giant's "assign its combat damage to a creature defending player
  controls", banding's swap of who assigns (702.22j–k) and Defensive Formation's ("rather
  than the attacking player, you assign the combat damage of each creature attacking you"), the
  whole assignment checked at once (510.1e), and the results (120.3: life loss, poison from
  infect and toxic, loyalty and defense counters removed, damage marked, -1/-1 counters from
  wither/infect, deathtouch marks, lifelink as one life-gain event per source, 702.15e;
  loyalty and defense never go below 0), all following the damage actually dealt.
- **Prevention and replacement of combat damage (510.2, 120.4b, 614, 615, 616, 702.16e)**:
  protection's prevention (of a permanent's `protection` abilities, and a player's
  `protection`), "prevent all combat damage [by sources matching a filter] [to targets]"
  (Fog, Fog Bank, Holy Day), "prevent N of that damage" (615.10), prevention shields
  "prevent the next N damage that would be dealt to [player or permanent] this turn" (615.7,
  used up across the two combat damage steps), "deals double / triple that damage instead"
  (Furnace of Rath, Dictate of the Twin Gods, Fiery Emancipation, Gratuitous Violence, with
  source and recipient filters), "deals that much damage plus N instead" (Torbran), and
  "damage can't be prevented" (615.12). Damage is assigned unmodified and modified as it's
  dealt; when several effects apply, the affected player or the affected permanent's
  controller chooses the order (616.1) and which simultaneous damage a shield prevents
  (615.7): every distinct result is listed and a policy picks one.

Out of scope (say so in any comparison):

- State-based actions (no creature dies; `run_combat_damage` takes a `between` callback
  where a harness performs them between the two damage steps), triggered abilities
  (rampage, flanking, provoke's trigger, "whenever ... attacks", Master of Cruelties's
  trigger: model their *results* in the state instead). Replacement and prevention effects
  other than those listed above: redirection (614.9: Soltari Guerrillas, "the next time
  ... deals combat damage to an opponent, it deals that damage to target creature
  instead"), "the next time [a source] would deal damage" (615.8), prevention with an
  additional effect (615.5: only the prevention part can be modeled), effects on the
  results of damage (120.4c: life loss or counters replaced), and excess-damage effects
  (120.4a).
- Effects that put creatures onto the battlefield attacking or blocking, reselect what a
  creature attacks, or make a creature blocked/unblocked are modeled only as states: write
  the resulting `Combat` (e.g. `blocked: true` with no blockers for Choking Vines, and for
  the whole band, 702.22i). What a creature put onto the battlefield attacking attacks (508.4)
  is the caller's to work out, including when several effects put it there, each with its own
  specification of what it's attacking (508.4e: all of them apply, in any order): write the
  one `target` that results. The crate doesn't check that choice.
- Phasing, regeneration and "remove from combat" effects: use `Combat::remove`.
- Last strike, and 506.4d's blocking planeswalker. Optional costs as a creature attacks (508.1g, e.g. enlist).
  Special actions that make an effect stop applying (Lost in Thought's "exile three cards
  from their graveyard ... to ignore this effect") aren't costs to attack: write the state
  after the choice.
- Two-Headed Giant shared life (810.9): damage and life are per player. For life payments
  write the team's life total as each member's `life` (810.9a); two members' payments in one
  declaration aren't checked against it together (810.9b).

## API

```rust
use mtg_combat_ref::*;

let state: State = State::from_json(json)?;
let check: DeclarationCheck = check_attackers(&state, &attack_decl)?;   // 508.1
let mut combat = Combat::from_attack(&state, &attack_decl)?;
let check: DeclarationCheck = check_blockers(&state, &combat, &block_decl)?; // 509.1
combat.add_blocks(&state, &block_decl)?;

has_first_strike_step(&state, &combat);                         // 510.4
participants(&state, &combat, &DamageStep::FirstStrike);
let step: StepResult = damage_step(&state, &combat, DamageStep::Only, &mut FirstLegal)?;
let after: State = apply_step(&state, &step);
let all: CombatDamage = run_combat_damage(&state, &combat, &mut policy, &mut |s, c| { /* SBAs */ })?;
legal_assignments(&state, &request, cap)?;                       // every legal answer
validate(&state, &request, &answer)?;                            // 510.1e
```

- `DeclarationCheck { legal, violations, requirements, obeyed, max_obeyable, total_cost,
  total, costs }`: `costs` lists each cost the declaration incurs (`CostItem { creature,
  player, target, part, cost }`, `part` saying where it comes from: `{"own": i}` (the
  creature's ability at index i), `{"own_against": [i, attacker]}`, `{"attacker_ability":
  [attacker, i]}`, `{"effect": i}`), `total` is their sum as a `Cost`, and `total_cost` its
  mana symbols (for generic costs, the mana). `attack_costs(state, creature, target)` and
  `block_costs(state, creature, attackers)` list the costs of one creature;
  `attack_cost`/`block_cost` (mana symbols; `block_cost` counts only costs that don't depend
  on what it blocks) are kept for mana-only callers.
  Every violated restriction is listed with its reason (`Flying { attacker, blocker }`,
  `Menace { attacker, blockers }`, `CantAttackAlone { creature }`, `CostUnaffordable {
  total, max_payable }` (total mana symbols over `max_payable`), `CostUnpayable { player,
  total, reason }` (that player's share against their `resources`), ...), and when fewer requirements are obeyed than possible,
  `AttackRequirementsNotMaximized { obeyed, max, witness }` /
  `BlockRequirementsNotMaximized { .. }` with a declaration that obeys `max`. For a legal
  declaration, `requirements` lists every requirement in effect and whether it's obeyed.
- Malformed input (unknown ids, several opponents but no defending player chosen) is a
  `CombatError::InvalidState`; a search over more than `SEARCH_CAP` (2^22) alternatives is
  `CombatError::SearchTooLarge`. The requirement search runs only when some requirement is
  in effect; with one, 23 potential attackers, or seven potential blockers each able to block
  any of eight attackers, are already too many. `damage_choices` fails the same way when one
  recipient's orderings and shield splits pass `replace::OUTCOME_CAP` (2^20).

### Decisions and policies

Each combat damage step asks one `Decision::AssignCombatDamage(AssignmentRequest)` per
player who assigns damage, in APNAP order: the active player first, then the others in turn
order (510.1, 802.5). Under shared team turns each team announces as one (805.10f): one
request per team, the active team first; `players` lists the team and `chooser` is its first
member. A request lists, sorted by id, every creature those players assign for (their
attackers or blockers, plus the other side's creatures that banding hands them, 702.22j–k),
each with its `chooser` (the player who assigns its damage: its controller, the other player
under banding, or the player a Defensive Formation effect names for creatures attacking them),
`amount`, allowed `recipients`, `alternative_recipients` (Cunning Giant: all of its damage
may instead go to one of these), `blockers` (for the trample check),
`over_planeswalker` (702.19c), `deathtouch` and `as_though_unblocked`; the damage already
announced this step (`prior`); and a legal `default`.

A `Policy` answers with an `Answer::AssignCombatDamage(Assignment)`. `FirstLegal` returns the
default: each creature in id order assigns lethal damage to its blockers (or the attackers
it blocks) in id order, then any excess to what it attacks (trample; trample over
planeswalkers: the planeswalker up to its loyalty, then its controller), else to the first
creature. `Scripted` replays a list of answers (optionally falling back to the default when
it runs out) — that's how a harness replays the engine's choices: group the engine's
per-creature assignments of a step by the player (or, under shared team turns, the team) who
made them. Sources with exactly one
possible assignment may be omitted from an answer. `as_though_unblocked` in an answer is the
choice "may assign as though it weren't blocked" (`as_though_unblocked` in its options); a
creature with `assigns_as_though_unblocked` already assigns as an unblocked one (its options
are an unblocked creature's), so its answer leaves the flag unset.

After all assignments of a step, for each recipient that some prevention or replacement
effect applies to, `damage_choices(state, assigned)` builds a `DamageEffectsRequest {
recipient, chooser, pieces, shields, outcomes }`: `pieces` lists each source's damage to it
(`source`, `assigned`, and the `effects` that apply: `{"protection": i}` (the permanent's
ability at index i), `{"player_protection": i}`, `{"effect": i}` (in `state.effects`)),
`shields` each prevention shield on it with what it has left, and `outcomes` every distinct
legal result (`DamageOutcome { dealt, shields_left }`, `dealt` in `pieces` order), sorted.
When there are several, the policy is asked `Decision::ApplyDamageEffects(request)` (in APNAP
order of the choosers, 616.1) and answers `Answer::ApplyDamageEffects(outcome)`, one of them;
`FirstLegal` takes the first (the least damage to the first piece). `Scripted` answers these
from its `dealt` list (`[{"source", "to", "amount"}]`, the damage a harness saw dealt in the
step being run: use one `Scripted` per step, with `damage_step`, when both steps of a
first-strike combat have such choices) when given: the first outcome dealing exactly that,
else `CombatError::PolicyFailed` (the damage isn't a legal result); without `dealt` it takes
the next answer. Outcomes dealing the same damage can differ in what the shields keep (a
shield applied before a "prevent all" is used up for nothing); `Scripted` then takes the
first, which keeps the least, so a harness that saw the shields keep more writes those
remainders into the next step's state. Decisions are numbered (`Policy::decide`'s `index`)
in the order asked within the step; a choice with one outcome isn't asked. A harness can
also call `damage_choices` directly and check the engine's damage is among `outcomes`. `StepResult`
records each request with the outcome taken (`damage_effects`); each `DamageEvent` has the
damage dealt (`amount`) and `assigned`; damage prevented to 0 makes no event; `apply_step`
writes the shields' remainders into the state.

Every answer is validated; an illegal one
fails the step with `CombatError::IllegalAnswer { decision, reason }`.

## JSON format

A `State`:

```json
{
  "active_player": 1,
  "players": [{"id": 1, "life": 20}, {"id": 2, "life": 20}],
  "permanents": [
    {"id": 10, "controller": 1, "types": ["creature"], "colors": ["green"],
     "power": 5, "toughness": 5, "abilities": ["trample", "deathtouch"]},
    {"id": 11, "controller": 1, "types": ["creature"], "power": 2, "toughness": 2,
     "abilities": [{"landwalk": {"subtype": "Island"}}]},
    {"id": 20, "controller": 2, "types": ["creature"], "power": 2, "toughness": 3},
    {"id": 21, "controller": 2, "types": ["creature"], "power": 1, "toughness": 1,
     "abilities": [{"can_block_only": {"has": "flying"}}]},
    {"id": 30, "controller": 2, "types": ["land"], "subtypes": ["Island"],
     "supertypes": ["Basic"]},
    {"id": 40, "controller": 2, "types": ["planeswalker"], "loyalty": 3}
  ],
  "effects": [{"attack_cost": {"player": 2, "amount": 2}}]
}
```

- `players` (seat/turn order): `id`, `team` (teammates share one; omitted: no team),
  `life`, `poison`, `range_of_influence` (seats; omitted: unlimited), `protection`.
- `permanents`: `id`, `controller`, `owner`, `name`, `types` (`artifact`, `battle`,
  `creature`, `enchantment`, `kindred`, `land`, `planeswalker`), `subtypes`, `supertypes`,
  `colors` (`white` `blue` `black` `red` `green`), `power`, `toughness`, `loyalty`,
  `defense`, `damage` (marked), `deathtouch_damage`, `tapped`,
  `controlled_since_turn_start` (default `true`), `protector` (battles), `goaded_by` (the
  players who goaded it, 701.15; duplicates count once), `attacked_players_this_turn` (the
  players it attacked in earlier combats this turn), `sector` (702.158b: `"alpha"`, `"beta"`,
  `"gamma"`), `abilities`. All but `id` and
  `controller` default.
- `abilities`: strings for `flying`, `reach`, `menace`, `shadow`, `horsemanship`, `fear`,
  `intimidate`, `skulk`, `cant_be_blocked`, `cant_be_blocked_unless_all_block`,
  `must_be_blocked_if_able`, `all_able_must_block`, `can_block_any_number`, `cant_block`,
  `cant_block_alone`, `blocks_each_combat_if_able`, `defender`,
  `can_attack_as_though_no_defender`, `cant_attack`, `cant_attack_alone`,
  `can_only_attack_alone`, `attacks_each_combat_if_able`, `haste`, `vigilance`, `banding`,
  `first_strike`, `double_strike`, `trample`, `trample_over_planeswalkers`, `deathtouch`,
  `lifelink`, `infect`, `wither`, `assigns_damage_equal_to_toughness`,
  `assigns_no_combat_damage`, `may_assign_as_though_unblocked`,
  `assigns_as_though_unblocked` (no choice: Outmaneuver, Predatory Focus once chosen),
  `may_assign_to_defending_players_creature` (Cunning Giant); objects for
  `{"landwalk": filter}`, `{"protection": filter}`, `{"cant_be_blocked_except_by": filter}`,
  `{"cant_be_blocked_by": filter}`, `{"min_blockers": n}`, `{"max_blockers": n}`,
  `{"can_block_additional": n}`, `{"can_block_only": filter}`, `{"must_block_if_able":
  attacker_id}`, `{"block_cost": n}`, `{"attack_cost": n}`, `{"bands_with_other": filter}`,
  `{"toxic": n}`, `{"block_cost_against": {"attackers": filter, "cost": cost}}` (Hipparion),
  `{"blockers_pay": cost}` (on the attacker: Awesome Presence), `{"must_be_blocked_by":
  {"filter": filter, "at_least": n, "at_most": n}}` (Slayer's Cleaver: `{"filter":
  {"subtype": "Eldrazi"}}`; Gorm the Great: `{"at_least": 2}`; Nacatl War-Pride:
  `{"at_most": 1}`; obeyed when the number of creatures declared to block it that match the
  filter is within the bounds; `filter` defaults to `"any"`, `at_least` to 1), `{"attacks_if_able": targets}` ("attacks [targets] if able": one
  requirement, obeyed only by attacking one of them), `{"cant_attack_targets": targets}`
  ("can't attack [targets]"; "can attack only X" is `{"not": X}`),
  `"cant_attack_player_attacked_this_turn"` (Port Razer, Bloodthirster: reads
  `attacked_players_this_turn`),
  `{"can_block_as_though_lacking": {"ability": ability_ref, "attackers": filter}}` (Aetherflame
  Wall, Aether Web, Street Savvy), `{"can_block_as_though_had": {"ability": ability,
  "attackers": filter}}` (Dragon Hunter: `{"ability": "reach", "attackers": {"subtype":
  "Dragon"}}`; Heartwood Dryad), `"can_block_as_though_untapped"` (Masako's grant),
  `{"attacks_if_another_attacks": filter}` (Ekundu Cyclops, "if a creature you control
  attacks": `{"controlled_by": its controller}`, which only matters when a teammate's creatures
  attack too, under shared team turns),
  `{"cant_attack_unless_others_attack": {"filter": filter, "at_least": n}}` and
  `{"cant_block_unless_others_block": {"filter": filter, "at_least": n}}` (Scarred Puma, Okk:
  `{"power_greater_than": its power}`, Orcish Conscripts: `"at_least": 2`; `filter` defaults
  to `"any"`, `at_least` to 1). Repeat an ability for several instances.
- An `ability_ref` is an ability (`"shadow"`, `{"landwalk": {"subtype": "Swamp"}}`: exactly
  that one) or a bare name (`"landwalk"`: every ability with that name).
- Costs: a number is generic mana; otherwise `{"generic": n, "colored": [color, ...],
  "phyrexian": [color, ...], "life": n, "sacrifice": [objects], "tap": [objects], "discard":
  n, "other": [string]}` (every field optional), where objects are `{"count": n (default 1),
  "filter": filter (default "any"), "not_declared": bool}` among the paying player's
  permanents. An {X} in a combat cost already has its value (write it into `generic`).
  `"attack_cost"` and `"block_cost"` abilities take a cost (Hollow Warrior: `{"tap":
  [{"filter": {"type": "creature"}, "not_declared": true}]}`; Leviathan: `{"sacrifice":
  [{"count": 2, "filter": {"subtype": "Island"}}]}`).
- Targets (sets of players and permanents, absolute: write "you", "its owner", "the chosen
  player" as ids): `"any"`, `"any_player"`, `{"player": p}`, `{"players": [p, ...]}`,
  `{"player_other_than": [p, ...]}`, `{"permanent": id}`, `{"permanents": filter}`,
  `{"any_of": [targets]}`, `{"not": targets}`. "You or a planeswalker you control" is
  `{"any_of": [{"player": 2}, {"permanents": {"all": [{"type": "planeswalker"},
  {"controlled_by": 2}]}}]}`.
- Filters: `"any"`, `{"color": c}`, `"colorless"`, `{"type": t}`, `{"subtype": s}`,
  `{"supertype": s}`, `{"name": s}`, `{"has": ability_name}`, `{"power_at_least": n}`,
  `{"power_at_most": n}`, `{"power_greater_than": n}`, `{"toughness_at_least": n}`,
  `{"toughness_at_most": n}`, `{"controlled_by": player}`, `"tapped"`, `{"not": f}`,
  `{"all": [f]}`, `{"any_of": [f]}`, `{"ids": [id, ...]}` (exactly those permanents: how the
  differential harness writes a filter the engine evaluated).
- `effects` (from other permanents; all instances apply): `{"max_attackers": n}`,
  `{"max_blockers": n}`, `{"max_attackers_against": {"player": p, "max": n}}`,
  `{"cant_attack": filter}`, `{"cant_block": filter}`, `{"attack_cost": {"player": p,
  "planeswalkers": bool, "targets": targets, "creatures": filter, "amount": cost}}` (each of
  `player`/`planeswalkers`, `targets` covers targets; with neither `player` nor `targets`, it
  taxes attacking anything; `creatures` defaults to `"any"`), `{"block_cost": {"amount": cost,
  "blockers": filter, "attackers": filter}}` (once per blocker matching `blockers` that blocks
  an attacker matching `attackers`; both default to `"any"`),
  `{"cant_attack_target": {"creatures": filter, "targets": targets}}` (Form of the Dragon,
  Reverence, Chronomantic Escape), `{"attack_requirement": {"creatures": filter, "targets":
  targets}}` (Taunt, Gideon Jura, Kardur: one requirement per matching creature an attacking
  player controls; `"targets": "any"` is plain "attacks if able"), `{"player_must_attack":
  {"player": p, "targets": targets}}` (Trove of Temptation, Seeker of Slaanesh: one
  requirement while `p` is an attacking player, obeyed by any creature `p` controls attacking
  one of the targets).
- Effect `"blocked_only_within_sector"` (Space Beleren's +1: an attacker with a sector can be
  blocked only by creatures in the same sector, 702.158e).
- Effect `{"max_attackers_at": {"targets": targets, "max": n}}` ("no more than N creatures can attack
  [targets]": Tomik gives each planeswalker one, `{"permanent": id}`; Mirri, Weatherlight
  Duelist: you). "[Player or permanent] can't be attacked" is `cant_attack_target` with
  `"creatures": "any"`.
- Effect `{"attack_requirement_if": {"creatures": filter, "if_attacks": filter}}` (Viashino Bey:
  `{"creatures": {"controlled_by": 1}, "if_attacks": {"ids": [bey]}}`; War's Toll): each
  matching creature of an attacking player attacks if able when another creature matching
  `if_attacks` attacks.
- Effect `{"assigns_attackers_damage": {"player": p}}` (Defensive Formation: `p` assigns the combat
  damage of each creature attacking `p`, making every choice, trample's included).
- Effects on damage: `{"prevent_damage": {"sources": filter, "to": targets}}` (Fog: `{}`),
  `{"prevent_some_damage": {"sources": filter, "to": targets, "amount": n}}` (615.10),
  `{"prevention_shield": {"to": target, "amount": n}}` (615.7; `target` is `{"player": p}`
  or `{"permanent": id}`), `{"multiply_damage": {"sources": filter, "to": targets, "factor":
  2}}`, `{"add_damage": {"sources": filter, "to": targets, "amount": 2}}` (Torbran),
  `{"damage_cant_be_prevented": {"sources": filter}}`. `sources` defaults to `"any"`, `to` to
  `"any"`. A player's `protection` is a list of filters (`["any"]`: from everything).
- Effect `{"blockable_as_though_lacking": {"ability": ability_ref, "attackers": filter, "blockers":
  filter}}` (Quagmire, Undertow, Lord Magnus, Staff of the Ages; filters default to `"any"`).
- Goad: write the goaders in `goaded_by`; "attacks each combat if able and attacks a player
  other than you if able" from a non-goad effect (Kardur, Maximum Carnage) is two
  `attack_requirement` effects (`"any"`, `{"player_other_than": [you]}`) or the abilities
  `"attacks_each_combat_if_able"` and `{"attacks_if_able": {"player_other_than": [you]}}`.
- `options`: `attack_multiple_players`, `shared_team_turns`, `attack_left`, `attack_right`
  (803.1: the only defending player is the neighbor in that direction, if an opponent),
  `attack_adjacent_only` (809.3c), `defending_player` (the
  opponent chosen at the beginning of combat, 506.2a).

Declarations:

```json
{"attackers": [{"creature": 10, "target": {"player": 2}},
               {"creature": 11, "target": {"permanent": 40}}],
 "bands": [], "max_payable": 2}
{"player": 2, "blockers": [{"creature": 20, "attackers": [10]}], "max_payable": 0}
```

Declarations may list `resources`, what paying players can pay with (508.1i-j, 509.1e-f):
`[{"player": 1, "mana": [{"colors": ["blue"], "permanent": 30}, {"colors": [], "amount": 2}],
"hand": 3, "other": ["return an enchantment you control to its owner's hand"]}]`. Each
listed player's share of the total must be payable: mana symbols from distinct units of mana
of an allowed color (no colors: colorless, generic only), each Phyrexian symbol with its
color or 2 life, life up to their life total (119.4), sacrifices from distinct permanents they
control, taps from distinct untapped permanents they control (not declared attackers without
vigilance, 508.1f; not declared creatures for `not_declared`; not a `permanent` whose mana is
used), discards up to `hand`, and each `other` cost listed among theirs. Players not listed
aren't checked; `max_payable` (mana symbols) still applies to the whole total.

A `Combat` (what `Combat::from_attack`/`add_blocks` build; write it directly for states
where creatures entered attacking, were made blocked, etc.):

```json
{"attackers": [{"id": 10, "target": {"player": 2}, "blocked": true},
               {"id": 11, "target": null, "original_target": {"permanent": 40},
                "attacked_planeswalker": true, "defending_player": 2}],
 "blockers": [{"id": 20, "blocking": [10]}],
 "bands": []}
```

`target` is `null` once a planeswalker or battle has been removed from combat (506.4c);
`blocked` defaults to "has a blocker"; `controller` (optional, on attackers and blockers)
records the controller as the creature entered combat, so a change removes it (506.4);
`target_controller` (optional) records the attacked planeswalker's or battle's controller
as attackers were declared, so a change removes that permanent from combat (506.4).
`Combat::from_attack` fills all of these in.

Answers (`Answer`), e.g. for a scripted policy:

```json
{"assign_combat_damage": {"sources": [
  {"source": 10, "damage": [{"to": {"permanent": 20}, "amount": 1},
                            {"to": {"player": 2}, "amount": 4}]},
  {"source": 30, "as_though_unblocked": true, "damage": [{"to": {"player": 2}, "amount": 7}]}]}}
```

Results (`DeclarationCheck`, `StepResult`, `CombatDamage`) serialize too; violations are
tagged, e.g. `{"violation": "landwalk", "attacker": 11, "blocker": 20, "land": 30}`.

## Readings

Places where the CR is silent or ambiguous, and the reading taken. Readings 1, 4, 5, 7, 24,
29 and 34 are debatable, and 27 in one case (a reasonable judge could take the other reading,
named in each); the others follow the text or a ruling closely, or are implementation notes
(3, 10, 11). Readings 20-35 come from nversion-combat-3; reading 26 reverses this crate's
earlier treatment of costs of {0}.

1. **Costs and requirements (508.1d, 509.1c).** "That player is not required to pay that
   cost" is read cost by cost: the maximum number of obeyable requirements is computed over
   the declarations that violate no restriction *and pay no cost the checked declaration
   doesn't pay* (each instance of a creature's own "can't attack/block unless its controller
   pays" ability, and each tax effect, per creature). So a player is never obliged to pay,
   and paying for one creature never obliges paying for another; but a cost that is paid
   doesn't excuse that creature from its requirements: a blocker whose cost is paid must
   block a Lure creature it's able to block (Lure ruling: "it doesn't block if that cost
   isn't paid"), and a creature that must attack but can't attack alone must join one whose
   attack cost is paid. A creature that must attack can be made to attack a planeswalker a
   tax doesn't cover (Lure, Gaea's Protector and Archangel of Tithes rulings agree).
   Debatable: the other reading takes the maximum over cost-free declarations only, so a
   creature whose cost is paid ignores its requirements. The engine agrees for attacks
   (`attack-requirements-once-a-cost-is-paid`, decided) and, since nversion-combat-2, for
   blocks (`block-requirements-once-a-cost-is-paid`, provisional).
2. **Counting requirements.** Each instance counts once: two "attacks each combat if able"
   on one creature are two requirements. Lure's "all creatures able to block it do so" is
   one requirement per creature the declaring player controls ("[that creature] blocks it");
   "must be blocked if able" is one requirement per instance, obeyed by any one blocker
   (Gaea's Protector, Goldenhide Ox and Satyr Piper rulings agree).
3. **Attack-search optimization.** The search over alternative attacks keeps, per creature,
   one target from each class of targets that nothing can tell apart: two targets are in one
   class when every requirement's target set and every "no more than N creatures can attack
   [targets]" set contains both or neither, and neither is the player of a "no more than N
   creatures can attack [player]". What a creature may attack (restrictions on targets) and
   what it costs are applied first, per creature. Swapping a creature's target for another in
   its class changes no requirement's status and no restriction's verdict, so the maximum
   stays exact; `tests/combat/search_exactness.rs` checks both searches against every
   declaration on random states.
4. **Bands and evasion (702.22h).** Evasion and blocker-count restrictions are checked
   against the declared pairs (blocker, the attacker it was declared to block); blocks then
   spread to the rest of the band. A band member that's blocked only through its band is not
   re-checked (Benalish Hero/banding ruling: "can be blocked by any creature that could block
   a single creature in the band"; Banding Sliver ruling: a creature without flying blocks the
   Sliver, and so the flyer in its band). Requirements are judged on the declared pairs too
   (509.1c comes before blocks spread, 509.1h): a block declared on one band member doesn't
   obey a requirement about another, so a "must be blocked" member that a creature can't be
   declared to block puts no requirement on that creature. Debatable: the other reading
   counts the blocks the band spreads ("blocking any creature in a band blocks the entire
   band", Benalish Hero ruling). The engine takes the same reading
   (`band-requirements-on-declared-pairs`, provisional; nversion-combat-2).
5. **Deathtouch from another source (702.2c, 702.19b).** A creature counts as assigned lethal
   damage if any source with deathtouch assigns it nonzero damage in the step, not only the
   trampler itself. Debatable: the other reading counts only the trampler's own deathtouch.
   The engine takes the same reading (part of `marked-deathtouch-damage-isnt-lethal-for-trample`,
   decided by the user Nov 18).
6. **"Damage from other creatures that's being assigned" (702.19b, 702.19c) across announcements.**
   Each announcement (a player's, or under shared team turns a team's, 805.10f) is one
   decision covering all the creatures it assigns for. The lethal-damage and loyalty checks
   count damage in the same announcement and in earlier ones (`prior`); damage announced
   later in the step (possible only when banding gives the defending player an attacker's
   assignment) is not counted.
7. **Trample against banding (702.22j).** When the defending player assigns an attacker's
   damage, they divide it "among any creatures blocking it": trample can't send any to the
   player. "As though it weren't blocked" stays available, decided by the defending player
   (Thorn Elemental ruling). Debatable: the other reading keeps trample, letting the
   defending player assign the excess to themselves; the engine takes that one
   (`banding-assigner-may-trample-over`, provisional; nversion-combat-2).
8. **Who "the defending player" is for 702.22j** with several defending players: that
   attacking creature's defending player (508.5, 805.10e: banding refers to the attacking
   creature and a defending player), who controls the blocking creature with banding, or
   under shared team turns is its teammate (and the team decides together anyway).
9. **Battles under shared team turns (805.10d vs 310.9c).** 805.10d names battles protected
   by any defending team member explicitly, so under shared team turns any defending team
   member's creatures may block creatures attacking them; otherwise only the protector's
   (310.9c).
10. **702.19e "attacking a planeswalker" after it's gone.** `attacked_planeswalker` records
    whether the target was a planeswalker as attackers are declared. If it's unknown and the
    target has left the battlefield, it's assumed to have been a planeswalker.
11. **Removal from combat (506.4)** is derived from the state: leaving the battlefield,
    stopping being a creature, becoming a battle, a recorded controller change, and for an
    attacked planeswalker/battle: leaving, stopping being a planeswalker/battle (506.4e), a
    controller change (recorded in `target_controller`; Invasion of Azgol ruling), or its
    controller/protector no longer being the attacker's defending player. Effects that
    remove from combat, regeneration and phasing are the harness's to apply.
12. **"Alone" in multiplayer (506.5, 802.3a, 802.4b).** "Can't attack alone"/"can only attack
    alone" look at the whole declaration of the attacking player or team (Jackal Familiar
    ruling: a Two-Headed Giant teammate's attacker counts); "can't block alone" and "no more
    than N creatures can block" (Silent Arbiter) look at the declaring defending player's (or
    under shared team turns the defending team's) declaration only (802.4b).
13. **Toughness 0 or less and lethal damage.** A creature whose toughness is already at most
    its marked damage needs no more damage to count as assigned lethal damage (Rules Lawyer
    ruling).
14. **Tromokratis** ("unless all creatures defending player controls block it") counts every
    creature that player controls, tapped or not: one that can't block makes it unblockable
    (its ruling).
15. **Landwalk** looks at the lands of the attacker's defending player (508.5): the
    protector's for a creature attacking a battle.
16. **Bands** of a single creature are allowed (harmless). A creature with "bands with
    other [quality]" must itself have the quality, as must every other member (702.22c).
17. **Toxic (120.3g)** is one poison result per combat damage event to a player. **Lifelink**
    is one life-gain event per source per step, for the total it dealt (702.15e; Archangel of
    Thune ruling).
18. **All damage is assigned (510.1a).** A creature assigns exactly its power (or toughness);
    an answer assigning less is illegal.
19. **Announcing as a team (805.10f, 510.1e).** Under shared team turns each team's
    announcement is one decision, checked as a whole: a trampler may rely on the damage a
    teammate's creature assigns to the same blocker.

20. **Goad (701.15b-d).** Each distinct player in `goaded_by` adds "attacks each combat if
    able" and "attacks a player other than [that player] if able"; the second is obeyed only
    by attacking a player, not a planeswalker or battle. So a creature goaded by some
    opponents must attack an opponent who didn't goad it if able, one goaded by every
    opponent must attack an opponent rather than a planeswalker, and one that can attack only
    its goader or permanents attacks one of those (Jeering Homunculus and Disrupt Decorum
    rulings). Follows the rulings.
21. **"Attacks [player] if able"** is obeyed only by attacking that player, not a planeswalker
    they control (Alluring Siren, Dulcet Sirens, Territorial Hellkite rulings); attacking
    something else obeys it no more than not attacking, so when the player can't be attacked
    (or only at a cost) the creature may attack elsewhere or not at all (Dulcet Sirens,
    Gideon Jura rulings). Territorial Hellkite's rulings on costs match reading 1: a cost to
    attack the chosen player excuses it, a cost to attack at all, once paid, doesn't. Follows
    the rulings.
22. **"Each opponent must attack [you or a planeswalker you control] with at least one
    creature"** is one requirement per attacking player (Trove of Temptation rulings,
    including Two-Headed Giant: each teammate separately), obeyed when any one creature
    that player controls attacks one of the targets. Follows the rulings.

23. **Blocking "as though" an attacker lacked an ability, or the blocker had one (509.1b,
    609.4).** For that blocker and a matching attacker, every blocking restriction of the
    pair (evasion, protection, "can't be blocked except by", "can block only") sees the
    attacker without the ability's instances, or the blocker with the ability. So "as though
    they didn't have shadow" stops a blocker that has shadow itself from blocking either kind
    of creature (Aetherflame Wall and Aether Web rulings), while "as though it had shadow"
    (Heartwood Dryad, no rulings) leaves a blocker with shadow able to block shadow creatures
    only: its ability covers only attackers with shadow, so against the others its own
    shadow still applies (702.28b). Count restrictions (menace, "except by N or more") are
    not pair checks and aren't affected (no card has such an exception). Follows the text
    and the rulings.

24. **Requirements whose condition depends on the declaration (508.1d: "or that it attacks if
    some condition is met").** "If [another creature] attacks, this creature attacks if
    able" is judged on the declaration being checked (and on each alternative in the
    search): it is disobeyed only when its condition holds there, the creature doesn't
    attack, and the creature could have joined that declaration (it can attack some target
    without a restriction on it alone, without a cost the checked declaration doesn't pay,
    and with the group restrictions still met). Otherwise it is obeyed, and it always counts
    toward the number obeyed. So nobody need attack, attacking with another creature brings
    the Cyclops along, and a Cyclops that can't join (tapped, unpaid cost, "no more than one
    creature can attack") neither forces nor forbids anything. A creature's own attack
    doesn't meet its condition (Scarred Puma's ruling reads "also" as "other than itself").
    Debatable: other readings count such a requirement only when its condition holds (then
    declaring nothing would be illegal whenever the Cyclops and another creature could
    attack together), or count it as obeyed whenever its condition fails, without the "could
    have joined" test (then a Cyclops that can't attack would excuse a creature that must
    attack from attacking, since attacking would disobey the Cyclops's requirement).
25. **"Also attack(s)"/"also block(s)"** counts the other creatures in the same declaration
    (for attacks the whole attacking player's or team's declaration, for blocks the declaring
    player's, as in reading 12), matching the filter as they are when declared. Okk's
    "greater power" is written with Okk's power as a number. Follows the text.

26. **A cost of {0} is a cost (508.1d, 509.1c).** A tax or "unless its controller pays" that
    comes to nothing still lists a cost the player may decline, so it excuses requirements
    like any other cost (War Tax and War Cadence rulings: "a cost of zero is not
    automatically paid"). Follows the rulings. (Before nversion-combat-3 this crate left
    costs of zero out.)
27. **Which costs are separate, and paying them.** Each instance of a creature's own cost,
    each tax effect, and for blocks each cost keyed to an attacker (one per attacker for
    Hipparion's kind, one per blocking creature for Awesome Presence's) is a separate cost, so
    a requirement never obliges paying one the checked declaration doesn't pay (reading 1).
    "For each blocking creature they control" (Heat Wave, War Cadence, Archangel of Tithes) is
    once per blocker, however many attackers it blocks; "for each creature they control
    that's blocking it" (Awesome Presence) once per blocker of that attacker (its ruling: in
    Two-Headed Giant still once per creature). Payability (508.1i-j) treats costs as paid in
    any order: a permanent may be tapped for a tap cost (or for mana) and then sacrificed,
    but one permanent pays only one tap cost and a permanent tapped for a tap cost makes no
    mana; each Phyrexian symbol is paid separately with mana or life (Norn's Annex rulings).
    Follows the text; the payability model is simple by design (no mana abilities with
    costs, no hybrid or snow mana). Debatable only for a Hipparion able to block several
    creatures with power 3 or greater (no rulings; its text has no "for each"): the other
    reading lets one {1} cover all of them.

28. **"Must be blocked by [N / a quality] if able"** is one requirement per instance, obeyed
    when the number of declared blockers of that attacker matching the filter is at least N
    (and, for "exactly one", at most one). One Eldrazi obeys every Slayer's Cleaver on a
    creature (its ruling); a creature with "must be blocked if able" and "by two or more"
    (Gorm) that only one creature can block is blocked by that one (its ruling); a War-Pride
    that can't be blocked by exactly one may be blocked by several or by none (its ruling),
    since neither obeys the requirement. Follows the rulings.

29. **Cunning Giant** assigns all of its combat damage to one creature its defending player
    controls ("to a creature"), tapped or not, in combat or not, instead of its normal
    assignment, whenever it's unblocked, even if what it attacked was removed from combat
    (its defending player is still defined, 802.2a, 805.10e). Debatable (no rulings): the
    other readings let it divide its damage among several such creatures, or apply 510.1b
    first so that an unblocked creature attacking nothing assigns no damage at all.
30. **Defensive Formation** covers creatures attacking its controller (not their planeswalkers
    or battles: "attacking you"); that player makes every choice for them, including trample
    and "as though it weren't blocked" (its ruling), and announces them with their own
    blockers' assignments (510.1, in APNAP order). This ruling keeps trample for a defending
    player who assigns an attacker's damage, which is the other reading of reading 7 for
    banding; banding's text and rule (702.22j) are kept as reading 7 says. Follows the ruling.
31. **"Assigns its combat damage as though it weren't blocked" without a choice** (Outmaneuver,
    Predatory Focus once chosen) makes a blocked creature assign as an unblocked one: to the
    planeswalker it attacks, not the player; even with no blockers left; nothing if it
    attacks nothing; its blockers still deal their damage (Outmaneuver, Predatory Focus and
    Indomitable Might rulings). Follows the rulings.

32. **"Can't attack you"** stops attacks on that player only, not on their planeswalkers or
    battles (Form of the Dragon, Reverence, Chronomantic Escape, Teferi's Moat, Personal
    Decoy, Port Razer and Alexios rulings), and a restriction that starts applying after a
    creature attacks doesn't remove it from combat (506.4a; The Aetherspark ruling). Follows
    the rulings.

33. **Multiplayer variants (803, 807, 809).** "Seated immediately to their left" is the next player
    in the state's seat (turn) order (103.1: turn order proceeds clockwise; 807.4c passes turn
    markers to the left). Under attack left or right the neighbor in that direction is the
    only defending player, and if it's a teammate nobody can be attacked (803.1a-b). Grand
    Melee's several simultaneous turns don't share a combat: each active player's combat is
    checked as its own state (807.4, 807.5 give each turn marker its own stack; 807 says
    nothing else about combat). Not covered: 807.4h (players on either side of departed
    players stay out of each other's range of influence until the next turn: the state has
    no record of departed seats) and 804 (deploy creatures is an activated ability, not a
    combat rule). Follows the text.

34. **Applying several damage effects (616.1, 615.7).** Each source's damage to a recipient
    is modified separately (Torbran ruling: 2 and 3 become 4 and 5; each source's damage is a
    damage event of its own, 615.10). The chooser orders the effects that apply to each
    source's damage independently, each applies once (614.5),
    and once a piece of damage is 0 nothing more applies to it (614.7a; Torbran ruling: "If
    all of the damage is prevented, Torbran's effect no longer applies"). A prevention
    shield applies to every source's damage to its recipient: the chooser picks how much of
    each it prevents, but a shield with something left at the end must have prevented all
    the damage it was applied to (615.7: "Each 1 damage ... is prevented"; "chooses which
    damage the shield prevents"); so a shield can't be partly saved, but can be used up for
    nothing by applying it before a "prevent all" (616.1e lets any applicable effect be chosen
    first). A shield reduced to 0 no longer applies.
    Protection and "prevent all" effects each count as one effect. Debatable: the split of
    a shield among simultaneous sources (the other reading lets the shield take sources one
    whole source at a time); the rest follows the rules and the Furnace of Rath, Dictate of
    the Twin Gods and Fiery Emancipation rulings.
35. **Protection from a player (702.16k)** prevents damage from sources that player controls,
    or owns and no other player controls. A source of combat damage is a permanent, which
    some player controls, so that is exactly `{"controlled_by": p}`. Follows the text.

Standing policies: rulings that predate battles give way to the CR (Benalish Hero's
"must all attack the same player or planeswalker" is applied to battles too, 702.22d); a
ruling contradicting the Oracle text with no dated change gives way to the Oracle text (none
met); "an opponent chooses" means the controller picks the opponent (not met). Banding
Sliver's ruling on "damage assignment order" is outdated (510.1c–d no longer have an order)
and is not cited; its other two rulings are.

## CR examples

Cited (12, in `tests/combat/cr_examples.rs`): 508.1c, 508.1d, 509.1b, 509.1c, 510.1c,
702.14d, 702.15e, 702.19b (both), 702.19c, 702.22h, 702.164b.

Not covered: 508.2a and 509.3f (they're about when abilities trigger, out of scope). Rules
506–511 and the combat keywords have no other examples.

## Cards

`tests/combat/cards.rs` models each card from its Oracle text and cites its combat rulings
(71 ruling citations over 44 cards, a few of them in `tests/combat/damage.rs`). From the item's list: Lure, Gaea's Protector,
Propaganda, Ghostly Prison, Master of Cruelties, Archangel of Tithes, Crashing Boars,
Crawlspace, Odric, Master Tactician, Tromokratis, Ensnaring Bridge, Two-Headed Sliver, Goblin
War Drums, Brave the Sands, Mirri the Cursed, Benalish Hero, Shelkin Brownie are cited.
Silent Arbiter, Guardian of the Gateless, Hundred-Handed One, Palace Guard and Mammoth Spider
are modeled in tests but have no combat rulings (Guardian's and Hundred-Handed One's are
about a trigger and monstrosity). Kami of False Hope (prevention), Brothers of Fire (no
rulings), Varchild's War-Riders (rampage and cumulative upkeep, triggers), Bloodcrazed
Hoplite and Huatli's Raptor (counters, proliferate) and Phage the Untouchable (triggers) have
no rulings within this scope. Added for coverage: Thrasta, Domri Rade, Temur Battle Rage, Kor
Blademaster, Kwende, Zacama, Rules Lawyer, Fog Bank, Divine Verdict, Engulfing Slagwurm,
Choking Vines, Thorn Elemental, Archangel of Thune, Goldenhide Ox, Satyr Piper, Raging
Kronch, Mogg Flunkies, Jackal Familiar, Gilt-Leaf Winnower, Thraben Foulbloods, Full Steam
Ahead, Guul Draz Vampire, Farbog Revenant, Wei Strike Force, Merfolk Spy, Invasion of Azgol,
Banding Sliver.

nversion-combat-3 added 80 ruling citations over 50 cards (48 of them not cited before;
Crawlspace and Fog Bank are cited again where their construct is tested), in the test files
named by construct: `attack_targets.rs` (Alluring Siren, Dulcet Sirens, Territorial Hellkite,
Jeering Homunculus, Disrupt Decorum, Kardur, Gideon Jura, Trove of Temptation, Seeker of
Slaanesh), `attack_restrictions.rs` (Form of the Dragon, Reverence, Chronomantic Escape,
Personal Decoy, The Aetherspark, Alexios, Crawlspace, Port Razer), `evasion_exceptions.rs`
(Aetherflame Wall, Aether Web, Street Savvy, Lord Magnus, Staff of the Ages, Masako; Heartwood
Dryad and Dragon Hunter have no rulings), `together.rs` (Viashino Bey, Scarred Puma; Ekundu
Cyclops, War's Toll's combat half, Okk and Orcish Conscripts have none), `costs.rs` (Hollow
Warrior, Exalted Dragon, Norn's Annex, Sivitri, War Tax, War Cadence, Awesome Presence,
Onakke Oathkeeper),
`block_requirements.rs` (Slayer's Cleaver, Ace's Baseball Bat, Gorm the Great, Nacatl
War-Pride), `assigners.rs` (Defensive Formation, Outmaneuver, Predatory Focus, Indomitable
Might, Siege Behemoth; Cunning Giant has none), `multiplayer_options.rs` (Mystic Barrier,
Pramikon, Space Beleren) and `prevention.rs` (Fog Bank, Furnace of Rath, Dictate of the
Twin Gods, Fiery Emancipation, Torbran, Gideon Jura).

## Tests

`cargo test -p mtg-combat-ref` (one test binary, `tests/combat/`, 185 tests): CR examples,
attackers, blockers and evasion, damage, banding, card rulings, the JSON format round
trip (including every construct added in nversion-combat-3), one file per
nversion-combat-3 construct (listed under Cards), and `search_exactness.rs`, which checks the
two requirement searches against every declaration of random small states. The last four
tests of `damage.rs` come from the differential harness (below).

## Differential harness (nversion-combat-2, nversion-combat-3)

`mtg-tools combat-diff` (`crates/mtg-tools/src/combat_diff/`) compares the engine's combat
with this crate. The engine records each combat decision point in this crate's JSON
(`crates/mtg-engine/src/combat_export.rs`): the state as attackers are declared, with the
engine's declaration and its verdict on random declarations; the same for each declaration
of blockers, with the combat; and each combat damage step as it begins (after the
state-based actions of the step before), with the creatures the engine has assign damage,
the damage assignment decisions it offered (the answers it accepts, enumerated on small
cases, with the damage already assigned in the step and the attackers still to assign),
the damage it assigned and dealt, the prevention and replacement effects that applied to
that damage, and the results. The harness checks the engine's declarations with
`check_attackers`/`check_blockers` (with no `max_payable` and no `resources`: the engine
checks payability apart), its verdict on each random declaration against `legal`,
`has_first_strike_step` and `participants`, replays the engine's damage assignment as
`Scripted` answers (one per announcement, built from the engine's per-creature choices)
and compares the damage assigned; with the prevention and replacement effects the engine
found applying (written as this crate's effects, only when every one is among those this
crate models: protection, "prevent all", "prevent N", prevention shields, multiplying and
adding damage, "can't be prevented"), the damage dealt must be one of `damage_choices`'
outcomes (`Scripted.dealt`); then the life, poison, marked damage, loyalty, defense and
-1/-1 counters, unless an effect on those results applies. Offers are compared with
`legal_assignments`, also where other sources assign to the same permanents (the reference
is asked the engine's question: the damage already assigned as `prior`, the attackers
assigning after it in the same request), and the player the engine asks with the source's
`chooser` (any player of that team under shared team turns). What the engine evaluated is
written as fixed lists (`{"ids": [...]}` filters, the targets each creature may attack as
`cant_attack_targets`, each requirement the engine lists as `attacks_if_able` /
`attacks_if_another_attacks` / `player_must_attack`, except goad's, written as the
creature's `goaded_by` so that this crate derives them (reading 20), each cost as an
`attack_cost` or `block_cost` effect for exactly the creatures it applies to, each damage
effect for exactly the sources and recipients the engine finds it applying to). So which
targets each creature may attack, which cost to attack applies to which creature and target,
and which prevention or replacement effect applies to which damage are the engine's
verdicts, which the comparison takes as given: it checks what follows from them
(requirements, the costs paid, the order and outcome of the effects), not them. A state with
a construct this crate can't express is skipped, counted by the first construct that stops it
(`--skip-cards` lists the cards behind each reason). Disagreements explained by a registered
reading of the engine (`known.rs`) are counted apart, only once the reading accounts for the
whole difference.

```sh
cargo run --release -p mtg-tools -- combat-diff --scenarios          # this crate's test inputs, rebuilt with real cards (also a cargo test)
cargo run --release -p mtg-tools -- combat-diff --games 1000 --seed 1000 --jobs 2
cargo run --release -p mtg-tools -- combat-diff --games 1000 --seed 1000 --players 4 --mix requirements --brawl
cargo run --release -p mtg-tools -- combat-diff --games 1000 --seed 1000 --2hg --mix requirements --brawl
MTG_COMBAT_SNAPSHOT=$PWD/target/csnap cargo test --workspace         # record the engine's tests
cargo run --release -p mtg-tools -- combat-diff --snapshots target/csnap
# --show N, --dump DIR (each disagreeing record), --state FILE (re-run a dumped record), --show-known,
# --skip-cards (the cards behind each skip reason), --quiet; games: --players N (free-for-all,
# attack multiple players), --2hg, --mix requirements (requirement and multi-block cards),
# --brawl (varied attack and block declarations), --turns T
```

Where the engine's registered readings differ from this crate's: reading 7 (trample under
702.22j) is `banding-assigner-may-trample-over` in `docs/interpretations/combat.md`
(provisional); reading 6 for an attacker whose damage banding gives the defending player is
`banded-attackers-damage-counts-for-trample` (provisional, the engine counts that damage for
the attacking player's tramplers); reading 1 for blocks is
`block-requirements-once-a-cost-is-paid` (provisional, the engine agrees); a tax that comes
to {0} is a cost to the engine (`combat-tax-of-zero-is-a-cost`, decided), and since
nversion-combat-3 this crate agrees (reading 26, from the War Tax and War Cadence rulings).

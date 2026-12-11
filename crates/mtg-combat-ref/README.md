# mtg-combat-ref — a clean-room reference implementation of combat

A small, explicit model of Magic combat (CR 506–511 and the combat keywords of CR 702),
written from the Comprehensive Rules text in `data/comprehensive-rules.txt` (effective
2026-09-25), card Oracle text and Scryfall rulings alone, without looking at the engine.
It is an oracle for differential testing: a harness (nversion-combat-2) extracts states
from `crates/mtg-engine`, feeds them here as JSON, and compares the results.

It prefers obviously-correct over fast: requirement maximization (508.1d, 509.1c) is an
explicit search over every alternative declaration, and damage assignments can be
enumerated outright and checked one by one.

## Scope

Covered:

- **Declare attackers (508.1)**: who can attack (508.1a: untapped, not a battle, haste or
  continuous control since the turn began, 302.6), what can be attacked (506.2, 508.1b:
  defending players, planeswalkers they control, battles they protect; 310.9b; 801.3 range
  of influence; 802 attack multiple players; 805.10 shared team turns), restrictions
  (defender, "can't attack", "can't attack alone", "can only attack alone", "no more than N
  creatures can attack (you)", can't-attack effects with a filter such as Ensnaring Bridge),
  requirements ("attacks each combat if able", every instance counted) maximized without
  violating restrictions or paying costs, bands (508.1e, 702.22c–d), and costs to attack
  (per-creature and Propaganda/Ghostly Prison/Archangel of Tithes taxes, 508.1h) against a
  declared maximum payable.
- **Declare blockers (509.1)**: who can block what (509.1a, 310.9c, 802.4, 805.10d), how
  many creatures a creature can block ("an additional N", cumulative; "any number"),
  evasion (flying/reach, shadow, horsemanship, fear, intimidate, skulk, landwalk with a land
  filter, protection incl. from everything and from a player), "can't be blocked (except)
  by [filter]", "can't be blocked", menace and "except by N or more", "by more than N",
  Tromokratis's "unless all creatures defending player controls block it", "can block only
  creatures with [filter]", "can't block", "can't block alone", "no more than N can block",
  requirements ("blocks each combat if able", "blocks [creature] if able", Lure's "all
  creatures able to block it do so", "must be blocked if able") maximized, and costs to
  block (509.1d).
- **The combat**: attacking/blocking creatures, blocked status that survives the loss of
  all blockers (509.1h), band propagation of blocks (702.22h), removal from combat derived
  from the state (506.4, 506.4c, 506.4e, 702.22f).
- **Combat damage (510)**: whether there is a first-strike step (510.4), which creatures
  assign damage in each step (incl. gaining/losing first strike or double strike between
  steps, 702.4c–d, 702.7c), each creature's assignment options (510.1a–d: divide freely,
  no damage assignment order), trample (702.19b, lethal damage counting damage already
  marked and damage assigned by other creatures in the same step), deathtouch making 1
  lethal (702.2c), trample over planeswalkers (702.19c, e, f), blocked creatures with no
  blockers (510.1c, 702.19d), "assigns damage equal to its toughness", "assigns no combat
  damage", "as though it weren't blocked", banding's swap of who assigns (702.22j–k), the
  whole assignment checked at once (510.1e), and the results (120.3: life loss, poison from
  infect and toxic, loyalty and defense counters removed, damage marked, -1/-1 counters from
  wither/infect, deathtouch marks, lifelink as one life-gain event per source, 702.15e).

Out of scope (say so in any comparison):

- State-based actions (no creature dies; `run_combat_damage` takes a `between` callback
  where a harness performs them between the two damage steps), triggered abilities
  (rampage, flanking, provoke's trigger, "whenever ... attacks", Master of Cruelties's
  trigger: model their *results* in the state instead), replacement and prevention effects
  (protection's damage prevention, Fog Bank, Kami of False Hope, damage doubling): the
  reference reports assigned damage as dealt.
- Effects that put creatures onto the battlefield attacking or blocking, reselect what a
  creature attacks, or make a creature blocked/unblocked are modeled only as states: write
  the resulting `Combat` (e.g. `blocked: true` with no blockers for Choking Vines).
- Phasing, regeneration and "remove from combat" effects: use `Combat::remove`.
- Goad, "attacks [player] if able", "must attack a specific player", last strike, and
  506.4d's blocking planeswalker. Optional costs as a creature attacks (508.1g, e.g. enlist)
  and non-mana costs (all costs are generic mana amounts).
- Two-Headed Giant shared life (810.9): damage and life are per player.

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

- `DeclarationCheck { legal, violations, requirements, obeyed, max_obeyable, total_cost }`.
  Every violated restriction is listed with its reason (`Flying { attacker, blocker }`,
  `Menace { attacker, blockers }`, `CantAttackAlone { creature }`, `CostUnaffordable {
  total, max_payable }`, ...), and when fewer requirements are obeyed than possible,
  `AttackRequirementsNotMaximized { obeyed, max, witness }` /
  `BlockRequirementsNotMaximized { .. }` with a declaration that obeys `max`. For a legal
  declaration, `requirements` lists every requirement in effect and whether it's obeyed.
- Malformed input (unknown ids, several opponents but no defending player chosen) is a
  `CombatError::InvalidState`; a search over more than `SEARCH_CAP` (2^22) alternatives is
  `CombatError::SearchTooLarge`.

### Decisions and policies

Each combat damage step asks one `Decision::AssignCombatDamage(AssignmentRequest)` per
player who assigns damage, in APNAP order: the active player (and, under shared team turns,
the active team) first, then the others in turn order (510.1, 802.5). A request lists, sorted
by id, every creature that player assigns for (their attackers or blockers, plus the other
player's creatures that banding hands them, 702.22j–k), each with its `amount`, allowed
`recipients`, `blockers` (for the trample check), `over_planeswalker` (702.19c),
`deathtouch` and `as_though_unblocked`; the damage already announced this step (`prior`);
and a legal `default`.

A `Policy` answers with an `Answer::AssignCombatDamage(Assignment)`. `FirstLegal` returns the
default: each creature in id order assigns lethal damage to its blockers (or the attackers
it blocks) in id order, then any excess to what it attacks (trample; trample over
planeswalkers: the planeswalker up to its loyalty, then its controller), else to the first
creature. `Scripted` replays a list of answers (optionally falling back to the default when
it runs out) — that's how a harness replays the engine's choices: group the engine's
per-creature assignments of a step by the player who made them. Sources with exactly one
possible assignment may be omitted from an answer. Every answer is validated; an illegal one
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
  `life`, `poison`, `range_of_influence` (seats; omitted: unlimited).
- `permanents`: `id`, `controller`, `owner`, `name`, `types` (`artifact`, `battle`,
  `creature`, `enchantment`, `kindred`, `land`, `planeswalker`), `subtypes`, `supertypes`,
  `colors` (`white` `blue` `black` `red` `green`), `power`, `toughness`, `loyalty`,
  `defense`, `damage` (marked), `deathtouch_damage`, `tapped`,
  `controlled_since_turn_start` (default `true`), `protector` (battles), `abilities`. All but
  `id` and `controller` default.
- `abilities`: strings for `flying`, `reach`, `menace`, `shadow`, `horsemanship`, `fear`,
  `intimidate`, `skulk`, `cant_be_blocked`, `cant_be_blocked_unless_all_block`,
  `must_be_blocked_if_able`, `all_able_must_block`, `can_block_any_number`, `cant_block`,
  `cant_block_alone`, `blocks_each_combat_if_able`, `defender`,
  `can_attack_as_though_no_defender`, `cant_attack`, `cant_attack_alone`,
  `can_only_attack_alone`, `attacks_each_combat_if_able`, `haste`, `vigilance`, `banding`,
  `first_strike`, `double_strike`, `trample`, `trample_over_planeswalkers`, `deathtouch`,
  `lifelink`, `infect`, `wither`, `assigns_damage_equal_to_toughness`,
  `assigns_no_combat_damage`, `may_assign_as_though_unblocked`; objects for
  `{"landwalk": filter}`, `{"protection": filter}`, `{"cant_be_blocked_except_by": filter}`,
  `{"cant_be_blocked_by": filter}`, `{"min_blockers": n}`, `{"max_blockers": n}`,
  `{"can_block_additional": n}`, `{"can_block_only": filter}`, `{"must_block_if_able":
  attacker_id}`, `{"block_cost": n}`, `{"attack_cost": n}`, `{"bands_with_other": filter}`,
  `{"toxic": n}`. Repeat an ability for several instances.
- Filters: `"any"`, `{"color": c}`, `"colorless"`, `{"type": t}`, `{"subtype": s}`,
  `{"supertype": s}`, `{"name": s}`, `{"has": ability_name}`, `{"power_at_least": n}`,
  `{"power_at_most": n}`, `{"power_greater_than": n}`, `{"toughness_at_least": n}`,
  `{"toughness_at_most": n}`, `{"controlled_by": player}`, `"tapped"`, `{"not": f}`,
  `{"all": [f]}`, `{"any_of": [f]}`.
- `effects` (from other permanents; all instances apply): `{"max_attackers": n}`,
  `{"max_blockers": n}`, `{"max_attackers_against": {"player": p, "max": n}}`,
  `{"cant_attack": filter}`, `{"cant_block": filter}`, `{"attack_cost": {"player": p,
  "planeswalkers": bool, "amount": n}}`, `{"block_cost": {"amount": n}}`.
- `options`: `attack_multiple_players`, `shared_team_turns`, `defending_player` (the
  opponent chosen at the beginning of combat, 506.2a).

Declarations:

```json
{"attackers": [{"creature": 10, "target": {"player": 2}},
               {"creature": 11, "target": {"permanent": 40}}],
 "bands": [], "max_payable": 2}
{"player": 2, "blockers": [{"creature": 20, "attackers": [10]}], "max_payable": 0}
```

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
records the controller as the creature entered combat, so a change removes it (506.4).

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

Places where the CR is silent or ambiguous, and the reading taken:

1. **Costs and requirements (508.1d, 509.1c).** "Not required to pay that cost" is read as:
   the maximum number of obeyable requirements is computed over the declarations that
   violate no restriction *and need no cost paid*; a declaration that does pay costs is
   compared against that same maximum. So paying for one creature never obliges paying for
   another, and a creature that must attack can be made to attack a planeswalker a tax
   doesn't cover (Lure, Gaea's Protector and Archangel of Tithes rulings agree).
2. **Counting requirements.** Each instance counts once: two "attacks each combat if able"
   on one creature are two requirements. Lure's "all creatures able to block it do so" is
   one requirement per creature the declaring player controls ("[that creature] blocks it");
   "must be blocked if able" is one requirement per instance, obeyed by any one blocker
   (Gaea's Protector, Goldenhide Ox and Satyr Piper rulings agree).
3. **Attack-search optimization.** The search over alternative attacks keeps, per creature,
   one target from each class the group restrictions can tell apart (each player named by a
   "no more than N can attack [player]" effect, and everything else): requirements here
   only ask *whether* a creature attacks.
4. **Bands and evasion (702.22h).** Evasion and blocker-count restrictions are checked
   against the declared pairs (blocker, the attacker it was declared to block); blocks then
   spread to the rest of the band. A band member that's blocked only through its band is not
   re-checked (Benalish Hero/banding ruling: "can be blocked by any creature that could block
   a single creature in the band").
5. **Deathtouch from another source (702.2c, 702.19b).** A creature counts as assigned lethal
   damage if any source with deathtouch assigns it nonzero damage in the step, not only the
   trampler itself.
6. **"Damage from other creatures being assigned" (702.19b, 702.19c) across announcements.**
   Each player's announcement is one decision covering all the creatures they assign for. The
   lethal-damage and loyalty checks count damage in the same announcement and in earlier ones
   (`prior`); damage announced later in the step (possible only when banding gives the
   defending player an attacker's assignment) is not counted.
7. **Trample against banding (702.22j).** When the defending player assigns an attacker's
   damage, they divide it "among any creatures blocking it": trample can't send any to the
   player. "As though it weren't blocked" stays available, decided by the defending player
   (Thorn Elemental ruling).
8. **Who "the defending player" is for 702.22j** with several defending players: the
   controller of the blocking creature with banding ("bands with other") that triggers it.
9. **Battles under shared team turns (805.10d vs 310.9c).** 805.10d names battles protected
   by any defending team member explicitly, so under shared team turns any defending team
   member's creatures may block creatures attacking them; otherwise only the protector's
   (310.9c).
10. **702.19e "attacking a planeswalker" after it's gone.** `attacked_planeswalker` records
    whether the target was a planeswalker as attackers are declared. If it's unknown and the
    target has left the battlefield, it's assumed to have been a planeswalker.
11. **Removal from combat (506.4)** is derived from the state: leaving the battlefield,
    stopping being a creature, becoming a battle, a recorded controller change, and for an
    attacked planeswalker/battle: leaving, stopping being a planeswalker/battle (506.4e), or
    its controller/protector no longer being the attacker's defending player. Effects that
    remove from combat, regeneration and phasing are the harness's to apply.
12. **"Alone" in multiplayer (506.5, 802.3a, 802.4b).** "Can't attack alone"/"can only attack
    alone" look at the whole declaration of the attacking player or team (Jackal Familiar
    ruling: a Two-Headed Giant teammate's attacker counts); "can't block alone" looks at the
    declaring defending player's declaration only (802.4b).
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
19. **Decision granularity under shared team turns (805.10f).** One decision per player
    rather than per team.

Standing policies: rulings that predate battles give way to the CR (Benalish Hero's
"must all attack the same player or planeswalker" is applied to battles too, 702.22d); a
ruling contradicting the Oracle text with no dated change gives way to the Oracle text (none
met); "an opponent chooses" means the controller picks the opponent (not met). Banding
Sliver's ruling on "damage assignment order" is outdated (510.1c–d no longer have an order)
and is not cited.

## CR examples

Cited (12, in `tests/combat/cr_examples.rs`): 508.1c, 508.1d, 509.1b, 509.1c, 510.1c,
702.14d, 702.15e, 702.19b (both), 702.19c, 702.22h, 702.164b.

Not covered: 508.2a and 509.3f (they're about when abilities trigger, out of scope). Rules
506–511 and the combat keywords have no other examples.

## Cards

`tests/combat/cards.rs` models each card from its Oracle text and cites its combat rulings
(63 ruling citations over 43 cards). From the item's list: Lure, Gaea's Protector,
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
Ahead, Guul Draz Vampire, Farbog Revenant, Wei Strike Force, Merfolk Spy, Invasion of Azgol.

## Tests

`cargo test -p mtg-combat-ref` (one test binary, `tests/combat/`): CR examples, attackers,
blockers and evasion, damage, banding, card rulings, and the JSON format round trip.

# mtg-settle-ref — clean-room reference for the settle loop

A small, independent model of what happens each time a player would receive priority:
state-based actions performed simultaneously and repeated until none apply, then waiting
triggered abilities put on the stack in APNAP order, then the check repeated (CR 117.5,
704.3, 603.3b, 101.4); with the end of the game (CR 104) and players leaving multiplayer
games (CR 800.4).

**Clean room.** Written only from `data/comprehensive-rules.txt` (CR effective 2026-11-06),
card rulings (`data/rulings.jsonl.gz`) and Oracle text (`data/oracle_cards.jsonl.gz`). It
does not depend on, and was written without reading, `crates/mtg-engine` or the other
`*-ref` crates. Its purpose is to be compared with the engine's own loop (`sba.rs`,
`triggers.rs`), item nversion-settle-2.

**CR version (2026-12-23).** First written from the CR effective 2026-09-25, then compared
rule by rule with the one effective 2026-11-06. No state-based action (704.5, 704.6), nor
any rule on the loop, trigger placement, losing or leaving the game that the model uses,
changed in substance: 704.5s and 603.3a differ only in cross-references, and 122.1g now
tells Siege from non-Siege battles as 704.5v and 704.5w already did.
Rules were renumbered: Sagas are 715 (were 714), double-faced cards 712.6 and 712.11 (were
712.8 and 712.14), "transformed permanent" 701.27h (was 701.27g). One behaviour changed:
712.11b now keeps any double-faced card that would enter with an instant or sorcery face up
in its zone (the old 712.14b spoke only of a modal one's front face), so
`exile_source_return_transformed` leaves such a card in exile (304.4 and 307.4, unchanged,
already said that instants and sorceries can't enter the battlefield). Meld cards are no longer
double-faced cards (713): see "Not covered".

## Entry points

- `settle::settle(&mut State, &mut dyn Policy) -> SettleResult` — the whole loop.
- `settle::check_once(&mut State, &mut dyn Policy) -> SettleResult` — one state-based-action
  check (704.3): everything applicable performed as one event, then what players leaving
  the game did, and the triggered abilities those events triggered (added to the waiting
  list, not put on the stack).
- `sba::check` — the check itself (first making the state consistent with 701.3d: reading
  33), returning the performed events in batches with the state
  to look back to (704.8, 603.10).
- `settle_json(&str) -> Result<String, String>` and the binary
  `cargo run -p mtg-settle-ref --bin settle-ref < input.json` — the same from JSON.

## The model (`src/model.rs`)

- **State**: players in turn order; the active player; who would receive priority; variant
  flags (Two-Headed Giant, shared team turns, Commander, Archenemy, Planechase, Emperor,
  Grand Melee); 2HG team totals; objects; the stack (bottom first); triggered abilities waiting to be put on the stack; input events not
  yet checked for triggers; whether this is a cleanup step; the next fresh object id; the
  outcome once the game is over.
- **Player**: life, poison, "attempted to draw from an empty library since the last check",
  team, left the game / lost, speed, commander damage by commander, protections (for Auras
  on players), planar controller, starting life, one-shot loss replacements, `range` (the
  players within their range of influence, 801, as determined when the turn began; absent:
  no limit), `emperor` (809).
- **Object**: name, owner, controller, *default controller* (who controls it with no
  control-changing effect; the owner unless set — set it to the caster for a spell cast by
  a non-owner), zone, token / card copy / spell copy, phased out, tapped, card types,
  supertypes, subtypes, colors, power and toughness **before counters and before this
  model's `modify_pt` statics**, counters by kind (`+1/+1`, `-1/-1`, `loyalty`, `defense`,
  `lore`, ...), damage, the objects that dealt it damage this turn, deathtouch damage since
  the last check, keywords (caller-given), indestructible, regeneration
  shields, can't be regenerated, what it's attached to, an Aura's enchant restriction
  (`Enchant`, externally tagged: `{"permanent": filter}`, `{"player": rel}`,
  `{"card_in_zone": {zone, filter}}` — "enchant creature card in a graveyard", Animate Dead;
  protection of the card doesn't count there — and `{"specific": {object, filter}}` —
  "enchant creature put onto the battlefield with this Aura", only that object),
  reconfigure, protections, timestamp, when it got the world supertype, "can't have more
  than N counters", dungeon venture marker on the bottommost room, battle protector, combat
  status (attacking, blocking, battle being attacked), space sculptor and sector, start
  your engines!, commander identity, put into its zone since the last check, face up
  (schemes and phenomena), other face and transformed, bestowed (see below), static
  abilities, triggered abilities.
- **Static abilities** the loop reads (function on the battlefield, or for emblems, schemes,
  planes and phenomena in the command zone, 113.6p; optional condition "as long as you
  control [filter]" or "if there are exactly N [filter] on the battlefield"):
  `modify_pt` (layer 7c, so 704.5f/g see "creatures get -1/-1" sources come and go),
  `legend_rule_doesnt_apply`, `cant_lose`, `opponents_cant_win` (never read: no
  state-based action makes a player win), `dont_lose_for_zero_life`, `lose_replacement`
  (Lich's Mirror, first form) and `loss_replacement { instructions }` (see below),
  `dying_triggers_additional_time` (Teysa Karlov: abilities of permanents
  only, not of emblems), `additional_trigger { cause, abilities_of, as_long_as }` (603.2d,
  see below), `regenerate { affects }` ("If this creature would be destroyed,
  regenerate it": each destruction of a permanent `affects` matches is replaced, 701.19b,
  without using a shield; "can't be regenerated" wins, 701.19c; the `regenerated` event
  says which static did it in `by_static`).
- **Loss replacements** ("if you would lose the game, instead ...", 614, 104.3, 704.7): a
  static `loss_replacement { instructions }` (Exquisite Archangel, The Golden Throne,
  Liliana's Other Contract, Puresteel Angel's emblem), or a player's one-shot
  `loss_replacements: [{ label, instructions }]` (Stunning Reversal, Nira, Hellkite Duelist:
  "the next time you would lose the game this turn"; used up when applied). Instructions
  (`LossInstruction`, done in order by the player whose loss is replaced): `exile_source`,
  `exile_source_return_transformed` (a new object on the battlefield under that player's
  control with its `other_face` up, `transformed: true`; a planeswalker face gets its
  `loyalty` in counters, 306.5b; no other face: it stays in exile, 712.11a; nor does
  one enter whose other face is an instant or sorcery, 712.11b, or a token, 111.8, which
  ceases to exist in the next check, 704.5d), `remove_source`
  (an emblem lost), `shuffle_into_library { hand, graveyard, permanents }` (owned cards),
  `life_becomes { life }`, `life_becomes_starting` (`Player::starting_life`, default 20; in
  Two-Headed Giant the team's, 30), `lose_poison_counters`, `draw { cards }` (recorded as a
  `cards_drawn` event, not performed). Events: `loss_replaced { player, by, effect }`,
  `life_became`, `poison_counters_lost`, `cards_drawn`, zone changes. A transformed
  permanent that leaves the battlefield turns its front face up (712.6a).
- **Faces** (`Face`: name, types, supertypes, subtypes, colors, power, toughness, loyalty,
  keywords, enchant, statics, triggers): an object's `other_face` (double-faced cards), and
  `bestow_creature`.
- **Bestow** (702.103): an object with `bestowed: true` is a bestowed Aura (its
  characteristics are the Aura's); `bestow_creature` is the enchantment creature it becomes
  when it ceases to be bestowed (without it: the Aura subtype and the enchant ability go,
  the creature type comes). When the enchanted creature leaves, it becomes unattached
  with that event (701.3d) and ceases to be bestowed at once; attached to an illegal object
  or player, or to nothing, it becomes unattached and ceases to be bestowed in the check
  instead of going to the graveyard (702.103f; events `unattached` and
  `ceased_to_be_bestowed`), staying the same object (reading 33).
  A bestowed Aura that changes zones isn't bestowed in its new zone.
- **Additional triggers** (`additional_trigger`, 603.2d): "If [cause] causes a triggered
  ability of [abilities_of] to trigger, that ability triggers an additional time". `cause`
  (`TriggerCause`): `any` (default), `dying { filter }` (Drivnod: creatures),
  `entering_or_leaving { filter }` (Gandalf the White), `inert { event }` (damage, attacking,
  casting, drawing, gaining life, turning face up: causes that never occur in the settle
  loop — representable, never apply). `abilities_of` (`AbilitiesOf`): `permanents { filter }`
  (default: permanents the static's controller controls, filter relative to it: Annie Joins
  Up, Harmonic Prodigy, Roaming Throne with the chosen type as a subtype, Delney, Jabs,
  Fractured Realm), `attached` (Wizard's Staff's "equipped creature"), `this_or_your_emblems`
  (The Masamune's granted ability). `as_long_as` (default `true`) is the caller's value of an
  "as long as" condition (Bifur, Sanctum of All, Wizard from Beyond). Each applicable
  static adds one instance; `dying_triggers_additional_time` (Teysa Karlov) is the same as
  `cause: dying` creatures with the default `abilities_of`.
- **Triggered abilities** the loop detects itself: `dies` (700.4: any permanent put into a
  graveyard from the battlefield — as first written, only creatures; the differential
  harness found it with a Rat Aura and Hungry Lynx's "Whenever a Rat dies"),
  `put_into_graveyard_from_battlefield`, `leaves_battlefield`, `leaves_without_dying`
  (to a zone other than a graveyard, or out of the game with its owner), `one_or_more
  { what, filter }` ("whenever one or more [filter] die / are put into a graveyard from
  the battlefield / leave the battlefield [without dying]": `what` is `dies`,
  `put_into_graveyard`, `leaves_battlefield` or `leaves_without_dying`; once per event in
  which at least one matching object did so, 603.2c), `sacrificed`,
  `player_loses_game`, `becomes_unattached` (704.5n/p unattaching it, the object it was attached to
  leaving, 701.3d, or it leaving the
  battlefield while attached, 603.10c), `chapter` (715.2b), `final_chapter_triggers`
  (an ability triggering on another ability triggering: 603.3b's second part), `state`
  (603.8, see below). Each has an `intervening_if` boolean supplied by the caller (603.4),
  and optionally `once_each_turn` ("This ability triggers only once each turn"; with
  `triggered_this_turn`, which the caller gives and the loop sets when it triggers) and
  `during_your_turn` (triggers only while its controller is the active player) and
  `zones` (the zones it functions from, 113.6b/m: `["graveyard"]` for Bridge from Below or
  Nether Traitor; empty means the battlefield, or the command zone for emblems and the like).
  The controller of an ability of a card in a graveyard (or another zone where cards have
  no controller) is its owner (108.4a).
- **State-trigger conditions** (`StateCondition`, relative to the ability's controller):
  `you_control_no { filter }`, `no_cards_in_hand`, `life_at_most { life }` (the first
  forms); `player { players: Rel, all, predicate }` — a player quantifier (`"you"`,
  `"opponent"`, `"any"`, `"not_you"`; some such player in the game, or with `all: true`
  every one: "your opponents control no creatures") and a `PlayerPredicate`: `life
  { at_least, at_most }` (the team's life in Two-Headed Giant, 810.9a), `cards_in_hand
  { at_least, at_most }`, `controls { filter, at_least, at_most }` (neither bound: one or
  more); `battlefield { filter, at_least, at_most }` ("when there are no creatures on the
  battlefield"); `this { filter }` (the source itself: "this creature's power is 7 or
  greater", "has no +1/+1 counters on it", "has flying", "a player other than its owner
  controls it").
- **Filters**: card types (any of), subtypes (any of), supertypes (all of), name, controller
  and owner relative to the ability's controller (`any`, `you`, `opponent`, `not_you`),
  colors / not colors, token, "this" / "other", without a counter kind (undying, read from
  last known information), `with_counter` (a kind), `counter_count { kind, at_least,
  at_most }`, `power` / `toughness` ranges `{ at_least, at_most }` (after counters and
  `modify_pt`), `any_of` (a list of filters, at least one of which must match too: "a
  legendary permanent or an artifact"), `keywords` (all of, compared without case with the object's caller-given
  `keywords`), `controlled_by_owner` (`false`: a player other than its owner controls it),
  `attacking` / `blocking` (combat status; from last known information for leaves-the-
  battlefield abilities, 603.10a), `dealt_damage_by` (`"this"`: the ability's source;
  `"attached"`: the object the source is attached to now — "a creature dealt damage by
  this creature / equipped creature this turn"), read from the object's
  `damaged_by_this_turn` (the ids of the objects that dealt it damage this turn).
- **Events** (`Event`): what the loop performed, each tagged with the rule that performed it
  (`Performed { rule, event }`), and the input kinds `zone_change`, `left_game_with_owner`,
  `unattached`, `player_lost`, `lore_counters_added` the caller can pass in `state.events`.

## JSON input

`tests/fixtures/example.json` is a complete example (and a test). The shape:

```json
{
  "mode": "settle",                       // or "check"
  "state": {
    "players": [ { "id": 1, "life": 12 }, { "id": 2, "life": 0 } ],
    "active_player": 1,
    "objects": [
      { "id": 10, "name": "Blood Artist", "owner": 1, "controller": 1,
        "card_types": ["creature"], "power": 0, "toughness": 1,
        "triggers": [ { "label": "Blood Artist",
                        "event": { "kind": "dies", "filter": { "types": ["creature"] } } } ] }
    ],
    "pending_triggers": [ { "source": 10, "controller": 1, "label": "earlier trigger" } ]
  },
  "answers": [ { "kind": "object", "id": 11 }, { "kind": "order", "order": [1, 0, 2] } ]
}
```

Every field not shown has a default (life 20, zone `battlefield`, empty lists, `false`).
Enums are snake_case; tagged enums (`StaticEffect`, `TriggerEvent`, `Condition`,
`StateCondition`, `PlayerPredicate`, `TriggerCause`, `AbilitiesOf`, `LossInstruction`,
`LossReplacementRef`, `Event`, `Decision`, `Answer`) carry a `"kind"` field; `Enchant`,
`Attachment` and `Protection` are externally tagged (`{"object": 5}`). Fields added since
the first version all default, so older inputs mean the same. The output is
`{ "state": <final state>, "result": { "log": [...], "decisions": [...], "priority": 1,
"cleanup_repeats": false, "game_over": null, "checks": 3, "error": null } }`.

## Decisions

Every choice goes through `policy::ask`, which validates the answer, falls back to the
first listed option, and records `{ decision, answer, fallback }`:

| Decision | Rule | First listed |
|---|---|---|
| `legend_rule { player, name, options }` → `object` | 704.5j | first in object order |
| `role_to_keep { player, attached_to, options }` → `object` | 704.5z (tie at the newest timestamp) | first |
| `protector { player, battle, options }` → `player` | 704.5x, 704.5y | first in seat order (`players`) |
| `sector { player, object }` → `sector` | 704.5u | alpha |
| `commander_to_command_zone { player, object }` → `yes` | 704.6d | yes |
| `loss_replacement { player, options }` → `index` | 616.1, 704.7 (two or more loss replacements apply to a player's, or a 2HG team's, loss; options are `{kind: "static", source}` in object order, then `{kind: "effect", player, index}`) | first |
| `regeneration_replacement { player, object }` → `yes` | 616.1, 701.19 (a static "regenerate it" and a shield both apply: yes = the static, the shield stays) | yes |
| `trigger_order { player, part, triggers }` → `order` | 603.3b, 805.7 | listed order (the first goes on the stack first, so the last listed ends on top) |

`Scripted` answers decisions in the order they are asked, which is: each player in APNAP
order makes their legend-rule, Role, protector, commander, regeneration and loss-replacement
choices (101.4, 616.1); then the
sector choices (704.5u's order); later, at each trigger placement, each player in APNAP
order, part 1 then part 2. The world rule involves no choice (704.5k decides ties: all go),
so it has no decision point.

With shared team turns (`variant.shared_team_turns`, always on with `two_headed_giant`;
set it for the default Archenemy setup, 904.2), APNAP order goes team by team: the active
team's players first, then each other team's in turn order (805.6). Trigger placement is
one `trigger_order` decision per team holding all the abilities its players control, which
the team may interleave (805.7); it is asked of the team's first player in APNAP order
(the model doesn't know seats, so not necessarily the primary player of 805.2).

## Coverage

State-based actions: 704.5a, b, c, d, e, f, g, h, i, j, k, m, n, p, q, r, s, t, u, v, w, x,
y, z, aa (with 111.8: a token that left the battlefield changes zones no more); 704.6a, b,
c, d, e, f (each as an option of the variant); 702.103f (bestow); 701.3d; 704.7 (one regeneration
shield, or one loss replacement, for every simultaneous action with that result); 704.8
(last known information from before the whole check). Indestructible (702.12b),
regeneration (701.19a, b, c: shields and static "regenerate it" abilities, with 616.1), protection and Auras/Equipment (702.16c, d, j, k), Equipment
and Fortification legality (301.5c, 301.6), Aura legality (303.4c, d; also Auras attached
to cards in a graveyard, which a zone change leaves attached to nothing, 400.7), Roles (303.7a),
battles (310.7–310.12), Sagas (715.2b, d, e, 715.4), dungeons (309.6), speed (702.179a),
space sculptor (702.158c).

The loop: 117.5 / 704.3 (repeat while actions are performed; then triggers; then check
again; cleanup-step variant of 704.3 and 514.3a), 603.3b (two parts, APNAP, each player
orders their own), 101.4 (APNAP, also for choices), 805.6 and 805.7 (shared team turns:
APNAP by team, each team orders all its players' abilities), 603.3a (controller), 603.2c
(one trigger per occurrence), 603.2d (additional triggers from a creature dying), 603.4
(intervening if as given), 603.6c, 603.10a, c, f (look back), 603.8 (state triggers, also
in the state the loop starts from; they don't retrigger while waiting or on the stack;
player quantifiers, permanent counts, power, toughness, counters, keywords and control of
the source), 810.9a (life in state triggers); "one or more" abilities once per event
(603.2c with 704.3: one check is one event; 800.4a's two steps are two more), with 603.2d
(one additional instance per event in which a creature died); 603.2d in general (any
event, a creature dying, a permanent leaving; abilities of permanents matching a filter,
of the equipped creature, of emblems); "dealt damage by this /
equipped creature this turn" (400.7: by object identity); triggered abilities that
function from a graveyard (113.6b, 113.6m, 108.4a, with 603.10a's look back).

Limited range of influence (801): 801.2, 801.2b, 801.2d (objects and battles in range),
801.5a (protectors chosen in range), 801.7, 801.7a (trigger events within range, looking
back), 801.8 (Auras), 801.9 (Equipment, Fortifications), 801.10 (`modify_pt`, legend-rule
exemptions, static regeneration, Lich's Mirror's shuffle affect only objects in range),
801.11 (state triggers see only players and objects in range), 801.12 (world rule), 801.18
(planes and phenomena exempt except in Grand Melee, 807.2a); Emperor 809.5b, 104.3i.

End of the game and leaving: 104.2a, 104.2c, 104.3b–d, g, 104.4a, 104.4d, 104.5, 810.8a
(including its Transcendence example), 810.8c, 810.8d, 810.9a (state triggers), 810.11
(poison), 903.10a, 800.4a (owned objects leave, control effects end, stack objects not
represented by cards cease, remaining permanents and spells they control exiled), 800.4d,
800.4j, 800.4n. Also 102.3 (teammates aren't opponents), 108.4 (only permanents and spells
have controllers), 201.2a (objects with no name share no name).

## Not covered

- Layers: characteristics are the caller's, except counters and `modify_pt` (additive
  layer 7c; P/T switching, layer 7d, isn't modeled: pass such an object's final toughness
  and no P/T counters). Control-changing effects are only "the object goes back to its
  default controller when its controller leaves the game": an effect that ends because its
  source left the game with its owner (an Aura that a third player controls) isn't
  recomputed. Replacement effects other than regeneration and "if you would lose the game,
  instead" (e.g. "if it would die, exile it instead", the commander replacement of 903.9b,
  Rest in Peace, Kumano's "If a creature dealt damage by this creature this turn would
  die, exile it instead"). Loss replacements record draws (`cards_drawn`) without
  performing them. Lich's Mirror's ruling that a creature dying in the same check lets that
  creature's controller choose between the graveyard and the library, and Exquisite
  Archangel's that its controller chooses between exile and the graveyard when it dies in
  that check, are not decision points: the graveyard is always taken (reading 31).
- Static abilities that function from zones other than the battlefield (and the command
  zone for emblems, schemes, planes and phenomena); triggered abilities whose trigger
  condition is their own card being put into a zone "from anywhere" (113.6k) or that trigger
  on events this model doesn't detect (pass them as `pending_triggers`). Objects with two
  or more names (201.2a; `name` is one string).
- Resolving anything; damage and life changes; modes and targets as abilities are put on
  the stack (603.3c, 603.3d); delayed and reflexive triggers being created; enters triggers,
  "becomes" triggers and every other trigger event the list above doesn't name (pass them as
  `pending_triggers`). 603.2h ("Do this only once each
  turn", Rinoa, Angel Wing) restricts what the ability does as it resolves and whether it
  triggers after it has done it: give the second part as `intervening_if: false`.
- 104.4b loops (the loop stops with an error after 10,000 iterations), 800.4b, c, e–i, k,
  m, p; 805.2's primary player (see "Decisions"). Of limited range of influence: attacks,
  targets, activation and choices other than protectors (801.3–801.6), replacement and
  prevention effects other than Lich's Mirror-style shuffles and static regeneration
  (801.13), winning, draws and loops (801.14–801.16, 104.3h, 104.4e, f), range limits on
  additional-trigger statics and on "can't lose" (a player's own: always in range);
  Grand Melee's turn markers and several stacks (807.4, 807.5); Emperor wins and draws by
  effects (809.5a, c).
- Meld cards (713), which aren't double-faced cards (712.1, 713.1): give one without
  `other_face`, so that an instruction to return it transformed leaves it in exile (712.11a).
  A melded permanent is one object here, also after it leaves the battlefield, where it would
  be two cards (713.8).
- 702.158b (sectors are lost when no player controls a space sculptor permanent — not a
  state-based action); planeswalking itself (704.6f moves the phenomenon and records the
  planeswalk); 704.6e beyond setting the scheme aside.
- Rooms: CR 709.5 has no state-based action, so nothing to model.

## Readings taken where the CR is ambiguous or silent

1. **"Since the last time state-based actions were checked"** (704.5b, 704.5h, 704.6d): every
   check starts a new period, whether or not it performed anything. A player who attempted
   to draw from an empty library while they couldn't lose (Platinum Angel) doesn't lose for
   it after the Angel leaves; a commander put into a graveyard *by* a check is "put into
   that zone since the last check" at the next one.
2. **704.5y while the battle is attacked.** 310.11 says "If a battle that isn't being
   attacked has no player designated as its protector, or its protector is a player who
   can't be its protector"; 704.5x has the attack condition and 704.5y doesn't. The model
   follows 704.5: 704.5y applies even while the battle is attacked (the Invasion rulings'
   "If a Siege's protector ever gains control of it ... This is a state-based action" has no
   attack condition either).
3. **Battle types other than Siege** (none exist, 205.3q): any player in the game can be the
   protector. A battle the same check puts into the graveyard (defense 0) isn't given a
   protector.
4. **An Aura that is also a creature or battle** (303.4d "becomes unattached, then is put
   into its owner's graveyard"): one check performs 704.5p (unattach) and the next 704.5m
   (graveyard, an Aura attached to nothing), as the Mycosynth Lattice (2009-10-01) and
   Encroaching Mycosynth (2023-02-04) rulings say ("It's unattached the next time
   state-based actions are checked, and then immediately put into its owner's graveyard as
   a second state-based action"). As first written, one check performed both; the
   differential harness (nversion-settle-2) found it against the engine. An Equipment that
   is also an Aura follows the Aura rules only.
5. **Legend rule groups** contain only the permanents the rule applies to (Cadric, Spider-
   Verse rulings), so an exempt token isn't an option. Permanents with no name are never
   grouped.
6. **Order of choices** (101.4): each player in APNAP order makes all of their choices for
   one check (legend rule, Roles, protectors, commanders); sector choices follow 704.5u's
   own order (players without a space sculptor permanent first, then the others), each group
   in APNAP order — the CR doesn't order players within a group; the Space Beleren ruling
   says "in turn order", read as starting from the active player.
7. **Roles with the same newest timestamp**: 704.5z doesn't say; the Witch's Mark ruling
   ("that player chooses which one to keep") is followed.
8. **Two-Headed Giant losses**: a player's "you can't lose the game" protects the whole team
   (810.8a), and so does a player's "you don't lose the game for having 0 or less life"
   against 704.6a (810.8a's Transcendence example) — but not against the other ways to
   lose (a teammate's attempted draw from an empty library still loses for the team).
   Individual life totals and poison counters aren't read in 2HG: 704.5a and 704.5c are
   read through the team totals (704.6a, 704.6b; 810.9a). One "if you would lose the game"
   replacement replaces the team's loss (Lich's Mirror's 2HG ruling, 704.7).
9. **"Can't lose" before replacements**: a player who can't lose doesn't have a loss to
   replace (Lich's Mirror ruling).
10. **Leaving the game** (800.4a): all leaving players are processed together, in the rule's
    order (owned objects leave the game; effects giving them control end — the object goes
    back to its default controller, if that player is still in the game; abilities and
    spell copies they control on the stack cease to exist; everything they still control is
    exiled). A spell whose card leaves the game leaves the stack with it. Leaving happens
    immediately after the check that made them lose; its leaves-the-battlefield triggers
    look back to the state just before leaving (or, for the exile of what they still
    control, just before that exile: reading 25).
11. **APNAP without an active player** (800.4j): when the active player has left, APNAP
    order starts from the next player in turn order. Priority goes to the player who would
    have received it or, if they left, the next player in turn order still in the game
    (800.4a).
12. **End of the game**: when the players still in the game are all on one team, that team
    wins (104.2a, 104.2c — including teammates who lost earlier), whatever "can't win"
    effects say (104.2a). When every remaining player loses at once, the game is a draw
    (104.4a).
13. **Listing order of triggered abilities** (only the default policy and the log depend on
    it): waiting abilities given as input first; then those triggered by input events; then
    state triggers of the starting state; then, per check, by event in the order performed
    (game losses; counters removed; unattachments; sectors, protectors, speed; permanents
    put into graveyards in object order, whatever rule moved them; tokens and copies
    ceasing; dungeons; commanders, schemes, phenomena; loss replacements; then what players
    leaving did), by source in object order, by ability in definition order; additional
    instances (603.2d) adjacent; abilities triggering on these triggering last.
14. **Additional triggers from a creature dying** (Teysa Karlov): counted from the look-back
    state, so a Teysa leaving at the same time still counts (Teysa rulings); applied to dies,
    put-into-a-graveyard and leaves-the-battlefield abilities of permanents (not emblems:
    "a triggered ability of a permanent you control") triggered by a creature dying, not
    to "whenever you sacrifice" abilities.
15. **Input events** are checked for triggers against the current state plus the last known
    information of the objects the events say left the battlefield (so objects that left
    together see each other, 603.10a). Waiting abilities given as input are taken as
    complete: abilities that trigger on them triggering are not derived.
16. **State triggers** are checked on the state the loop starts from (a game state like any
    other: what the first check changes — a life total Lich's Mirror sets, control coming
    back when a player leaves — doesn't undo the triggering) and after every check; one
    doesn't trigger again while an instance of it (same source, same label) waits or is on
    the stack (603.8). The states between a check's actions and the leaving it causes
    aren't examined.
17. **Regeneration** replaces a destruction only when every action of the check that moves
    the permanent is a destruction (704.5g/h); with 704.5f, the legend rule etc. it goes.
18. **Counters on a permanent leaving in the same check** (704.5q, r) are still removed and
    logged; last known information is from before the check (704.8).
19. **Object identity**: every zone change gives the object a new id (400.7); events carry the
    old id, the new id and the last known information. New ids are above every id in use,
    including sources of abilities on the stack or waiting.
20. **704.5q with 704.5r** on the same counters: performed together, 704.5r counts what
    704.5q leaves, so the permanent ends with N counters of the kind (not fewer, as adding
    the two removals would give).
21. **Shared team turns** (805.6, 805.7): the decider for a team's trigger order is its first
    player in APNAP order; the team's abilities may be interleaved in any order (part one
    and part two of 603.3b stay separate).
22. **One state trigger, however many players or objects match** (603.8): "when an opponent
    has 10 or less life" is one ability with one trigger condition; it triggers once when
    the game state matches, whether one or three opponents are at 10 or less, and not again
    until it has left the stack (Endrek Sahr, Nine Lives rulings). Its controller is the
    source's controller (603.3a), whoever made the condition true.
23. **Players a quantifier ranges over** are those still in the game (a player who left
    has no hand or life total in the game). "Your opponents control no creatures" (`all`)
    is true when no opponent controls one, including when no opponent is left (the game
    is then over anyway, 104.2a).
24. **Power and toughness in filters** are the model's (given value, counters, `modify_pt`)
    in trigger conditions; in the filters and conditions of static abilities themselves
    (`modify_pt`'s `affects`, "as long as you control a creature with power 4 or greater")
    they are the values after counters only, so that power isn't computed from itself
    (layer dependencies, 613.8, aren't modeled).

25. **What is one event for "one or more" abilities** (603.2c): everything one check of
    state-based actions performs is one event (704.3: "performs all applicable state-based
    actions simultaneously as a single event"). Players leaving the game because of it
    (800.4a, not a state-based action) are further events: the leaving players' owned
    objects leaving the game, control effects ending and their stack objects ceasing are
    one, and "then" the objects they still control being exiled another, each with its own
    look-back state (a source that left with its owner doesn't see the exile). Input events
    (`state.events`) are taken as one event: pass what one event did. With 603.2d
    (Teysa Karlov), a "one or more" ability triggers one additional time per event in
    which at least one of the matching objects is a creature that died, not one per
    creature. In the listing order (reading 13), an event's "one or more" abilities come
    after the abilities its single objects triggered.
26. **"This ability triggers only once each turn"**: at most one instance per turn, also
    with 603.2d additional-trigger effects (the ability states it triggers only once).
    After it triggers, the loop records `triggered_this_turn` on the ability of the source
    if the source is still the same object (400.7); a source that left the battlefield is a
    new object with a new ability.

27. **"Dealt damage by this creature this turn"** is by object (400.7): damage dealt by an
    earlier object that became the source (it left the battlefield and returned) doesn't
    count, and a creature that changed zones hasn't been dealt damage as the new object
    (its record starts empty). The source itself counts (Dread Slaver ruling). For
    "equipped creature", the creature the source is attached to in the look-back state is
    checked (Unscythe, Scythe of the Wretched rulings). Fresh ids stay above every id named
    in a damage record. Regeneration removes damage but not the record.

28. **Abilities functioning from a graveyard and the event that put their card there**:
    whether the source is in the zone its ability functions from is read, for abilities that
    look back in time (dies, leaves the battlefield, put into a graveyard from the
    battlefield, sacrificed, loses the game), from the state immediately before the event
    (603.10a): a card put into the graveyard by the same event — the same check of
    state-based actions, or the same input event — doesn't see it (Bridge from Below,
    Nether Traitor, Furious Forebear, Syrix, Boneyard Scourge rulings), and one that left the
    graveyard in that event still does. For input events, objects their zone changes created
    (by `new_id`) are left out of the look-back state.

29. **Static regeneration** (701.19b) is a replacement effect applied when the destruction
    would happen, so it is evaluated on the state before the check (its source being
    destroyed in the same check still regenerates the others). With a regeneration shield
    also applicable, the permanent's controller chooses (616.1, 616.1e) in their place in
    APNAP order; the first listed answer is the static ability, which keeps the shield
    (Mossbridge Troll ruling: "It retains that shield even if it's used"). Several static
    sources applying are one choice (the result is the same).

30. **What causes a triggered ability to trigger** (603.2d): for dies, put-into-a-graveyard,
    leaves-the-battlefield and "one or more" abilities, the permanents whose leaving is the
    trigger event (for "one or more", those that matched); for a "becomes unattached"
    ability triggered by its source leaving the battlefield while attached, that leaving.
    A "whenever a player sacrifices" ability is caused by the sacrifice, not by a creature
    dying or a permanent leaving (Teysa Karlov, Drivnod, The Masamune rulings; read the same
    way for Gandalf the White's "leaving"). Players losing, 704.5n/p unattachments, chapter
    abilities, state triggers and abilities triggering on abilities triggering have no
    object cause: only `cause: any` applies to them. The effects, and the abilities'
    sources, are read from the look-back state for abilities that look back (a Teysa, Drivnod
    or Gandalf leaving at the same time still applies; Delney's "power 2 or less" is the
    power as the creature last existed), and from the current state otherwise; once an
    ability has triggered, later changes don't add or remove instances (Annie Joins Up,
    Delney rulings). A card in a graveyard isn't a permanent: `permanents` never applies to
    its abilities.

31. **Loss replacements and the check's other actions** (704.7): the replacement is chosen
    with the check's other choices and done after the check's other actions; a source the
    check already moved (an Exquisite Archangel dealt lethal damage) is a new object that
    "exile this" no longer finds (400.7), so it stays in the graveyard, and its other
    instructions are still done (the Archangel ruling: "its effect applies"). Objects the
    check moved aren't shuffled away either (as before for Lich's Mirror).
32. **Choosing among loss replacements** (616.1): when two or more apply to a loss (two
    Archangels, a Throne and Nira's effect), the losing player — for a Two-Headed Giant team
    losing together, its first player in APNAP order (reading 21) — chooses one, in their
    place in the check's APNAP order of choices; the one chosen is done by its own
    controller ("you"). The others don't apply to this loss (704.7: one replacement per
    loss), and a one-shot effect not chosen stays for the next loss.

33. **Becoming unattached when the object or player goes** (701.3d) **and bestow**
    (702.103f): a permanent attached to an object that leaves its zone, or to a player who
    leaves the game, becomes unattached as part of that event — not by a later state-based
    action. So when a check (or a player leaving, or a loss replacement's moves) moves an
    object, what was attached to it is unattached in the same batch (`unattached`, rule
    `701.3d`; its "becomes unattached" abilities trigger with that event, 603.10c), and a
    bestowed Aura so unattached ceases to be bestowed at once (702.103f's first sentence;
    `ceased_to_be_bestowed`, rule `702.103f`): it is already a creature when the next check
    looks (Gnarled Scarhide, Boon Satyr, Nyxborn Rollicker rulings). An ordinary Aura so
    unattached is put into the graveyard by the next check (704.5m), as before. A state
    given with something attached to an object no longer in it (an input event moved it)
    or to a player who left is made consistent first: each check begins with those
    unattachments, as their own batch before the state-based actions. Only a bestowed Aura
    attached to an object or player that is still there but illegal (or to nothing,
    702.103g) is unattached by the check itself, as the exception to 704.5m (702.103f's
    second sentence). Becoming a creature isn't entering the battlefield: it keeps its id,
    counters, damage and tapped status. (As first written, the reference deferred the
    leaving case to the next check; a review found it against 701.3d.)

34. **Ids that attachments and enchant abilities name** count as in use: a fresh id is never
    one an Aura is attached to or a `specific` enchant names, so an Aura never comes to
    enchant a new object with a recycled id.

35. **Range of influence** (801): an object is within a player's range if its controller is
    (a card with no controller: its owner, 108.4a) or it is a battle protected by a player
    who is (801.2d). Ranges are the caller's, fixed for the turn (801.2c, 807.4h: players
    leaving don't change them). A trigger event involving an object that left the
    battlefield happens within range if the object as it last existed was (801.7a); a
    "one or more" ability counts only the matching objects within range (801.11: it doesn't
    see the others) and triggers if any; a player losing must be within range; "becomes
    unattached" needs the object it was attached to within range ("entirely within",
    801.7). State-trigger conditions read only players and permanents within range (801.11:
    "an opponent has 10 or less life" ignores opponents out of range; "no creatures on the
    battlefield" ignores creatures out of range). Static effects affect only objects within
    their controller's range (801.10). The world rule compares each world permanent with
    the world permanents within its controller's range (801.12), which needn't be
    symmetric. A protector is chosen among players in range (801.5a); if none can be, the
    battle is put into the graveyard (704.5x, 310.11).
36. **Emperor** (809.5b): when an emperor loses the game, every teammate still in the game
    loses in the same check (reason `emperor`, rule `809.5b`), except a teammate who can't
    lose the game; a teammate's own loss replacement applies to their loss. An emperor
    whose loss is replaced doesn't lose, so the team doesn't either.

## Differential harness

`mtg-tools settle-diff` (work item nversion-settle-2; `crates/mtg-tools/src/settle_diff/`)
compares this crate with the engine's settle loop (`sba.rs`, `triggers.rs`). The engine
records each settle loop (`crates/mtg-engine/src/settle_export.rs`): its state in this
crate's JSON before every check of state-based actions, what each check did, the state
triggers it found and the order it put triggered abilities on the stack. The harness then
compares
- **step by step**: from the engine's own state before each step, this crate performs the
  same step (`check_once`; `triggers::detect_state`; `triggers::put_on_stack`), and the
  actions performed (class of rule — put into a graveyard, destroyed, sacrificed, ceased,
  unattached, counters removed, lost, left — object and destination), the abilities they
  triggered (source, controller, label; only abilities the export translated) and the order
  abilities went on the stack are compared;
- **the whole loop**: when every state was exported, no ability outside this crate's
  vocabulary triggered and no characteristic this crate doesn't recompute changed between
  checks, `settle` runs from the engine's first state and the final zone of every object,
  the abilities added to the stack and the outcome are compared, under the id mapping the
  two sides' zone changes give (both mint new ids, 400.7).

Abilities that trigger on another ability triggering (603.3b's second part: Historian's
Boon, Strict Proctor, Aboleth Spawn, Firebender Ascension) are seen by the engine as that
ability is put on the stack, or removed from it for want of a legal target, and go on the
stack in the same placement: they are given to this crate as waiting abilities flagged
`on_ability_triggering`, and a whole loop with one isn't compared (reading 15: this crate
doesn't derive them from the abilities it's given as waiting).

The engine's decisions (the legendary permanent it kept, protectors, sectors, commanders,
each player's trigger order) are replayed by a policy that answers this crate's decisions in
its own order; the answers it used are written as `answers` in the dumped inputs, so
`cargo run -p mtg-settle-ref --bin settle-ref < input.json` reproduces a dumped step. The
export translates what this crate's vocabulary has (triggered abilities: dies, put into a
graveyard from the battlefield, leaves the battlefield, sacrificed, a player loses the game,
becomes unattached, chapter abilities, undying, persist, "when you control no ..."; statics:
Teysa Karlov's additional triggers, Lich's Mirror's replacement; protections by color, card
type and subtype) and gives what the engine evaluates as facts (a permanent the legend rule
doesn't apply to; "can't lose" and "doesn't lose for 0 life" as emblems of the player; an
Aura's enchant restriction as "anything" or "nothing" for what it's attached to); states it
can't express are skipped and counted by reason. Disagreements explained by a registered
reading or a named harness limit are counted apart (`settle_diff/known.rs`). This crate
stays free of any engine dependency.

```sh
cargo run --release -p mtg-tools -- settle-diff --stress               # this crate's test boards with real cards (also a cargo test)
cargo run --release -p mtg-tools -- settle-diff --games 200 --jobs 2   # random games: two-player, Free-for-All, 2HG, Commander, Archenemy, Planechase
MTG_SETTLE_SNAPSHOT=$PWD/target/settle-snap cargo test -p mtg-engine   # every settle of the engine's tests ...
cargo run --release -p mtg-tools -- settle-diff --snapshots target/settle-snap   # ... compared
```
Options: `--variant NAME` (one kind of game), `--show N`, `--dump DIR` (each disagreeing
record with this crate's inputs for the disagreeing steps), `--record FILE` (re-run one
dumped record), `--show-known`, `--quiet`. The run exits with status 1 on an unexplained
disagreement or an error.

## Tests

`cargo test -p mtg-settle-ref`: CR 704 sub-rules and the examples of 704.4, 704.7, 704.8
(`tests/cr704_sbas.rs`); the loop, trigger placement and detection with the examples of
603.2c, 603.8, 603.10a, 800.4d (`tests/cr603_117_loop.rs`); the end of the game, 800.4a's
four examples, 810.8a's Transcendence example, 2HG and shared team turns, Commander,
Archenemy and Planechase (`tests/multiplayer_and_variants.rs`, `tests/cr603_117_loop.rs`);
card rulings (`tests/rulings.rs`); the JSON format (`tests/json.rs`); state triggers with
general conditions (`tests/cr603_8_state_triggers.rs`); "one or more" abilities, once each
turn and events (`tests/cr603_2c_one_or_more.rs`); damage records
(`tests/r400_7_dealt_damage_by.rs`); graveyard abilities (`tests/r113_6_graveyard_triggers.rs`); static regeneration
(`tests/r701_19b_static_regeneration.rs`); additional triggers
(`tests/cr603_2d_additional_triggers.rs`); loss replacements
(`tests/r104_3_loss_replacements.rs`); bestow (`tests/k702_103_bestow.rs`); Auras on cards in graveyards
(`tests/r303_4_auras_on_cards.rs`); range of influence and Emperor
(`tests/r801_range_of_influence.rs`).

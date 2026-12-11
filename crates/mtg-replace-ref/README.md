# mtg-replace-ref — a clean-room reference for replacement and prevention effects

An independent implementation of Comprehensive Rules 614–616 (replacement effects,
prevention effects and their interaction), written **only** from
`data/comprehensive-rules.txt`, the Scryfall rulings and Oracle text — never from
`mtg-engine`'s code or tests. Its purpose is comparison: `nversion-replacement-2` feeds it
the events our engine processes and compares the results, so that a misreading shared by
our engine and the tests written from the same reading shows up as a disagreement.

It is not a game engine. It knows nothing of priority, the stack, triggers, layers or
state-based actions; it takes a snapshot of the game, the replacement/prevention effects
and "can't" effects that exist, and the events that would happen, and returns what does
happen.

## Use

```rust
use mtg_replace_ref::*;
let out: Outcome = run(&input);          // or run_json(&json_string)
```

or `cargo run -p mtg-replace-ref < input.json > outcome.json`.

### Input (`Input`, JSON)

```json
{
  "state": {
    "players": [{"id": 0, "life": 20}, {"id": 1, "life": 20}],
    "active_player": 0,
    "step": "precombat_main",
    "objects": [
      {"id": 10, "owner": 1, "controller": 1, "zone": "battlefield",
       "chars": {"name": "Bear", "types": ["creature"], "power": 2, "toughness": 2}},
      {"id": 20, "owner": 0, "controller": 0,
       "chars": {"name": "Rest in Peace", "types": ["enchantment"]}}
    ]
  },
  "effects": [
    {"id": 1, "source": 20, "controller": 0, "timestamp": 1, "origin": {"kind": "static"},
     "pattern": {"kind": "zone_change", "to": ["graveyard"]},
     "action": {"kind": "change_destination", "to": "exile"}}
  ],
  "restrictions": [],
  "steps": [[{"kind": "zone_change", "object": 10, "from": "battlefield",
              "to": "graveyard", "cause": "destroy"}]],
  "policy": {"scripted": [{"value": {"effect": 1}}]}
}
```

Almost every field has a default (`zone` defaults to the battlefield, lists to empty,
`origin.zones` to `["battlefield"]`, a filter left out matches anything; but a player's
`life` defaults to 0, and a `sacrifice` without `count` sacrifices every matching
permanent while `discard` and `move_chosen` default to one). The types are documented
in the source:

- `model.rs` — `GameState`, `Player` (life, counters, library top first, `cant_win`,
  cards drawn this step), `Object` (owner, controller, zone, token, `chars`, tapped,
  damage, counters, in combat, `abilities_from`/`copiable` for copies, "as enters"
  choices).
- `event.rs` — `Event`: `zone_change` (with `cause`, the player putting it there `by`,
  and for entering the battlefield an `enter` status: controller, tapped, counters,
  copy, back face up, cast, the characteristics it would have there, choices),
  `damage` (source, recipient, amount, combat, preventable), `gain_life`, `lose_life`
  (`from_damage`), `pay_life`, `put_counters` (`by_effect`), `remove_counters`,
  `mark_damage`, `draw`, `create_tokens`, `tap`, `untap`, `remove_all_damage`,
  `remove_from_combat`, `begin_step`, `begin_turn`, `win_game`, `lose_game`; and
  instructions that expand into events: `mill`, `exile_top`,
  `look_at_top_put_one_in_hand`, `sacrifice`, `discard`, `move_chosen` (and `draw` with a
  count above 1, `create_tokens`).
- `effect.rs` — `Effect` (id, source, controller, timestamp, `origin`: `static`
  (optionally `self_only`: "this permanent ..."), `resolved` (a shield or "this turn"
  effect) or `self_replacement` of a resolving spell; `pattern`: which events;
  `condition`; `action`: what it does; `uses` for "the next time ..."; `shield` for
  "prevent the next N"), `Restriction` ("can't"), and the filter language.
- `decision.rs` — `Policy` (`"first_listed"` or `{"scripted": [answers]}`) and the
  `Decision` records.

The events of one step happen at the same time; steps happen in order.

### Output (`Outcome`)

- `groups` — the events that happened, in order; each group happened at the same time.
- `decisions` — every choice a player made: chooser, kind (`apply_effect`, `optional`,
  `copy_choice`, `enter_choice`, `choose_objects`, `shield_amount`, `choose_target`), the
  rule giving the choice, the options, the bounds, what was chosen and whether the policy
  defaulted. A choice with only one legal answer (one option; all of them, or none, to
  take) isn't a decision: it isn't recorded and takes no scripted answer.
- `applications` — each effect applied, to which event (before), under which step of
  616.1, with what result.
- `ignored` — instructions that couldn't be carried out (CR 614.6, 609.3, 614.17).
- `prevented` — damage prevented, one record per prevention effect per step (615.13).
- `scheduled` — what "skip ..., then ..." effects scheduled (614.10b).
- `state`, `effects` — the game and the effects afterwards.

### Answering decisions

`Policy::FirstListed` takes the first option (the first `min` for a multi-pick).
`Policy::Scripted(answers)` consumes one answer per decision, in order: `{"index": n}`,
`{"indices": [..]}`, `{"value": <option>}` or `{"values": [..]}` (options are
`{"effect": id}`, `{"object": id}`, `{"player": id}`, `{"target": ...}`,
`{"amount": n}`, `{"color": "red"}`, `{"label": "..."}`, `"yes"`, `"no"`). An invalid or
missing answer falls back to the first listed option and marks the decision
`defaulted`. Effects are offered in timestamp order (then id).

## How it applies the rules

For each step:

1. The events are taken in APNAP order of the player who makes their choices (616.1,
   101.4): the affected object's controller, its owner if it has none (a card outside the
   battlefield and stack), the affected player, or for an entering permanent the player
   it would enter under the control of (Land Equilibrium's ruling: "the player who will
   control that land chooses"; by default the player putting it there, 110.2a). A zone
   change of an object that isn't in the zone it moves from (it moved earlier, 400.7)
   never happens and no effect applies to it (614.7).
2. For each event, the effects that apply are found (an effect exists if it's a resolved
   effect; a self-replacement of the spell that produced the event; or a static ability
   whose source is on the battlefield before the event — except "this permanent ..."
   abilities, which also apply as their own permanent (or a copy of it) enters,
   614.12). An event that can't happen (a restriction) is open only to self-replacement
   effects (614.17c). The candidates are narrowed by 616.1g (a destruction's effects
   before those on the zone change it is, reading 9) and 616.1a–d (self-replacement;
   control of an entering object; copy as it enters; back face up), and one is chosen — a
   decision when more than one remains. It applies; each effect gets one opportunity per
   event and the events replacing it (614.5); the loop repeats with what is now
   applicable (616.1f, 616.2). Zero damage, zero life gain and the like aren't events
   (614.7a, 119.10). An instruction (`sacrifice`, `discard`, `mill`, `exile_top`,
   `move_chosen`, `create_tokens`) is offered as a whole, then its events (the
   instructed player choosing, APNAP) join the step's other events and are offered in
   turn; a `draw` of N cards is N draws, one at a time (121.2, 121.2c). Events an
   instruction or a replacement produces keep the effects already applied (614.5:
   Thought Reflection's "draw two cards instead" isn't doubled again).
3. An effect either modifies the event (destination, amount, recipient, how it enters)
   or replaces it with a sequence of new events, processed the same way. One effect may
   modify the event in several ways at once (`all`: "This creature enters tapped with
   three stun counters on it" is one replacement effect, CR 614.1c, chosen once among the
   others, 616.1; added by nversion-replacement-3).
4. The results of the damage that will be dealt (120.3, 120.4c: life loss, poison and
   -1/-1 counters, marked damage, loyalty and defense counters removed, lifelink) are
   part of the same event: they go through steps 1–3 after the step's other events, so
   the effects that exist as the step happens modify them (Ali from Cairo destroyed at
   the same time still applies). The surviving events happen together, the zone changes
   last (damage to a creature destroyed at the same time is dealt); restrictions are
   checked against the game before any of them. Then the replacing sequences run.

"Enters" effects see the permanent as it would exist on the battlefield (614.12: a copy
effect already applied changes it; `enter.chars` lets the caller give an effect that
would apply there). "As enters" choices are made before it enters (614.12a), never
choosing objects entering at the same time or already chosen (614.13a–b), and a library's
cards that are entering aren't milled or exiled (614.13b).

## Readings where the rules leave room (judgment calls)

1. **"The next time" over simultaneous events.** An effect used up after one use (a
   "next time ..." shield, regeneration shield, skip) applies to every event of one
   simultaneous step it matches and is then used up. CR 615.8 says this for damage ("the
   next instance of damage from that source"), and Mirrorwood Treefolk's ruling for a
   "next time" redirection of combat damage from several sources; the reference extends
   it to every one-shot replacement (two lifelink sources' life gains at once, say). (Only an event it changed uses it up: a shield applied to damage
   that can't be prevented, or a redirection that does nothing, stays, CR 609.7b.)
2. **Splitting a prevention shield** (615.7). When a "prevent the next N" shield applies
   to damage while other damage dealt at the same time could also use it, the player
   chooses how much of the shield to spend here (`shield_amount`), between what the
   other damage can't absorb and all of it. The first listed option spends as much as
   possible. A player's own simultaneous events are taken in input order.
3. **Simultaneous events replaced by sequences.** When some events of a step are
   replaced by a sequence of events (Kalitas: exile and create a token), the unreplaced
   and modified events of the step happen first, together, then each sequence in APNAP
   order (as CR 121.7 has it for draws). The rules say all of it happens "instead" at
   that moment; the reference linearizes it. The same holds for a permanent whose
   entering requires paying or moving something (Breeding Pool's life, devour's
   sacrifices, Sutured Ghoul's exile, Mox Diamond's discard, the sacrifices of Heart of
   Yavimaya, Lotus Vale and Sheltered Valley): its cost happens, then it enters, after
   the permanents entering at the same time without one, and such permanents one after
   another. The exception, following Thunder-Thrash Elder's ruling that, when two
   creatures with devour enter together, "All creatures devoured this way are
   sacrificed at the same time": the objects that permanents entering at the same time
   move as they enter ("as enters" choices of objects: devour's sacrifices, Sutured
   Ghoul's exile) move at the same time, then those permanents enter together (until
   nversion-replacement-2 each moved in a step of its own).
   A known defect of this linearization (found by nversion-replacement-2's review, not
   fixed: it needs the restructure into one simultaneous step): a static ability of a
   permanent that leaves in the step no longer applies to what a replacing sequence puts
   onto the battlefield, against CR 614.4 and Rhythm of the Wild's ruling (2019-05-03,
   "If Rhythm of the Wild leaves the battlefield at the same time that a nontoken
   creature enters the battlefield ..., that creature still gets a +1/+1 counter or
   haste."): Kalitas's Zombie gets no counter from a Grumgully, the Generous destroyed at
   the same time (our engine gives it one; register
   `replacing-instructions-run-as-the-effect-applies`).
4. **"If you do" after a replaced cost.** An "if you do" cost that the player performed,
   even if another effect replaced part of it (a discard exiled by Rest in Peace, a life
   payment Ashiok turns into exiling cards), counts as done; Breeding Pool paid through
   Ashiok enters untapped. A mandatory cost that can't be paid in full is paid as far as
   possible (609.3) and "if you do" is false (Lotus Vale with one untapped land
   sacrifices it and goes to the graveyard). An optional cost that can't be paid in full
   can't be chosen (608.2d).
5. **Counters from damage and "if an effect would put counters"** (614.16). -1/-1 and
   poison counters that are the result of damage aren't put "by an effect", whether the
   damage is combat damage or dealt by a resolving spell or ability (Doubling Season
   doubles neither): Selesnya Loft Gardens' ruling (2012-06-01), on the same wording,
   "Any -1/-1 counters that are placed on a creature because of wither or infect are
   also not doubled." Wordings without "an effect" (Hardened Scales, Vizier of Remedies)
   see both. (Until nversion-replacement-2 the reference doubled those of noncombat
   damage; the ruling was found by the comparison.)
6. **Damage results are aggregated.** The life loss of one player from damage dealt at
   the same time is one event; so are the -1/-1 counters on one creature (as Vizier of
   Remedies' ruling requires), the damage marked on one creature, and the life a
   lifelink source's controller gains per source.
   (Our engine's register differs on two points: counters that different players put
   are separate events, decided by the user on Nov 19,
   `damage-counters-put-by-different-players-are-separate-events`; and the life lost to
   each source is an event of its own, provisional, `damage-life-loss-per-source`.)
7. **Who "you" is for a permanent's own ability as it enters**: the player it will enter
   under the control of (Breeding Pool's payment, Clone's choice, Heart of Yavimaya's
   sacrifice), also for a card that has no controller yet (CR 109.5 makes "you" a card's
   owner while it has no controller; the reference looks at the permanent as it would
   exist on the battlefield, as 614.12 has replacement effects look at it).
8. **Leaving and arriving permanents.** A static ability of a permanent applies to the
   event that moves that permanent off the battlefield (Rest in Peace destroyed is
   exiled; Kalitas dying with other creatures exiles them) but not to a permanent
   entering at the same time as it (Containment Priest, Vizier of Remedies, Spelunking,
   Solemnity, Orb of Dreams), following the rulings.
9. **A destruction and the zone change it is.** Destroying a permanent is moving it to
   its owner's graveyard (701.8a), worded as creating a token is putting it onto the
   battlefield (701.7a), which 616.1g's example calls "an event contained within the event
   of creating a token": the effects on the destruction (regeneration shields, shield
   counters, "if ~ would be destroyed") are chosen first, and those on the zone change
   ("would die", "would be put into a graveyard") only after one of them has been (616.1g;
   `on_destruction`). A destruction whose destination another effect changed is still a
   destruction (Bane of Progress's, Hellfire's and Saw in Half's rulings), so either order
   would regenerate. (Until nversion-replacement-3's review the player ordered both kinds
   under 616.1e, and an effect replacing the death with a sequence of events, Kalitas's
   exile and Zombie, chosen first ended the destruction: the shield went unused, against
   616.1g and those rulings. Found by the comparison with our engine.)
10. **The game ending.** Once a player wins (or all but one lose), nothing more is
    processed (104.1; Laboratory Maniac's ruling).
11. **Choices offered by expansion instructions** (which card Underrealm Lich keeps,
    which permanent is sacrificed) are made by the instructed player; "first listed"
    picks the first in the state's object order.
12. **A cost paid while a permanent enters comes first.** The cost an "as enters" or
    "If this would enter" effect requires is paid as soon as that effect is applied, and
    the remaining replacement effects are then applied (616.1f) to the game as it is
    after the payment: Land Equilibrium applied after Heart of Yavimaya's replacement
    counts the lands without the sacrificed Forest (applied before it, it counts the
    Forest). Land Equilibrium's ruling ("After applying one, if the other one would
    still be applicable, it's then applied") leaves the moment open.
13. **"The first one they draw."** "Except the first one they draw in each of their
    draw steps" (Notion Thief) counts the draws that happened, an attempted draw from an
    empty library included, not a draw another effect replaced.

## What it covers

CR 614.1–614.13 (614.1a–d kinds, 614.4 timing, 614.5, 614.6, 614.7/614.7a, 614.8
regeneration, 614.9 redirection, 614.10 skips and 614.10a–b, 614.11/614.11a draws,
614.12 and 614.12a–c, 614.13a–c), 614.15 self-replacement, 614.16, 614.17/614.17c; 615.1
through 615.13; 616.1, 616.1a–g, 616.2; and the replacement effects of counters
(122.1c–d, 122.1h), 119.7, 119.10, 120.3–120.4, 121.2/121.4/121.6, 306.5b, 310.4b, 701.19.

Tests: every example in CR 614–616 (`cr_example!`), the rules above (`cr!`), and the
rulings of the replacement and prevention cards named by the work item (`ruling!`):
Rest in Peace, Leyline of the Void, Doubling Season, Hardened Scales, Furnace of Rath,
Torbran, Fog, Circle of Protection: Red, Worship, Containment Priest, Spelunking,
Laboratory Maniac, Notion Thief, Underrealm Lich, Anafenza, Kalitas, Clone, Phyrexian
Metamorph, Heart of Yavimaya, Land Equilibrium, Lotus Vale, Mox Diamond, Sheltered Valley,
the five "Words of", Pariah, Stuffy Doll, Gisela, Solemnity, Vizier of Remedies, Melira,
and Essence of the Wild, Soul-Scar Mage, Breeding Pool, Mending Hands, Thought
Reflection, Black Vise, Thunder-Thrash Elder, Fortune Thief (Progenitus and Kitchen
Finks modeled without rulings).

Added by nversion-replacement-3 (each with a test): one effect doing several
modifications (`Action::All`, CR 614.1c, 616.1; `cards_counters::one_ability_entering_tapped_with_counters_is_one_effect`);
`modify_count` on life gained or lost ("If you would gain life, you gain twice that much
life instead", CR 614.1a, Boon Reflection's and Rhox Faithmender's rulings;
`cards_damage::life_gain_doublers_are_cumulative_and_only_for_their_controller`);
`Template::SetLife` ("your life total becomes N", CR 119.5) and `Template::MoveAll`
(everything a player owns in some zones, permanents whoever controls them: Lich's
Mirror's rulings; `cards_zones::lich_s_mirror_moves_what_its_controller_owns_draws_seven_and_sets_life`);
`Action::PreventEach` (a prevention whose additional effect happens for each damage event
it prevents: "If a source would deal damage to you, prevent that damage. Put an
incarnation counter on ~", Nine Lives's and Ironscale Hydra's rulings;
`cr615::r615_5_a_source_wording_prevention_puts_a_counter_for_each_source`). Fixed by
nversion-replacement-3: `prevent`'s additional effect (CR 615.5) happens once for all the
damage it prevents to one recipient at the same time, not once per damage event
(Undergrowth Champion's, Oathsworn Knight's and Phantom Tiger's rulings;
`cr615::r615_5_a_prevention_effects_additional_effect_happens_once_for_damage_from_several_sources`).
Fixed by nversion-replacement-3's review: 616.1g for a destruction and the zone change it
is (reading 9; `cr616::r616_1g_a_destruction_contains_the_zone_change_it_is`), and an
`all` effect's 616.1b–d step, which is that of any of its parts, not of its first alone
(`cr616::r616_1b_one_effect_with_a_control_part_is_chosen_first`).

## What it doesn't cover

- 614.11b / 121.6c (an additional action on a drawn card when the draw is replaced),
  614.14 (linked "exiled with" abilities), 614.17a/b/d (can't-effects on costs and on
  entering) — no events for them in the model.
- Replacement effects on the *number* of cards drawn by one instruction (121.2a), on
  mana, on casting, on turning face up (614.1e), on game losses, and "excess damage"
  (120.4a).
- Layers: characteristics are given by the caller (`chars`, `enter.chars`, `copiable`).
  A copy takes the copied object's copiable values plus the "except" types.
- 101.4d (restarting APNAP order); team play; "as though" effects.
- Shield counters' "destroyed as the result of an effect" is `cause: destroy`; a
  destruction by lethal damage or deathtouch (CR 704.5g–h) is `state_based_destroy`
  (`Pattern::destroyed` matches both, `Pattern::destroyed_by_effect` only the first), so
  a shield counter doesn't stop it (Protection Magic's ruling). (Until
  nversion-replacement-2 the two weren't distinguished.)
- A card put into a library goes on top (no shuffling or positions).
- (Found by nversion-replacement-3, left out:) an object two simultaneous events would
  move to different zones (CR 400.6: its controller chooses; Lich's Mirror's ruling with a
  creature dying at the same time); which objects can enter transformed and what a
  permanent entering transformed has (701.27j, 712.11a; the caller gives `enter.chars`
  only for the face as proposed); "can't enter the battlefield" effects (614.17d).

Not in this edition of the CR: the work item mentions 616.3–616.5 and "614.16 (if you
do)"; the CR effective 2026-09-25 has only 616.1–616.2, and 614.16 is about tokens and
counters created by replacement effects. "If you do" is covered under reading 4.

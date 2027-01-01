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
  `won`, `lost`, `left_game`, cards drawn this step), `Object` (owner, controller,
  `control_effect`: an effect gives that player control, default false, reading 24;
  `control_effects`, a list of `{"player", "source"}`, and `default_controller`, reading 31; zone,
  token, `chars`, tapped,
  damage, counters, in combat, `abilities_from`/`copiable` for copies, "as enters"
  choices; `face_down`, with the `face_up_chars` it has again elsewhere, and
  `no_abilities`, a copy of a face-down permanent: all default to no, reading 30).
- `event.rs` — `Event`: `zone_change` (with `cause`, the player putting it there `by`,
  for entering the battlefield an `enter` status: controller, tapped, counters and who
  puts them (`counters_by`; `counter_parts` when several players do, reading 6), copy, back
  face up, cast, the characteristics it would have
  there, choices; for another destination the counters it is put there with,
  `with_counters`), `damage` (source, recipient, amount, combat, preventable),
  `gain_life`, `lose_life` (`from_damage`), `pay_life`, `put_counters` (`by_effect`, default
  true: false for counters put as a cost, by a turn-based action or as a result of damage,
  reading 5; the player putting them `by`, or `parts` when several players do, reading 6),
  `remove_counters`,
  `mark_damage`, `draw`, `create_tokens` (`by_effect`, default true: false for tokens created as a
  cost, reading 5), `tap`, `untap`, `turn_face_down`,
  `remove_all_damage`,
  `remove_from_combat`, `begin_step`, `begin_turn`, `win_game`, `lose_game`; and
  instructions that expand into events: `mill`, `exile_top`,
  `look_at_top_put_one_in_hand`, `sacrifice`, `discard`, `move_chosen`, `set_life`,
  `move_all` (and `draw` with a
  count above 1, `create_tokens`).
- `effect.rs` — `Effect` (id, source, controller, timestamp, `origin`: `static`
  (optionally `self_only`: "this permanent ..."; its "you" is whoever controls `source`
  at the time, CR 109.5, not `controller`), `resolved` (a shield or "this turn" effect;
  its "you" is always `controller`) or `self_replacement` of a resolving spell (likewise);
  `pattern`: which events; `condition`; `action`: what it does; `uses` for "the next time ..."; `shield` for
  "prevent the next N" and "the next N damage ... is dealt to ... instead"; `once_for`:
  which damage dealt at the same time one application is for, reading 32),
  `Restriction` ("can't"), and the filter language.
- `decision.rs` — `Policy` (`"first_listed"` or `{"scripted": [answers]}`) and the
  `Decision` records.

The events of one step happen at the same time; steps happen in order.

### Output (`Outcome`)

- `groups` — the events that happened, in order; each group happened at the same time (the
  order within one says nothing; a step of which nothing is left, its damage all prevented say,
  has none).
  One step is one group, with what replaced its events; before it, if a permanent
  entering in it required something first, a group of those costs (one per part of a
  cost with several parts, and the draws a cost was replaced with); after it, a group for
  each draw, "then" and additional effect of a prevention that follows it (reading 3).
- `decisions` — every choice a player made: chooser, kind (`apply_effect`, `optional`,
  `copy_choice`, `enter_choice`, `choose_objects`, `shield_amount` (also how much damage
  a `redirect_next` takes from an event, rule `614.9`), `counter_part` (in which player's
  part of the counters several players put a change is made, reading 6), `choose_target`,
  `choose_player`, reading 31), the
  rule giving the choice, the options, the bounds, what was chosen and whether the policy
  defaulted. A choice with only one legal answer (one option; all of them, or none, to
  take) isn't a decision: it isn't recorded and takes no scripted answer.
- `applications` — each effect applied, to which event (before), under which step of
  616.1, with what result.
- `ignored` — instructions that couldn't be carried out (CR 614.6, 609.3, 614.17),
  and those of a mandatory cost that wasn't paid (118.3, reading 4).
- `prevented` — damage prevented, one record per prevention effect per step (615.13).
- `scheduled` — what "skip ..., then ..." effects scheduled (614.10b).
- `draw` — the game is a draw (default false): all the players left lost at once (104.4a), or
  prevention effects' additional effects form a loop nobody can stop (104.4b; reading 27).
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
   whose source is on the battlefield as the step is proposed, 614.4 — except "this
   permanent ..." abilities, which also apply as their own permanent (or a copy of it)
   enters, 614.12). An event that can't happen (a restriction) is open only to self-replacement
   effects (614.17c). The candidates are narrowed by 616.1g (a destruction's effects
   before those on the zone change it is, reading 9; a payment of life's before those on the
   loss, reading 33) and 616.1a–d (self-replacement;
   control of an entering object; copy as it enters; back face up), and one is chosen — a
   decision when more than one remains. It applies; each effect gets one opportunity per
   event and the events replacing it (614.5); the loop repeats with what is now
   applicable (616.1f, 616.2). Zero damage, zero life gain and the like aren't events
   (614.7a, 119.10). An effect chosen for damage is applied at the same time to the step's
   other damage that its text makes part of the same event (700.1; reading 32). An
   instruction (`sacrifice`, `discard`, `mill`, `exile_top`,
   `move_chosen`, `create_tokens`) is offered as a whole, then its events (the
   instructed player choosing, APNAP) join the step's other events and are offered in
   turn; a `draw` of N cards is N draws, one at a time (121.2, 121.2c). Events an
   instruction or a replacement produces keep the effects already applied (614.5:
   Thought Reflection's "draw two cards instead" isn't doubled again); a prevention's
   additional effects are new events (615.5; reading 27).
3. An effect either modifies the event (destination, amount, recipient, how it enters)
   or replaces it with a sequence of new events. Those are part of the same step (614.6)
   and join its other events, to be processed the same way, up to the first card draw:
   the draws, one at a time, and what the sequence has after them follow the step
   (121.7; reading 3). One effect may modify the event in several ways at once (`all`:
   "This creature enters tapped with three stun counters on it" is one replacement
   effect, CR 614.1c, chosen once among the others, 616.1; added by
   nversion-replacement-3).
4. When every event of the step has been through this, what its entering permanents need
   done first (a cost, the objects they move as they enter) happens, all of it together.
   Until then nothing has been done: applying an effect only settles what will be
   (reading 12).
5. The results of the damage that will be dealt (120.3, 120.4c: life loss, poison (infect,
   and toxic if the source has `chars.toxic`) and -1/-1 counters, marked damage, loyalty
   and defense counters removed, lifelink), and the life a prevention effect has a player gain (120.4d's example; reading 23), are
   part of the same event: they go through steps 1–3 last, so the effects that exist as
   the step happens modify them (Ali from Cairo destroyed at the same time still
   applies). After those come the losses of life of a player with an effect on what the step
   makes of their life total ("If your life total would be reduced to 0 or less"), all
   together, and last what a "your life total becomes N" needs, with what its text has after
   it (reading 25). The surviving events happen together, as one group, the zone changes
   last (damage to a creature destroyed at the same time is dealt); restrictions are
   checked against the game before any of them. Then what follows the step happens, each
   as a step of its own, to which the effects that exist by then apply: the draws, what a
   text puts after the event with "then" (Land Equilibrium's sacrifice), and the
   other additional effects of prevention effects (615.5).

"Enters" effects see the permanent as it would exist on the battlefield (614.12: a copy
effect already applied changes it; `enter.chars` lets the caller give an effect that
would apply there). "As enters" choices are made before it enters (614.12a). A choice of
objects that will change zones never includes an object entering or leaving any zone in
the same step, or already chosen for such an effect (614.13a; reading 22), and a
library's cards that are entering aren't milled or exiled (614.13b).

## Readings where the rules leave room (judgment calls)

1. **"The next time" over simultaneous events.** An effect used up after one use (a
   "next time ..." shield, regeneration shield, skip) applies to every event of one
   simultaneous step it matches and is then used up. CR 615.8 says this for damage ("the
   next instance of damage from that source"), and Mirrorwood Treefolk's ruling for a
   "next time" redirection of combat damage from several sources; the reference extends
   it to every one-shot replacement (two lifelink sources' life gains at once, say). Of two
   such effects on the same damage, one takes all of it and the other is kept (reading 32).
   (Only an event it changed uses it up: a shield applied to damage
   that can't be prevented, or a redirection that does nothing, stays, CR 609.7b.)
2. **Splitting a prevention shield** (615.7). When a "prevent the next N" shield applies
   to damage while other damage dealt at the same time could also use it, the player
   chooses how much of the shield to spend here (`shield_amount`), between what the
   other damage can't absorb and all of it. The first listed option spends as much as
   possible. A player's own simultaneous events are taken in input order. The shield is
   applied to all the damage it covers at once, however it is divided: no other effect comes
   between two sources' parts of it (reading 32).
3. **One simultaneous step.** What replaces one of several simultaneous events is part of
   that simultaneous event (614.6: the replaced event "never happens. A modified event
   occurs instead"). For a single event an official answer says so: when Thalia, Heretic
   Cathar would die and Kalitas replaces that, "Thalia ends up exiled and the token that was
   created enters the battlefield tapped" by Thalia's ability (Nathan Long, Magic Rules
   NetRep, January 4, 2018, https://apps.magicjudges.org/forum/topic/40342/; not in
   `data/`). For several events at once: Kalitas's exile and Zombie, umbra armor's removal of damage and
   destruction of the Aura, and the other creatures dying are one group. So the effects
   that apply to any of it are those that existed as the step was proposed (614.4:
   "Replacement effects must exist before the appropriate event occurs"): Kalitas's Zombie
   gets the counter of a Grumgully, the Generous dying at the same time, and an effect
   whose source arrives in the step applies to none of its events (614.12 lets the
   entering permanent's own "this permanent" abilities apply to its own entering).
   What an entering permanent needs done first (Breeding Pool's life, devour's sacrifices,
   Sutured Ghoul's exile, Mox Diamond's discard, the sacrifices of Heart of Yavimaya, Lotus
   Vale and Sheltered Valley) is a group before it: "You have to sacrifice a forest before
   this card is put onto the battlefield" (Heart of Yavimaya's ruling). How it's
   worked out and when it is done is reading 12. This follows from it, or is this
   reference's own reading:
   - **A cost's own events are judged by the effects that existed as the whole step was
     proposed**, not by those left as the cost is paid: they are settled with the rest of
     the step, before anything moves (reading 12). Rhythm of the Wild's ruling (2019-05-03)
     has such a cost paid "at the same time that" the creature enters: "If Rhythm of the
     Wild leaves the battlefield at the same time that a nontoken creature enters the
     battlefield (most likely because that creature has a replacement effect, such as that
     of Rescuer Sphinx), that creature still gets a +1/+1 counter or haste." So an effect
     whose source one cost moves applies to the others (Samurai of the Pale Curtain,
     devoured with devour 3 before another creature is with devour 5).
   - **Draws that replace a cost come before the permanent enters** (its own reading; no rule
     or ruling states it). 121.7 puts draws after
     the parts "of the original event that haven't been replaced"; the reference takes the
     original event to be the cost's (the sacrifice, the payment), not the entering it is
     paid for, so that the cost is finished before the permanent enters. Taking the cost for
     a part of the entering, as the first of these readings does for which effects exist,
     would put the draws after it.
   What the rules put after the event stays after it: card draws ("if there are any
   parts of the original event that haven't been replaced, those parts occur first, then
   the card draws happen one at a time", 121.7) and what the replacing sequence has after
   them (Lich's Mirror: "then draw seven cards and your life total becomes 20"), "then"
   (Land Equilibrium) and the additional effects of prevention effects (615.5), except the
   life they have a player gain (reading 23). There the effects that exist by then apply
   (614.4). So they do to the draws that replace a part of a cost, wherever these come: a
   Notion Thief devoured as a creature enters has left before them (121.7) and doesn't apply
   to them (The Darkness Crystal with Nefarious Lich). What replaces one of several players'
   draws isn't simultaneous with the other draws either (121.2, 121.2c).
   If two events of the step would move one object, the first one processed does, and the
   other is `ignored` without effects applying to it. This is a simplification: if they are
   contradictory, the object's controller (or its owner, if it has no controller) chooses
   (400.6). An event that takes cards from the top of a library takes other cards than the
   step's earlier events do (one that replaces another comes in its place, also if an effect
   applies to it: Bruvac's to a milling), and an instruction to sacrifice, discard or move a
   number of objects takes others than the step's earlier such instructions chose: one permanent
   can't be sacrificed twice (701.21a). It can still be one that is being moved otherwise,
   destroyed say (reading 22), which the rules don't exclude.
   "Sacrifice that many permanents instead" (Dralnu, Lich Lord; `sacrifice_that_many`) counts
   the damage as it is when the effect is applied, after what was applied before it (Furnace
   of Rath: 616.1f) and not what would have been afterwards, since there's no damage left.
   It is all the damage dealt to her at the same time, by however many sources (reading 32).
   With fewer permanents than that, all are sacrificed (609.3; her
   ruling), but for one that can't be, which isn't chosen (reading 4).
   (Until replace-ref-update the step's unreplaced events happened first and then each
   replacing sequence, and each permanent with a cost entered after the others, as steps
   of their own: an effect whose source left in the step didn't apply to them.)
4. **"[Do something]. If you do, ... If you don't, ...": a cost, paid in full or not at
   all.** Lotus Vale: "If this land would enter, sacrifice two untapped lands instead. If you
   do, put this land onto the battlefield. If you don't, put it into its owner's
   graveyard." With fewer than two untapped lands its controller sacrifices none, and it
   goes to the graveyard.
   - 118.12, on "[Do something]. If [a player] [does, doesn't, or can't], [effect]": "The
     action [do something] is a cost, paid when the spell or ability resolves." It says so
     of the wording without "may" too ("a mandatory cost"), Standstill's in its example.
     And 118.3: "A player can't pay a cost without having the necessary resources to pay it
     fully." So 609.3 ("If an effect attempts to do something impossible, it does only as
     much as possible") has no part of a cost done.
   - Rulings on this shape and on "unless": Egon, God of Death (2021-02-05), whose "exile two
     cards from your graveyard. If you can't, ..." has no "may" either: "If there's only one
     card in your graveyard, you won't exile it." Hecatomb (2004-10-04): "If you have less
     than 4 creatures, you do not partially sacrifice. You pay 4 creatures or none."
     Dreamshaper Shaman (2020-01-24): "The cost must be paid in full or not at all."
   - The room that is left: 118.12 names "spells, activated abilities, and triggered
     abilities", and Lotus Vale's is a static ability whose replacement effect does this. The
     reference takes the same words to mean the same there: 614.12b speaks of "the combined
     costs of those effects" for the replacement effects that modify how permanents enter,
     and nothing else in the rules tells what such a cost would be. No ruling in the data
     is about Lotus Vale or Scorched Ruins with one untapped land ("If you don't sacrifice
     the lands, Lotus Vale never enters" fits both readings).

   What it decides (`if_you_do`, and `enter_optional_cost`, where it was so before):
   - A mandatory cost that can be paid in full has to be paid ("You can't choose not to exile
     cards and sacrifice Egon instead"). One that can't be is not paid at all, "if you do" is
     false, and its `sacrifice`, `sacrifice_that_many`, `discard` and `move_chosen` parts are
     `ignored` (reason: CR 118.3). An optional one isn't offered (608.2d).
   - "If an object requires a player who has left the game to pay a cost or choose whether to
     pay a cost, that cost is not paid" (800.4f): none of it is if any part is for such a
     player, whatever life they had (reason: CR 800.4f), nor if it is optional and the effect
     is theirs. A mandatory cost that only players still in the game pay is paid, even if the
     effect's controller has left (reading 31).
   - All the parts of a cost count together: none is done if one can't be, two payments of
     life need the sum, and an object pays for one part only. The objects chosen for one
     part must leave the later ones payable: others aren't offered, and an answer that
     combines them otherwise is invalid (the first valid objects are taken).
   - An object that can't be sacrificed (or moved as the cost says) doesn't pay: "If an event
     can't happen, a player can't choose to pay a cost that includes that event" (614.17b;
     Assault Suit's ruling). Nor is it chosen for an instruction to sacrifice a number of
     permanents, or for devour (608.2d; "You can't try to sacrifice the equipped creature,
     fail, and therefore ignore the effect", the same card's ruling).
   - Of two Lotus Vales entering together with three other untapped lands, one enters for two
     of them and the third stays (614.12b, 118.3; which one enters: reading 22).
   - A counted instruction that no "if you do" makes a cost is followed as far as possible
     (609.3): `sacrifice`, `discard` and `move_chosen` in a step, and those and
     `sacrifice_that_many` in `replace_with`, `before` and `after`.
   - A cost that the player paid, even if another effect replaced part of it (a discard exiled
     by Rest in Peace, a life payment Ashiok turns into exiling cards), counts as done:
     118.12 looks at whether the player paid or started to, "regardless of what events
     actually occurred". Breeding Pool paid through Ashiok enters untapped.

   Not looked at: whether a cost's other parts (`mill`, `exile_top`, `remove_counters`,
   `for_each`) can be done, which are taken to be possible. (A player who can't pay or can't
   lose life can't pay a cost with life, 614.17b, 119.8: reading 33.)
   (Until diff-triage-3 a mandatory cost that couldn't be paid in full was paid as far as
   possible: Lotus Vale with one untapped land sacrificed it. Each part of a cost was judged
   by itself, and an object that can't be sacrificed could be chosen, the cost then counting
   as paid.)
5. **"If an effect would put counters", "If an effect would create tokens": those that no effect
   puts or creates, until one changes how many there are** (614.16; `effect_only`, and `by_effect` of
   a `put_counters` or `create_tokens` event).
   - *Not put by an effect:* counters put as a cost (Doubling Season's ruling on loyalty
     abilities: "those counters are put on as a cost, not as an effect"), by a turn-based
     action (a Saga's lore counter at the beginning of the main phase, 703.4f, 715.3c), and
     -1/-1 and poison counters that are the result of damage, whether the
     damage is combat damage or dealt by a resolving spell or ability: Selesnya Loft Gardens'
     ruling (2012-06-01), on the same wording, "Any -1/-1 counters that are placed on a
     creature because of wither or infect are also not doubled." Doubling Season doubles none of
     them. Wordings without "an effect" (Hardened Scales, Vizier of Remedies) see all of them.
     Counters a permanent enters with are an effect's (614.1c: loyalty 306.5b, defense 310.4b, a
     Saga's first lore counter 715.3a).
   - *Once another replacement effect has changed how many there are, that effect puts them*: all
     of them, not only those it added. 614.16's effects "also apply if another
     replacement or prevention effect does so, even if the original event being modified wasn't
     itself an effect", and what a replacement effect replaced "never happens. A modified event
     occurs instead" (614.6). So Doubling Season, not applicable to the original event, becomes
     applicable to the changed one (616.1f, 616.2). It isn't among the options before
     that: a +2 loyalty ability with Pir, Imaginative Rascal ("that many plus one ... instead")
     puts (2 + 1) x 2 = 6 counters, and nothing is chosen; 3 wither damage to a creature with
     Vizier of Remedies puts (3 - 1) x 2 = 4. It rests on a rules manager's answer for the first
     of these (Nathan Long, Magic Rules NetRep, July 2018,
     https://apps.magicjudges.org/forum/topic/44425/; quoted from the work item, not in `data/`):
     "Normally, Doubling Season cannot apply to a cost, since a cost is not an effect. But if
     another replacement effect (like Pir's ability) applies, Doubling Season can now apply to
     that event and can double the counters. ... it ends up gaining six counters". This is a
     **provisional** reading of the project: no rule or ruling in `data/` has an example.
     The other reading: the cost still puts its two counters, and only Pir's one is an
     effect's, so 4 in all.
   - *It is enough that the effect applies.* One that leaves the number as it was ("one counter
     is put on it instead", of one) has replaced the event with another of the same size, and
     puts that. This is the reference's own reading; no card does it to counters on a permanent.
     The other reading: the counters are an effect's only if it changed how many there are. If it
     leaves no counters, there is no event.
   - *Tokens and counters that replace something else, or are the additional effect of a
     prevention effect*, are an effect's, whatever they replace (614.16): a turn-based
     draw replaced by a token (Words of Wilding), combat damage by counters (Phytohydra), Vigor's
     counters.
   - *Tokens created as a cost* are like counters put as one. Varchild's War-Riders has
     "Cumulative upkeep—Have an opponent create a 1/1 red Survivor creature token", and B.O.B.
     (Bevy of Beebles) creates a Beeble as its loyalty goes up. Rulings on B.O.B. (2020-02-29)
     settle what each wording does. "If an effect would create one or more tokens" (Doubling Season,
     Anointed Procession, Parallel Lives: `effect_only`): "because such cards apply only to
     effects and not costs, you'd still create only one Beeble". But "other cards like Primal Vigor
     don't mention "effects."" ("If one or more tokens would be created": also Adrix and Nev,
     Twincasters, and Peregrin Took), and make it two. With one of each there are four, and nothing
     is chosen, since the second one's effect creates the two. That is **provisional**, as it is
     for counters; no ruling has both.
     Whether "you may create a 2/2 green Wolf creature token. If you do, ..." (Turntimber Ranger;
     Terrapact Intimidator alike) creates it as a cost (118.12) or by "the effect of a resolving
     spell or ability" (614.16), no ruling says. The caller does, with `by_effect`.
   - Counters on a player aren't "on a permanent", whoever or whatever puts them.
   - For counters of several players see reading 6.

   (Until nversion-replacement-2 the reference doubled the counters of noncombat
   damage; the ruling was found by the comparison. Until replace-ref-614-16 counters that
   weren't put by an effect at first never were, whatever changed their number, and tokens were
   always taken to be an effect's.)
6. **Damage results are aggregated, and counters several players put are one event with a
   part for each player.** The life loss of one player from damage dealt at the same time is
   one event; so are the counters of one kind it has put on one creature or player, the
   damage marked on one creature, and the life a lifelink source's controller gains per
   source. Counters are put by the source's controller (CR 120.3b, 120.3d, 120.3g), so an
   event of counters that sources of several players put has a **part** for each of those
   players. The project owner decided this on Dec 23, 2026:
   - An effect that doesn't ask who puts the counters applies to the whole event, once
     (614.5). Vizier of Remedies takes one counter in all ("If multiple creatures with wither
     and/or infect deal damage to a creature at once, Vizier of Remedies causes only one
     counter fewer to be put on that creature. Its effect doesn't apply separately for each
     creature dealing damage."), Winding Constrictor adds one in all, and Melira, the Living
     Cure leaves one poison counter in all. All Will Be One's ruling has the counters of
     several creatures with toxic "placed as a single event".
   - An effect that asks who puts them (Vorinclex, Monstrous Raider, whose ruling says it
     "cares deeply about who is putting the counters"; a `put_counters` pattern with `by`
     `you`, `opponent` or `{"is": id}`) applies to the parts of the players it names, each
     rounded on its own: two opponents' parts of 1 and 1 are halved to nothing. Both of
     Vorinclex's abilities can apply to one event, whose affected player then orders them.
   - A fixed change ("plus one", "minus one", "one ... instead") to an event with two or more
     parts it can apply to is made in one of them. The controller of the affected object, or
     the affected player, who also chooses the order of the effects (616.1), chooses which.
     The owner decided this for the counters an entering creature gets. For all other
     counters it is a **provisional** reading: no rule or ruling says in whose part it is
     made, and it matters only if an effect that asks who puts them applies afterwards.
   - *Whose counters an effect puts afterwards* (614.16, reading 5; the owner's decision of Dec
     23 says nothing of it): those of every part the effect applied to.
     - An effect that asks who puts them changes only the parts of the players it names. Those are
       an effect's from then on; the other players' are still what they were, the result of
       damage say (part of the project's provisional reading). With P1's Innkeeper's Talent ("If
       you would put one or more counters ..."), P1's 2 and P2's 3 wither damage to P0's creature
       are 4 counters of an effect and 3 of damage, and P0's Doubling Season makes them 8 and 3.
     - An effect that doesn't ask replaces the whole event, so it puts all of the counters,
       every player's: also those of a part that it left as it was because the fixed change
       was made in another's. With Vizier of Remedies, P1's 2 and P2's 3 become 1 and 3 (or 2 and
       2), all put by Vizier's effect, and Doubling Season doubles both parts. This is the
       reference's own reading. For it: the effect speaks of all the counters together
       ("that many -1/-1 counters minus one are put on it instead"), applies once to the one
       event, and that event never happens (614.6), so nothing of it is still the result of
       damage; Vizier's ruling has it see the counters without regard to which creature they come
       from; and it is how reading 5 treats one player's counters, those not added included. In
       which part the change is made is only a way to keep count of who puts how many. The other
       reading: only the part the change is made in is an effect's (2 and 3, or 2 and 4).
     - Doubling Season itself, and any `effect_only` pattern, then applies to the parts an effect
       puts and leaves the rest, still once per event (614.5): a part that becomes an effect's
       after Doubling Season has been applied to another isn't doubled any more. With P1's
       Vorinclex (P1's part doubled, P2's halved to 1), P0's creature gets 6, 9 or 10 counters,
       depending on the order.

   A part reduced to nothing is gone: that player puts no counters, no change can be made in
   their part any more, and an event left with one part is that player's ordinary event.
   The counters a permanent enters with are treated the same, kind by kind. The formats are
   under "Counters several players put" below.
   (Until nversion-replacement-4 the counters were one event whoever put them, without
   parts. From then until Dec 23, 2026 they were one event per player, so that Vizier took a
   counter from each player's: Vorinclex needs to know who puts them, but the split went
   against Vizier's ruling, which doesn't depend on who controls the creatures.)
7. **Who "you" is for a permanent's own ability as it enters**: the player it will enter
   under the control of (Breeding Pool's payment, Clone's choice, Heart of Yavimaya's
   sacrifice), also for a card that has no controller yet (CR 109.5 makes "you" a card's
   owner while it has no controller; the reference looks at the permanent as it would
   exist on the battlefield, as 614.12 has replacement effects look at it).
8. **Leaving and arriving permanents.** A static ability of a permanent applies to the
   events of the step in which that permanent leaves the battlefield (Rest in Peace
   destroyed is exiled; Kalitas dying with other creatures exiles them) but not to those
   of the step in which it arrives, a permanent entering at the same time as it included
   (Containment Priest, Vizier of Remedies, Spelunking, Solemnity, Orb of Dreams),
   following 614.4 and the rulings (reading 3).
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
10. **The game ending.** Once a player wins, or all but one have lost (that one then wins,
    whatever says they can't, 104.2a) or all have (a draw, 104.4a; for another, reading 27), nothing more is
    processed (104.1; Laboratory Maniac's ruling), nor what would follow the step: with
    Stunning Reversal, "you win the game as soon as everyone else has lost the game", before
    drawing (its ruling). A player who would both win and lose loses (104.3f). See
    reading 24 for a loss that doesn't end the game.
11. **Choices offered by expansion instructions** (which card Underrealm Lich keeps,
    which permanent is sacrificed) are made by the instructed player; "first listed"
    picks the first in the state's object order.
12. **How every permanent enters is worked out first, then what the effects have players
    do is done, then the permanents enter.** Applying an effect carries nothing out: every
    choice, condition and count sees the other objects where they are and the life
    totals as they are, whatever has been chosen to be sacrificed, discarded, removed
    or paid. When all the step's events have been worked out, all of that is done together,
    as a group before the one in which the permanents enter. Judges' answers and rulings
    have it so (the web pages aren't in `data/`):
    - "to 'apply' a replacement effect is not to perform the actions it describes, but
      instead to modify the set of instructions you're about to carry out" (Callum Milne,
      January 6, 2017, https://apps.magicjudges.org/forum/topic/31843/): Erebos, God of the
      Dead, having devoured the creatures that make it one, still enters tapped under
      Imposing Sovereign.
    - "you first need to lay out exactly how all the involved replacements are going to
      affect the event that's about to happen, and only after making all of those decisions
      will anything actually happen and things actually start moving" (Callum Milne, Cranial Insertion,
      December 8, 2014, https://www.cranial-insertion.com/article/1470): what Mycoloth
      devours can't be exiled for Sutured Ghoul entering with it, being "still on the
      battlefield".
    - "All creatures devoured this way are sacrificed at the same time" (Mycoloth's ruling);
      "You sacrifice the permanents before Shimatsu enters" (Shimatsu the Bloodcloaked's);
      Ixidron's, that the other creatures "will be face down before Ixidron enters".
    - The Mimeoplasm "looks at the power of the creature card as it existed in the
      graveyard, not the power of the creature card in exile" (Nathan Long, October 23, 2014,
      https://apps.magicjudges.org/forum/topic/13514/). That fits, but the answer rests on
      what "those cards" means, comparing Fling, not on when the exile happens.

    It follows that Thromok the Insatiable devouring Corpsejack Menace enters with twice the
    counters, and that Rescuer Sphinx returning Metallic Mimic gets the Mimic's counter
    whichever effect is applied first.

    What one effect uses, another can't: an object chosen to be moved (614.13a), life
    (614.12b), and counters (`enter_remove_counters`: of several Thieves of Blood entering
    together one "will enter with additional +1/+1 counters due to its own ability and the
    others will not").

    Two things are this reference's own readings:
    - **What is done "as this enters" isn't done if the permanent doesn't enter after all**,
      because an effect applied later puts it elsewhere or it can't enter: Thunder-Thrash
      Elder, exiled by Containment Priest instead of entering, devours nothing, whichever
      effect is applied first. It would modify an event that never happens (614.6). What was
      chosen is then free for permanents worked out later. Against it: the choice was made,
      and no rule or ruling speaks of the case.
    - **What is done instead of entering** ("sacrifice a Forest instead. If you do, put this
      land onto the battlefield": Heart of Yavimaya, Lotus Vale, Mox Diamond, Sheltered
      Valley) is chosen and waits in the same way, and is done wherever another effect then
      puts the permanent. So Land Equilibrium, applied after Heart of Yavimaya's effect,
      still counts the Forest that will be sacrificed, whether the Heart enters alone or
      with other permanents. For it: the first answer above is about applying any
      replacement effect, and what else enters shouldn't change what a land's own effects do.
      Against it: "put this land onto the battlefield" is an instruction after the sacrifice
      (608.2c), "you have to sacrifice a forest before this card is put onto the
      battlefield" (Heart of Yavimaya's ruling), and Land Equilibrium's "After applying one,
      if the other one would still be applicable, it's then applied" may mean that the
      sacrifice can make it inapplicable (or only that a land which isn't paid for goes to
      the graveyard).

    (Until replace-ref-update such a cost was paid before the permanent's remaining effects
    were applied, and they saw the game after it.)
13. **"The first one they draw."** "If an opponent would draw a card except the first one
    they draw in each of their draw steps" (Notion Thief, Chains of Mephistopheles)
    counts the cards the player has drawn in the step: the exemption lasts until they
    have drawn one.
    - A draw another effect replaced doesn't count: "that draw didn't happen" (Narset's and
      Leovold's rulings; 614.6).
    - An attempted draw from an empty library doesn't count either. That is this reference's
      inference: no rule or ruling says whether it is "the first one they draw". For it: "A
      player draws a card by putting the top card of their library into their hand" (121.1);
      a player with an empty library "attempts to draw a card" (121.4; 704.5b, "attempted to
      draw"); one who has to draw more cards than are left "draw[s] the remaining cards"
      (104.3c). Rulings: "you'll draw a card, or more accurately, attempt to draw a card
      from your empty library" (Gollum, Scheming Guide, 2023-06-16); "You'll then be forced
      to draw three cards and fail to draw one" (Cruel Ultimatum, 2017-03-14); "If you try
      to draw from an empty library, nothing happens" (Rules Lawyer, 2025-01-24). Against
      it: effects that replace a draw apply to such a draw (614.11, 121.6a), so it is a draw
      for them, and some rulings call it drawing: "drawing a card from an empty library"
      (Liliana's Undead Minion, 2024-11-08), "for drawing a card from a library with no
      cards in it" (Amass the Components, 2017-11-17).
    Chains of Mephistopheles' ruling (2007-09-16), "A player's normal card draw on their
    turn is exempt from this effect. All other draws will be affected.", describes the
    normal case, in which the turn-based draw (504.1) is the first card drawn; the text
    doesn't name the turn-based draw. The rulings of Notion Thief don't bear on it.
    (Until replace-ref-update an attempted draw counted.)
14. **"Enter tapped as a copy" (Vesuva).** Tapped is part of how the copy effect has it
    enter, only when a copy is chosen (Vesuva's ruling: declining, it "enters the
    battlefield untapped as itself"). If the land it copies has an "enter as a copy" ability
    and that is then applied too, it stays tapped. CR 707.9e, by which a later copy effect
    cancels what an earlier one does besides copying, speaks of exceptions ("except ..."),
    which this isn't; that the same goes for *counters* worded otherwise (reading 29) was
    decided for counters only, and says nothing about tapped. Its copy effect is chosen first (616.1c), so "Lands you control enter
    untapped" (Spelunking) applied after it untaps it.
15. **Copying a card leaving its zone at the same time.** A copy candidate in a zone
    other than the battlefield (Body Double: "any creature card in a graveyard") can be
    chosen even when it is entering the battlefield at the same time: it is still in
    its zone as the choice is made, unlike a permanent entering at the same time, which
    isn't on the battlefield yet (Clone's ruling). This follows Port Town's ruling for a
    card revealed from the hand ("If a Plains or Island is entering the battlefield from
    your hand at the same time as Port Town, you may reveal the other land"); nothing
    rules on copies.
    A permanent chosen to be sacrificed or returned as something enters can be copied too,
    whichever effect is applied first: it is still on the battlefield (reading 12). Clone
    can copy the creature that Thunder-Thrash Elder, entering with it, devours. In the same
    way Lakeside Shack doesn't see the life paid for a Breeding Pool entering with it: "use
    the life totals of all players before choices are made for that shock land's replacement
    effect" (its ruling of 2024-09-20).
16. **Who puts counters when the input doesn't say.** A `put_counters` event without
    `by`: the player controlling the object (its owner if it has none), or the player
    the counters are put on. Counters an effect's instruction puts (a `put_counters`
    template): that effect's controller. Damage results: the source's controller (CR
    120.3b, 120.3d). Counters a permanent enters with: the players `enter.counter_parts`
    names, or the player `enter.counters_by` names for that kind, else its controller (CR
    122.6a and Vorinclex's ruling, not a reading).
17. **"The next N damage ... is dealt to ... instead" (Harm's Way).** The damage it
    takes from an event is redirected (the event's recipient changes) and the rest of
    that damage stays with its recipient as a second damage event of the same step;
    that second event isn't offered to the same effect again (CR 614.5: one opportunity
    on an event and what replaces it). Over simultaneous damage the effect's controller
    chooses, one event at a time in the step's order, how much each event gives up,
    between what the step's later matching damage couldn't take and as much as the
    remaining amount allows (as reading 2 for a prevention shield; the first listed
    option takes as much as possible), so the total is the remaining amount or all the
    damage. The remaining amount is the effect's `shield`; a redirection to a recipient
    that can't be dealt damage redirects nothing and uses none of it (614.9, 609.7b).
18. **Revealing a card as an entering cost.** Revealing ("you may reveal a Plains or
    Island card from your hand", or behold) happens as the effect applies, records no
    decision for which card and no event (nothing moves, CR 701.20b); the permanent then
    enters with the step's other events, as nothing has to happen first (unlike the
    costs of reading 12). The entering card itself is never revealed.
19. **"Can't enter the battlefield" (614.17d) and 614.17c.** An entering event is
    checked against "can't" effects as modified so far, each time an effect is to be
    chosen, and once more as it would happen: once it can't happen, only
    self-replacement effects can modify it (614.17c). A copy effect of the entering
    permanent isn't one, so a permanent that can't enter as itself can't become a copy
    that could (Grafdigger's Cage's ruling has Phyrexian Metamorph not enter "even if
    it would copy a noncreature artifact"); one that could enter as itself and is made
    one that can't by a replacement effect (Sculpting Steel copying a creature under a
    "creatures can't enter" effect worded as 614.17d) doesn't enter. An object that
    can't enter stays where it is (`ignored`). "Creature cards in graveyards and
    libraries" (Grafdigger's Cage) look at the card where it is (`object_in_from_zone`),
    following its ruling.
20. **Umbra armor's instructions.** "Remove all damage marked on it and destroy this
    Aura" happens with the step's other events (reading 3). The Aura is
    destroyed by what was destroying the creature (its ruling: the spell, or the
    state-based action for lethal damage): it has that destruction's `cause` and
    `produced_by`. When the Aura is destroyed at the same time as the creature, its two
    destructions are one (CR 400.6) — "the result is the same as destroying it once".
21. **A card changing zones off the battlefield keeps no counters.** It is a new object
    (CR 400.7) with only the counters it is put there with (`with_counters`, Dauthi
    Voidwalker's void counter). Until nversion-replacement-4 a card moving between
    zones other than the battlefield kept its counters.
22. **What can't be chosen as a permanent enters (614.13a).** "While applying an effect
    that modifies how a permanent enters the battlefield, you may have to choose a number
    of objects that will also change zones. You can't choose the object that will become
    that permanent or any other object entering or leaving any zone at the same time that
    object is entering."
    - It covers every way such an effect has a player choose objects that will move: the
      objects moved "as this enters" (`enter_move_chosen`: devour, Sutured Ghoul) and the
      costs that sacrifice, discard, exile or return objects (`enter_optional_cost`,
      `if_you_do`), and what `before` has them do. A cost for which too few objects can be
      chosen can't be paid in full, and so isn't paid at all, optional or not (118.3,
      608.2d; reading 4); `before`'s instructions are followed as far as possible (609.3).
    - "If this land would enter, sacrifice a Forest instead. If you do, put this land onto
      the battlefield" (Heart of Yavimaya, Lotus Vale, Mox Diamond) is such an effect,
      though 614.12 points to 614.1c–d ("enters with", "as ... enters", "enters ...") and
      it is worded with "instead" (614.1a), which decides whether the permanent enters.
      An ability of a card functions only on the battlefield unless a rule says otherwise
      (113.6), and the only one that makes this ability function where the card is
      entering from ("no matter how it is put onto the battlefield", its ruling) is
      113.6h: "An object's ability that modifies how that particular object enters the
      battlefield functions as that object is entering the battlefield. See rule 614.12."
      So it is an effect that modifies how the permanent enters, and applying it has the
      player choose an object that will change zones. (Read otherwise, a Forest that is
      being destroyed in the same event could be sacrificed too, two moves of one object,
      400.6.) An official answer, which names no rule, has it so for such a cost (Callum
      Milne, August 4, 2015, https://apps.magicjudges.org/forum/topic/19866/; not in `data/`):
      Loxodon Smiter is discarded to Mind Rot together with a land card and is put onto the
      battlefield instead, entering as a copy of Mox Diamond. "The land has already been
      chosen to be discarded to Mind Rot, and so cannot also be chosen to be discarded for
      the Moxodon's ability." Another treats such an ability as 614.12 does those that modify
      how a permanent enters: asked whether Scorched Ruins ("If this land would enter,
      sacrifice two untapped lands instead") needs the sacrifice under Blood Sun, it answers
      that "if the land will not have one of the abilities printed on it once it's on the
      battlefield, that ability does not apply as that land is entering the battlefield"
      (Callum Milne, January 23, 2018, https://apps.magicjudges.org/forum/topic/41038/).
    - Choices that move nothing aren't restricted: what to copy (reading 15), a color or a
      player, what to reveal (Port Town's ruling: a land entering at the same time).
      Neither are the choices of other instructions in the step ("each player sacrifices a
      creature").
    - An object leaves at the same time only if its move happens as such: a creature whose
      destruction regeneration or umbra armor replaces stays and can be chosen. So the
      choice is made after the step's other events of the choosing player that may move
      such objects have been through the effects; those of other players still to be
      processed count as they stand.
    - Choices are made one effect at a time, each among what the earlier ones left (614.12b:
      the combined costs must be payable): a cost that nothing is left for can't be paid.
      So of two Lotus Vales entering together with two or three other untapped lands, one
      gets two lands and enters, and the other goes to the graveyard with no land sacrificed
      for it (reading 4); neither can be sacrificed for the other. The rules leave open which
      one: the order in which one player's simultaneous events are taken is nowhere given. The
      reference takes the first in the input and records no decision; a caller who wants the
      other lists it first. (The lands
      can't be split so that neither enters: each cost is paid in full or not at all.)
    - Not looked at: what an effect still to be applied will need. Lotus Vale and Heart of
      Yavimaya entering together with a Forest and two Plains can both be paid for, so the
      player may not sacrifice the Forest for Lotus Vale (614.12b); the reference offers it
      if Lotus Vale comes first, and the Heart is then not paid for.
    (Until replace-ref-update only objects entering at the same time were excluded, as
    614.13a had it, and the objects of a cost were chosen as it was paid.)
23. **"Damage that would reduce your life total to less than N reduces it to N instead"**
    (`life_floor`: Worship, Ali from Cairo, Fortune Thief, Elderscale Wurm) looks at what
    the damage event as a whole does to the life total: the life the player loses for the
    damage and the life they gain in the same damage event. 120.4d's example decides it:
    at 2 life, with 5 damage dealt and 5 prevented by Awe Strike, "the damage event is now
    [the defending player loses 5 life, the defending player gains 5 life]. Worship's
    effect sees that the damage event would not reduce the player's life total to less
    than 1, so Worship's effect is not applied." Life gained from lifelink is a result of
    the damage too (120.3f), of all the damage dealt at once (510.2): "the damage it deals
    will cause you to simultaneously lose and gain life. If your life total is 1, you won't
    lose the game" (Spawn of Mayhem's ruling; Firesong and Sunspeaker's: "Your life total
    doesn't change").
    - It applies if the total is N or more before the event (Fortune Thief: at less than
      1, it "won't apply at all") and would be less than N after it.
    - What it does then is leave the total at N after the event: "It reduces your life
      total to 1, not the damage to 1" (Worship's ruling). The loss becomes what takes the
      total there, the gain counted: at 3 life, 6 damage taken and 2 life gained make a
      loss of 4 and a total of 1. No rule or ruling has an example of this; the other
      reading (a loss of 2, then a total of 3) would have the effect leave the total above
      the number it names.
    - The gain counts as the effects on it leave it (120.4c: Boon Reflection's double, or
      none if the player can't gain life), so the loss is offered to a `life_floor` after
      the player's gains in the event have been through theirs.
    - Only the damage event counts. Another player's gain doesn't (an attacker's lifelink),
      nor does a later one, nor what else happens in the step: a gain that isn't part of
      the damage event, or a loss that isn't from damage ("Fortune Thief's effect applies
      only if your life total is being reduced by damage. Other effects or costs ... can
      reduce your life total below 1 as normal"), which is lost on top of it. 120.4d speaks
      of "the damage event" only; the rules don't have an example of the rest.
    - The example has the life Awe Strike has the player gain in the damage event ("the
      damage event becomes [5 damage is dealt to the defending player, the defending player
      gains 5 life]"), while 615.5 has the additional effect of a prevention effect take
      place "immediately afterward". The reference follows the example for what it is
      about, life gained, which goes through the effects with the damage's results and
      happens in the damage's group; it follows 615.5 for every other additional effect
      (counters, draws, damage), which is a step after it.
    (Until replace-ref-update it looked at the life loss alone, and the life gained for
    prevented damage came in a group after the damage.)
24. **A player who loses leaves the game at once** (104.5, 800.4a), when the step in which
    they lose has happened: what follows the step finds neither them nor their permanents.
    P0 loses in the check in which P0's creature is exiled for P1's The Darkness Crystal,
    and P1's Nefarious Lich turns the 2 life P1 gains into two draws, which come after the
    step (121.7): P0's Notion Thief has left, and P1 draws both (if a third player is still
    in the game; otherwise P1 has won, reading 10). The effects of the player's permanents
    did apply to the step itself, simultaneous with the loss (704.3).
    - Every object they own goes to `outside`, and their library is emptied. An object of
      another player they control because of an effect (`control_effect`) is controlled by
      whoever reading 31 says, by default its owner; one they control without such an effect
      is exiled, as a group of its own that nothing replaces (this reference's own reading: 800.4a is no effect or state-based action, and
      says nothing about replacing it).
    - A static ability of an object returned to its owner is then its owner's: its "you" is
      "the current controller of the object it's on" (109.5) as the step it would apply to is
      proposed (614.4), for replacement, prevention and "can't" effects. P1, who controls
      P2's Notion Thief because of an effect, loses in the check in which P1's creature is
      exiled for P0's The Darkness Crystal: the two draws P0's Nefarious Lich makes come after
      the check, when P0 is an opponent of the Thief's controller P2, so P2 draws both. For
      the check itself the Thief was P1's.
    - Nothing later is done by, given to or enters under the control of that player
      (800.4a, 800.4b): such events are `ignored`. Resolved effects of theirs (a prevention
      shield, or a "can't") stay, and "you" in them is still that player, whoever controls
      their source now: 800.4a ends only effects that give control, and theirs last "as long
      as stated" (611.2a). For the choices these give them see reading 31.
    (Until replace-ref-update a loss was only recorded, and the last player left wasn't
    marked as having won.)

25. **An instruction is worked out when it is carried out.** "The controller of the spell or
    ability follows its instructions in the order written" (608.2c, which the reference
    takes to hold for the instructions of a replacement effect too). "Your life total becomes
    N" (`set_life`) gains or loses "the necessary amount of life to end up with the new total"
    (119.5) given what the instructions before it did: at 0 life with Lich's Mirror, and
    Words of Worship replacing one of the seven draws, the player gains 5, then 15.
    `move_all` moves what is in the zones then, cards just drawn included.
    - **The total is N after everything else its step does to it.** Without a draw (or damage, see
      the end of this reading) before it, `set_life` stays a part of the step (reading 3). It is
      worked out last, and counts the earlier instructions of its sequence and all of the step's
      other gains and losses, those that are results of damage included, as the effects on them
      leave them. Only what its own sequence has after it comes on top ("your life total becomes 20
      and you gain 3 life": 23).
      The project owner decided this (Dec 25, 2026) for Enduring Angel, on 119.5's words "to end
      up with the new total"; that it holds for every `set_life` is the reference's own extension.
      Of several in one step, each is worked out after the one before it, those of two sequences
      in the order the sequences were begun, so the last decides: the reference's own too, and no
      card has two.
      Lich's Mirror's comes after its seven draws, so in a step of its own (121.7), and nothing
      changes for it.
    - **The necessary gain or loss is one like any other** (119.5; The Endstone, 2025-07-25: "you
      will gain or lose the appropriate amount of life"), to which effects apply:
      Boon Reflection makes the 1 life that is necessary at 2 life 2, and the total 4 (its
      ruling: at 3 life, "becomes 10" makes 17); if players can't gain life, it stays 2. So N is
      what the event aims at, not always the outcome.
    - **"If your life total would be reduced to 0 or less, instead ... your life total becomes 3"**
      (Enduring Angel; pattern `life_reduced`):
      - *It looks at what the whole step does to the life total*, and applies if the total goes
        down and ends at 0 or less. All that the player gains and loses counts, from damage or
        not, paying life included (reading 33), as the other effects on it leave it: Boon
        Reflection's double, no gain if players can't gain life, Tainted Remedy's loss instead of
        a gain. 120.4d's Worship example measures the damage event so (reading 23), and so does
        Cranial Insertion of February 5, 2007 (https://www.cranial-insertion.com/article/108) for
        Fortune Thief (as the work item gives it; the article isn't in `data/`).
      - *It applies once, and replaces everything the player would lose in the step*, not each loss
        by itself (settled from the same sources; Lich's Mirror's ruling of 2008-10-01 has it so for
        several game losses at once: "a single Lich's Mirror will replace all of them. You'll do what
        Lich's Mirror says just once"). The life they gain in it is still gained, and other
        things see it. At 5 life, 7 damage taken and 2 life gained from lifelink are [gain 2, lose
        4], and the total is **3**, not 5: the owner's decision. A loss of another player's is
        another event.
      - *Of several effects that could replace a loss* the player chooses one (616.1), and the
        loop goes on with what it leaves (616.1f): with Worship too, the choice is offered once,
        and Worship leaves a total of 1, which isn't 0 or less; with a second Enduring Angel the
        total is 3 (the project's decided reading).
      - *With several losses*, the player can choose any effect that applies to one of them before
        the Angel's, and is asked about that loss first: Bloodletter of Aclazotz can have doubled
        both, one or neither of two losses. This is the reference's own reading, from the losses
        counting as other effects leave them. The other: the losses are "contained within" the
        event the Angel's effect applies to, which is then chosen first (616.1g), and leaves nothing
        for the others. An effect on *paying* life does come before both, whichever loss is looked
        at first (616.1g, reading 33). About effects on the life gained nothing is asked: they are
        applied before (reading 23).
      - *When it is asked.* The losses are worked out when nothing else of the step is left, the
        results of all its damage included, also of damage that replaced one of them. So the
        choices about them come after the step's other choices, other players' too, though 101.4
        has the active player make theirs first: the reference's own arrangement.
      - *The gain or loss to get to 3 is open to other effects, but not to the same one again
        (614.5), nor to one that has applied to any of the losses replaced* (the project's decided
        reading). At 2 life with Tainted Remedy the 1 life is lost instead, and the total is 1; if
        the Remedy had made a life gain of the step one of the losses replaced, the 1 life is
        gained: 3.
      - *A life total that is 0 or less already* can be reduced further, so the effect applies:
        at 0 life, 2 lost makes 3. It doesn't if more is gained than lost. This is the
        reference's own reading of "reduced to 0 or less". For it: "If you have less than 1 life,
        damage dealt to you reduces your life total further below 0" (Angel's Grace, 2021-03-19;
        Serra the Benevolent, 2019-06-14). The other: as for Fortune Thief (reading 23), the total
        has to be more than 0 before. But that one "reduces it to 1", which no total below 1 can be.
      - *Costs paid as a permanent enters* are paid before the rest of the step (reading 12), as an
        event of their own: the effect looks at the total after the payment by itself, then at the
        rest (the reference's own). The other reading: the payment is one of the step's losses, as
        "at the same time that" the permanent enters (reading 3) could mean.
      - *Another "becomes N" in the same step* settles the total, so the effect doesn't look at
        what is lost besides it, only at the loss that this N itself takes. No card
        does both at once; the reference's own reading.
      - *A "can't" effect* never asks this: no card says that a life total can't be reduced to 0 or
        less, and as a restriction's pattern `life_reduced` matches nothing.
      - The model doesn't transform anything. "Then if this creature didn't transform this way, you
        lose the game" is for the caller, who knows whether it can: `lose_game` after the `set_life`.
    - `move_all` after another instruction, and `set_life` after damage dealt by an earlier
      one, follow the step instead: an object moves only once in a step, and the
      results of damage are worked out last. This is the reference's own arrangement.
    (Until replace-ref-update both were worked out as the replacement effect was applied. Until
    replace-ref-614-16 `set_life` counted "what the earlier instructions of its sequence do in
    the step, but not the step's other events, which are simultaneous with it", which would have
    made the example's total 5, and there was no `life_reduced`.)

26. **How often a prevention effect's additional effect happens** (615.5) for damage dealt
    at the same time. Its amount is always all the damage it's about that was prevented.
    - *One-use, on a source* ("The next time target creature would deal damage this turn",
      Awe Strike; Ria Ivor, Shadowbane): once, over all recipients. The effect prevents "the
      next instance of damage from that source, regardless of how much damage that is"
      (615.8), which for damage dealt simultaneously (510.2) is one, whoever it's dealt to:
      Ria Ivor's is "the next time target creature would deal combat damage to one or more
      players". 615.13 speaks of a prevention effect "applied to one or more simultaneous
      damage events", and life gained "equal to the number" of something "is gained as one
      event" (Ajani's Pridemate's ruling). 2 to a blocker and 4 to a player are one gain of
      6. (The work item also quotes rules managers' and judges' answers to this effect, on
      Awe Strike with Heartless Hidetsugu and on Channel Harm; they aren't in `data/`, and
      weren't read for this.)
    - *One-use, on a recipient* ("The next time a source of your choice would deal damage to
      you", Reverse Damage, Deflecting Palm): once; it's one source's damage to one player.
    - *A shield of N damage* (615.7: Refraction Trap, Divine Deflection, Vengeful Archon) or
      *for the turn* (Chant of Vitu-Ghazi, Channel Harm), from a resolved spell or ability:
      once each time it prevents damage, over all sources and recipients. "You gain life
      each time that shield prevents 1 or more damage" (Chant of Vitu-Ghazi's ruling);
      "you might choose to prevent the next 2 damage it would deal to you and the next 1
      damage it would deal to a creature you control", and "as part of that same prevention
      effect, Refraction Trap deals its damage" (Refraction Trap's). That these are one
      deal of 3, not of 2 and 1, is this reference's reading of them, with 615.13. The other
      side: 616.1 has each player or permanent's controller apply the effect to their own
      damage, and no ruling adds up two recipients' amounts.
    - *A static ability about what is dealt damage* (`prevent`; "If damage would be dealt to this
      creature", Undergrowth Champion, Oathsworn Knight, the Phantoms): once for each recipient,
      for the damage from all sources ("its prevention effect will apply once to all that
      damage"). No rule or ruling counts the additional effects of one over several recipients;
      Vigor's counters ("on that creature") have to be per recipient, and 615.10 has a static
      ability "apply separately to damage from other applicable events".
    - *A static ability about what deals damage* (`prevent_each`; "If a source / a spell / a
      creature ... would deal damage to ..., prevent that damage and ...": The Mindskinner,
      Hostility, Nine Lives, Ironscale Hydra, Swans of Bryn Argoll): **once for each source and
      each recipient, each time an event of its own**, one after another in the order the damage
      events were worked out (no rule gives one; the order is the reference's own). Several
      instructions of one are followed in the order written, each after the one before it (608.2c,
      615.5): "that player mills that many cards, then exiles their graveyard" (no such card)
      exiles the cards just milled, for each source and recipient in turn. The Mindskinner's
      controller has a source deal 2 damage to one opponent as another deals 3 to a second, or one
      source deal 2 and 3 to them: each opponent mills two cards, and then three. One spell damaging
      two opponents makes Hostility's tokens twice.
      - *For each source and each recipient* is settled by rulings on the same words: "1 damage
        from each of those sources to each of those planeswalkers is prevented" (Djeru, With Eyes
        Open, 2017-07-14), Plated Pegasus "will prevent 1 damage that the spell would deal to
        each of them" (2006-09-25), "you may prevent X damage that source would deal to each of
        those players. The choice for each player is made separately" (Battletide Alchemist,
        2008-04-01), with Nine Lives' ("prevent the damage from each of them") and Ironscale
        Hydra's. It is what reading 32's table has.
      - *That each is an event of its own*, not one event together, no rule or ruling says: the
        project owner decided it (Dec 25, 2026). It shows with effects that add to each: The
        Water Crystal ("that many cards plus four instead") makes the millings 6 and 7, not one
        of 9, and Peregrin Took adds a Food each time.
      - Life the effect has a player gain is a gain for each, in the damage's event (reading 23).
      - The Mindskinner's ruling (2024-09-20), of two of them, "will be replaced only once with that
        opponent milling that many cards", isn't the card's text, "each opponent mills"; the
        reference takes "only once" from it, and who mills from the text.
    - *Damage that can't be prevented* (615.12) changes none of this: the effect is applied to
      it, prevents none of it, and its additional effect happens as often as it would for
      damage that can be prevented. So "If damage would be dealt to this creature" applies
      once to all the damage dealt to the creature at the same time, whether all, some or none
      of it can be prevented, and a Phantom Tiger loses one counter to two creatures' damage
      in each case. The project owner decided this reading (user-decisions-dec23-d), based on:
      - 615.12a, "a prevention effect is applied to any particular unpreventable damage event
        just once". Combat damage is dealt simultaneously (510.2), and 120.4d's example has
        two attackers' damage as one event, "[10 damage is dealt to the defending player]";
        615.13 has an effect "applied to one or more simultaneous damage events".
      - The cards' rulings: for several sources Undergrowth Champion's effect "will apply once
        to all that damage", Oathsworn Knight's "applies once", and "only one +1/+1 counter is
        removed" from a Phantom; for damage that can't be prevented a counter is still removed
        (one: "one counter is still removed from it", Oathsworn Knight).
      - Matt Tabak, then rules manager, asked why these creatures lose only one counter to
        several blockers: "No, combat damage is a single event. The damage is all dealt at the
        same time." (2015-10-01, https://magicjudge.tumblr.com/post/130228783309; quoted from
        the work item, as it isn't in `data/`.)

      If only some of the damage can be prevented, that part is prevented and the rest is
      dealt, in the one application. An additional effect with a fixed amount happens once; one
      that refers to the damage prevented counts only the part that was (615.5), and does
      nothing if none was.

      The reading not followed: static abilities' additional effects "are applied only once
      per source of damage" when damage can't be prevented (the rulings of Unstable Footing,
      2009-10-01, and Leyline of Punishment, 2010-08-15), so that the Tiger would lose a counter
      for each source of such damage, and one more for all the damage prevented at the same
      time. Those rulings are general and older than Undergrowth Champion's. They still fit the
      wording "If a source would deal damage" (Nine Lives, Ironscale Hydra, The Mindskinner): once
      for each source and recipient, whether or not its damage can be prevented.
    - Whatever the kind, an additional effect about the recipient ("that creature":
      `event_recipient`, `event_player`, `event_object`) happens for each recipient, and one
      about the source of damage to a player (`event_object` is then the source;
      Comeuppance's "to that creature") for each source.
    What the effect itself is applied to at once, and so what its player can order differently,
    is reading 32; this one is about how often the additional effect happens.
    (Until replace-ref-update it was once for each recipient, for every kind but
    `prevent_each`. Until user-decisions-dec23-d a static ability's was once for each source
    of damage that can't be prevented. Until replace-ref-614-16 this reading had `prevent_each`
    for "If a source would deal damage" once for each source, said nothing of its
    recipients, and counted Hostility among the static abilities with an effect once for each
    recipient, over all sources; `prevent_each` itself did as it does now.)

27. **A prevention effect's additional effect is a new event, and may be part of a loop.**
    614.5 gives an effect "only one opportunity to affect an event or any modified events that
    may replace that event". What a replacement effect has happen "instead" is such a modified
    event (614.6). The additional effect of a prevention effect isn't: it "takes place
    immediately afterward" (615.5). So every effect has its opportunity on it, those applied to
    the damage prevented included.
    - Channel Harm's ruling (2014-11-24) has it so: the other player's Channel Harm prevents the
      damage the first one deals, the first one prevents what that deals, and "this forms a loop
      that either player can break by choosing to not have Channel Harm try to deal damage". So
      does an answer about Comeuppance, whose damage isn't optional: "This is considered a
      different source of damage, so your Comeuppance applies again ... and the game ends up in
      a draw" (Nathan Long, Magic Rules Tips, December 12, 2014,
      https://blogs.magicjudges.org/rulestips/2014/12/comeuppance-and-blocking-creatures/; not in
      `data/`). The reference takes it for every prevention effect and every additional effect
      after the damage; damage that Deflecting Palm deals is doubled by Furnace of Rath whether
      or not the damage it prevented was. Damage a *replacement* effect has dealt "instead"
      keeps the effects applied, so these never loop.
    - "You may have ~ deal that much damage" (`may`) is the choice of the effect's controller as
      it would happen (`optional`, rule `615.5`). They aren't asked if it can't happen
      (608.2d: the creature has left, or no damage was prevented).
    - *A loop* is an additional effect that would do the same things, in the same game with the
      same effects, as one it comes from. If nobody made a choice on the way round, all of it is
      mandatory and the game is a draw (104.4b, 733.4; `draw`). Otherwise the active player, or
      if they made no choice in it the first in turn order who did, "must then make a different
      game choice so the loop does not continue" (733.3): what they chose is no longer
      an option for them. That rule is about shortcuts and "independent actions"; using it for
      choices within one event is this reference's own reading, which only decides who says no,
      as "it doesn't matter which player breaks the loop". With a choice between several
      prevention effects (616.1e) in the loop, but nothing optional, it is that choice that has
      to be another. Here too the reference goes by 733.3: 733.5 ("No player can be forced to
      perform an action that would end a loop other than actions called for by objects involved
      in the loop") doesn't stand against it, since every effect to choose from is one that has
      to be applied.
    - Damage may change on its way round (Furnace of Rath with two Comeuppances). A chain of 256
      additional effects that hasn't come back to the same game counts as a loop: a draw unless
      something in it was optional, which is then not done.
    (Until engine-fixes-dec24-1 the damage kept the effects applied, and two Channel Harms
    stopped after one round, with the last damage dealt.)
28. **"That many" for damage that can't be prevented** (615.12: "Those effects won't prevent
    any damage, but any additional effects they have will take place"). What an additional
    effect counts depends on its words:
    - *"Prevent that damage and remove that many +1/+1 counters"*: that much damage would be
      dealt, prevented or not (`event_damage`). "If damage that can't be prevented is dealt to
      Polukranos, the damage is dealt and you'll simultaneously remove that many +1/+1 counters
      from it" (its ruling of 2020-01-24); so say those of Protean Hydra, Bloatfly Swarm, Jared
      Carthalion, True Heir, Gatta and Luzzu, Sekki, Seasons' Guide, Gloom Surgeon and Angel of
      Suffering. Ugin's Conjurant, Magma Pummeler, Anti-Venom, Horrifying Healer, Panther Habit
      and The Mindskinner ("prevent that damage and each opponent mills that many cards") are
      worded the same, without a ruling on such damage.
    - *"For each 1 damage prevented this way"*, *"equal to the damage prevented this way"* and
      *"if damage is prevented this way, ... that much"*: only the damage prevented
      (`event_amount`), so nothing if none was: Phyrexian Hydra's, Stormwild Capridor's,
      Refraction Trap's and Vengeful Archon's rulings. That is also the "additional effects that
      don't depend on the amount of damage prevented" of Unstable Footing's and Leyline of
      Punishment's rulings.
    - "That damage" is the damage as the effect is applied to it: if it can't be prevented and
      is then doubled (Furnace of Rath), the counters removed are for the damage before that.
      This follows from 616.1; no ruling has an example.
    - More damage than there are counters removes them all (609.3; the rulings of Polukranos and
      Protean Hydra); the `remove_counters` event still has the whole amount.
    - The rulings of Polukranos, Jared Carthalion and Ironscale Hydra have the counters move
      "simultaneously" with the damage; 615.5 has them "immediately afterward". The reference
      goes by the rule, in a group after the damage. Either way it's "before the game checks
      for lethal damage", which is what the rulings are about.
    (Until engine-fixes-dec24-1 there was only the damage prevented to count.)

29. **The Mimeoplasm: a copy of one card exiled as it enters, with counters for the other**
    (`enter_as_copy_of_one_exiled`; no other card is worded so).
    - It is one effect, and since it would have the permanent enter as a copy, it is chosen
      among those of 616.1c. Its choices are made as it's applied (614.12a): whether to exile;
      which two cards, never one ("You can't choose to exile just one creature card"), from
      whichever graveyards; which of them it copies. They can't be the card entering, nor
      cards moving at the same time or chosen for another such effect (614.13a), nor ones that
      can't be exiled: "you may exile two ... If you do" is a cost (118.12, 614.17b; reading 4).
    - The cards are exiled as every other cost of entering (reading 12): before the permanent
      enters, and not if it doesn't enter after all. The power is the one the card has in the
      graveyard (Nathan Long's answer there); a power less than 0 counts as 0 (107.1b).
    - The copied card's own "as it enters" and "enters with" abilities then work: "Treat The
      Mimeoplasm as though it were the creature card it's copying entering the battlefield".
      616.1f has them applied next, and their counters are added to those for the power (its
      ruling), which The Mimeoplasm's controller puts (122.6a; reading 6).
      Copying Sutured Ghoul, it can't exile the same two cards again.
    - *Another copy effect applied after it takes the counters away*: Essence of the Wild's, or
      the "enter as a copy" ability of a Clone it copied. The permanent is then a 6/6 Essence
      of the Wild without counters, though the two cards have still been exiled. If the Clone's
      ability is declined, no other copy effect is applied and the counters stay. Copying
      another The Mimeoplasm, whose ability then exiles two more cards, it has only the
      counters for the last copy. The project's owner decided this in December 2026, for The
      Mimeoplasm and for any counters that belong to a copy effect ("If you do, it enters with
      additional counters on it ...", Dominion Saboteur).
      For it: 707.9e by analogy ("If another copy effect is applied to that object after
      applying the copy effect with that exception, the exception's effect doesn't happen"),
      and Eli Shiffrin, rules manager, on July 3, 2019: "copying something else wipes out the
      other bonuses of the first copy effect." Against it: 707.9e says "exception", and these
      counters aren't worded as one ("it enters as a copy ... with a number of additional
      +1/+1 counters").
      Counters that aren't the copy effect's are unaffected: those another permanent's
      effect or the event itself gives, and those of the "enters with" abilities of what it
      copied last. (Until deep-review-dec25-2 the counters stayed.)
    - *Effects that change how many counters are put change these too*, "If an effect would put
      ..." ones included: the copy effect gives them (122.6a, 614.16; reading 5), so Doubling
      Season makes Altered Ego's three six. As copy effects are chosen first (616.1c), another
      one has usually taken the counters away before anything can change their number. It comes
      afterwards only if it didn't apply until then (616.1f, 616.2). With real cards: Dominion
      Saboteur copies an Idol of False Gods that has five +1/+1 counters. Essence of the Wild's
      effect doesn't apply to it, as an Idol with five isn't a creature. Doubling Season makes
      them ten, with which it is one, and now Essence of the Wild's effect applies. "The
      exception's effect doesn't happen" (707.9e), so the other effects are taken to have had
      only the other counters to change. This is the reference's own reading; no ruling was
      found on it:
      - What they made of the copy's counters goes too: none of the ten are left. (Until
        replace-ref-614-16 only the number first given was taken away, and five were left.)
      - Of the other counters there are as many as the effects would have made of them alone. With
        two others, seven in all, four of the fourteen are left; with Hardened Scales ("that many
        plus one") instead of Doubling Season, three of the eight. Of a copied Idol's seven alone,
        which Hardened Scales makes eight, none are left: no counters aren't "one or more".
      - A change made in one player's part (reading 6) stays in that part. If it can't be made
        there, as nothing is left to take away, or if nobody had to choose a part, it's made in
        the first part it can be made in. Nobody is asked again.
      - Counters added between the two copy effects stay, also those of an "enters with" ability
        of what it copied first. An effect that has been applied isn't applied again to counters
        added later (614.5).
    - Of other copy effects, the counters are given as an `enter_with_counters` in one `all`
      with the `enter_as_copy`; see the input under "What it covers".

30. **Ixidron: other creatures turned face down as it enters** (`enter_turn_face_down`; no other
    card does it). The creatures "will be face down before Ixidron enters" and there "is
    never a moment when Ixidron is on the battlefield and the creatures are face-up" (its
    rulings), so they are turned face down with the other costs of entering (reading 12), all
    at once, in the group before it. If it doesn't enter after all, they aren't.
    - A creature entering at the same time "enters face up" (its ruling), and one that is face
      down already isn't turned (708.2b). A creature it turns is a 2/2 without a name, subtypes or
      abilities, which is also what a copy of it gets (708.2a). Leaving the battlefield it
      is revealed, and has its own characteristics again (708.9).
    - *The effects of the creatures it turns face down still apply to what enters with it*, and
      to Ixidron itself: Imposing Sovereign has them enter tapped, Containment Priest exiles an
      Ixidron that wasn't cast. They "must exist before the appropriate event occurs" (614.4),
      and they do: 614.12 looks at the effects there are while how the permanents enter is
      worked out, and turning creatures face down is part of the event that comes of it. It
      can't go back and undo what gave rise to it, just as Erebos, having devoured the creatures
      that make it one, still enters tapped (reading 12). For what enters later they are
      gone (708.2). No ruling or judge's answer was found on exactly this: for the
      creatures Ixidron turns face down it is this reference's own reading.
    - *A permanent entering with Ixidron as a copy of a creature* it turns face down is a copy of
      it face up: of Clone and Ixidron returned together with a Barbarian Horde on the
      battlefield, "the Clone will be a face-up copy of that, and the final board state will be
      a face-up Clone (copying Barbarian Horde), a face-up Ixidron, and then face-down
      creatures" (Cranial Insertion, https://www.cranial-insertion.com/article/3105). A Clone
      entering later as a copy of Ixidron turns Ixidron face down.
    - Double-faced permanents and meld cards on the battlefield can't be turned face down
      (712.13, 713.7). The input doesn't say which objects those are, so the caller leaves them
      out of `filter` (`not_is`).

31. **Who controls what, and who chooses, once a player has left** (800.4a, 800.4c, 800.4f–h).
    - `control_effects` are the effects giving control of an object, oldest first: the last one
      decides (613.7), and `controller` says whom it names. When one ends, the last of
      the others does; without any, the object is its default controller's (`default_controller`,
      110.2: the player under whose control it entered; its owner if not given). An effect
      ends when the player it gives control to leaves the game (800.4a), and one with a
      `source` when that leaves the battlefield. If the object is then controlled by a player
      who has left, it is exiled (800.4a, or 800.4c when the effect ends later on). So a
      judge's answer on MTG Salvation (thread 513051; not in `data/`): the player with the most
      recent effect still there gets it, and it is exiled if there is none and its
      default controller is gone.
    - All this happens after the step in which the effect ends, until nothing changes: a
      source that is exiled ends its own effects. Each round's exiles are a group.
    - An effect without a `player` is a static ability's of its source ("You control enchanted
      creature"), and gives control to whoever controls that (109.5). If P0 leaves while
      an effect gives P0 control of P1's Mind Control, the enchanted creature is P1's with it: a
      static ability's effect "applies at any given moment to whatever its text indicates"
      (611.3a), so nothing but P0's part in it has ended. 800.4a's "any effects which give
      that player control of any objects ... end" could be read otherwise; this is the
      reference's own reading.
    - A permanent spell controlled because of an effect stays so as a permanent, and by default
      it is controlled by the player who cast it (110.2b, 400.7a). Any other move ends the
      effects (400.7). (Until engine-fixes-dec24-1 `control_effect` was forgotten as the spell
      resolved, and the permanent exiled as its controller left.)
    - *Choices.* One a rule requires (the order of effects, 616.1; how a prevention shield is
      divided, 615.7) is made by the next player in turn order (800.4h). One an object requires
      ("any target", "you may") is made by a player its controller chooses (800.4g, a
      `choose_player` decision, not recorded with one player to choose): "another player", "another
      opponent if possible", and every player who left was an opponent of an object's
      controller who hasn't, so the controller can't choose themself. The object is the
      effect's `source`, and its controller the one it has now. A resolved spell's card has no
      controller any more: then the next player in turn order chooses. The rules don't say who
      does; this is the reference's own reading.
    - A cost they would be asked to pay, or to choose whether to pay, isn't paid (800.4f), nor
      any other part of it (118.3; reading 4). The Mimeoplasm's two cards are such a cost.

32. **Damage dealt at the same time: once to all of it, or once to each source's.** The words
    of the effect decide: "The text of triggered abilities and replacement effects defines the
    event they're looking for. One 'happening' may be treated as a single event by one ability
    and as multiple events by another" (700.1). Combat damage is dealt simultaneously (510.2).
    The input has an event for each source and recipient; what one application of an effect
    takes together is this (`once_for`, or if left out what the action's usual wording has):

    | Wording | Applied | Decided by |
    |---|---|---|
    | "If damage would be dealt to you / this creature, ... instead" (Force Bubble, Phytohydra, Dralnu) | once, to all sources' damage | Force Bubble (2004-10-04): "damage from multiple sources that happens at one time (such as combat damage) gives one choice, not one per source" |
    | "All damage that would be dealt to you is dealt to ... instead" (Pariah) | once, to all sources' damage | Pariah (2024-04-12): "You can't divide damage dealt by one source or combat damage dealt by multiple creatures simultaneously" |
    | "... to you and permanents you control" (Palisade Giant, Saving Grace, Channel Harm) | once, to all sources' damage to all of them | Saving Grace (2017-07-14): "all damage that would be dealt at once to you and/or permanents you control is dealt to one of the enchanted creatures of your choice"; Gideon's Sacrifice (2019-05-03) alike |
    | "... by unblocked creatures" (Veteran Bodyguard) | once, to all those sources' damage | the same words; its ruling (2004-10-04): you decide which one "each time damage would be dealt to you" |
    | "If a source / creature / Zombie would deal damage to ..., ... instead" or "prevent that damage and ..." (Undead Alchemist, Nine Lives, Soul-Scar Mage) | to each source's damage to each recipient | Nine Lives (2020-06-23): "prevent the damage from each of them and put that many incarnation counters"; 700.1 |
    | "If a source would deal damage to ..., it deals double / plus 1 / prevent 1 of that damage" | to each source's damage to each recipient | 615.10, 702.64b; Protection of the Hekma (2017-04-18), Djeru, With Eyes Open (2017-07-14: "to each of those planeswalkers") |
    | "If a creature would deal combat damage to you and/or one or more creatures you control, prevent X of that damage" (Cover of Winter) | to each source's damage, over all recipients | its ruling (2006-07-15): "creature by creature", "you decide how to divide the prevention effect" |
    | "The next time damage would be dealt to ..." (Glarecaster, Mirrorwood Treefolk, Kill-Suit Cultist) | once, to all of it, and used up | Glarecaster (2004-10-04): "will apply to both chunks of damage"; reading 1 |
    | "The next N damage that would be dealt to ..." | once, to all of it, up to N; divided by choice | 615.7: "the number of events or sources dealing it doesn't matter"; readings 2 and 17 |

    - *How certain it is.* Rulings settle the first three rows and the amounts. For "If a
      Zombie you control would deal combat damage" and the like with a *replacement*, no ruling
      has two such sources at once; 700.1 and the rulings on the same words of prevention
      effects suggest it strongly. Judges read the third row so for two Channel Harms with one
      attacker blocked: "there is only one instance of the event", and "it doesn't matter if one
      or both of the 3/3s is blocked" (Callum Milne, February 10, 2015,
      https://apps.magicjudges.org/forum/topic/15946/; not in `data/`), and two Empyrial
      Archangels against damage "from any number of sources (such as combat damage)" (Cranial
      Insertion, October 13, 2008, https://www.cranial-insertion.com/article/197).
    - *Against it.* The rulings of Palisade Giant (2012-10-01), Protector of the Crown
      (2016-08-23) and Ancient Adamantoise (2025-06-06) only say "You can't divide damage dealt by
      one source", which leaves open that two sources' damage can go two ways. 615.10 speaks of
      "other applicable events that would happen at the same time", but of an effect worded "If
      a source would deal damage". Pariah's ruling, newer than two of the three and on the same
      words, and Saving Grace's say it outright. (The follow-up,
      https://apps.magicjudges.org/forum/topic/16159/, asks how one event fits with several
      affected players and with an effect applied before a redirection; the answer calls both
      moot for the cards asked about, and doesn't say how they'd come out for others.)
    - *Recipients.* An effect is applied by one player at a time, to the damage of which that
      player makes the choices (616.1, 101.4): Fog, or Crumbling Sanctuary's "a player", once
      for each. "To another creature you control" (Vigor), "to a permanent or player" name one
      recipient: each by itself. That is the reference's reading of the singular, with
      Battletide Alchemist's ruling (2008-04-01) on "to a player, you may": "The choice for
      each player is made separately."
    - *What replaces the damage is one event* (614.6), with the total as "that much": Phytohydra
      dealt 2 and 3 damage under Hardened Scales gets 5 + 1 counters, and Dralnu's controller
      sacrifices five permanents, chosen at once. Under an "If a Zombie" wording there is an event
      for each source, and a fixed change is made to each. No ruling has such an example; it follows
      from the effect having been applied once.
    - *What a redirection keeps.* Each part keeps its source, its amount and whether it is combat
      damage ("Saving Grace's redirection effect doesn't change the source of the damage or
      whether the damage is combat damage", 2017-07-14; Pariah's and Palisade Giant's): lifelink,
      infect and "deals combat damage" see each source as before. An effect on the new
      recipient, "If damage would be dealt to this creature", then takes all of it together.
    - *Order.* The affected player chooses one effect; it is applied to everything it covers;
      then they choose again among those still applicable (616.1f). So with Force Bubble
      and Undead Alchemist against two Zombies and another attacker, the player may have
      either, both or neither Zombie's damage milled first; Force Bubble then takes all that is
      left, once, and nothing is left for the Alchemist. Veteran Bodyguard before Pariah takes
      the unblocked creatures' damage and leaves Pariah the rest; Pariah first takes it all.
      Of two effects that cover the same damage there is one choice for all of it.
      The reference asks about the first event's damage, and if an effect chosen
      for it also covers other damage to which effects apply that weren't among those options,
      about each of those: `apply_effect` decisions with the effect already chosen as one of the
      options, the answer naming what to apply to that damage first.
    - *A redirection onto damage already there.* With Pariah on Phytohydra, itself dealt 3
      damage while its controller is dealt 4, that player chooses whether Pariah comes first (one
      event of 7) or Phytohydra's effect (3, and then the redirected 4, which is damage that
      effect hasn't been applied to, 614.5). It's asked only if the effect does something
      fixed or rounded or replaces the damage. The same goes for a source wording: 2 damage of one
      source to a blocker and 3 to its controller, all redirected to Palisade Giant, are then
      5 damage of that source to one permanent, which Torbran increases by 2 once. Both are this
      reference's own reading.
    - *"You may have that damage dealt to you instead"* (`may_redirect`; Blood of the Martyr, "If
      damage would be dealt to any creature"): its controller is asked once for each creature,
      about all the damage dealt to it, when the creature's controller applies the effect. It has
      no ruling; the wording is read as above.
    - *One-use effects* don't change what is covered. But of two that cover the same damage
      only one is used: a second Kill-Suit Cultist's ability waits for the next time.
    - Two Saving Graces or Palisade Giants: the second also applies to what the first has dealt to
      its creature, "a permanent you control" (616.1f), so the damage ends on the creature of the
      effect applied last. It's still all of it on one, and the player's choice which.

    (Until engine-fixes-dec24-2 each source's damage to each recipient was an event of its own to
    which every effect was applied and ordered separately, so two Pariahs could split two attackers'
    damage and Dralnu's controller sacrificed for each source.)
33. **Paying life is losing life, and the payment contains the loss.** 119.4: "If a player pays
    life, the payment is subtracted from their life total; in other words, the player loses that
    much life." Rulings say the same: "An opponent paying life also causes loss of life"
    (Exquisite Blood, 2012-05-01; Bloodthirsty Conqueror, 2024-11-08), "A player loses life if
    they pay life" (Savage Gorger, 2019-07-12). So "If an opponent would lose life during your
    turn, they lose twice that much life instead" (Bloodletter of Aclazotz) applies to life
    they pay, and a `lose_life` pattern matches a `pay_life` event, unless it is about damage
    (`from_damage: true`: "Fortune Thief's effect applies only if your life total is being
    reduced by damage. Other effects or costs (such as losing or paying life) can reduce your
    life total below 1 as normal", 2018-03-16; Elderscale Wurm's, 2012-07-01).
    - **The cost has been paid**, whatever becomes of the loss: "The actions performed when
      paying a cost may be modified by effects. Even if they are, ... the cost has still been
      paid" (118.11; Invigorate's ruling of 2020-08-07 on life gained as a cost, "even though
      the cost's action is replaced with nothing"). Breeding Pool paid for by losing 4 life
      enters untapped.
    - **What a player can pay is judged by the payment**, not by what they will lose: they need
      a life total "greater than or equal to the amount of the payment" (119.4). At 2 life they
      can pay 2 and lose 4. (Ashiok's ruling is the counterpart: his effect "doesn't allow you
      to attempt to pay an amount of life greater than your current life total".)
    - **Effects on paying life** ("If you would pay life", Ashiok, Wicked Manipulator) apply to
      payments only, and before those on the loss (616.1g). This order is the reference's own
      reading; no example or ruling has both. For it: a payment is carried out by subtracting
      the life (118.3b) and "causes" the loss (the rulings above), as a destruction is carried
      out by a zone change (reading 9); and "You can't choose to pay life instead of exiling
      cards from the top of your library while you control Ashiok" (2023-09-01). Against it:
      "in other words" (119.4) may make them one event, whose effects the player orders
      (616.1e); they could then lose twice the life and exile nothing.
    - **What replaces the loss is a loss**: `lose_life` with the new amount takes the place of
      the `pay_life` in the output ("they lose twice that much life instead": 614.6), and
      effects on paying don't apply to it. A payment of 2 isn't one of 4. If the amount stays
      the same, or only an effect on paying changes it, the event stays a `pay_life`.
    - **Paying 0 life** is always possible, "even if an effect says players can't pay life"
      (119.4b, 118.3b), and no life is lost by it: no effect on losing life applies, as none on
      gaining life does to a gain of 0 (119.10). An effect on paying life is still offered such
      a payment; no text says whether it should be.
    - **A player who can't lose life can't pay any** but 0 (119.8, 614.17b; Platinum Emperion's
      ruling): a cost with life isn't payable, and a `pay_life` in a step is `ignored`,
      unreplaced (614.17c). The same goes for a `pay_life` restriction.

    "If your life total would be reduced to 0 or less, instead ..." (Enduring Angel) doesn't say
    "lose", but paying life is subtracting it from the life total (118.3b, 119.4), so it is
    about payments too (pattern `life_reduced`, reading 25). It is an effect on the loss, not on
    paying: 2 life paid for Breeding Pool at 2 life become a gain of 1, and the land enters
    untapped. An effect on paying comes before it, also when the player loses other life in the
    step. What it replaces is a `pay_life` if that is all the player loses, else one
    `lose_life` of all of it.
    (Until engine-fixes-dec24-2's second change to this crate, effects on losing life, and
    "can't lose life", ignored payments, and `modify_count` did nothing to a payment.)

## What it covers

CR 614.1–614.13 (614.1a–d kinds, 614.4 timing, 614.5, 614.6, 614.7/614.7a, 614.8
regeneration, 614.9 redirection, 614.10 skips and 614.10a–b, 614.11/614.11a draws,
614.12 and 614.12a–c, 614.13 and 614.13a–b), 614.15 self-replacement, 614.16, 614.17/614.17c/614.17d;
615.1 through 615.13; 616.1, 616.1a–g, 616.2; and the replacement effects of counters
(122.1c–d, 122.1h, 122.6a), 119.5, 119.7, 119.10, 120.3–120.4, 121.2/121.4/121.6, 306.5b, 310.4b,
121.1, 121.7 and 122.2 (added by replace-ref-update), 701.4a (behold), 701.8, 701.17a (milling),
701.19, 701.20b, 702.89a (umbra armor), 707.2, 707.9e.

Tests: every example in CR 614–616 (`cr_example!`), the rules above (`cr!`), and the
rulings of the replacement and prevention cards named by the work item (`ruling!`):
Rest in Peace, Leyline of the Void, Doubling Season, Hardened Scales, Furnace of Rath,
Torbran, Fog, Circle of Protection: Red, Worship, Containment Priest, Spelunking,
Laboratory Maniac, Notion Thief, Underrealm Lich, Anafenza, Kalitas, Clone, Phyrexian
Metamorph, Heart of Yavimaya, Land Equilibrium, Lotus Vale, Mox Diamond, Sheltered Valley,
the five "Words of", Pariah, Stuffy Doll, Gisela, Solemnity, Vizier of Remedies, Melira,
and Essence of the Wild, Soul-Scar Mage, Breeding Pool, Mending Hands, Thought
Reflection, Black Vise, Thunder-Thrash Elder, Fortune Thief (Progenitus and Kitchen
Finks modeled without rulings); added by nversion-replacement-4: Vesuva, Body Double,
Grafdigger's Cage, Vorinclex, Monstrous Raider, Harm's Way, Dauthi Voidwalker,
Grumgully, the Generous, Hyena Umbra, Port Town (Theorist's Sanctum without rulings);
added by replace-ref-update: Rhythm of the Wild (with Rescuer Sphinx); Awe Strike and
Boon Reflection in 120.4d's examples.

Added by replace-ref-update: one simultaneous step (reading 3; `simultaneous`), CR 614.4,
614.6, 121.7; 614.13a as it is worded now, objects leaving any zone at the same time
included (reading 22; `enter_choices`); a floor on a life total and the life gained in
the same damage event, CR 120.4d with both its examples (reading 23; `life_floor`); an
attempted draw isn't a card drawn, CR 121.1 (reading 13); a player losing and leaving the
game, and winning as the last one left, CR 104.1, 104.2a, 104.3f, 104.4a, 104.5, 800.4a–b,
800.4h (readings 10 and 24; `leaving_the_game`); a static ability's "you" as the current
controller of its object, CR 109.5 (reading 24; `leaving_the_game`); how often a prevention
effect's additional effect happens, CR 615.5, 615.8, 615.12 (reading 26;
`additional_effects`); two "sacrifice a
permanent" in one step (reading 3;
`simultaneous::two_sacrifices_in_a_step_take_two_permanents`); the condition
"a player has N or less life" (Lakeside Shack):
`{"kind": "a_player_has_life_at_most", "life": 13}`; how all of a step's permanents enter
worked out before anything is done (reading 12; `worked_out_first`), with Thief of Blood's
`{"kind": "enter_remove_counters", "filter": {}, "counters_each": ["+1/+1", 1]}` (`filter`:
the permanents, by default all); instructions worked out in order, CR 119.5, 608.2c
(reading 25; `in_order`), with the events `{"kind": "set_life", "player": 0, "amount": 20}`
and `{"kind": "move_all", "player": 0, "zones": ["hand"], "to": "library"}`.

Added by diff-triage-3: costs paid in full or not at all, CR 118.3, 118.12, 614.17b (reading
4; `costs_in_full`), with Assault Suit's rulings; with a player who has left, 800.4f.

Added by nversion-replacement-3 (each with a test): one effect doing several
modifications (`Action::All`, CR 614.1c, 616.1; `cards_counters::one_ability_entering_tapped_with_counters_is_one_effect`);
`modify_count` on life gained or lost ("If you would gain life, you gain twice that much
life instead", CR 614.1a, Boon Reflection's and Rhox Faithmender's rulings;
`cards_damage::life_gain_doublers_are_cumulative_and_only_for_their_controller`);
`Template::SetLife` ("your life total becomes N", CR 119.5) and `Template::MoveAll`
(everything a player owns in some zones, permanents whoever controls them: Lich's
Mirror's rulings; `cards_zones::lich_s_mirror_moves_what_its_controller_owns_draws_seven_and_sets_life`);
`Action::PreventEach` (a prevention whose additional effect happens for each source and
recipient of the damage it applies to, reading 26: "If a source would deal damage to you,
prevent that damage. Put an incarnation counter on ~", Nine Lives's and Ironscale Hydra's rulings;
`cr615::r615_5_a_source_wording_prevention_puts_a_counter_for_each_source`). Fixed by
nversion-replacement-3: `prevent`'s additional effect (CR 615.5) happens once for all the
damage it prevents to one recipient at the same time, not once per damage event
(Undergrowth Champion's, Oathsworn Knight's and Phantom Tiger's rulings; since
replace-ref-update a resolved effect's once for all recipients, reading 26;
`cr615::r615_5_a_prevention_effects_additional_effect_happens_once_for_damage_from_several_sources`).
Fixed by nversion-replacement-3's review: 616.1g for a destruction and the zone change it
is (reading 9; `cr616::r616_1g_a_destruction_contains_the_zone_change_it_is`), and an
`all` effect's 616.1b–d step, which is that of any of its parts, not of its first alone
(`cr616::r616_1b_one_effect_with_a_control_part_is_chosen_first`).

Added by nversion-replacement-4 (each with tests citing the rules and rulings; the JSON
forms are pinned by `json::json_forms_of_the_nversion_replacement_4_constructs`):

- **Entering tapped as a copy, only if it copies** (Vesuva, CR 614.1c, 616.1c, 707.2;
  `cards_copies::vesuva_*`): `enter_as_copy` takes `"tapped": true` (default false), the
  permanent entering tapped only when a copy is chosen (reading 14):
  `{"kind": "enter_as_copy", "of": {"types": ["land"]}, "optional": true, "tapped": true}`.
- **Entering as a copy of a card that isn't on the battlefield** (Body Double, CR 707.2,
  614.1c, 614.12; `cards_copies::body_double_*`,
  `entering_as_a_copy_of_one_given_card_in_another_zone`): `enter_as_copy`'s candidates
  are in the zone `of.zone` names, or, when `of.is` names one object and `of.zone` is
  left out, that object wherever it is; otherwise on the battlefield, as before. The copy
  takes the card's copiable values (`copiable`, else `chars`) and its "this permanent"
  abilities (the entering copy's `abilities_from` is the card):
  `{"kind": "enter_as_copy", "of": {"types": ["creature"], "zone": "graveyard"}, "optional": true}`,
  `{"kind": "enter_as_copy", "of": {"is": 40}}`. Reading 15.
- **"Can't enter the battlefield"** (Grafdigger's Cage, CR 614.17, 614.17c, 614.17d;
  `cards_copies::grafdiggers_cage_*`, `r614_17d_cant_enter_checked_as_it_would_exist`): a
  restriction with a `zone_change` pattern to the battlefield; the pattern's new field
  `"object_in_from_zone": true` checks `object` against the card as it is in the zone
  it's leaving (default false: as it would exist on the battlefield). Reading 19.
  `{"id": 9, "source": 50, "controller": 1, "origin": {"kind": "static"}, "pattern":
  {"kind": "zone_change", "object": {"types": ["creature"]}, "from": ["graveyard",
  "library"], "to": ["battlefield"], "object_in_from_zone": true}}`.
- **Who puts counters** (Vorinclex, Monstrous Raider, CR 122.6, 122.6a, 120.3b, 120.3d,
  616.1; `cards_counters_by`): the `put_counters` event's `"by": <player id>` (left out:
  reading 16), the entering permanent's `"enter": {"counters": {"+1/+1": 3},
  "counters_by": {"+1/+1": 0}}` (a kind not listed: its controller), and the
  `put_counters` pattern's `"by": "you" | "opponent" | "any" | {"is": id}` (left out: any
  player). An effect with a `by` pattern modifies, of the counters a permanent enters
  with, only the kinds that player puts (or that player's part of a kind, reading 6). `modify_count` takes `"divide": n` (default 1):
  `count * multiply / divide + add`, rounded down. Vorinclex is two static effects:
  `{"kind": "put_counters", "on": {"player": "any", "object": {"zone": "battlefield"}},
  "by": "you"}` with `{"kind": "modify_count", "multiply": 2, "add": 0}`, and `"by":
  "opponent"` with `{"kind": "modify_count", "multiply": 1, "divide": 2, "add": 0}`.
- **Redirecting part of the damage** (Harm's Way, CR 614.9, 615.7 by analogy, 616.2;
  `cards_redirect`): `{"kind": "redirect_next", "to": {"player": 1} | {"object": id}}`,
  the remaining amount in the effect's `"shield": 2`; the effect's controller's choices
  are `shield_amount` decisions with rule `614.9`. Reading 17. Harm's Way resolved:
  `{"id": 1, "controller": 0, "origin": {"kind": "resolved"}, "shield": 2, "pattern":
  {"kind": "damage", "source": {"is": 30}, "recipient": {"player": "you", "object":
  {"controller": "you"}}}, "action": {"kind": "redirect_next", "to": {"player": 1}}}`.
- **Exiled with a counter** (Dauthi Voidwalker, CR 614.1a, 122.1, 400.7;
  `cards_destroy_exile::dauthi_*`): `change_destination` takes `"counters": {"void": 1}`
  (default none), and the zone change then carries `"with_counters": {"void": 1}`, the
  counters the object has in its new zone (reading 21; onto the battlefield they are
  added to `enter.counters` instead). The pattern: `{"kind":
  "zone_change", "object": {"token": false, "owner": "opponent"}, "to": ["graveyard"]}`
  with `{"kind": "change_destination", "to": "exile", "counters": {"void": 1}}`.
- **Not a subtype** (Grumgully, the Generous; `cards_enter_reveal::grumgully_*`): filters
  take `"not_subtypes": ["Human"]` (none of them). `{"kind": "zone_change", "object":
  {"types": ["creature"], "controller": "you", "not_subtypes": ["Human"], "other":
  true}, "to": ["battlefield"]}` with `{"kind": "enter_with_counters", "counter":
  "+1/+1", "amount": 1}`.
- **Umbra armor** (CR 702.89a, 701.8, 701.19c; Hyena Umbra; `cards_destroy_exile::umbra_*`):
  templates `{"kind": "remove_all_damage", "object": <obj>}` and `{"kind": "destroy",
  "object": <obj>}` (`<obj>`: `"event_object"`, `"source"`, `{"is": id}`); `destroy` is a
  destruction (effects on destructions apply to it, 616.1g) with the replaced
  destruction's cause and spell. Reading 20. "Enchanted creature" is the creature's id:
  `{"kind": "zone_change", "object": {"is": 10}, "from": ["battlefield"], "causes":
  ["destroy", "state_based_destroy"]}` with `{"kind": "replace_with", "events":
  [{"kind": "remove_all_damage", "object": "event_object"}, {"kind": "destroy",
  "object": "source"}]}`.
- **An entering cost that reveals a card** (Port Town, Theorist's Sanctum, CR 614.12a,
  701.20b, 701.4a; `cards_enter_reveal::port_town_*`, `theorists_sanctum_*`): template
  `{"kind": "reveal", "player": "you", "filter": {...}, "behold": false}`, possible only
  if the player has such a card in hand (with `"behold": true`, or such a permanent they
  control on the battlefield); in `enter_optional_cost`: `{"kind":
  "enter_optional_cost", "cost": [{"kind": "reveal", "player": "you", "filter":
  {"subtypes": ["Plains", "Island"]}}]}`. Reading 18.

Added by engine-fixes-dec24-1 (each with tests):

- **A prevention's additional effect as a new event, and loops of them** (Channel Harm,
  Comeuppance, Deflecting Palm; CR 104.4b, 614.5, 615.5, 733.3–733.5; reading 27;
  `prevention_loops`): template `{"kind": "may", "template": <template>}`, the effect's
  controller deciding; the output's `"draw": true`. Channel Harm:
  `{"kind": "prevent", "amount": "all", "then": [{"kind": "may", "template": {"kind":
  "damage", "source": "source", "to": {"object": {"is": 10}}, "amount": "event_amount"}}]}`.
- **"That many" of a prevention's additional effect, for damage that can't be prevented**
  (Polukranos, Unchained, Protean Hydra, Jared Carthalion, True Heir, Gatta and Luzzu, Sekki,
  Seasons' Guide, Gloom Surgeon; CR 615.5, 615.12, 615.12a; reading 28; `that_many`): the
  amount `"event_damage"`, wherever `"event_amount"` can be. `{"kind": "prevent", "amount":
  "all", "then": [{"kind": "remove_counters", "on": {"object": "source"}, "counter":
  "+1/+1", "amount": "event_damage"}]}`.
- **"Sacrifice that many permanents instead"** (Dralnu, Lich Lord, the only card worded so; CR
  609.3, 614.5, 616.1, 701.21a; reading 3; `that_many`): template `{"kind":
  "sacrifice_that_many", "player": "you"}`, with a `filter` (default: any permanent).
- **Entering as a copy of one of two exiled cards, with counters for the power of the other**
  (The Mimeoplasm; CR 107.1b, 614.12a, 614.13a, 616.1c, 616.1f, 707.9e; reading 29;
  `mimeoplasm`): action `{"kind": "enter_as_copy_of_one_exiled", "of": {"types":
  ["creature"]}, "optional": true}`, and `"counter"` (default `"+1/+1"`).
- **Counters that go with a copy effect** (Altered Ego, Dominion Saboteur; CR 707.9e; reading 29;
  `mimeoplasm`, `copy_counters`; added by deep-review-dec25-2). No new field: in an `all` that has
  an `enter_as_copy` (or `enter_as_copy_of_one_exiled`), each `enter_with_counters` is part of the
  copy effect. The counters are given only if something is copied, and a copy effect applied
  later takes them away, with what a `modify_count` has made of them: `{"kind": "all", "actions": [{"kind": "enter_as_copy", "of":
  {"types": ["creature"]}, "optional": true}, {"kind": "enter_with_counters", "counter":
  "+1/+1", "amount": 3}]}`. (Before, such an `all` gave them whether or not it copied, and they
  stayed.) The number and kind are fixed: counters that depend on what is chosen to be copied
  (Dominion Saboteur's "the same number and kinds of counters the copied permanent has",
  Moritte of the Frost's "if it's a creature") have to be given for the choice that is made.
- **Turning other creatures face down as a permanent enters** (Ixidron; CR 614.4, 614.12,
  708.2–708.2b, 708.9, 712.13, 713.7; reading 30; `ixidron`): action `{"kind":
  "enter_turn_face_down", "filter": {"types": ["creature"], "token": false, "other": true}}`,
  event `{"kind": "turn_face_down", "object": 12}`, and `"face_down"`, `"face_up_chars"` and
  `"no_abilities"` of an object.
- **Who controls what when a control effect ends, and the choices of players who left** (CR
  110.2, 110.2b, 400.7a, 800.4a, 800.4c, 800.4f–h; readings 24 and 31; `control_effects`): of an
  object `"control_effects": [{"player": 1}, {"player": 0, "source": 20}, {"source": 21}]` and
  `"default_controller": 2` (defaults: none, and the owner); the decision kind
  `choose_player`, rule `800.4g`.

Added by engine-fixes-dec24-2 (reading 32; CR 614.5, 614.6, 616.1, 616.1f, 700.1;
`once_or_each`):

- An effect's `"once_for": {"each_source": true, "each_recipient": false}` (each default
  false): what damage dealt at the same time one application is for. Left out, it's what the
  action usually stands for: `multiply_damage`, `add_damage`, `prevent_each` and `prevent` of a
  number or half are for each source and recipient; `prevent` of all, shields and redirections for
  all sources; `replace_with` and the rest for each source if the pattern's `source` filter
  says anything, else for all. So an effect worded "If a source would deal damage to you, [do
  this] instead", or a redirection worded so (Harsh Judgment), has to say `each_source`, and one
  worded "If damage would be dealt to you by an artifact, [do this] instead" has to give
  `"once_for": {}`.
  In a `prevent`, `each_source` also has its additional effect happen for each source, as
  `prevent_each`.
- Action `{"kind": "may_redirect", "to": {"player": 0}}`: an `optional` decision (rule
  `614.1a`) of the effect's controller.
- One `apply_effect` decision may be for several damage events (`about` is the first of them), and
  `applications` has a record for each. A prevention of a number over several recipients (Cover
  of Winter) is divided by `shield_amount` decisions, rule `615.10`.

- Effects on losing life apply to paying it (reading 33; CR 118.3b, 118.11, 119.4, 119.4b, 119.8,
  616.1g; `paying_life`). No new input. In `groups` a payment whose loss an effect changed is a
  `lose_life`.

Added by replace-ref-614-16:

- **"If an effect would put", of counters whose number another effect has changed** (CR 614.16,
  616.1f, 616.2; readings 5 and 6; `put_by_an_effect`), with the rulings of Doubling Season and
  Selesnya Loft Gardens on what isn't an effect: no new pattern or action. A pattern with
  `"effect_only": true` matches a `put_counters` event if an effect puts at least one part of it, and
  the effect then applies to those parts. `by_effect` of a part, and of the events in the output, is
  under "Counters several players put" below. Doubling Season's second ability: `{"kind":
  "put_counters", "on": {"object": {"controller": "you", "zone": "battlefield"}}, "effect_only":
  true}` with `{"kind": "modify_count", "multiply": 2, "add": 0}`.
- **"If an effect would create one or more tokens"**, and tokens created as a cost (Doubling Season,
  Primal Vigor, with B.O.B.'s rulings, and Varchild's War-Riders; CR 118.12, 614.16, 702.24a;
  reading 5; `put_by_an_effect`): the `create_tokens` pattern takes `"effect_only": true` (default
  false: "If one or more tokens would be created"), and then matches only events with a true
  `by_effect`. An event has `"by_effect": false` (default true) for tokens created as a cost, and
  true in the output once a `modify_count` has applied to it. Doubling Season's first ability:
  `{"kind": "create_tokens", "controller": "you", "effect_only": true}` with `{"kind":
  "modify_count", "multiply": 2, "add": 0}`; the War-Riders' cost: `{"kind": "create_tokens",
  "controller": 1, "count": 1, "token": {"chars": {"name": "Survivor", "types": ["creature"],
  "power": 1, "toughness": 1}}, "by_effect": false}`.

- **"If your life total would be reduced to 0 or less, instead ..."** (Enduring Angel; CR 119.5,
  120.4d, 614.5, 616.1f; reading 25; `life_reduced`): pattern `{"kind": "life_reduced", "player":
  "you", "to": 0}` (default: any player, 0). It matches the player's `lose_life` and `pay_life`
  events when the step as a whole takes their total down, to `to` or less. In a step in which a
  player with such an effect loses life, those losses are worked out after everything else. The
  effect's action then replaces one event, `{"kind": "lose_life", "player": 0, "amount": <all they
  would lose>, "from_damage": <true if all of it is>}`, which is what `applications` has and what
  `event_amount` counts (a single loss or payment stays as it is). Before it applies,
  `applications` and `decisions` name the losses one by one. In a restriction the pattern matches
  nothing. Enduring Angel:

  ```json
  {"id": 1, "source": 10, "controller": 0, "origin": {"kind": "static"},
   "pattern": {"kind": "life_reduced", "player": "you", "to": 0},
   "action": {"kind": "replace_with", "events": [
     {"kind": "set_life", "player": "you", "amount": {"fixed": 3}}]}}
  ```

  If it can't transform (a token, a single-faced copy: its ruling of 2021-09-24), the events end
  with the new template `{"kind": "lose_game", "player": "you"}`.
- **`set_life` counts everything else in its step** (reading 25): `[{"kind": "set_life", "player":
  0, "amount": 10}, {"kind": "lose_life", "player": 0, "amount": 4}]` leaves P0 at 10,
  whatever the order. In a group it is, as before, the `gain_life` or `lose_life` it takes.

- **"If a source you control would deal damage to an opponent, prevent that damage and ..."**
  (The Mindskinner, Hostility; CR 615.5, 615.10; readings 26 and 32; `each_source`): the action
  `prevent_each` is the one for these words, as for Nine Lives. Its additional effect happens for
  each source and each recipient, each in a group of its own after the damage's. `prevent`, for a
  static ability, is for "If damage would be dealt to ..." (once for each recipient, over all
  sources), and for resolved spells and abilities. ("each_source" in a `prevent`'s `once_for`
  still does as `prevent_each`.) The Mindskinner, with the new template `{"kind": "mill",
  "player": ..., "count": ...}`:

  ```json
  {"id": 1, "source": 20, "controller": 0, "origin": {"kind": "static"},
   "pattern": {"kind": "damage", "source": {"controller": "you"}, "recipient": {"player": "opponent"}},
   "action": {"kind": "prevent_each", "amount": "all", "then": [
     {"kind": "for_each", "players": "each_opponent",
      "template": {"kind": "mill", "player": "each", "count": "event_damage"}}]}}
  ```

  Hostility's count is `"event_amount"` ("for each 1 damage prevented this way", reading 28).
- **Effects on milling** (The Water Crystal, Bruvac the Grandiloquent; CR 614.1a, 701.17a;
  `each_source`): the pattern `{"kind": "mill", "player": "opponent"}` (default: any player)
  matches a `mill` of one or more cards, counted as instructed, however many are in the library, and
  `modify_count` changes its `count`: The Water Crystal's is `{"kind": "modify_count",
  "multiply": 1, "add": 4}`. The player who mills chooses among several. Neither `exile_top` nor
  another way into a graveyard is a `mill`. A `mill` that replaces another event is offered to
  these effects too, and then takes its cards before the player's next event in the step takes any.

### Counters several players put

Added by user-decisions-dec23-d (reading 6; tests in `counter_parts`).

**Input, a step's event.** `put_counters` takes `parts`, one entry for each player who puts
counters:

```json
{"kind": "put_counters", "target": {"object": 10}, "counter": "-1/-1", "by_effect": false,
 "parts": [{"by": 1, "amount": 2}, {"by": 2, "amount": 3}]}
```

- With `parts`, `amount` may be left out; it's set to their sum, and `by` to null, whatever
  the input says. Entries of the same player are added up, entries of 0 dropped, and the rest
  put in the order of the players' ids. If one entry is left, the event is the same as one
  without `parts` and with that `by`, `amount` and `by_effect`.
- An entry may say whether an effect puts that player's counters, `"by_effect": true` or `false`
  (added by replace-ref-614-16; readings 5 and 6). Left out, the event's own `by_effect` holds for
  it, which in turn is true if left out. Entries of the same player are put by an effect
  only if each of them is:

  ```json
  {"kind": "put_counters", "target": {"object": 10}, "counter": "-1/-1", "by_effect": false,
   "parts": [{"by": 1, "amount": 4, "by_effect": true}, {"by": 2, "amount": 3}]}
  ```
- Without `parts`, an event is one player's, as before. **Separate `put_counters` events of a
  step are never joined**, whoever puts them: each is an event of its own, to which every
  effect can apply (an effect's several instructions, Winding Constrictor's ruling). A caller
  whose counters are one event gives one event with `parts`.

**Input, an entering permanent.** `enter.counter_parts` gives the parts of a kind, and
`enter.counters` of that kind is set to their sum (it may be left out):

```json
"enter": {"counter_parts": {"+1/+1": [{"by": 0, "amount": 1}, {"by": 1, "amount": 2}]}}
```

Counters that effects add as it enters (`enter_with_counters` and the like) are put by the
player `counters_by` names for the kind, else by the permanent's controller (122.6a). They go
into that player's part if the kind has `counter_parts` (a list of one part is allowed, and
says that only those counters are that player's). A kind without `counter_parts` is all put
by one player, as before. An effect puts all of them (reading 5): a part's `by_effect` is ignored
here, and never in the output.

**Damage.** The reference joins the poison counters, and the -1/-1 counters, that all the
damage of a step has put on one player or creature, and gives them the parts itself. They
aren't joined with `put_counters` events of the input, or with counters that replacement and
prevention effects have put. Toxic (CR 120.3g, 702.164c) counts if
the source's `chars` have its total toxic value, `"toxic": 2` (default 0: none): once for a
creature that deals combat damage to a player. A `"toxic 2"` among the `keywords` does
nothing. A caller who gives the toxic counters as events must leave `chars.toxic` out.

**Output.** In `groups`, `applications`, `ignored` and a decision's `about`, a
`put_counters` event of two or more players has `parts` in the order of the players' ids,
`amount` their sum and `"by": null`. An event of one player has no `parts` field, and
`by` (as given: null if the input didn't say).

Every `put_counters` event has `by_effect`, true if an effect puts all of the counters: that is
so after a `modify_count` that applied to an event the input or damage gave as `"by_effect": false`
(reading 5). A part has a `by_effect` only if effects put some of the parts and not others: the
event's is then false, the parts an effect puts have `"by_effect": true`, and the others have no
such field, exactly as in the JSON above. So an event is never given as true with parts that are
false. The `applications` record of an effect has the event before it applied, with the
`by_effect` it had then.

An entering permanent's `enter.counter_parts` has every kind given with parts, also when one part
is left; a kind of which nothing is left is in neither map. `state` has the totals.

**The choice.** Each time a fixed change can be made in two or more parts, a decision follows
the `apply_effect` decision for that effect, if there was one:

```json
{"seq": 1, "chooser": 0, "kind": "counter_part", "rule": "616.1", "about": "<event>",
 "options": [{"player": 1}, {"player": 2}], "min": 1, "max": 1, "chosen": [0], "defaulted": false}
```

- The options are the players whose parts the change can be made in, in the order of their
  ids; the answer is `{"value": {"player": 2}}` (or an index). `about` is the `put_counters`
  event before the effect applies, as a JSON string. For an entering permanent it is a
  `put_counters` event for the kind in question, with the permanent as its target, one
  decision for each kind, in the alphabetical order of the kinds.
- `modify_count` multiplies and divides each part, then makes `add` in the chosen part. A
  pattern without `by` (or with `"any"`) changes the total as a whole, so what the parts lose
  by being rounded separately is put in the chosen part too. Doubling needs no choice.
  Melira, the Living Cure is `{"kind": "modify_count", "multiply": 0, "add": 1}`: the
  choice is whose part the one counter is.
- If the part has less than is to be taken away, the rest is taken from another part, with
  another decision if two or more are left.
- The choice is recorded even if nothing depends on it. With only one part, nothing is
  recorded.

**Other effects that ask who puts the counters**: one that replaces the event (`replace_with`,
`skip`) replaces those players' parts (`event_amount` is theirs), and the others' stay as an
event. A "can't" effect stops only those players' parts (each `ignored` on its own).

## What it doesn't cover

- Loops in a game with limited range of influence (104.4f), and any number of rounds a player
  would like a loop to make (733.2).
- "Can't" effects that ask who puts the counters a permanent enters with: a restriction's
  `by` isn't looked at there (no card has one).
- 614.11b / 121.6c (an additional action on a drawn card when the draw is replaced),
  614.14 (linked "exiled with" abilities), 614.17a — no
  events for them in the model. 614.17b (can't-effects on costs) beyond objects that can't
  be moved (reading 4) and life that can't be paid or lost (reading 33). Of 614.17d, the "can't" effects that modify *how* a
  permanent enters (rather than whether) aren't modeled, beyond counters it can't get.
- Replacement effects on the *number* of cards drawn by one instruction (121.2a), on
  mana, on casting, on turning face up (614.1e), and "excess damage" (120.4a).
- Layers: characteristics are given by the caller (`chars`, `enter.chars`, `copiable`).
  A copy takes the copied object's copiable values plus the "except" types. What a permanent is
  only with enough counters (a creature: an Idol of False Gods, reading 29; station cards,
  722.2b) doesn't follow the counters it would enter with, and no filter asks for a number of
  counters.
- 101.4d (restarting APNAP order); team play; "as though" effects.
- Face-down permanents beyond reading 30: entering face down (708.3), being turned face up,
  and which cards can't be turned face down.
- Peregrin Took's Food (reading 26) is a different token from those created: `modify_count` can only
  make one more of the same.
- Amounts that are a multiple or a part of the damage ("mill twice that many cards", Angel of
  Suffering; "half that many", Sokrates, Athenian Teacher), and what counts the counters
  really removed (Bloatfly Swarm's rad counters, Magma Pummeler's triggered ability).
- "Any target" chosen for damage an effect's instruction deals (`choose_any`) is chosen as
  the effect is applied, not when that instruction is carried out.
- Of a player leaving the game: the ante zone (800.4n), limited range of influence (104.3h),
  teams, and effects controlling players aren't modeled. Copies of spells and abilities on the
  stack are exiled like cards, rather than ceasing to exist (800.4a). Nothing in a step gives
  a player control of an object that's already on the battlefield: control effects come
  with the input, and those that end at a time (end of turn) are for the caller to remove.
- Shield counters' "destroyed as the result of an effect" is `cause: destroy`; a
  destruction by lethal damage or deathtouch (CR 704.5g–h) is `state_based_destroy`
  (`Pattern::destroyed` matches both, `Pattern::destroyed_by_effect` only the first), so
  a shield counter doesn't stop it (Protection Magic's ruling). (Until
  nversion-replacement-2 the two weren't distinguished.)
- A card put into a library goes on top (no shuffling or positions).
- The choice between two simultaneous events that would move one object (CR 400.6: its
  controller, or its owner if it has none, chooses; Lich's Mirror's ruling with a creature
  dying at the same time). The first one processed moves it (reading 3).
- (Found by nversion-replacement-3, left out:) which objects can enter transformed and what a
  permanent entering transformed has (701.27j, 712.11a; the caller gives `enter.chars`
  only for the face as proposed). ("Can't enter the battlefield" effects, 614.17d, were
  added by nversion-replacement-4.)
- Of Enduring Angel (reading 25): transforming it, whether it can, and what it is afterwards; and
  life totals shared by a team, for this and every other effect on life.
- "Enchanted permanent": the model has no attachments; an Aura's effect names the
  permanent it enchants (`{"is": id}`).

Not in this edition of the CR: the work item mentions 616.3–616.5 and "614.16 (if you
do)"; the CR effective November 6, 2026 has only 616.1–616.2, and 614.16 is about tokens
and counters created by replacement effects. "If you do" is covered under reading 4.

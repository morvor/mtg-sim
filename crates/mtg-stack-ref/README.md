# mtg-stack-ref: a clean-room reference for targets and resolution

A small, independent model of choosing targets, resolving spells and abilities with
illegal targets, changing targets and copying spells, written only from
`data/comprehensive-rules.txt` (and its examples), the Scryfall rulings
(`data/rulings.jsonl.gz`) and Oracle text (`data/oracle_cards.jsonl.gz`). It never read the
engine (`crates/mtg-engine`), the other `*-ref` crates or the interpretation register. A
later item (nversion-stack-2) compares it with the engine; the comparison should drive
the engine's choices into this model through `Announcement` (announcements) and
`Policy::Scripted` (decisions made while resolving).

Run its tests: `cargo test -p mtg-stack-ref` (88 tests, each citing its rules with
`cr!`/`cr_example!` and its rulings with `ruling!`).

## The model

- `model.rs`: players (life, hexproof, shroud, protection), objects (zone, owner,
  controller, characteristics, damage, counters, +N/+N, attachment, a stack item when on the
  stack). Every zone change makes a new object id (CR 400.7); the old record stays as last
  known information. Characteristics hold what targeting reads: types, subtypes, colors,
  power, mana value, flying, shroud, hexproof, "hexproof from [quality]", protection from
  [quality], "can't be the target of [quality] spells/abilities" bans, a permanent's bans
  on the objects in another zone ("cards in graveyards can't be the targets of spells or
  abilities", Dennick), and "becomes the target" triggers (ward, Tectonic Giant). Keywords gained from a resolved effect (Odric's
  trigger) count like printed ones. Qualities: a color, monocolored, a card type,
  everything.
- Target requirements as data (`TargetSlot`, one per instance of the word "target"): a
  filter (`AnyTarget`, a player or opponent, a permanent, a spell, a spell or ability, a card
  in (your) graveyard, unions) with object predicates (type, subtype, color, power N or
  greater, flying, you control, controlled by the bound player, "with a single target",
  not/and/or); a count range (`one`, `up to N`, `any number`, `one or two`), or one more than
  the number of kicks (Comet Storm); the mode it belongs to; kicker-only targets; "another
  target" (differs from other slots' targets); "for each opponent ... that player controls"
  (one instance per opponent, bound to that player); relations among one instance's targets
  ("controlled by different players", "that share a card type"); an amount divided among
  the targets (601.2d).
- Effects as ordered instructions (`Instr`): damage to targets or "you", divided damage,
  damage divided evenly (Fireball), destroy (several slots at once), exile, return to hand,
  gain control, exchange control, +N/+N, distribute counters, untap, tap all / grant a
  keyword to all (untargeted), gain/lose life, draw, counter, change targets (115.7a, 115.7b
  "to this", 115.7d), copy (707.10c, optionally recolored), notes for effects outside the
  model, and mode / kicked guards. Amounts: fixed, X, the sacrificed creature's power (its
  last known information: the caller sacrifices it and announces the id it had on the
  battlefield), a target's mana value or power. A negative amount is 0 (107.1b); 0 damage
  and 0 life gained are no events (120.8, 119.9); only untapped permanents are tapped and
  only tapped ones untapped (701.26a–b).
- `game.rs`: target legality (`target_ok`, `can_be_targeted_by`, `relational_violations`,
  `legal_now`, `candidates`), announcing (`cast`, `activate`, `trigger`, with
  `Announcement` = modes, X, kicks, the sacrificed creature, targets per instance, division
  per instance), whether a legal choice exists (`has_legal_choice`, `first_legal_choice`
  with a legal division; `has_any_legal_choice` over every mode combination; `can_cast`,
  `legal_modes`), the 115.9 queries
  (`number_of_targets`, `current_targets`, `only_target`), and decisions (`Policy::First` /
  `Policy::Scripted`, recorded in `decisions`).
- `resolve.rs`: `resolve` / `resolve_top` (608.2b–c, 608.2n, 608.3a–c, 701.6a). Which
  targets are legal is decided once as the item starts to resolve (608.2b); a later part of
  the effect doesn't act on a target an earlier part moved (it is a new object, 400.7).
- `change.rs`: `change_ok`, `new_target_options`, `change_targets` (115.7a, b, d–f),
  `copy_spell` (707.10, 707.10c), `copy_with_target` (707.10e).
- `cards.rs`: the cards the tests use, hand-encoded from their Oracle text.

Events (`Event`) report what happened, in order, including "became the target" and the
"becomes the target" triggers that fired.

## Cards

Electrolyze, Decimate, Fiery Justice, Fire Covenant, Fireball, Arc Lightning, Arc Trail,
Comet Storm, Hex, Seeds of Strength, Swords to Plowshares, Fling, Psionic Blast, Sorin's
Thirst, Plague Spores, Moment of Triumph, Lightning Bolt, Shock, Cancel, Redirect,
Deflection, Misdirection, Willbender, Bolt Bend, Spellskite, Twincast, Reverberate, Fork,
Orim's Thunder and Rushing River (kicker adds a target), Horses of the Bruinen and Regenesis
("up to"), Blatant Thievery and Dismantling Wave (per-opponent targets), Chaos Mutation
(different controllers), Shifting Loyalties (share a card type), Abzan Charm, Cryptic
Command, Branching Bolt ("choose one or both"), Emerald Charm, Pacifism and Curse of the
Pierced Heart (Aura spells), Prodigal Pyromancer (an ability's source), Odric, Lunarch
Marshal (no targets), Knight of Autumn and Sawblade Slinger (modal triggered abilities,
"choose one" and "choose up to one"), Meteor Swarm (X targets for a fixed divided amount),
Raise Dead and Scavenging Ooze (targets in graveyards), Dennick, Pious Apprentice (cards in
graveyards can't be targeted), Gladecover Scout, Simic
Sky Swallower, Paladin en-Vec, Knight of Grace, Karplusan Strider, Waterfall Aerialist,
Tectonic Giant, Leyline of Sanctity, and plain permanents (Grizzly Bears, Runeclaw Bear,
Llanowar Elves, Ornithopter, Dryad Arbor, Mind Stone, Forest, Seat of the Synod).

Names in the item brief checked against the data: all exist with the Oracle text used.
Substitutions: Gatekeeper of Malakir exists but is a creature whose kicked enters trigger
targets, not a spell whose kicker adds a target, so Orim's Thunder, Rushing River and Comet
Storm cover kicker targets; Abzan Charm is "Choose one" and Cryptic Command "Choose two", so
Branching Bolt covers "choose one or both"; Psionic Blast has no rulings (608.2b's Sorin's
Thirst example covers the same case); Ravager Wurm's "choose up to one" has a mode the
model can't express ("land with an activated ability that isn't a mana ability"), so its
ruling is tested on Sawblade Slinger's trigger of the same shape. Some tests use custom spells where no card fits: the
601.2c example's "Tap two target creatures" and "Destroy target artifact and target land", a
"change the target(s) of target spell" spell with a two-target Sorin's Thirst (115.7a), and
"return target creature to its owner's hand; target creature gets +2/+2".

## Readings the reference chose

Each is a judgment call; where the CR or a ruling decides part of it, the entry says so.

1. **Requirements among targets are checked again on resolution.** The same target twice
   for one instance (115.3), "another target", "controlled by different players" and "that
   share a card type" are checked when targets are chosen and changed, and again by 608.2b.
   For a failing pair both targets are illegal: decided for "share a card type" by Shifting
   Loyalties' ruling ("both permanents are illegal targets (perhaps because they no longer
   share a card type)"), extended by analogy to Chaos Mutation's "controlled by different
   players" (no ruling says so). For "another target" only the later slot's target is
   illegal. A relation counts every target still in its zone, also one illegal for another
   reason; a target that left its zone doesn't count.
2. **"Any number" of targets for a divided amount may be zero**, also when the amount is
   more than zero (Fiery Justice with no damage targets; Fire Covenant paying X > 0 life with
   no targets). With targets, each gets at least 1 and the parts add up to the amount: that
   part is decided by 601.2d, and so is "X = 0 allows no targets" (Fire Covenant's ruling).
   So an instance dividing N takes at most N targets: with more required (Meteor Swarm with
   X = 9) there is no legal choice (decided by 601.2d and Meteor Swarm's ruling: "X can't be
   greater than 8"). The amount is the item's X when it divides X; `can_cast` and
   `with_spell` take no X, so they read X as 0. `first_legal_choice` gives each target 1 and
   its first target the rest.
3. **A copy's new targets follow 115.7d too:** 707.10c says the new targets must be legal;
   the model also forbids new targets that make an unchanged legal target illegal (115.7d's
   clause, which 707.10c doesn't repeat). Shifting Loyalties' ruling supports it for copies
   ("(or perhaps copy it and choose new targets for the copy), you can change the targets
   only such that the final set of targets is still legal").
4. **A copy's targets "become the target" as the copy is put on the stack**, unchanged ones
   included, so ward and similar triggers fire for a copy.
5. **A "becomes the target" trigger fires once per spell or ability per object**, however
   many instances target it: decided for a spell by Tectonic Giant's ruling ("If a spell
   targets Tectonic Giant more than once, its ability triggers only once"), applied to ward
   and to abilities. After a target change, only the changed targets become targets again;
   an unchanged one doesn't.
6. **707.10e sets every target of the copy to the one object or player** (decided by
   707.10e and Frontline Heroism's ruling: "the copy's targets will all be the token"), even
   several targets of one instance (115.3 isn't applied); only each instance's own legality is
   checked, not requirements among targets, and an instance with no targets stays empty. On
   resolution reading 1 then makes the repeated positions of one instance illegal, so the
   object is affected once (a divided amount reaches it once, with the first position's
   part).
7. **"Change the target(s)" (115.7a) needs every target to change to a different legal
   target** at its position, with the final set legal (115.7e), or nothing changes (decided
   by 115.7a). The new set may be a permutation of the old (each position still changes).
   Willbender, Bolt Bend, Deflection and Misdirection use it (single targets).
8. **"Change a target ... to this" (Spellskite, 115.7b) is mandatory when some target can
   legally become the source**, by analogy with Willbender's and Bolt Bend's rulings ("You
   must change the target if possible"); a target that already is the source isn't
   "changed"; the controller picks which one as the ability resolves (decided by its
   ruling).
9. **Decision defaults (Policy::First):** "you may choose new targets" (Redirect, copies) is
   option 0 = unchanged; "change the target" takes the first legal option, in candidate
   order (players by seat, then objects by id); Spellskite the first target in order. A
   decision with a single possible outcome isn't asked or recorded.
10. **An object's own hexproof, shroud, protection and "can't be the target of" apply to
    permanents and players only**; objects in other zones and spells have none of their own
    in this model (mostly decided by 113.6: a permanent's abilities work only on the
    battlefield). A permanent's ability that bans targeting the objects in another zone
    ("Cards in graveyards can't be the targets of spells or abilities", Dennick) applies to
    them while that permanent is on the battlefield (113.6 again, and Dennick's ruling: it
    "affects only spells and abilities that actually target cards in graveyards"). All of
    them are checked against the targeting item's controller and qualities as they are when
    checked (a control change after targeting, or Dennick entering, matters on resolution,
    608.2b).
11. **The qualities targeting reads are the spell's own characteristics, or an ability's
    source's** (its last known information once it has left its zone): decided by 702.11d,
    702.16b and 608.2b. A recolored copy (Fork) uses its new color (707.10's Fork example).
12. **"Opponent" is any other player** (no teams).
13. **Information about an illegal target fails** (decided by 608.2b): a part of the effect
    that needs a target's mana value, power or controller takes it from the first legal
    target of that slot (no card here has more than one) and doesn't happen if there is
    none. A target that left during this resolution gives its last known information
    (608.2h).
14. **"Destroy target A and target B" destroys each legal target once**, one object chosen
    for both instances included (Plague Spores' "them"); an instance whose target is
    illegal contributes nothing (decided by 608.2b's Plague Spores example).
15. **An exchange of control needs both targets legal; with the same controller nothing
    happens** (decided by Shifting Loyalties' rulings and 701.12a–b).
16. **Fireball's even division rounds down per legal target**; with more legal targets than
    X each share is 0 and nothing is dealt (decided by its rulings).
17. **A triggered ability with no legal choice is removed** (603.3d); a modal one is removed
    when no mode is chosen (700.2b, 603.3c): when no mode could be chosen, or when it may
    choose none ("choose up to one") and none is announced (decided by Ravager Wurm's
    ruling: "You may choose neither mode ... the ability is removed from the stack"). So for
    a triggered ability `has_any_legal_choice` doesn't count choosing no mode. A modal spell
    that may choose no mode is cast with none (700.2a has no such sentence). A triggered
    ability with legal choices but an otherwise illegal announcement (a mode announced
    without its legal targets, no mode for "choose one") is refused like an illegal cast.
18. **"Targets only [something]" (115.9c) needs the single target to be there now**; a
    target that left its zone gives nothing (decided by 115.9b–c).
19. **A spell copy is its own damage source; an ability copy keeps its source** (707.10,
    707.10b). A countered or unresolved copy, and an ability, cease to exist; a spell goes
    to its owner's graveyard (608.2b, 608.2n, 701.6a, 707.10a).
20. **Mode legality (700.2a) is checked mode by mode** (`legal_modes`); a combination with
    `can_cast`.
21. **Losing 0 life is no event**, like gaining 0 life (119.9) and dealing 0 damage
    (120.8); no rule says it for losing life.
22. **A copy keeps the players its "for each opponent" instances were bound to**, even when
    the copy's controller is one of them (no card here is copied with such targets; the
    copy's controller may still choose new targets, which must be permanents those players
    control).

## Not modelled

Costs and their payment (kicker, X, Fireball's and Bolt Bend's cost changes, ward's
payment), state-based actions, damage prevention (702.16e), regeneration, layers, text
changes, intervening "if" clauses (608.2a), "an effect says this must be chosen as a target"
(601.2c), "change any targets" (115.7c; no card here), copies for each object a spell
"could target" (707.10d), copies of abilities beyond keeping their source, bestow and
mutate (608.3b), APNAP choices while resolving (608.2e–f), split second, keyword abilities
that target (115.1e), split cards (fused or not), what ward and "becomes the target" triggers
do once they trigger, Odric's condition (assumed true), and who chooses when an opponent
chooses targets (602.3).

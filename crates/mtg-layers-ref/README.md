# mtg-layers-ref — a clean-room reference for the layer system

A second, independent implementation of how continuous effects determine object
characteristics in Magic: The Gathering — Comprehensive Rules **613** (with 611, 612, 205,
208, 305.6–305.7, 604.3, 702.26, 707 and 708 where they feed it), using the CR effective
2026-11-06 in `data/comprehensive-rules.txt`. The subtype lists (`src/subtype_lists.rs`) are
generated from 205.3g–205.3q (planar types left out); `tests/subtype_lists.rs` checks them
against the CR in `data/` and says how to regenerate them after an update.

## Purpose

This crate is the "N-version" reference for the differential harness of work item
`nversion-layers-2`. It was written clean-room from the rules text (with its examples), the
Scryfall rulings (`data/rulings.jsonl.gz`) and Oracle text only — without reading
`crates/mtg-engine` or its tests — so that fuzzing the engine against it catches misreadings
that tests written from the engine's own reading can't. Work item `nversion-layers-3` widened
its input vocabulary (the values, filters and modifications marked *(n3)* below, and
readings 23–29) so that more of the engine's states translate; that round was no longer
clean-room (it read the engine's export to know what to express), but every new construct is
implemented here from the rules and rulings it cites, in `tests/vocabulary.rs`. It shares no
code with the engine and depends only on `serde`/`serde_json` (`mtg-data` is a
dev-dependency for the citation macros).

Where the rules are ambiguous or silent this crate takes a reading; every one is listed under
[Readings](#readings), so the harness can tell "the engine disagrees with the reference" from
"the two took different readings".

## Using it

```rust
use mtg_layers_ref::{compute, compute_json, from_json, model::*};
let state: GameState = from_json(json_text)?;      // or build it in Rust (model.rs has builders)
let out = compute(&state)?;                          // ComputedState
let bear = out.get("bear").unwrap();
assert_eq!(bear.pt(), Some((5, 5)));
let json_out: String = compute_json(json_text)?;     // JSON in, JSON out
```

`compute` validates ids and object references (`Error`), never panics on its own paths, and
returns, per object, its final characteristics (`name`, `mana_cost`, `mana_value`,
`color_indicator`, `colors`, `card_types`, `subtypes`, `all_creature_types`, `supertypes`,
`abilities`, `power`/`toughness`, `base_power`/`base_toughness` (after 7b, CR 208.4b),
`loyalty`, `defense`, `controller`, and its `copiable` values after layer 1, CR 613.2c), the
players' abilities (613.10), and a `trace`: every effect applied, in order, with its layer
and the objects it applied to.

## The model

**`GameState`** = `players` (turn order from the active player; optional), `objects`,
`effects`.

**`Object`**: `id` (any string), `owner`, `controller` (before control-changing effects;
default the owner; ignored off the battlefield and stack), `zone` (`battlefield`, `stack`,
`graveyard`, `hand`, `library`, `exile`, `command`; default battlefield), `timestamp`
(CR 613.7d–g: give the latest of entering the zone, becoming attached, turning face up/down,
transforming; becoming a copy or gaining an ability isn't one, reading 6), `token`, `printed`
(a `Characteristics`: the card's printed values, or the values the creating effect defined
for a token or card copy, 613.1; what the object has from a later copy effect goes in
`effects`, as its abilities' timestamps depend on that effect's, 613.7a), `counters`
(`{kind, count, timestamp?}`; `+1/+1`-style kinds modify P/T in 7c, keyword kinds and their
variants (`"flying"`, `"hexproof from black"`, `"trample over planeswalkers"`; ignoring case)
grant the ability in layer 6, `loyalty`/`defense`/`hone` as in 122.1), `attached_to`, `face_down` (+
optional `face_down_characteristics`, default 708.2a's 2/2 nameless creature), `flipped`,
`phased_out`, and `choices` (values chosen as it entered, e.g. `{"color": "red"}`; not
copiable, 707.6).

**`Characteristics`**: `name`, `mana_cost` (`{2}{W}{W}`), `color_indicator`, `colors` (if
absent: from mana cost and color indicator), `card_types`, `subtypes`, `supertypes`,
`abilities`, `power`, `toughness`, `loyalty`, `defense`, `flip` (the alternative half of a
flip card). Absent `name`/`mana_cost` mean "none". Power and toughness that are part of an
ability (a station card's, 208.3, 722.2) belong to that ability's effect, not here.

**`Ability`**: `name` (identity for "loses X"/"can't have X"/`has_ability`; compared ignoring
case; X also means its variants "hexproof from [quality]" and "trample over planeswalkers",
702.11e and reading 30), `text` (informational; rewritten by text-changing effects), `effects`: the continuous
effects the ability generates if it is a static ability (`EffectSpec`); *(n3)* `kinds`
(`"activated"`, `"triggered"`, `"mana"`: what kind of ability it is, for `add_abilities_of`
and `remove_all_abilities_except`; a keyword standing for activated abilities lists
`"activated"`), `keyword` (the keyword it is an instance of, `"Flying"`, `"Landwalk"`, for
`add_keywords_of`; a variant has its keyword, `"Hexproof"` for "Hexproof from black";
keyword counters give it) and `amount` (a keyword's number, "Bushido 2").
Keyword, activated and triggered abilities are opaque named tokens. Because effects hang off abilities, copying an
ability copies its effect (with the copy as source), changing its text changes the effect,
and removing it stops the effect.

**`EffectSpec`**: `cda` (characteristic-defining, 604.3; honoured only for an ability that
affects just its source, has no condition and wasn't granted by an effect, 604.3a(2)–(5)),
`affects`, optional `condition` ("as long as ..."), optional `functions_in` (zones; default
battlefield, or every zone for a CDA), `mods`.

**`ContinuousEffect`** (top-level `effects`, typically from resolved spells/abilities):
`id`, optional `source`, `controller`, `timestamp` (613.7b; for kind `static`, the one 613.7a
gives), informational `duration`, `kind`
(`resolved` — default — or `static` with an optional `source_ability` name it depends on),
`cda`, `affects`, `mods`. Every listed effect is active; the caller drops expired ones.

**`Affects`**: `"source"`, `"attached"` (the object the source is attached to now; for a
`resolved` effect whose source has moved since, give `objects`),
`{"objects": [ids]}`, `{"matching": {"filter": F, "zones": [..]}}` (default zones:
battlefield; every zone for a CDA), `{"players": "all"|"you"|"opponents"|{"players": [..]}}`.
For a static ability `matching` is re-evaluated whenever the effect applies (611.3a). For a
`resolved` effect it is evaluated once, against the game computed with only the effects that
began earlier (earlier timestamp) — that is how "an effect that begins applying at a point in a
sequence" is expressed (611.2c); see reading 15.

**`Filter`**: `"any"`, `"source"`, `"attached_to_source"`, `"token"`, `"colorless"`,
`"multicolored"`, `{"id": ..}`, `{"ids": [..]}`, `{"card_type": ..}`, `{"subtype": S}`,
`{"supertype": ..}`, `{"color": C}`, `{"controller": P}`, `{"owner": P}`, `{"zone": [..]}`,
`{"has_ability": name}`, `{"and": [..]}`, `{"or": [..]}`, `{"not": F}`; *(n3)* `{"is": R}`,
`{"compare": {"left": V, "cmp": "<"|"<="|"=="|"!="|">="|">", "right": V}}` (both numbers
evaluated for the object tested), `{"shares_creature_type_with": R}`, `{"shares_color_with":
R}`, `{"shares_card_type_with": R}`, `{"named": name}`, `{"same_name_as": R}`, `"modified"`
(CR 700.9), `{"attached_by": F}` (an object attached to it matches F), `{"attached_to": F}`,
`"has_abilities"`. A subtype `S` or color `C` is a literal (`"Swamp"`, `"red"`) or
`{"chosen": key}` (looked up in the source's `choices`). `P` is `"you"`, `"opponent"` or
`{"player": n}`. *(n3)* An object reference `R` is `"source"`, `"affected"` (the object the
effect is being applied to), `"attached"` (what the source is attached to), `{"id": ..}`, or
`{"last_of": {"ids": [..], "filter": F}}` (the last listed object matching F as layers stand).

**`Condition`**: `{"const": bool}` (caller-evaluated, e.g. devotion), `{"count_at_least":
{filter, zones?, n}}`, `{"object_matches": {object, filter}}`, `and`/`or`/`not`.

**`Value`** (numbers): a literal number, `"mana_value"` (of the affected object),
`{"count": {filter, zones?}}`, `{"card_types_among": {filter, zones?}}`, `{"sum": [..]}`;
*(n3)* `"power"`, `"toughness"`, `"base_power"`, `"base_toughness"` (of the object the value
is evaluated for: the affected object, or the one a `compare` tests), `{"power_of": R}`,
`{"toughness_of": R}`, `{"mana_value_of": R}`, `{"counters_on": {object: R, kind?}}`,
`{"aggregate": {op: "max"|"min"|"sum", stat: "power"|"toughness"|"power_or_toughness"|
"mana_value"|{"counters": kind|null}, filter, zones?}}` (0 when nothing matches),
`{"among": {what: "card_types"|"creature_types"|"basic_land_types"|"colors"|"names"|
"mana_values", filter, zones?}}` (domain is basic land types among lands you control),
`{"max": [..]}`, `{"min": [..]}`, `{"difference": [a, b]}`, `{"product": [..]}`,
`{"divide": {value, by, round_up?}}`, `{"keyword_amount": {keyword, object: R}}`,
`{"party_size": {filter, zones?}}` (CR 700.8), `{"by_object": {id: n, ..}}` (a number the
caller gives for each object the value may be evaluated for; 0 for others).

**`Modification`** — the layer follows from the kind (613.1–613.4):

| Layer | Modifications |
|---|---|
| 1a | `{"copy": {"source": id, "values": Characteristics?, "except": {...}}}` — exceptions: `set` (specific values, 707.9b), `add_types` ("in addition", 707.9b), `add_abilities` (707.9a), `retain` (not copied, 707.9c: `name`, `mana_cost`, `colors`, `card_types`, `subtypes`, `supertypes`, `abilities`, `power`, `toughness`, `loyalty`), `if_card_type: {card_type, then, decided?}` (707.9f; `decided` fixes whether it holds, see reading 16) |
| 1b | (face-down status, a rule: 708.2) |
| 2 | `{"control": P}` |
| 3 | `{"text_swap": {"from": W, "to": W}}` with `W` = `{"color": ..}` or `{"subtype": ..}`; `{"full_text": {"of": id, "plus_abilities": [..]}}` (612.6); `{"set_name": ..}` (612.8); *(n3)* `"all_creature_names"` (612.7) |
| 4 | `{"add_types": {card_types, subtypes, supertypes}}`, `{"set_card_types": [..]}`, `{"set_subtypes": [..]}`, `{"remove_card_types": [..]}`, `{"remove_subtypes": [..]}`, `{"remove_supertypes": [..]}`, `{"add_supertypes": [..]}`, `"lose_all_creature_types"`, `"all_creature_types"`; *(n3)* `"lose_all_land_types"`, `{"creature_types_of": R}` |
| 5 | `{"set_colors": [..]}` (`[]` = colorless), `{"add_colors": [..]}` |
| 6 | `{"add_abilities": [Ability..]}`, `{"remove_abilities": [names]}`, `"remove_all_abilities"`, `{"cant_have": [names]}` (113.11); *(n3)* `{"add_abilities_of": {filter, zones?, kinds}}` (113.10), `{"add_keywords_of": {keywords, filter, zones?}}` (702.1c), `{"remove_all_abilities_except": [kinds]}` |
| 7a / 7b | `{"set_pt": {"power": V?, "toughness": V?}}` — 7a if the effect is a CDA, else 7b |
| 7c | `{"modify_pt": {"power": V, "toughness": V}}` (and P/T counters) |
| 7d | `"switch_pt"` |
| players (613.10) | `{"player_add_abilities": [..]}`, `{"player_remove_abilities": [..]}` |

A modification list may span several layers; each part applies in its layer (613.6).

### Complete example

`tests/fixtures/example.json` (loaded by `tests/json.rs`):

```json
{
  "players": [0, 1],
  "objects": [
    {
      "id": "opal",
      "owner": 0,
      "timestamp": 1,
      "printed": {
        "name": "Opalescence",
        "mana_cost": "{2}{W}{W}",
        "card_types": ["enchantment"],
        "abilities": [
          {
            "name": "Opalescence",
            "text": "Each other non-Aura enchantment is a creature in addition to its other types and has base power and base toughness each equal to its mana value.",
            "effects": [
              {
                "affects": {
                  "matching": {
                    "filter": {
                      "and": [
                        { "card_type": "enchantment" },
                        { "not": { "subtype": "Aura" } },
                        { "not": "source" }
                      ]
                    }
                  }
                },
                "mods": [
                  { "add_types": { "card_types": ["creature"] } },
                  { "set_pt": { "power": "mana_value", "toughness": "mana_value" } }
                ]
              }
            ]
          }
        ]
      }
    },
    {
      "id": "humility",
      "owner": 0,
      "timestamp": 2,
      "printed": {
        "name": "Humility",
        "mana_cost": "{2}{W}{W}",
        "card_types": ["enchantment"],
        "abilities": [
          {
            "name": "Humility",
            "effects": [
              {
                "affects": { "matching": { "filter": { "card_type": "creature" } } },
                "mods": ["remove_all_abilities", { "set_pt": { "power": 1, "toughness": 1 } }]
              }
            ]
          }
        ]
      }
    },
    {
      "id": "urborg",
      "owner": 1,
      "timestamp": 3,
      "printed": {
        "name": "Urborg, Tomb of Yawgmoth",
        "card_types": ["land"],
        "supertypes": ["legendary"],
        "abilities": [
          {
            "name": "Each land is a Swamp in addition to its other land types.",
            "effects": [
              {
                "affects": { "matching": { "filter": { "card_type": "land" } } },
                "mods": [{ "add_types": { "subtypes": ["Swamp"] } }]
              }
            ]
          }
        ]
      }
    },
    {
      "id": "moon",
      "owner": 1,
      "timestamp": 4,
      "printed": {
        "name": "Blood Moon",
        "mana_cost": "{2}{R}",
        "card_types": ["enchantment"],
        "abilities": [
          {
            "name": "Nonbasic lands are Mountains.",
            "effects": [
              {
                "affects": {
                  "matching": {
                    "filter": { "and": [{ "card_type": "land" }, { "not": { "supertype": "basic" } }] }
                  }
                },
                "mods": [{ "set_subtypes": ["Mountain"] }]
              }
            ]
          }
        ]
      }
    },
    {
      "id": "bear",
      "owner": 0,
      "timestamp": 5,
      "printed": {
        "name": "Grizzly Bears",
        "mana_cost": "{1}{G}",
        "card_types": ["creature"],
        "subtypes": ["Bear"],
        "power": 2,
        "toughness": 2
      },
      "counters": [{ "kind": "+1/+1", "count": 1 }]
    },
    {
      "id": "clone",
      "owner": 1,
      "timestamp": 6,
      "printed": {
        "name": "Clone",
        "mana_cost": "{3}{U}",
        "card_types": ["creature"],
        "subtypes": ["Shapeshifter"],
        "power": 0,
        "toughness": 0,
        "abilities": [{ "name": "You may have this creature enter as a copy of any creature on the battlefield." }]
      }
    },
    {
      "id": "demon",
      "owner": 1,
      "timestamp": 7,
      "face_down": true,
      "printed": {
        "name": "Grinning Demon",
        "mana_cost": "{2}{B}{B}",
        "card_types": ["creature"],
        "subtypes": ["Demon"],
        "power": 6,
        "toughness": 6,
        "abilities": [{ "name": "Morph {2}{B}{B}" }]
      }
    }
  ],
  "effects": [
    {
      "id": "clone-copy",
      "source": "clone",
      "controller": 1,
      "timestamp": 6,
      "affects": { "objects": ["clone"] },
      "mods": [{ "copy": { "source": "bear" } }]
    },
    {
      "id": "giant-growth",
      "controller": 0,
      "timestamp": 10,
      "duration": "until end of turn",
      "affects": { "objects": ["bear"] },
      "mods": [{ "modify_pt": { "power": 3, "toughness": 3 } }]
    },
    {
      "id": "all-creatures-black",
      "controller": 1,
      "timestamp": 11,
      "duration": "until end of turn",
      "affects": { "matching": { "filter": { "card_type": "creature" } } },
      "mods": [{ "set_colors": ["black"] }]
    }
  ]
}
```

Result (abridged): Opalescence isn't a creature; Humility is a 1/1 black enchantment creature
with no abilities (Opalescence entered first, so Humility's 7b part is applied after
Opalescence's); Blood Moon is a 1/1 creature with no abilities, but its layer-4 effect already
applied, so Urborg is a Mountain with only `{T}: Add {R}.`; the Bears are a 5/5 black
creature with no abilities (1/1 from Humility, +1/+1 counter, Giant Growth); the Clone is a
1/1 black Grizzly Bears; the face-down Demon is a 1/1 nameless black creature (the
"all-creatures-black" effect locked in the creatures that existed when it began).

## What it covers

- All layers and sublayers, in order (613.1, 613.2, 613.4); CDAs first within layers 2–6 and
  as sublayer 7a (613.3, 613.4a), an ability granted by an effect never being one (604.3a);
  timestamp order (613.7, 613.7a–c, 613.7n); dependencies
  with loops (613.8a–c); effects that started applying continue in later layers to the same
  objects even if their ability is lost (613.6 — the Humility/Opalescence interactions);
  player-affecting effects last (613.10).
- Static vs resolved effects: dynamic vs locked affected sets (611.2c, 611.3a), effects
  beginning at a point in a sequence (by timestamp).
- Copy effects (707.2–707.4, 707.9a–d, 707.9f): copiable values including other copy effects,
  face-down status and the flip status of the copy (707.3, 710); exceptions; CDAs not
  copied with overridden characteristics (707.9d); conditional exceptions judged on the
  resulting permanent (707.9f); locked values for resolved copy effects (707.2b); copiable
  values reported per object (613.2c).
- Face-down (708.2, 708.2a, 708.8, 708.10), flip cards (710.1c, 710.2), phasing (702.26b,
  702.26e).
- Control-changing (layer 2) feeding later "you control" filters.
- Text-changing: color words and subtypes in the object's own text and type line, not in
  names, color indicators or granted abilities (612.1–612.3); "full text" (612.6); set name
  (612.8).
- Type-changing: card types/subtypes/supertypes (205.1a–b, 205.3c–d, 205.4b), correlation of
  subtypes, "every creature type", setting basic land types (305.7) with intrinsic mana
  abilities (305.6).
- Abilities: add/remove/remove all, "can't have" (113.11), keyword counters and counters of
  their variants (122.1b), hexproof from [quality] (702.11d–e), trample over planeswalkers
  (702.19c).
- P/T: CDAs, setting, modifying, counters, hone counters (122.1j), switching; base P/T
  (208.4b); no P/T for noncreature permanents (208.3), 0 for a creature without a value
  (208.5); loyalty/defense from counters on the battlefield (306.5c, 310.4c).

## What it doesn't cover

- 613.11 (rules-modifying effects: hand size, attack requirements, cost changes) and
  replacement/prevention effects; how objects enter the battlefield (611.2e, 611.3c, 707.5
  entering abilities, 707.9e, 707.9g) — the caller gives the resulting state. "As ... enters"
  and "as ... is turned face up" abilities that set power and toughness (613.2a): give the
  values in `printed` (they are copiable values) or as a `copy` effect with `values`.
- Durations (611.2a–b): every listed effect is active. 611.2d (X fixed on resolution): give the
  number. 611.2f (next-spell effects), 611.3d.
- Merged permanents (613.2a mutate, 731), stickers (612.9, 613.7k), planes/schemes/vanguards/
  conspiracies (613.7h–j), Exchange of Words (612.5), Spy Kit (612.7), splice (612.10).
- Double-faced cards and melds: the caller gives the face that's up as `printed` (707.8 is then
  automatic); 707.8a/707.10g (copies of DFCs as tokens/spells) and mana value of back faces,
  melded and split cards (202.3b–d) aren't modelled; X in a mana cost always counts as 0.
- Copies of spells' choices (707.10), name tracking (707.11), 707.12–707.14.
- APNAP ordering of simultaneous timestamps (613.7m): give distinct timestamps.
- Static copy effects' "values when it first started applying" (707.2c): a static copy
  effect copies the source's current values unless the caller gives `values`; its 707.9f
  conditions are judged on the copied values unless the caller gives `decided`.
- Inputs that re-create effects without end (an ability that copies the object it's on,
  forever re-created): each layer has an iteration budget proportional to the input; when
  it runs out the layer stops and the trace has a `(stopped: ...)` step.
- Abilities are opaque except for the continuous effects they generate; "protection", "can't
  be blocked" and other qualities (113.12) are just names.

## Readings

1. **Existence of an effect from a static ability** (604.2, 611.3b, 613.8a "existence"). It
   exists while its source has the ability (in the source's characteristics as they stand at
   that point of the layer computation), the source is phased in and in a zone where the
   ability functions, and its condition holds — re-checked after every effect applied (613.8c).
   So an ability removed in layer 4 (305.7) or 6 never applies in a later layer unless its
   effect already started (reading 2). An ability granted by an effect is never
   characteristic-defining, whatever its `cda` flag says (604.3a(2), (4); the Svogthos example
   of 613.6 applies its granted "power and toughness are each equal to" in 7b), nor is one
   that affects other objects or applies only under a condition (604.3a(3), (5)).
2. **613.6 continuation.** An effect (static or resolved) that has applied in some layer keeps
   applying in each of its later layers, to the set of objects fixed when it first applied in
   this computation, even if its ability is removed or its condition stops holding meanwhile.
   Its modifications are read from the ability if still present (so layer-3 text changes
   count), otherwise as they were. This gives the Humility/Opalescence rulings (2006 and
   2009). (Magus of the Moon's ruling follows from layer order alone: its effect is all in
   layer 4.) "Even if its condition stops holding" goes beyond 613.6's words ("even if the
   ability generating the effect is removed"): debatable, rarely reachable. The engine takes
   the same reading (register `started-effect-continues-after-its-condition-stops`,
   decided; nversion-layers-2).
3. **Abilities granted in layer 6** generate effects in layer 6 itself (they appear as soon as
   the granting effect has applied, 613.8c) and in layer 7, but not in layers 1–5, which are
   finished. Layers are applied once, in order; 613.8 dependencies are only within a layer.
4. **What "depends on" means** (613.8a(b)), decided counterfactually within the current layer:
   B depends on A if applying A's part in this layer to the current state would change B's
   existence, B's text (the ability's effect description, after text changes), the set B would
   apply to (unless already fixed — resolved effects and reading 2), or what B does to any
   object it applies to. "What B does" is B's modifications with every value resolved for that
   object (numbers, chosen words, the player "you", copied values) — not the resulting
   characteristics. Only effects in the same layer/sublayer and both CDA or both non-CDA
   (613.8a(a), (c)) are compared.
5. **Applying in dependency order** (613.8b). A *loop* is a set of effects that depend on each
   other directly or through other effects (a strongly connected component of "depends on").
   At each step the earliest-timestamp effect is applied among those that may apply now. An
   effect may apply now when (i) no member of its own loop with an earlier timestamp is still
   waiting and (ii) everything it directly depends on is a member of its own loop (an effect
   in no loop: it depends on nothing still unapplied). Then the remaining effects'
   dependencies, and so the loops, are worked out afresh (613.8c). Debatable on two counts:
   (a) "waits to apply until just after all of those effects have been applied" is
   read as "not before them", so a dependent effect with a later timestamp than an
   independent one still applies after it (C at 2, B at 3, A at 5 depending on C: C, B, A);
   the other reading applies a dependent effect immediately after the last effect it depends
   on, ahead of independent effects with earlier timestamps (C, A, B), which matters when A
   and B are independent but order-sensitive (613.9). The engine takes the same reading
   (register `dependent-effect-waits-without-jumping-ahead`, decided).
   (b) 613.8b doesn't say what happens when a member of a loop also depends on an effect
   outside the loop. Here a loop starts as soon as its oldest remaining member depends on
   nothing outside it: a younger member's dependency on an outside effect doesn't hold back
   older members, and nothing waits for an effect it doesn't depend on, except that a member
   waits for the older members of its loop; when the oldest remaining member does depend on
   something outside, the loop waits for that. This reading was settled on Dec 23, 2026, from:
   - David DeLaney, Wizards NetRep, May 3, 2002
     (<https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/5ZT2WeRBx38>): the
     loop stays in timestamp order "except for pieces that are either dependent on something
     outside the loop, or pieces that are being "pushed" by earlier-timestamped pieces that
     are thus dependent"; his worked example, a loop whose youngest member waits for something
     outside, ends "So we end up A,B,D,E,C again".
   - The rules experts' list two weeks later
     (<https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/ZcTOhjPXPjM>): "move
     that something, plus everything in the loop timestamped after it".

   Tests (`dependencies.rs`): the oldest member waits in
   `a_loop_waits_for_what_its_oldest_member_depends_on` and
   `life_and_limb_and_blood_moon_wait_for_prismatic_omen`; a younger one in
   `conspiracy_and_life_and_limb_start_before_blood_moon` and
   `maskwood_nexus_and_life_and_limb_start_before_yavimaya`; both, with made-up effects, in
   `only_the_oldest_waiting_member_holds_a_loop_back`.
6. **Timestamps of static abilities' effects** (613.7a): the later of the object's timestamp
   and that of the effect that created the ability. Sort key: (that timestamp; then static
   abilities' effects before resolved ones, reading 7; then the creating effect's timestamp,
   abilities no effect created first; then input order). So when the object gets a new
   timestamp, its abilities' effects keep their relative order, as 613.7a requires (Rune of
   Flight example). "The effect that created the ability" is, by how the object has it:
   - printed, defined with a token, or listed for a face-down permanent (708.2): none, so the
     object's timestamp. The same for the object's own flipped half (710.2; flipping gives no
     new timestamp);
   - granted in layer 6: the granting effect;
   - copied (707.2a), or added by a copy effect (707.9a): **the copy effect**, for the
     flipped half of a copied flip card too. A later copy effect creates them anew; abilities
     a copy effect lets the object *retain* (707.9c) stay as they were;
   - taken with another object's "full text" (612.6), or added to it: the text-changing
     effect. A change of words (612.2) creates no ability.

   **Debatable for copies and full text**, since the CR doesn't say what "created" covers and
   613.7a's only example is a granted ability. For the object's timestamp (this crate's reading
   until January 1, 2027): a copy "acquires" abilities, "derived from its rules text" (707.2a),
   which are its copiable values (613.2c) like those of a printed card; and becoming a copy
   isn't among the events that give an object a new timestamp (613.7d-g). For the copy
   effect's, which is the reading taken: 613.7a makes no exception for copiable values, and
   the object's timestamp is only the first of the two it compares; the CR describes copy
   effects as effects an object gains abilities from ("cause the copy to gain an ability",
   707.9a; "ability-adding effects, text-changing effects, or copy effects", 107.3j; "any
   abilities gained by a permanent, whether due to a copy effect, ...", 702.165c; "abilities
   generated from ... any copiable effects", 305.7); and in timestamp order the effect
   "generated last 'wins'" (613.9), which the object's timestamp would turn around for an
   ability the object didn't have before. For an object that enters as a copy the readings
   agree. Tests: `static_timestamps.rs`.
7. **Simultaneous timestamps.** A static ability's effect precedes a resolved effect with
   the same timestamp (613.7n), also if the ability is a copied or granted one: 613.7n speaks
   of "a static ability of an object", though its last words, "the object's own static
   ability", could be read as leaving out granted ones. Remaining ties break as in reading 6,
   in the end by position in the input (listed effects by index, abilities by object and
   ability index). APNAP (613.7m) is the caller's job.
8. **Counters** are not effects but are applied as one in their sublayer, with their
   timestamp (613.7c): P/T counters in 7c on the object (on a creature or creature card in any
   zone, 122.1a), keyword counters as a layer-6 grant of one instance of the keyword per counter
   (Emissary of Soulfire ruling: "that many instances of exalted"; a counter named for a
   variant gives the variant, reading 30), hone counters in 7c on the equipped
   creature (only while the bearer is an Equipment attached to something).
   A counter of a variant of a keyword (122.1b: "as well as any variants of those keywords")
   gives that variant, beside the plain keyword a counter of its own gives: they are different
   abilities (702.11d, 702.19c), and `add_keywords_of` finds the variant by its keyword.
9. **Intrinsic mana abilities** (305.6) are added after layer 4 (when the land types are
   known), as abilities that layer-6 effects can remove (Humility ruling: animated lands lose
   them). They are added even if the object has its own ability with the same words (a
   Pendelhaven that is also a Forest has its own "{T}: Add {G}." and the Forest's; changed
   in nversion-layers-2, which found the reference deduplicating them), so callers must not
   list a basic land's intrinsic mana ability among its printed abilities.
10. **305.7** applies when an effect sets a land's subtypes and every land type it sets is a
    basic land type, judged after the card types the same effect sets (Song of the Dryads):
    the land loses every ability from its rules text, including abilities acquired through copy
    effects (707.9a) and its intrinsic mana abilities; abilities granted by effects come later
    (layer 6) and are kept.
11. **Subtype correlation** (205.1a, 205.3d) is enforced after every layer-4 modification:
    a subtype whose card type the object no longer has is dropped and is not restored if
    another effect later in the same layer gives the card type back; a subtype added to an
    object without the matching card type is not gained; "every creature type" is dropped
    with the creature/kindred type. Subtypes outside the CR 205.3 lists are never dropped.
    Debatable: 205.1a says such subtypes are removed "for the entire time the object's card
    type is removed", which can also be read as restoring them when the card type is back by
    the end of layer 4 (a God that isn't a creature, then made one by Opalescence, would be a
    God again). A consequence of this reading: changeling (a CDA, applied first in layer 4)
    gives nothing to an object that only a later layer-4 effect makes a creature. The engine
    agrees that removed subtypes stay removed (register
    `subtypes-removed-with-a-card-type-stay-removed-once-it-returns`, decided by the user) but
    checks a static ability's subtypes against the card types at the end of layer 4, so a
    static "is every creature type" given to a noncreature that a later layer-4 effect makes a
    creature counts (register `subtype-gained-only-if-it-corresponds-as-the-effect-begins`).
    A permanent a resolved spell or ability puts onto the battlefield and says "is" a creature
    type (611.2e; Rise from the Grave's "is a black Zombie") gets that type only if it's a
    creature as it enters; one that isn't never gets it, even if an effect makes it a creature
    later (same register entry, decided by the user, Dec 24). One that is a creature as it
    enters keeps being given the type for as long as the effect applies: while it's no creature
    it doesn't have it, and once a later layer-4 effect makes it a creature again the engine
    gives it the type (checked at the end of layer 4), where this reference doesn't restore it.
    A resolved effect on a permanent already on the battlefield still gives a subtype only if it
    corresponds as the effect begins. The harness counts these differences, for static abilities
    and resolved effects alike, under this reading (nversion-layers-2).
12. **Setting subtypes** replaces only the subtypes of the kinds being set (205.1a): "is a
    Treefolk" replaces creature types, "is a Mountain" land types. Setting card types keeps
    instant/sorcery (205.1a).
13. **Text-changing** (612.2, 612.3) rewrites whole words (plus plural "-s" and "[type]walk") in
    the abilities from the object's own text (printed, token-defined or copied) and in its
    type line's subtypes — not the name, mana cost or color indicator (Dryad Arbor ruling),
    not abilities granted by effects, not values chosen as the object entered (they aren't
    text; Conspiracy's chosen type), and not effects of resolved spells (Magical Hack
    rulings). Articles aren't fixed ("a Island").
14. **"Full text"** (612.6, Volrath's Shapeshifter) takes the other object's copiable values
    (after its layer 1): name, mana cost, color indicator and colors, types, abilities, P/T;
    loyalty and defense unchanged. It is applied in layer 3 even though it removes the ability
    generating it (613.6). "The top card of your graveyard" is an object reference the caller
    supplies.
15. **Resolved effects that begin at a point in a sequence.** A `resolved` effect's
    `matching` set, and the values a `resolved` copy effect copies (707.2b), are determined by
    computing the game with only the effects whose timestamp is earlier, then evaluating
    against that result. Every input object is assumed to have existed then: an object that
    entered later must be left out by giving a fixed `objects` list. Phased-out objects are
    excluded (702.26e).
16. **Copy exceptions.** Retained characteristics (707.9c) come from the copying object as it
    is when the copy effect is applied in 1a, and are not part of "what the effect does" for
    dependencies. 707.9d removes the CDAs defining any characteristic that is retained or given
    a specific value, and the color indicator when color is; "in addition" type exceptions
    remove nothing. A 707.9f condition ("if it's a creature") is decided once, when the copy
    effect begins, on "the resulting permanent's characteristics": for a `resolved` copy
    effect the reference computes the game with the effects that began earlier plus this copy
    effect without the conditional exception, and looks at the affected object's resulting
    card types — other effects (Opalescence) and the copy's own copied static abilities (a
    God's "isn't a creature") included (Moritte ruling: "Use the characteristics of Moritte as
    it enters the battlefield"). If several affected objects disagree, or for a static
    ability's copy effect, the copied values with the other exceptions decide; a caller can
    fix the decision with `decided`. Only a top-level `if_card_type` is decided this way.
17. **Flip status** is applied after all copy effects (end of 1a, before face-down), so a
    copy effect copies both halves and the copy uses its own flip status (707.3 example,
    Vesuvan Doppelganger ruling). **Face-down status** applies only to permanents and spells
    (110.5d); a copy effect copying a face-down object copies the face-down values.
18. **Phased-out objects** are not sources of effects (except their own CDAs on themselves),
    aren't affected by effects (except their counters and own CDAs), and aren't counted by
    filters or conditions.
19. **Power/toughness output.** A noncreature permanent has none (208.3) even if an effect
    modified it (208.3a: the effect exists and would apply if it became a creature); a creature
    with no value has 0 (208.5); a noncreature card elsewhere keeps its printed values.
20. **Player effects** (613.10) are applied in timestamp order, from static abilities whose
    source still has the ability once all object characteristics are known (a Leyline
    animated by Opalescence and stripped by Humility gives nothing); 613.6's continuation
    doesn't extend to them. 613.10 refers to 613.8 too, but in this model no player effect
    can depend on another: their existence and the players they affect follow from object
    characteristics, which are final by then.
21. **"You"** for a static ability is its source's controller at the moment of evaluation
    (after layer 2 has applied, for later layers); off the battlefield and stack, its owner.
    The same holds for a `static` effect listed in `effects` with a `source` (its
    `controller` field is then ignored); for a `resolved` effect, "you" is its `controller`.
22. **Within one effect**, the modifications of one layer apply in the listed order
    (Darksteel Mutation: loses all other abilities, then has indestructible), and all values
    for all affected objects are determined before any object is changed.

23. *(n3)* **"Has all activated abilities of [objects]"** (`add_abilities_of`, CR 113.10,
    613.1f) gains the abilities whose `kinds` are selected — an ability is selected if it is
    activated or triggered and each of those it is (a keyword can stand for both) is selected
    — that the matching objects have when the effect applies in layer 6 (abilities earlier
    layer-6 effects gave them included; an effect that gives them one changes what this one
    does, so this one depends on it, 613.8a). The affected object doesn't gain its own
    abilities again. Each gained ability is a distinct ability (duplicates kept).
24. *(n3)* **"Has [keyword] as long as [objects] have it"** (`add_keywords_of`, 702.1c) gains
    each distinct keyword ability (by name) of those keywords that the matching objects have
    as the effect applies, the affected object included if it matches (a redundant instance).
25. *(n3)* **Aggregates over nothing** ("the greatest power among creatures you control" with
    none) are 0; a characteristic an object lacks counts as 0 (power of a noncreature, mana
    value without a mana cost, 202.3).
26. *(n3)* **Base power and toughness** (208.4b) in a value are those after layer 7b (0 for a
    creature with no value, 208.5, even once a 7c modification has given it one); while
    layers 7a and 7b are still being applied, the object's power and toughness as they stand.
    (The engine reads the previous computation's base values before layer 7c, so the harness
    compares base-power filters only for effects applying in 7c or later; no supported card
    has an earlier one.)
27. *(n3)* **"All names of nonlegendary creature cards"** (612.7) is reported as a flag beside
    the name; this crate doesn't know those names, so filters and values comparing names
    ignore it (callers don't give such states with name comparisons). A name-setting effect
    (612.8) clears it.
28. *(n3)* **Object references** (`R`) to a phased-out object, or to nothing, refer to no
    object: values about it are 0 and filters about it match nothing (702.26b).
29. *(n3)* **A party** (700.8) is the largest set of the four roles the matching objects can
    fill, one object per role; an object that is every creature type can fill any role.
    "Sharing a creature type" (205.3m) holds when the two objects have a creature type in
    common, every creature type counting as each of them.
30. **Variants of the keyword-counter keywords.** 122.1b lets a keyword counter be any of
    fifteen keywords "as well as any variants of those keywords"; it doesn't list the
    variants. The CR's sections on the fifteen define two: "hexproof from [quality]" (702.11d;
    Kathril's ruling: "a counter of each variant kind will be put onto a creature") and
    "trample over planeswalkers" (702.19c). Any other kind of several words ("flying carpet")
    gives nothing. Any words count as a quality: the crate doesn't judge whether something can
    have it. A counter gives one ability, named as its kind is, also for the shorthands of
    702.11f–g ("hexproof from white and from black"), which stay one name as in a printed
    ability.
    An effect that names a keyword ("loses", "can't have", "with") means its variants too.
    702.11e says this for hexproof. 702.19 doesn't say it for trample, and names "trample or
    trample over planeswalkers" side by side (702.19d, 702.19g), so that part is debatable;
    the reading rests on 702.19c calling it "a variant of trample" and on two rulings about
    lists that include trample: Odric, Blood-Cursed ("Variants of an ability are counted as
    that ability") and Akroma, Vision of Ixidor ("multiple variants of the same keyword"
    count once, for that keyword). An effect that names a variant means only that variant,
    and having a variant doesn't give the keyword itself: the output lists the variant only.

### Rulings not cited

- Volrath's Shapeshifter (2004): "If the top card in the graveyard has any other undefined
  characteristics, then those characteristics are not acquired and the shapeshifter uses the
  characteristic from its own card." Not cited, and not followed: 612.6 says the full text
  changes the text representing the name, mana cost, color indicator, power and toughness,
  with no exception for a characteristic the card lacks, so this crate takes the full text
  (a creature card with no mana cost, such as Dryad Arbor, gives the Shapeshifter none).
  The project owner decided the same on December 23 (the Shapeshifter has the card's missing
  mana cost, mana value 0 and its colors only), so the engine agrees and the ruling is treated
  as outdated.
- Lignify (2007): "Lignify will overwrite static abilities that come from the creature itself
  (such as the one on Verduran Enchantress)" — Verduran Enchantress's ability is triggered, so
  the example doesn't fit (the same set's Dauntless Dourbark, named by another Lignify ruling,
  has such an ability); the general point is covered by other Lignify rulings. Logged as a
  misleading ruling in `docs/RULING_DISCREPANCIES.md` (nversion-layers-2).
- Arcane Adaptation's rulings are about replacement effects as creatures enter and about
  choosing the type, which this crate doesn't model; its test checks its Oracle text's reach.
- Starfield of Nyx has no ruling about the layer system; its test cites CR 613.8 only.
- The work item names "Mirrorweb": no such card exists; Mirrorweave's rulings are used.
- Apart from the two above, no ruling was found to contradict the CR or Oracle text.

## Differential harness (how to run)

`mtg-tools layers-diff` (work item nversion-layers-2; `crates/mtg-tools/src/layers_diff/`)
compares this crate with the engine's layer system. The engine exports a game state in this
crate's JSON format with what it computed (`crates/mtg-engine/src/layers_export.rs`); the
harness computes it here and compares names, types, subtypes, supertypes, colors, abilities,
P/T, base P/T, controller and copiable values, printing this crate's per-layer trace of each
disagreeing object. Disagreements a registered reading explains are counted apart
(`layers_diff/known.rs`). This crate stays free of any engine dependency.

```sh
cargo run --release -p mtg-tools -- layers-diff --stress                 # the boards of this crate's tests, with real cards
cargo run --release -p mtg-tools -- layers-diff --games 200 --jobs 2     # random layer-heavy games, every priority pass
MTG_LAYERS_SNAPSHOT=$PWD/target/snap cargo test -p mtg-engine            # the engine's tests' final boards ...
cargo run --release -p mtg-tools -- layers-diff --snapshots target/snap  # ... compared
```
Options: `--show N` (disagreements printed), `--dump DIR` (disagreeing states as JSON;
`--dump-all` also the agreeing ones), `--state FILE` (re-run one dumped state), `--show-known`
(print every disagreement a registered reading or a named harness limitation explains),
`--quiet`. The run exits with status 1 on an unexplained disagreement or an error (the
reference rejecting a state, or a panic in the engine or the export). With
`MTG_LAYERS_DETAIL=1` set, skip reasons carry the construct in full and the name of the
object it's on (for finding the cards behind a reason; the counts then split finer).

**What the export translates, and what it gives as engine-evaluated data** (nversion-layers-3).
Constructs that depend on characteristics the layers change are translated into this crate's
vocabulary, so this crate evaluates them as layers stand: power/toughness/mana-value
comparisons (`compare`, base power and toughness for effects applying in layer 7c or later),
"the greatest/least/total [stat] among", domain and other "among" counts, distinct names,
sharing a creature type/color/card type, "modified", attachments (`attached_by`,
`attached_to`), "has all activated abilities of" and "has [keyword] as long as ... has it",
names (`named`, `same_name_as`, Spy Kit's all names), party size, bushido points, Duplicant's
"last creature card exiled", "loses all abilities except mana abilities", "loses all land
types", chosen-type replacements, static copy effects (with the engine's locked values, as
for resolved copy effects, CR 707.2c), arithmetic (difference, product, max/min, division).
What doesn't depend on characteristics is given as data the engine computed:
- **constants**: numbers from history and players (life totals, hand sizes and their extremes
  over players, events this turn or during a window, spells cast and permanents entered this
  turn, players' counters, unspent mana, die results, noted numbers, commander casts, players
  who lost), counters on objects picked without characteristics (the source, the attached
  object, linked objects), the commander's mana value while no effect changes a mana cost,
  and values over objects that are gone (their last known information doesn't change);
- **per-object numbers** (`by_object`): such a number about the affected or tested object
  ("for each time it attacked this turn", "for each +1/+1 counter on it");
- **fixed object lists** (`ids`): filters about pairing (soulbond), what is attached to the
  host, saddled, transformed, foretold, ring-bearer, cards exiled with an object (delve,
  craft), counters put on this turn, attacking the enchanted player, history filters, and
  selections of linked, noted or targeted objects (in their order, for "the last ... of");
- **draft notes** (names and creature types noted for a card, CR 905.2b) as literals, while
  no effect changes names or text.
Each is faithful because nothing the layers change can change it: a fixed list of an atom
relating an object to other objects picked by their characteristics ("attached to a creature
you control") or comparing it with a number that depends on them is skipped instead (the
nversion-layers-3 review). So is a state measuring mana values while an object's mana value
isn't the one its mana cost gives with X as 0 (a back face, a melded permanent, a spell's X on
the stack: CR 202.3b–c, 202.3e, which this crate doesn't model). Copy exceptions that only
remove the mana cost or add colors are applied to the copy's locked values as the engine
applies them (not compared); "isn't a [creature type]" and "is a [type] instead" give the
resulting card types and subtypes as a specific set of values (707.9b), so this crate drops
the characteristic-defining abilities defining them (707.9d). Still skipped (each a reason
in the output): whole features this crate doesn't model (stickers, Rooms, planes, schemes
and vanguards, flip cards, prototype, limited range of influence, the deploy option, keyword
text changes on spells), selections of objects the export doesn't include (the top card of a
library), granted keywords computed per object for several objects at once (foretell's cost),
activation terms and loyalty/keyword classes of "abilities of", draft-removed keywords,
Snowblind's per-object "if", a constant condition on an object a text-changing effect can
reach, and a few custom behaviors.

## Tests

`cargo test -p mtg-layers-ref`. Every example of CR 613 and of 707 that concerns
characteristics is cited with `cr_example!`; rules with `cr!`; card rulings with `ruling!`
(the macros fail the test if the citation doesn't exist). Files: `cr613_examples.rs`,
`cr707_examples.rs`, `dependencies.rs`, `rules.rs`, `rulings.rs`, `json.rs`,
`static_timestamps.rs` (613.7a for every way an object comes to have an ability),
`subtype_lists.rs` (the lists of 205.3 and what depends on them), `cr_lists.rs` (the crate's
other copies of lists the CR gives: keyword counters and variants, card types, ...), and
`vocabulary.rs` (the constructs added by nversion-layers-3, each on real cards with the
rules and rulings it follows).

CR 707 examples not tested, as they aren't about characteristics: 707.5 (Skyshroud Behemoth
entering tapped with fade counters, Wall of Omens's trigger — the tests check only that the
copy has those abilities, citing 707.2a), 707.8a (tokens copying double-faced permanents),
707.9e (Altered Ego counters), the Fling and Dawnglow Infusion examples of 707.10 (costs paid),
707.10e (Frontline Heroism targets), 707.11 (name tracking).

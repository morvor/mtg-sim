# nversion-settle-1 — clean-room reference for state-based actions and putting triggered abilities on the stack

## What was built

`crates/mtg-settle-ref` (added to the workspace members; no dependency on `mtg-engine`; deps
`serde`, `serde_json`; dev-dependency `mtg-data` for `cr!`/`cr_example!`/`ruling!`). Written
from `data/comprehensive-rules.txt` (CR 2026-09-25: 704, 117.5, 603.2–603.4, 603.6c, 603.8,
603.10, 101.4, 104, 800.4, 810.8, 903.9–903.10, 301.5–301.6, 303.4, 303.7, 309.6, 310,
702.2, 702.12, 702.16, 702.26, 702.158, 702.179, 714), card rulings and Oracle text only.
The crate's `README.md` documents the model, the JSON format (complete example:
`tests/fixtures/example.json`), the decision points, coverage, and the 21 readings taken.

- `src/model.rs` — the input/output state (serde JSON): players (life, poison, drew from an
  empty library since the last check, team, left/lost, speed, commander damage, protections,
  planar controller), objects (types, supertypes, subtypes, colors, P/T before counters,
  counters, damage, deathtouch damage, indestructible, regeneration shields, attachments
  and enchant restrictions, protections, timestamps and world timestamps, max counters,
  dungeon marker, battle protector and combat status, sectors, start your engines!,
  commander identity, static and triggered abilities), the stack, waiting triggered
  abilities, input events, cleanup-step flag, variant flags (2HG with team totals, shared
  team turns, Commander, Archenemy, Planechase).
- `src/sba.rs` — one check: every applicable action found on the current state, choices
  made in APNAP order, all performed together with last known information from before the
  check (704.8); regeneration replaces only a destruction (one shield for 704.5g+h, 704.7);
  loss replacement once per player or team (704.7).
- `src/leave.rs` — game end (104.2a, 104.2c, 104.4a) and 800.4a leaving for all losers at
  once; priority passing (800.4a, 800.4j).
- `src/triggers.rs` — trigger detection from events (look-back for leaves-the-battlefield,
  sacrifice, loses-the-game and becomes-unattached abilities; chapter abilities from lore
  counters; abilities triggering on a final chapter ability triggering), Teysa-style
  additional triggers, state triggers, and placement (603.3b two parts, APNAP, each player's
  order a decision — each team's with shared team turns, 805.7; 800.4d drops).
- `src/settle.rs` — the 117.5 loop with the cleanup-step variant of 704.3; `check_once` for
  one check.
- `src/policy.rs` — decisions (legend rule, Role tie, protector, sector, commander, trigger
  order), `FirstListed` and `Scripted` policies, a validated and recorded `ask`.
- `src/bin/settle-ref.rs` — JSON in, JSON out.

## Tests (145: 121 implementer, 24 review)

`cargo test -p mtg-settle-ref`:

- `cr704_sbas.rs` (36): every 704.5 sub-rule the model has (a–aa, without the letters the CR
  skips), 704.3 (one event, repeat), 704.7 with regeneration, 704.5q with 704.5r, nameless
  legendaries (201.2a), fresh ids (400.7), and the examples of 704.4 (Maro), 704.7 (Lich's
  Mirror) and 704.8 (Young Wolf), cited with `cr_example!`.
- `cr603_117_loop.rs` (15): 603.3b APNAP with each player's order, 603.3b's second part
  (Historian's Boon on a final chapter ability, not on an opponent's), 117.5 ordering of
  checks and placements, 603.3a, 603.4, 603.6c (owner leaving the game), 101.4/800.4j (no
  active player), 704.3 cleanup, a state trigger holding in the starting state (Dandân),
  805.6/805.7 (shared team turns), and the examples of 603.2c, 603.8, 603.10a, 800.4d.
- `multiplayer_and_variants.rs` (22): the four examples of 800.4a (Mind Control both ways,
  Act of Treason, Bribery both ways, Genesis Chamber), stack objects of a leaving player,
  800.4n, 104.4a, 104.4d, 104.2a, 104.2c, 704.6a–f, 810.8a (and its Transcendence
  example), 810.9a, 810.11, 102.3.
- `rulings.rs` (69): 81 `ruling!` citations over 42 cards — Platinum Angel, Gideon of the
  Trials (emblem, simultaneous Gideon death, a later Gideon, indestructible creature-Gideon,
  2HG), Phyrexian Unlife, Lich, Nefarious Lich, Lich's Mirror (704.7, Platinum Angel, 2HG,
  everyone else losing, what it shuffles, a second loss, a creature dying in the same
  check), Incite Rebellion, Bone Picker, Sengir, Blood Tyrant, Blood Artist, Zulaport
  Cutthroat, Grave Pact (incl. 2HG and the chain reaction), Butcher of Malakir, Teysa Karlov
  (eight rulings), Sephiroth, Mayhem Devil, Mirror Gallery, Brothers Yamazaki, Sakashima of
  a Thousand Faces, Mirror Box, Cadric, Spider-Verse, Night of Souls' Betrayal, Crovax,
  Elesh Norn, Kaervek, In Bolas's Clutches, Inalla, Primevals' Glorious Rebirth, Dual
  Nature, The Eldest Reborn, Witch's Mark, Invasion of Azgol, Teferi's Protection, Psychic
  Possession, Dying Wish, Lynde, Grafted Wargear, Mystic Decree, Space Beleren, Glimpse of
  Tomorrow; plus Kokusho, Lich's Mastery and Sephiroth's emblem from Oracle text (no ruling
  on the point).
- `json.rs` (3): the README example file, JSON round trips, check mode.

Item cards not used: Worship (a damage replacement, no state-based or trigger-order
content in its rulings), Sakashima the Impostor (its rulings are about copying, not the
legend rule; Sakashima of a Thousand Faces and Mirror Box carry the point), Hallowed
Moonlight, Necropotence-type draws, Sylvan Library and Rhythm of the Wild (skipped by the
item). Kokusho has no rulings in the data.

## Readings (README "Readings taken")

The ones a judge might take the other way: (1) every check, even an empty one, ends the
"since the last time state-based actions were checked" period (704.5b's attempted draw is
forgotten after a check a Platinum Angel survived); (2) 704.5y applies while the battle is
attacked, following 704.5y over 310.11's wording (flagged debatable by the review: 310.11's
"that isn't being attacked" can be read to govern both of its clauses); (6) sector choices
within each group in APNAP order (the CR is silent; the ruling says "in turn order"); (7)
ties at the newest Role timestamp are a choice (Witch's Mark ruling, CR silent); (10)
800.4a's steps for several leaving players at once; (11) APNAP from the next player when the
active player has left; (14) Teysa's additional triggers counted from the look-back state
and not applied to sacrifice triggers; (20) 704.5q and 704.5r together leave N counters;
(21) a team's trigger order decided by its first player in APNAP order (805.2's primary
player isn't modeled). Reading 8 (2HG) was wrong as first written and now follows the CR's
own example (see Review).

## Review (adversarial, same item)

Clean room confirmed: the crate depends on `serde`, `serde_json` and (dev) `mtg-data`
only; nothing imports `mtg-engine` or another `*-ref` crate; the item's diff touches only
the crate, the workspace member list, `Cargo.lock` and this report. The reviewer worked from
the CR, rulings and Oracle text only, like the implementer.

Defects fixed in the reference (each pinned by a test that fails on the old code):
1. Two-Headed Giant: a player's "you don't lose the game for having 0 or less life" now
   keeps the whole team from losing under 704.6a — 810.8a's own Transcendence example
   ("that team doesn't lose the game"); the README's reading 8 had it the other way.
2. 805.6/805.7 (shared team turns, always used in 2HG) were missing: APNAP choices now go
   team by team, and each team puts all its players' triggered abilities on the stack in one
   order (`variant.shared_team_turns`).
3. 810.11: larger 2HG teams need 5 more poison counters per player beyond the second.
4. 800.4n/108.4: cards a leaving player owns in the ante zone were exiled by 800.4a's third
   step (only permanents and spells have controllers).
5. 603.8: state triggers holding in the state the loop starts from were missed when the
   first check changed that state (Lich's Mirror setting the life total, control reverting
   when a player leaves).
6. 603.10c: an Equipment leaving the battlefield while attached didn't trigger its
   "becomes unattached" ability (Grafted Wargear ruling).
7. Teysa Karlov multiplied abilities of emblems ("a permanent you control").
8. Lich's Mirror shuffled phased-out permanents (702.26b).
9. Robustness: fresh object ids could reuse an id an ability on the stack or waiting still
   names.

README errors fixed: 104.3a (concession) claimed as covered; reading 13's listing order
didn't match the code (permanents leaving are listed by object, not by rule); readings 16
and 19 extended, 20 and 21 added; "Not covered" now names layer 7d, control effects whose
source leaves, abilities functioning from other zones, Auras enchanting cards, multiple
names.

Test errors (15 tests): unexercised citations — Sengir (104.3a), Grave Pact 2HG (810.8a),
Grave Pact chain (603.3b), In Bolas's Clutches (704.5m asserted absent, 101.4c), the first
legend-rule test (101.4), the Equipment-creature test (704.5n, and named "needs reconfigure"
with no reconfigure case); tests passing with their logic broken (found by mutants) —
704.5f with regeneration (the next check moved the creature anyway), 704.5g without a
"can't be regenerated" case, Historian's Boon (lore jumps and "a Saga you control" both
untested), 704.5aa (a player without the permanent), 704.5w (reading 3), the stack objects
of a leaving player (their own spell); ruling parts cited but untested — Gideon's emblem
applying "again later", Teferi's Protection's "Auras attached to players", Lich's Mirror's
2HG teammate draw. Untested model behavior now tested: 704.5q with 704.5r, Lich's Mirror and
objects the same check moved, 2HG life for state triggers, nameless legendaries, put into a
graveyard vs exiled, teammates vs opponents, enchant opponent, enchant creature you control.

Mutation testing by the review: 95 mutants of `src/` (2 equivalent); the final suite catches
all 93 others; the implementer's tests caught 68 of the 95 (the 25 non-equivalent survivors:
16 in code that existed, 9 in the code the fixes added).

## What nversion-settle-2 (the comparison harness) needs

1. **An exporter from the engine's `Game` to `mtg_settle_ref::Input`** at the moment the
   engine's settle loop starts (each time a player would receive priority): players (life,
   poison, the drew-from-empty flag, teams, left/lost, speed, commander damage), every
   object with characteristics as the engine computed them but with P/T *before counters*
   (the reference adds `+1/+1`/`-1/-1` counters itself), counters, damage, deathtouch-damage
   flag, attachments, protections, timestamps; the stack (kind, source, controller, chapter
   / room flags); the triggered abilities already waiting, as `pending_triggers`.
2. **Translating static and triggered abilities** into the reference's kinds where they
   exist (legend-rule exemptions, can't lose, don't lose for 0 life, Lich's Mirror, Teysa,
   dies / put into a graveyard / leaves / sacrificed / loses the game / becomes unattached /
   chapter / final-chapter-triggers / state triggers, and simple "creatures get ±N/±N"
   anthems). Boards with abilities outside these kinds should either pass their triggers as
   `pending_triggers` or compare only the first check (a P/T change from a source leaving
   the battlefield isn't recomputed otherwise).
3. **Replaying decisions**: record the engine's choices (legend rule, trigger order per
   player — per team in 2HG; set `variant.shared_team_turns` for other shared-team-turns
   games — battle protector, sector, commander to the command zone, Role ties) and feed them
   as `answers` in the reference's decision order (README "Decisions"), or compare with
   `FirstListed` on boards where the engine also takes the first option. Lich's Mirror's
   graveyard-or-library choice for a creature dying in the same check isn't a decision
   point (the reference takes the graveyard): compare such boards only when the engine does
   the same.
4. **Comparing**: per check, the set of events (rule, object by owner+name or a stable card
   id since both sides create new ids on zone changes, destination zone, sacrificed or not,
   unattachments, counters removed, players lost/left); the waiting triggers after each
   check (source, controller, count); the final stack order (controller, source, label);
   the game outcome; who gets priority. The engine's object ids map through `new_id`.
5. **Boards**: scripted multiplayer boards for simultaneous triggers of several players
   (the referent-sweep-1 gap: 603.3b with APNAP, 101.4), the stress boards of this crate's
   tests recreated with real cards, plus states captured from random games
   (`mtg-sim --random-decks`) at every settle.
6. **Tooling note**: `mtg-tools cr-coverage` excluded only `crates/mtg-layers-ref` from its
   citation scan, so the `cr!` citations of this crate (and of `mtg-replace-ref` and
   `mtg-combat-ref`) counted as engine coverage. The review made the exclusion cover every
   `crates/*-ref` crate (`cr_citations` in `crates/mtg-tools/src/main.rs`, the principle its
   doc comment already stated). Ruling citations weren't affected (that scan reads only
   `crates/mtg-engine` and `crates/mtg-api/tests`).

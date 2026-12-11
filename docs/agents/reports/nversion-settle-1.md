# nversion-settle-1 — clean-room reference for state-based actions and putting triggered abilities on the stack

## What was built

`crates/mtg-settle-ref` (added to the workspace members; no dependency on `mtg-engine`; deps
`serde`, `serde_json`; dev-dependency `mtg-data` for `cr!`/`cr_example!`/`ruling!`). Written
from `data/comprehensive-rules.txt` (CR 2026-09-25: 704, 117.5, 603.2–603.4, 603.6c, 603.8,
603.10, 101.4, 104, 800.4, 810.8, 903.9–903.10, 301.5–301.6, 303.4, 303.7, 309.6, 310,
702.2, 702.12, 702.16, 702.26, 702.158, 702.179, 714), card rulings and Oracle text only.
The crate's `README.md` documents the model, the JSON format (complete example:
`tests/fixtures/example.json`), the decision points, coverage, and the 19 readings taken.

- `src/model.rs` — the input/output state (serde JSON): players (life, poison, drew from an
  empty library since the last check, team, left/lost, speed, commander damage, protections,
  planar controller), objects (types, supertypes, subtypes, colors, P/T before counters,
  counters, damage, deathtouch damage, indestructible, regeneration shields, attachments
  and enchant restrictions, protections, timestamps and world timestamps, max counters,
  dungeon marker, battle protector and combat status, sectors, start your engines!,
  commander identity, static and triggered abilities), the stack, waiting triggered
  abilities, input events, cleanup-step flag, variant flags (2HG with team totals,
  Commander, Archenemy, Planechase).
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
  order a decision; 800.4d drops).
- `src/settle.rs` — the 117.5 loop with the cleanup-step variant of 704.3; `check_once` for
  one check.
- `src/policy.rs` — decisions (legend rule, Role tie, protector, sector, commander, trigger
  order), `FirstListed` and `Scripted` policies, a validated and recorded `ask`.
- `src/bin/settle-ref.rs` — JSON in, JSON out.

## Tests (121)

`cargo test -p mtg-settle-ref`:

- `cr704_sbas.rs` (33): every 704.5 sub-rule the model has (a–aa, without the letters the CR
  skips), 704.3 (one event, repeat), 704.7 with regeneration, and the examples of 704.4
  (Maro), 704.7 (Lich's Mirror) and 704.8 (Young Wolf), cited with `cr_example!`.
- `cr603_117_loop.rs` (12): 603.3b APNAP with each player's order, 603.3b's second part
  (Historian's Boon on a final chapter ability), 117.5 ordering of checks and placements,
  603.3a, 603.4, 603.6c (owner leaving the game), 101.4/800.4j (no active player), 704.3
  cleanup, and the examples of 603.2c, 603.8, 603.10a, 800.4d.
- `multiplayer_and_variants.rs` (16): the four examples of 800.4a (Mind Control both ways,
  Act of Treason, Bribery both ways, Genesis Chamber), stack objects of a leaving player,
  104.4a, 104.2a, 104.2c, 704.6a–f, 810.8a.
- `rulings.rs` (57): 64 `ruling!` citations over 38 cards — Platinum Angel, Gideon of the
  Trials (emblem, simultaneous Gideon death, indestructible creature-Gideon, 2HG), Phyrexian
  Unlife, Lich, Nefarious Lich, Lich's Mirror (704.7, Platinum Angel, 2HG), Incite Rebellion,
  Bone Picker, Sengir, Blood Tyrant, Blood Artist, Zulaport Cutthroat, Grave Pact (incl. 2HG
  and the chain reaction), Butcher of Malakir, Teysa Karlov (seven rulings), Mayhem Devil,
  Mirror Gallery, Brothers Yamazaki, Sakashima of a Thousand Faces, Mirror Box, Cadric,
  Night of Souls' Betrayal, Crovax, Elesh Norn, Kaervek, In Bolas's Clutches, Inalla,
  Primevals' Glorious Rebirth, Dual Nature, The Eldest Reborn, Witch's Mark, Invasion of
  Azgol, Teferi's Protection, Lynde, Grafted Wargear, Mystic Decree, Space Beleren, Glimpse
  of Tomorrow; plus Kokusho and Lich's Mastery from Oracle text (no ruling on the point).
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
attacked, following 704.5y over 310.11's wording; (6) sector choices within each group in
APNAP order (the CR is silent; the ruling says "in turn order"); (7) ties at the newest Role
timestamp are a choice (Witch's Mark ruling, CR silent); (8) in 2HG a player's "don't lose for
0 or less life" doesn't save the team when the teammate loses; (10) 800.4a's steps for
several leaving players at once; (11) APNAP from the next player when the active player has
left; (14) Teysa's additional triggers counted from the look-back state and not applied to
sacrifice triggers.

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
   player, battle protector, sector, commander to the command zone, Role ties) and feed them
   as `answers` in the reference's decision order (README "Decisions"), or compare with
   `FirstListed` on boards where the engine also takes the first option.
4. **Comparing**: per check, the set of events (rule, object by owner+name or a stable card
   id since both sides create new ids on zone changes, destination zone, sacrificed or not,
   unattachments, counters removed, players lost/left); the waiting triggers after each
   check (source, controller, count); the final stack order (controller, source, label);
   the game outcome; who gets priority. The engine's object ids map through `new_id`.
5. **Boards**: scripted multiplayer boards for simultaneous triggers of several players
   (the referent-sweep-1 gap: 603.3b with APNAP, 101.4), the stress boards of this crate's
   tests recreated with real cards, plus states captured from random games
   (`mtg-sim --random-decks`) at every settle.
6. **Tooling note**: `mtg-tools cr-coverage` excludes `crates/mtg-layers-ref` from its
   citation scan by path; the `cr!` citations in `crates/mtg-settle-ref` (and
   `crates/mtg-replace-ref`) are still counted. Ruling citations aren't (that scan reads only
   `crates/mtg-engine` and `crates/mtg-api/tests`). Excluding every `*-ref` crate is a
   one-line change in `cr_citations` that this item didn't make (the item's only shared edit
   was the workspace member list).

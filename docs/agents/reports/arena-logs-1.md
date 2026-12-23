# arena-logs-1: MTG Arena game logs as a source of truth

Work item `arena-logs-1` (brief: `docs/agents/items/arena-logs-1.md`). Step 1 (finding sources) and
step 2 (feasibility) were mostly done by the item's coordinator; this report adds the measured
facts per log, the prototype (`mtg-tools arena-replay`), its results on every log found, and a
plan for a corpus run. No raw log is in the repository: the logs live in the git-ignored cache
`data/cache/arena-logs/<owner>__<repo>/` (their commits in `SOURCES.commits.tsv` there). Nothing
in this report, the tool's output or the tests names a player, a screen name or an account id;
match ids appear only as an index ("match 2 game 1").

**Bottom line.** The prototype checks 230 turn-start boards, 637 more boards within turns and
68 combat damage steps from 44 recorded games against our engine: **no divergence is left that
is our engine's**. Every divergence the tool reported while it was being built (11 kinds, below)
was a limitation of the prototype or of the record, and each led to a general fix in the tool.
A mutation check (the tool deliberately leaving +1/+1 counters off) makes 70 of 230 turn-start
checks, 188 of 637 in-turn checks and 13 of 68 combat checks diverge, so the comparisons do
bite. What limits the method is mapping and missing state, not the engine: 9 to 39% of the card
ids in a complete game (2024–2026 records) don't map to a card offline (more in older or newer
logs), and
records cut down (sanitized fixtures) or with missing messages can't be checked, or only
partly.

## Sources (coordinator)

Searched on 2026-12-10 with GitHub code search (`GREMessageType_GameStateMessage`, `GameStateType_Full`,
`greToClientEvent`, `ClientMessageType_PerformActionResp`, `GREMessageType_MulliganReq` by file extension) and
repository search. Public Arena logs exist only as test fixtures of tracker/parser projects and as 17lands replay
exports; no research dataset of raw Arena logs was found. Every raw file used is kept out of the repository in the
git-ignored `data/cache/arena-logs/<owner>__<repo>/` (source commits in `SOURCES.commits.tsv` there): several have
no licence or a copyleft one, and the logs carry player names and account ids (personal data), so none is committed.
Only derived findings (counts, card names, divergences) are.

| Source | Licence / terms | What it records | Size | Stored |
|---|---|---|---|---|
| MTGArenaLogReader (owner left out, see below) `src/test/resources/logs/multigame.log`, `*-cat-room.log` (named after a player), `fixtures/validation/focused/*.log` | **No licence** (all rights reserved by default) | Real Player.log, 2026-07 client format, user id anonymised (`TEST-USER-ID`) but opponents' names present; GRE→client state stream (Full + Diff GameStateMessages, annotations) **and the logging player's ClientToGRE decisions** (PerformActionResp, DeclareAttackersResp, SelectTargetsResp, SelectNResp, ...) | 16 MB / 6 Constructed Bo3 games; 1 game; 8 focused one-interaction excerpts | cache only (read locally) |
| manabot-community/manabot `tests/fixtures/arena_logs/client.log`, `pro_games/arena_logs/*-g5.log` (named after its players; + `cards.json`, `managym/arena_ids.json` id maps) | MIT | client.log: 2 games, state stream only; `*-g5.log`: 26 full-state snapshots of a broadcast pro game (reconstructed) | 0.6 MB, 0.1 MB | cache (MIT would allow committing, but personal data) |
| sensei-top/sensei-top `tests/fixtures/*_session.log` | AGPL-3.0 | Short real sessions (match, mulligan, combat, undo, intermission, sideboard) | 0.6 MB largest; 5 short games | cache only |
| deckmaster (owner left out, see below) `replayer/test_log.txt`, `review_log.txt` | MIT | 2018–19 client format (output_log.txt era), state stream + client UI messages | 3.8 MB | cache |
| snowfoxbuilds/SilverquiLLM-bench `data/replays/golden/*.json`, `sample_replay.json`, `card_id_map.json` | MIT (the repository); the underlying 17lands data's own terms unverified (host blocked) | **17lands replay exports**: one game per file, the GRE message stream as JSON (`events[]`), Foundations (FDN) Limited, 2024-11; grpId→name map for FDN/SPG built from Scryfall | 7 games (+1 sample), up to 1.5 MB each | cache |
| L0nE-F0x/Filthy-Net-Deck `bo1_win_full.log` | MIT | Short Bo1 excerpt | 4 KB | cache |
| riffletcg/riffle `core/contracts/imports/arena/sample.log` | AGPL-3.0 | Excerpt | 16 KB | cache |
| scry-2 (owner left out, see below) `test/fixtures/mtga_logs/*.log` | MIT | One message per file (tap, draw, phase, connect, game complete) | ≤40 KB each | cache |
| Leads not downloaded: Mythic-Edge (owner left out, see below; Apache-2.0, small slices, some synthetic), davidertl/MTG-Companion (Apache-2.0, synthetic), HearthSim/LotusTracker `tests/res/game/GameStateDiff*.txt` (LGPL-3.0, 2019 diffs), manasight/manasight-parser (Apache-2.0, tiny), uberkie/mtga_ass (no licence), M0DIAN/MTGAPlayer (jsonl fixtures, licence unchecked), ebursztein/alkemyst (Rust ingestion tests), kazooki117/mtg-data-analysis `sample.htm` | as listed | excerpts | small | — |

Four repositories are named here without their owners (GitHub account names): each owner's handle is, or holds, a
player or screen name in that repository's own fixtures (the owners logged their own games), and no player
name goes into this repository. The cache's `SOURCES.commits.tsv` has their full names and commits.

**17lands.** The largest corpus: 17lands' client (MIT, `mtga-log-client`) uploads users' Player.log data, and
17lands serves (a) public aggregate datasets (draft, game and "replay" CSVs: per-game/per-turn summaries — cards
drawn, cast, attacked; not GRE states) and (b) per-game GRE replay histories behind the web UI
(`/data/history`), the format of the SilverquiLLM goldens. Both are on **www.17lands.com, which this environment's
network policy refuses** (proxy: "this session's network settings don't allow this host"), so neither the datasets
nor their licence/terms page could be read. The CSV datasets are commonly cited as CC BY 4.0, unverified here; the
per-game histories are not a published dataset (the SilverquiLLM downloader scrapes them with a browser user
agent), so their reuse needs 17lands' permission. The aggregate CSVs cannot drive a state replay.

**Other blocked hosts** (refused by the proxy, not worked around): `huggingface.co`, `zenodo.org` (dataset hosts
searched for Arena game datasets), `api.scryfall.com`, `data.scryfall.io` (Scryfall's per-printing bulk data, which
carries `arena_id` for every printing and would give a complete grpId→card map; our `data/oracle_cards.jsonl.gz`
holds one printing per card, 11,681 with an `arena_id`).

**Arena's own sources.** Wizards publishes no logs; the client writes `Player.log` (with "Detailed Logs" enabled)
under `%APPDATA%/../LocalLow/Wizards Of The Coast/MTGA/`. The user's own logs, volunteered, are the cleanest corpus:
complete, current format, their own data.

### Per-log facts (measured)

"Games" counts the games the tool found (a full state or a new match id/game number starts
one). "Messages" counts GRE state messages plus the logging player's client-to-GRE messages.
"Card ids mapped" is over the distinct `grpId`s of card and token objects seen, with the FDN maps
of the SilverquiLLM-bench bundle given as `--grp-map` (the other logs' counts change little
without them).

| Source (cache dir) | License | What it records | Games | Format / date | Store raw data in the repo? |
|---|---|---|---|---|---|
| `<owner>__MTGArenaLogReader` `multigame.log` (16 MB) | none (all rights reserved) | A real client log, detailed logging on, anonymized user id: every GRE message to one seat (full + diff states, all annotations, persistent annotations), the logging player's own client messages (`PerformActionResp` 134, `DeclareAttackersResp` 37, `SelectNResp` 19, `SelectTargetsResp` 18, `MulliganResp` 9, ...) | 6 (two Constructed Bo3 matches; the logging player is seat 2 in the first, seat 1 in the second) | 2026-07 client; 2,884 state messages, 4 gaps in state ids | No (no license) |
| same, `*-cat-room.log` | none | Same kind, one game | 1 (11 turns) | 2026 client; 304 states | No |
| same, 8 focused logs (`bounce`, `copy`, `counter`, `etb-trigger`, `exile-on-counter`, `sacrifice`, `saga-chapter`, `simultaneous-triggers`) | none | Hand-made fixtures: 1–2 state messages each, invented match ids and names | 8 (no turn played in them) | — | No |
| manabot-community__manabot `client.log` | MIT | Says "Sanitized Arena client capture. Only GRE board and outcome fields are retained": no colors, abilities, supertypes, few annotations | 2 (13 and 23 turns) | 2026-11 client; 939 states; card ids 0/68 mapped (a set newer than our data) | License allows; content not useful |
| same, the other log (`*-g5.log`, named after its players) | MIT | Says "synthetic offline projection": 26 full states reconstructed from a recorded pro game | 1 (synthetic) | — | License allows; not Arena output |
| sensei-top__sensei-top (7 `*_session.log`) | AGPL-3.0 | Real client log excerpts; most start mid-game or skip messages (missing state ids) | 12 (match_session 5, intermission 2, others 1) | 2026-08 client; 499 states | AGPL: only with the AGPL's terms; keep out |
| `<owner>__deckmaster` `test_log.txt` | MIT | A real client log of the 2018 protocol: no persistent annotations (each message repeats the annotations in force), abilities as `abilities` | 2 (1 and 13 turns) | 2018-04 client; 346 states; 5/18 card ids mapped | License allows |
| L0nE-F0x__Filthy-Net-Deck `bo1_win_full.log` | MIT | A fixture: one state message | 1 (none played) | 2026-07 | License allows; not useful |
| riffletcg__riffle `sample.log` | AGPL-3.0 | A made-up log ("Initialize engine version ... (synthetic)"): 11 state messages | 3 | — | Keep out; not useful |
| `<owner>__scry-2` (33 fixtures) | MIT | One message per file (deck, rank, draft, single GRE states) | — (not games; not run) | 2026-04 | License allows; not useful |
| snowfoxbuilds__SilverquiLLM-bench `golden/*.json` | MIT (the repo); the data are 17lands GRE replay exports | One game per file: `{"seat_id", "opponent_seat_id", "events": [GRE messages, a few client messages]}`; 17lands strips most transient annotations (no `DamageDealt`, `ZoneTransfer`, `AbilityInstanceCreated`, `ResolutionStart`) and puts a combat damage step's damage in the message after the one entering the step | 7 FDN Limited games (6–30 turns), plus `sample_replay.json` marked `"_synthetic": true` | 2024-11; 3,709 states | 17lands' terms apply to the data, not only the repo's MIT; keep out until checked |
| same, `card_id_map.json`, `token_id_map.json` | MIT (built by that repo from Scryfall and the corpus) | grpId → card name for FDN and SPG (592 entries, 10 marked synthetic and skipped), token and Arena-only ids | — | — | Derived mapping; could be stored if wanted |

## Feasibility

What a log determines and what it doesn't (counts from `multigame.log` unless said):

- **One player's view.** State messages are addressed to the logging seat. The opponent's hand
  is a list of instance ids without card ids; both libraries are id lists (60 cards each at the
  start of every game here) whose cards are unknown until drawn or revealed. Of the opponent's
  60 cards, the instances seen with a card id per game were 3–34 (an instance is a card in one
  zone, so a card seen in two zones counts twice).
- **Decisions.** Only the logging player's are logged (the client messages above). The
  opponent's show only through their results: a declared attack (`attackState`), a block
  (`blockInfo`), a spell on the stack, the damage it dealt.
- **Randomness.** Shuffles are annotated (`Shuffle`, 0–2 per game) without the order; the die
  roll for the starting player is logged.
- **Arena's shortcuts.** Auto-passing and auto-tapping show up as state changes without a client
  message; a player's "stops" decide which steps the client sees at all.
- **Missing messages.** 4 of the 2,884 state messages of `multigame.log` follow a state that
  isn't in the log (`prevGameStateId` names a state never received); 5 of the 7 sensei-top logs
  start mid-game or have gaps. A diff after a gap may have lost deletions and annotation changes.
- **Card ids.** `grpId` is Arena's id of a printing. Offline, the only mapping is Scryfall's
  `arena_id` in the Oracle bulk file (one printing per card; 11,681 cards have one). The tool
  adds: other printings with the same title id (Arena's `name` field, a localized-title id) as a
  mapped one, basic lands by their types, a double-faced card's back face by its other face's id
  (`othersideGrpId`), predefined tokens (CR 111.10) by their subtype, and tokens without
  abilities from Arena's characteristics. With that, per game: `multigame.log` 70–91% of the
  card ids map, `*-cat-room.log` 78%, the FDN games 61–85% (84–97% with the bundle's map), the
  2018 log 28–29%, the 2026-11 sanitized log 0% (a set newer than our data). Scryfall's
  per-printing data (which has every printing's `arena_id`) would map nearly all of them, but its
  hosts are blocked here.

So a replay from turn 1 isn't determined by a log, as the coordinator found: hidden libraries
and hands, unlogged shuffles and opponent choices. What is determined is each **state** Arena
sends (as the logging player sees it: the battlefield, graveyards, exile, life totals,
counters, attachments, combat) and what happened between two states (annotations). The
prototype therefore checks **segments anchored on Arena's own states**: rebuild Arena's state in
our engine, compute or run one step, compare with Arena's next state.

## Prototype

```sh
cargo run --release -p mtg-tools -- arena-replay <Player.log or replay .json>... \
    [--grp-map FILE]... [--every-state] [--verbose]
```

Code: `crates/mtg-tools/src/arena/` (`log.rs` reading, `state.rs` accumulation, `cards.rs` ids,
`build.rs` our state from Arena's, `checks.rs` the checks, `mod.rs` the command; tests with a
small synthetic log in `tests.rs`). Two small additions elsewhere: `ScryfallCard::arena_id`
(mtg-data) and `TestGame::place_def` (places a card definition directly). 44 games run in about
2.6 seconds (release build; each record is read twice, see the review below).

**Reading.** A client log in any of the layouts seen (JSON on the header line or the next lines,
one line or pretty-printed, 2018 to 2026 headers): from every line that starts a JSON value, or
a header line naming a GRE message, one balanced JSON value is read; GRE events and client
messages are kept. A 17lands replay export (`{"events": [...]}`) is recognized by its shape.
`--grp-map` takes a TSV (`grpId<TAB>name`) or the bundle's JSON maps.

**Accumulating.** A full state replaces the state; a diff replaces objects, zones and players by
id, adds persistent annotations and applies `diffDeletedInstanceIds` and
`diffDeletedPersistentAnnotationIds`; a new match id or game number starts a new game. In a 2018
log (no persistent annotations), the characteristics-changing annotations of the last message
stand for the persistent ones. A state after a missing message is not checked until the next
full state.

**Building our state.** Seat 1 and 2 become our players 0 and 1: life totals, library and hand
sizes (fillers), graveyard and exile contents, the active player and step. Each permanent is
placed with its controller, owner, tapped status, damage, summoning sickness, +1/+1 and loyalty
counters, a counter of another kind when the card's text names exactly one kind of counter
(Arena's numbers for counter kinds aren't known), attachments (`Attachment` annotations), class
level (`ClassLevel`) and face (back face by `othersideGrpId`). A permanent is **real** when its
card is mapped, in our data, a paper card, fully compiled, of a layout whose state a placed card
captures (not rooms, flip cards, levelers, cases, mutate, prototype), has no choice made as it
entered, and isn't affected by an effect we don't have; otherwise it is a **proxy**: an object
with Arena's current types, subtypes, supertypes, colors and P/T and no abilities, there so that
"for each creature you control" counts right, never compared. Token copies of cards and tokens
built from Arena's characteristics are real but not compared themselves (a copy's exceptions,
CR 707.9, aren't in the log).

**Effects we don't have.** Arena lists every continuous effect as a persistent annotation naming
its source and the objects it applies to. An effect whose source isn't a real permanent, or that
a resolving spell or ability created (the annotation names the ability, `sourceAbilityGRPID`, or
its `LayeredEffectCreated` came from an ability or an object on the stack — checked on the full
logs, game by game: of 36 effects whose creation was logged, the 19 created by a resolving spell
or ability named it and the 17 created by a permanent on the battlefield didn't), is one our
game doesn't have: a P/T-only effect makes the objects it applies to uncertain (not compared, and
not usable in combat), any other turns them into proxies, until nothing changes.

**Checks.**

- **static** — at the first state of each turn (no until-end-of-turn effect can be live):
  power/toughness of creatures, card types, supertypes, subtypes and colors of every real
  permanent, ours after our layers vs Arena's.
- **static+** (`--every-state`) — the same at every later state with a new board, an empty
  stack and nobody attacking or blocking.
- **combat** — at each message entering a combat damage step: our battlefield and combat
  (attackers and what they attack, blockers and what they block, first-strike state) are built
  from the state before it; our step runs (players pass); damage assignment among several
  blockers or with trample is Arena's (from `DamageDealt` annotations, or, in 17lands exports,
  from the damage each blocker has marked); life gained and lost earlier in the turn is seeded
  from Arena's life totals; then life totals, damage marked on each real creature, which real
  permanents left the battlefield (after state-based actions) and the triggered abilities put on
  the stack (by source) are compared with Arena's state at the end of the step's window (until a
  player acts, something resolves or the step ends). Skipped unless every attacker and blocker is
  real with certain P/T and every nonland permanent is real.

## Results

All 44 games, with the FDN maps given (`--grp-map card_id_map.json --grp-map
token_id_map.json --every-state`):

| Record | Games | Static: run / passed (values) | Static+: run / passed (values) | Combat: run / passed (values) | Main skip reasons |
|---|---|---|---|---|---|
| `multigame.log` | 6 | 75 / 75 (706) | 251 / 251 (2,546) | 21 / 21 (147) | static: 15 after missing messages; combat: 10 unmapped nonland permanent, 9 after missing messages, 6 rooms |
| `*-cat-room.log` | 1 | 10 / 10 (89) | 40 / 40 (426) | 4 / 4 (33) | 1 unmapped combatant |
| MTGArenaLogReader focused logs | 8 | 0 | 0 | 0 | no turn played |
| manabot `client.log` | 2 | 0 | 0 | 0 | sanitized (36 turn starts, 15 combats) |
| manabot `*-g5.log` | 1 | 0 | 0 | 0 | synthetic (12 turn starts) |
| sensei-top (7 logs) | 12 | 7 / 7 (20) | 24 / 24 (74) | 0 | 19 turn starts and 3 combats after missing messages |
| deckmaster `test_log.txt` (2018) | 2 | 12 / 12 (77) | 28 / 28 (192) | 0 | combat: 7 unmapped, 3 pumped combatants |
| L0nE-F0x, riffle | 4 | 0 | 0 | 0 | one state; synthetic |
| SilverquiLLM-bench FDN (17lands) | 7 | 126 / 126 (1,702) | 294 / 294 (4,389) | 43 / 43 (367) | combat: 13 with a nonland permanent changed by an effect we don't have (an Infernal Vessel returned as a Demon by its own trigger), 7 unmapped combatants, 7 pumped combatants |
| **Total** | **44** | **230 / 230 (2,594)** | **637 / 637 (7,627)** | **68 / 68 (547)** | |

The 68 combat checks involved: blocks 18 (2 with several blockers), creatures leaving the
battlefield 17, triggered abilities 22, lifelink 18, deathtouch 27 (no first strike, double
strike or trample among them). Without the bundle's map the FDN games give 124 static and 15
combat checks instead of 126 and 43.

**Mutation check.** With the tool changed to leave +1/+1 counters off (not committed), the same
logs give 70 diverging static checks of 230, 188 of 637 static+ and 13 of 68 combat checks: the
comparisons catch a wrong P/T at once (re-measured by the review; the first draft's 212 and 587
were from an earlier build).

### Divergences found, and their classification

Every divergence the tool reported during development, all of class (3), prototype limitation
or record limitation, each fixed in the tool as a general rule (none by card name):

| # | Where | What diverged | Why | Class / fix |
|---|---|---|---|---|
| 1 | `multigame.log` combat, 7 steps | Arena put Tinybones, the Pickpocket's trigger on the stack, we didn't | Arena creates the ability instance and removes it when it has no legal target (the opponent's graveyard had only a sorcery); CR 603.3d: "If a choice is required when the triggered ability goes on the stack but no legal choices can be made for it, ... the ability is simply removed from the stack." Both agree. | (3): compare the abilities still on the stack at the window's end |
| 2 | `*-cat-room.log` static | Inquisitive Glimmer: Arena's subtypes include Reflection | A token copy made with an exception (CR 707.9); the log has the token's card id only | (3): token copies aren't compared |
| 3 | manabot `client.log` static | Heartwood token: Arena colorless, ours red and green | The record is sanitized (no object anywhere has colors); CR 111.10x: "A Heartwood token is a red and green Heartwood artifact token" — ours is right | (3): records without abilities or colors aren't checked |
| 4 | deckmaster 2018 static, 6 turns | Skymarcher Aspirant, Duskborne Skymarcher 1 larger in Arena | An unmapped enchantment (Arena card 66653; the review found it isn't a creature lord) gives them +1/+1; the 2018 protocol has no persistent annotations, so its effect wasn't seen | (3): older logs' per-message annotations stand for persistent ones |
| 5 | sensei-top `intermission_session.log` combat | Arena dealt 1 more damage | Momo, Friendly Flier had +1/+1 until end of turn from its own trigger: an effect from a real permanent that a resolving ability made | (3): effects named by `sourceAbilityGRPID` or created by an ability are ours to lack |
| 6 | FDN `fdn_dormant_events` combat, 4 steps | Arena dealt 1–2 more damage | Dauntless Veteran's attack trigger (+1/+1 until end of turn), same as 5; 17lands drops `LayeredEffectCreated` | (3): as 5 |
| 7 | FDN, all combats | Arena "dealt no damage, nobody died" | 17lands exports deal the damage in the message after the one entering the step and strip `DamageDealt`/`ZoneTransfer` | (3): compare with the state at the end of the step's window, damage as marked |
| 8 | FDN `fdn_consuming_aberration_mill` combat, 3 steps | Arena put Nine-Lives Familiar's dies trigger on the stack, we didn't | Its revival counters weren't placed (unknown Arena counter kind), so its "if it had a revival counter on it" was false | (3): a counter of the one kind the card names |
| 9 | FDN `fdn_equipment_funding` combat | Cat Collector triggered for us, not for Arena | "Whenever you gain life for the first time during each of your turns": the player had gained life earlier that turn, which our rebuilt game didn't know | (3): life gained and lost this turn seeded from Arena's life totals |
| 10 | FDN `fdn_equipment_funding` combat | Felidar Savior's 3 damage split 1/2 by Arena, 2/1 by us | A blocked creature's damage is divided "as its controller chooses" (CR 510.1c); the export has no damage annotations | (3): the division taken from the damage each blocker has marked |
| 11 | sensei-top `combat_session.log` static+ | Slickshot Show-Off +2/+0 in Arena | Its until-end-of-turn pump came in messages missing from the log (10 state ids missing) | (3): states after missing messages aren't checked |

No divergence was classified as (1) our engine's bug or (2) Arena's own deviation. Arena's
rebalanced and digital-only cards (`is_paper()` false) are never placed as real, so they can't
diverge; none appeared on a battlefield here.

## Engine bugs fixed

None: no divergence was ours. No interpretation entry was added (the tool's choices are
documented in its code and above; none is a reading of the rules our engine makes).

## Review (2026-12-11)

**Re-run.** Release build, the same 44 records, both bundle maps, `--every-state`: 44 games,
10,283 messages, 8,741 states; static 230/230 (2,594 permanents compared), static+ 637/637
(7,627), combat 68/68 (547 quantities: life totals, damage marked per creature, the set of
permanents that left, the triggers), as reported. Without the maps the FDN games give 124
static and 15 combat checks, as reported. 17 of the 44 games have a check run (the others are
fixtures, sanitized, synthetic or missing messages).

**What isn't compared.** The 230 turn-start checks saw 2,864 permanents (counted at each
check): 2,594 compared (9 of them without P/T: Vampires pumped by an unmapped enchantment in the
2018 log, 8 times, and a Goblin Boarders pumped by a Heraldic Banner whose color choice isn't in
the record), 39 tokens not compared (built
from Arena's characteristics, or copies of cards, CR 707.9) and 231 proxies (182 unmapped, 19
an Infernal Vessel made a Demon by its own resolved trigger, 18 a choice made as it entered:
Heraldic Banner, Secluded Courtyard, 12 Rooms). The tool now prints these counts per game; it
reported the 9 and the 39 as plain "real" before.

**Do the skip rules hide divergences?** The review relaxed three conservative rules at once
(token copies compared, states after missing messages checked, nonland proxies allowed in
combat checks): 248 static checks ran (2 diverged), 710 static+ (16 diverged), 107 combat (0
diverged). All 18 divergences are the classified limitations #2 (the Reflection token copy,
15) and #11 (Slickshot Show-Off pumped in missing messages, 3); the 39 extra combat checks pass.
A temporary trace of every combat check printed both sides' triggers, deaths and life totals:
they agree in every check (Tinybones, the Pickpocket, Fynn, the Fangbearer, The Serpent
Society, Unstoppable Slasher, Nine-Lives Familiar, Infernal Vessel, Vengeful Bloodwitch, Ajani's
Pridemate, Vanguard Seraph, Goldvein Pick, Cat Collector).

**The effect rule.** Whether an effect is one our rebuilt game has rests on Arena naming the
resolving ability that made it (`sourceAbilityGRPID`). Re-measured game by game (effect ids are
reused from game to game): of the 36 effects whose creation is logged, the 19 created by a
resolving spell or ability (gone from the state by the end of that message) all name one, and
the 17 created by a permanent on the battlefield none (the draft's 73 = 40 + 33 counted
otherwise; the split is the same). A test pins both sides: the same +1/+0 is left
out when it comes from an unreproduced source or a resolved ability, and compared (and
diverging) when it comes from a real permanent's static ability.

**The 11 divergences, re-checked against the records, the CR and every ruling of the cards
involved: all are tool or record limitations; none is our engine's.**

1. Tinybones, the Pickpocket: CR 603.3d, "If a choice is required when the triggered ability
   goes on the stack but no legal choices can be made for it, ... the ability is simply
   removed from the stack." Arena creates and removes the trigger when the graveyard has no
   nonland permanent card; when it has one (turn 8 of one game), Arena's stack and ours both
   hold it after the damage. Its one ruling ("You choose whether to cast the target nonland
   permanent card as Tinybones's triggered ability resolves.") is about resolution.
2. Inquisitive Glimmer: the record has a Token with Inquisitive Glimmer's card id and subtypes
   Fox Glimmer Reflection, made by Mirror Room ("create a token that's a copy of target
   creature you control, except it's a Reflection in addition to its other creature types";
   CR 707.9b, "Some copy effects modify a characteristic as part of the copying process.";
   ruling: "Except for the stated exception, the token created by Mirror Room's ability copies
   exactly what was printed on the original creature and nothing else"). A token's card id
   can't tell the exception.
3. Heartwood: CR 111.10x, "A Heartwood token is a red and green Heartwood artifact token": ours
   is right; the sanitized record has no colors at all.
4. The 2018 log: every state message repeats the effect annotations in force (the
   ModifiedPower/ModifiedToughness of an unmapped enchantment, Arena card 66653, on the two
   Vampires is in each message of turns 8 to 13), so the last message's stand for persistent
   ones.
5. Momo, Friendly Flier: Arena's +1/+1 names the resolving ability ("Whenever another creature
   you control with flying enters, Momo gets +1/+1 until end of turn"; CR 611.2a). Its one
   ruling is about its cost reduction.
6. Dauntless Veteran: its attack trigger's "+1/+1 until end of turn" names the resolving
   ability too (turns 8 and 10 of one game). No rulings.
7. 17lands exports: a damage step's life and damage change in the message after the one
   entering the step (life 12/16 entering it, 15/18 a message later).
8. Nine-Lives Familiar: its counters are counter type 201 in the record (8, then 7, 6 and 5 as
   it returns), which the tool didn't know; "if it had a revival counter on it" was false for
   our game. No rulings.
9. Cat Collector: the player's life went 7, 8, 9 in the precombat main phase, so the combat
   lifelink wasn't the turn's first gain; its rulings: "Cat Collector's last ability triggers
   just once and creates just one Cat token for the first life-gaining event on each of your
   turns, no matter how much life you gain." and "If you gain life during your turn before
   Cat Collector is on the battlefield, its last ability won't trigger that turn even if you
   gain life again later in the turn."
10. Felidar Savior: CR 510.1c, "If two or more creatures are blocking it, it assigns its combat
    damage to those creatures divided as its controller chooses among them.": a player's
    choice, which the record shows only as the damage each blocker has. Its one ruling is about
    its enters trigger's targets.
11. Slickshot Show-Off: 3/2 at turn 8 with no annotation for its pump in the record (10 state ids
    missing; "Whenever you cast a noncreature spell, this creature gets +2/+0 until end of
    turn"). Its rulings are about plot.

**Problems found and fixed.**

- Untrusted input. `--grp-map` as the last argument panicked (an index past the arguments) and
  an unknown option was read as a file; the per-turn life tally and the damage plan overflowed
  on extreme values (a panic with overflow checks, as in `cargo test`); a record's numbers went
  into our engine unclamped (now clamped to 1,000,000); a zone of 300,000 ids took over two
  minutes per check (each object placed recomputes the game; a placed zone over 1,000 objects
  is now a skip, Arena's limbo excepted); 200,000 lines opening JSON that never closes took 24 s
  (each scanned to the end of the file; the scan now stops past serde_json's nesting limit and
  at a line break inside a string); a panicking check would end the run (now reported as a
  divergence); a self-attachment was placed. Fifteen malformed records (empty, garbage, wrong
  types, missing fields, 17lands-shaped junk, huge integers and floats, life swinging by more
  than an i64 holds, deep nesting, huge zones, unbalanced lines, attachment cycles, a creature
  attacking and blocking itself, a combat at extreme numbers) now run in under a second each,
  without a panic, in both a release and an overflow-checked build.
- Memory. Every message's state was a deep copy of every object (867 MB peak for the 16 MB
  `multigame.log`), and every record was held at once, so a corpus run on the full-session logs
  this plan proposes would have run a 15 GB machine out of memory. Object records and
  persistent annotations are now shared between states, games are replayed one at a time and
  records read one at a time (two passes: title ids, then the checks): 388 MB peak for all 44
  games, results unchanged.
- The "choice made as it entered" test matched any text with "as " (inside "has " too, or
  "as a sorcery"), " enters" and "choose": of the permanent cards in our Scryfall data, 117
  would have been proxies for nothing (Inferno Titan's "divided as you choose"), while 75 that
  make a lasting choice as they enter or enter as a copy (mostly clones: Phyrexian Metamorph,
  Mercurial Pretender) would have been placed as themselves (a false divergence to come). It
  now looks for a sentence "As ... enters ..." with a choice, or entering as a copy. No change on
  these records.
- Report: the mutation check's denominators (212 and 587 were from an earlier build), the 13
  combat skips said to be crewed Vehicles (Infernal Vessels), the run time; and personal data:
  the first source's owner handle is also a player name in its fixtures, and two fixture file
  names name players. None of the three is in the repository any more (the tool prints a file
  name as it is given, so the cache's names show in its output).

Engine bugs: none (confirmed). Compiler fixes: none. Interpretation entries: none.

## Remaining gaps (prototype)

- Mapping: unmapped cards are proxies (9–39% of a complete game's card ids without
  per-printing data); nonbasic lands from other printings are the most common.
- Rooms (`Split` layout with doors), flip cards, levelers, cases, mutate and prototype
  permanents are proxies; so are permanents with a choice made as they entered (the choice
  isn't in a state message, though `ChoiceResult` annotations might give it).
- Creatures pumped by a resolved spell or ability are left out of combat checks; applying
  Arena's own P/T modification as an effect would bring most of them back.
- A crewed Vehicle or animated land (a type-changing effect from a resolved ability) turns into
  a proxy and blocks combat checks it's not part of when nonland.
- Turn history is seeded only with life gained and lost; other "this turn" conditions (spells
  cast, creatures died) aren't.
- Counter kinds other than +1/+1 (Arena's type 1) and loyalty (7) are guessed from card text;
  a table of Arena's counter type numbers (revival counters are 201) would replace the guess.
- A permanent made a proxy by a resolved effect (an Infernal Vessel returned as a Demon) blocks
  every combat check while it is on the battlefield (13 here).
- A record's parsed messages are held whole while it is replayed (about 24 times its size:
  388 MB for the 16 MB `multigame.log`); a log of several hundred megabytes needs a streaming
  reader.
- (C) spell and ability resolution against `ResolutionStart`/`ResolutionComplete` with targets
  from `TargetSpec` isn't implemented.

## Plan for a corpus run

**Corpus.** Either (a) players' own logs, volunteered: Arena writes `Player.log` (and keeps the
previous session as `Player-prev.log`) once detailed logging is enabled in the client's
settings; one session holds every game played since the client started, and the tool reads
several files at once; or (b) 17lands' per-game GRE streams, if their terms allow (its host is
blocked here, so this report doesn't say what its public datasets contain). Either way the
card-id mapping should come from Scryfall's per-printing bulk data (`default_cards`, which has
every printing's `arena_id`); it would be read as a `--grp-map` TSV built once, so the tool needs
no change for it.

**Size.** One game from a complete record gave 5–29 turn-start checks, 7–73 static+ checks and
1–11 combat checks here (about 32 board checks and 2.5 combat checks per game on average). To
see each card of a Limited set (~280 cards) in several combats takes a few hundred games per
set; a Standard snapshot about a thousand. 1,000 games is roughly 32,000 board checks and
2,500 combat checks (more once pumped creatures stop blocking combat checks); at the measured
speed (44 games in 2 s) the run takes under a minute per thousand games, so the cost is in
mapping and triage, not runtime.

**Engineering, in order** (estimates for one engineer):

1. Per-printing mapping file from Scryfall's bulk data, and a report of unmapped ids per set —
   0.5 day.
2. Pumped and animated permanents: apply Arena's P/T and type changes as effects, so combat
   checks keep them — 1–2 days.
3. Rooms, classes from annotations, levelers, choices as permanents entered (from `ChoiceResult`
   annotations) — 1 day.
4. (C) resolution checks: spells and abilities with Arena's targets, compared at
   `ResolutionComplete` — 3–5 days.
5. Triage tooling: group divergences by card and by kind across games, print a reproduction
   (the state and the step) as a `TestGame` snippet — 1 day.
6. Triage itself: a few hours per distinct divergence class; unknown count.

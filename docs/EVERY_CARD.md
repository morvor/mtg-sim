# Every-card fuzzing

`mtg-sim --every-card` plays games built around every fully supported card, with the
rules checks running, so that a crash, hang or rules violation involving any card is
found — and reports which cards were never cast and which of their abilities were never
used.

```sh
cargo run --release -p mtg-sim -- --every-card --threads 4                  # everything
cargo run --release -p mtg-sim -- --every-card --from 4000 --count 4000      # a chunk
cargo run --release -p mtg-sim -- --every-card --filter "goblin" --report r.tsv
cargo run --release -p mtg-sim -- --every-card --kind planechase             # by game kind
cargo run --release -p mtg-sim -- --every-card --list                        # the pool
cargo run --release -p mtg-sim -- --every-card --from 6437 --count 1 --game 0 --log  # replay
```

## How it works

- **The pool**: every playable paper card (one per name) whose every ability the
  compiler understood, sorted by name. Card N is the Nth card of the pool; the seeds of
  its games are derived from N, so every failure is printed with the one command that
  replays it (`--from N --count 1 --game G --log`). The pool grows as card support does,
  so indexes shift between versions: replay with the same build.
- **The games** (`--games-per-card K`, default 2; `--max-turns`, default 30): both
  players' decks hold eight copies of the card, 22–24 basic lands of its colors (snow
  basics and Wastes when it asks for them), cards that make its abilities matter (cards
  with the types and keywords its text names — Goblins for a Goblin lord, creatures with
  flying for "target creature with flying" — and cards that do what it cares about:
  discard for "whenever you discard", mill for graveyard abilities, energy, poison,
  lifegain, tokens, targeting spells for heroic, ...), and random cheap supported spells.
  The opening hand holds two copies and enough lands (a stacked start,
  `GameConfig::top_of_library`), and the first draws bring the lands up to its mana
  value (or the mana value of its most expensive activated ability, if greater).
  A few cards random cheap spells of their colors hardly ever make castable (Red Elemental
  Blast, Hex, Daybreak Coronet) get chosen ones instead, of any color (`HELPERS`), and a
  card that refers to the draft (Regicide) a drafted copy for each player (CR 905.2b).
  Cards that need more get the right game (`--kind`):
  - `commander`: a Commander game with the card as commander, or with a commander of its
    colors (a Background goes with a commander that can choose one);
  - `planechase`, `archenemy` (Supervillain Rumble), `vanguard`: the card on top of a
    legal supplementary deck (or as the vanguard);
  - `attractions`, `dungeon`: an Attraction deck or the dungeon card, with cards that
    open Attractions or venture into the dungeon (in any colors);
  - `conspiracy`: the card in the sideboard; ante cards play for ante; cards that learn or
    wish get Lessons and other cards in the sideboard.
- **The players** (`coverage.rs`, `FocusAgent`): random play, but when a player can use
  the card — cast or play it, activate its abilities (mana abilities too, which the
  engine doesn't list as priority actions), take a special action with it — they
  usually do, preferring what they haven't done yet; they build loyalty for a
  planeswalker's ultimate, don't use the card up from their hand (cycling, say) before
  casting it, pick optional costs, casting methods, numbers, scry and surveil splits,
  orders and card names at random, and answer a yes-or-no question asked over and over
  in a step one way, then the other, for longer and longer stretches (a loop can go on
  by "yes" or by "no"), and so a choice among options, one option after another (votes for
  grace bring back one Magister of Worth after another).
- **What's counted**, through the engine's events (`Game::observer`): spells cast and
  lands played, abilities activated (every activation, mana abilities included, is in the
  turn history), triggered abilities put on the stack, abilities that resolved, and
  triggered mana abilities that resolved without the stack (CR 605.4a). A card is
  *fully exercised* when it was cast or played (unless it's a supplementary-deck or
  conspiracy card) and each activated and triggered ability on any face — keyword
  abilities included — resolved at least once.
- **The checks** (`checks.rs`, every 4th priority decision unless `--check N` says
  otherwise, and on every event): no state-based action pending when a player gets
  priority (CR 117.5); every object in exactly the zone that lists it (CR 400.7);
  characteristics computable and up to date (a forced recompute on a copy must agree);
  damage marked only on creatures, battles, or permanents dealt damage this turn
  (CR 120.3); the stack empty and mana pools emptied as each step ends (CR 500.2, 500.5;
  mana an effect keeps is fine); no damage left as a turn begins (CR 514.2); life totals
  and counters on players and permanents equal to what the life and counter events add
  up to (reversed illegal actions excepted, CR 734.1). Each check has unit tests showing
  it reports a violation.

## Latest full sweep

The final sweep (item verified-refresh-final, Dec 10), engine at d03c61d, pool of 32,675
cards, 3 threads, four chunks, nothing else running on the 4-core machine:

| Chunk | Cards | Games | Time | Cast or played | Abilities used | Fully exercised | Failed games |
|---|---:|---:|---:|---:|---:|---:|---:|
| `--from 0` | 8,500 | 17,000 | 44.9 min | 8,426 / 8,457 | 7,252 / 7,605 | 8,140 | 2 (slow) |
| `--from 8500` | 8,500 | 17,000 | 45.4 min | 8,414 / 8,436 | 7,471 / 7,858 | 8,118 | 0 |
| `--from 17000` | 8,500 | 17,000 | 44.7 min | 8,412 / 8,431 | 7,294 / 7,677 | 8,130 | 0 |
| `--from 25500` | 7,175 | 14,350 | 41.1 min | 7,082 / 7,101 | 6,406 / 6,710 | 6,884 | 0 |
| **All** | **32,675** | **65,350** | **176 min** | **32,334 / 32,425 (99.7%)** | **28,423 / 29,850 (95.2%)** | **31,272 (95.7%)** | **2** |

Game kinds: 32,081 standard, 344 commander, 110 planechase, 69 archenemy, 30 vanguard,
22 attractions, 18 conspiracy, 1 dungeon. No panic, hang or rules-check violation. The two
failed games are Charismatic Conqueror's own (card 4509, both stopped as slow on turn 10):
the growing loop described below (register `growing-loops-run-to-the-limit`; loops are
post-finish work, decision D4).

Not used, by likely reason (all chunks): 958 triggered abilities never triggered, 339
activated abilities never activatable, 62 cards never legal to cast, 56 and 40 abilities on
another face never triggered or activatable, 27 activated abilities offered but never
activated, 18 cards with no mana cost, 7 lands "chosen, but never completed", 5 abilities
activated but never resolved, 2 + 2 spells offered or chosen but never cast, 1 trigger never
resolved.

**What it found: a land its own replacement puts onto the battlefield was never announced as
played.** The 7 lands "chosen, but never completed" were Heart of Yavimaya, Lotus Vale,
Scorched Ruins, Balduvian Trading Post, Kjeldoran Outpost, Lake of the Dead and Soldevi
Excavations ("If this land would enter, sacrifice ... instead. If you do, put this land onto
the battlefield."). The replays show them played and on the battlefield, but
`perform_land_play` announced a land play (`LandPlayed`, the CR 400.7i grants) only when the
land's own move went through, so "when you play a land" abilities (City of Traitors, Horn of
Greed, Fastbond) missed them and Deep Gnome Terramancer's "enter ... without being played"
saw them. Fixed (e536192, with the two reviews' e98d971 and 87fd708: the zone change has the
land-play cause, and the permanent is the one the card's own move made, even when Land
Equilibrium sacrifices it at once); registered provisional as
`land-play-replaced-by-its-own-instead-is-played`; tests in
`tests/cr/r305_001_land_play_replaced.rs`. The first review found a second, older bug on the
same path: a land card exiled face down (Praetor's Grasp, hideaway, Kheru Mind-Eater) was
played still face down, so its own replacement effects didn't apply as it entered (Azorius
Guildgate entered untapped); CR 406.3a turns it face up first (15c4f4a,
`tests/cr/r406_003a_face_down_land_played.rs`). The 126 cards the fix touches (the "instead"
lands, every card that cares about a land being played, the cards that exile cards face down
for play) were re-swept at 87fd708 (`--names`, 252 games, 54 s): all 123 castable ones cast
or played, no failure. The seat-symmetry property then found a second bug (docs/PROPERTIES.md:
a choice of objects that must go together, such as Jötun Grunt's "two cards from a single
graveyard", answered without the relationship, was completed in the engine's seat-dependent
order; fixed in 749c39f and 1fe71c3). The final re-sweep, at 1fe71c3, covers those 126 cards
and the 463 more whose text has such a relationship ("from a single graveyard", "different
names", "total mana value", "that share a ..."): 589 cards, 1,178 games in 215 s, 583 of 584
castable cards cast or played, abilities used 699 / 732, no failure. Its results replace the
full sweep's in the tier file.

Tiers (of 32,111 cards), before → after (the tier file regenerated from this sweep and the
re-sweep, structure logs and every coverage report from 1fe71c3): verified 19,909 → 19,913 (62.0%); round-trip 8,871 →
8,867; compiled 3,296 → 3,296; unsupported 35 → 35. In: Heart of Yavimaya, Kjeldoran
Outpost, Lake of the Dead, Lotus Vale (the fix) and Vraan, Executioner Thane (its structure
is now exercised). Out: Terminal Criticism ("Destroy target creature or planeswalker that's
blue or red"): both its games had two mono-black decks, so it never had a target (replayed);
the fuzz-cast check moves both ways between sweeps, as before.

**Random-deck fuzz** (`--random-decks`, at 87fd708, the land-play fix): 10,002 games (3,334 each at
`--seed 11`, `12` and `13`, three processes, 31 min; 1.7–1.8 games a second a process;
average 27.1–27.4 turns; 23 draws), no panic, hang or rules-check violation. One slow game,
stopped at the 60-second limit on turn 41 (`mtg-sim --seed 13 --only 3090 --players 2
--random-decks --max-turns 100 --log`): three Horns of Gondor ("{3}, {T}: Create X 1/1 white
Human Soldier creature tokens, where X is the number of Humans you control"), activated once a
turn, double the Humans every turn (15, 30, 55, 110 … 1,738 tokens made on turn 41), a game
state that legitimately grows, like the Phoenix Fleet Airship game of finish-line-review-1's
10,202 games (docs/agents/reports/finish-line-review-1.md). Run again on the final code
(1fe71c3, after the seat-symmetry fix): 10,002 games (3,334 each at `--seed 21`, `22` and `23`,
28–32 min; average 26.9–27.2 turns; 33 draws), no panic, hang or rules-check violation, one
slow game stopped on turn 86 (`mtg-sim --seed 21 --only 998 --players 2 --random-decks
--max-turns 100 --log`): Ensnaring Bridge holds off the attacks while Scute Swarm ("Landfall
— ... If you control six or more lands, create a token that's a copy of Scute Swarm
instead") copies itself on every land, so the Swarms double with each land, another board
that legitimately grows. These are the first random-deck results this document records.

### The sweep at fb94ed0

At commit fb94ed0 (pool of 29,534 cards), 2 threads on a 4-CPU machine shared with
another build, in eight chunks of 4,000 cards (`--from N --count 4000`, the last one
1,534):

| | |
|---|---:|
| Cards | 29,534 |
| Games | 59,068 (2 per card) |
| Time | 196 min of chunk wall time (~5 games/s on 2 threads) |
| Panics, hangs | **0** |
| Rules violations | 2 games (the checker's own mistake, fixed; see below) |
| Stopped (slow) games | 3 (two Charismatic Conqueror games, one Earth Kingdom Protectors game; see below) |
| Cast or played (of 29,308 castable cards) | 29,211 (99.7%) |
| Activated and triggered abilities used | 25,470 / 26,890 (94.7%) |
| Cards fully exercised | 28,141 (95.3%) |

Game kinds: 29,007 standard, 301 commander, 99 planechase, 62 archenemy, 29 vanguard,
18 conspiracy, 17 attractions, 1 dungeon.

What it found:

- **Counters that remain on a moving object** (Skullbriar, the Walking Grave as a
  commander; Me, the Immortal cast from its graveyard): "counters put on and removed add
  up to 0". The engine was right (the counters aren't *put* on the new object, so no
  event says so); the counter check now carries the old object's counters over when
  `rule_statics::counters_remain::remain` says the engine did (unit test
  `counters_that_remain_on_a_moving_object_are_accounted_for` in `checks.rs`). Both
  games replay clean.
- **Charismatic Conquerors on both sides** ("whenever an artifact or creature an
  opponent controls enters untapped, they may tap that permanent; if they don't, you
  create a 1/1 Vampire"): each token triggers the other player's Conquerors, and here
  "no" continues the loop where the focus agent's old rule (say "yes" less often the
  more it has this step) assumed "yes" did. The focus agent now answers a question asked
  over and over in a step (same source name and prompt) at random six times, then one
  way 24 times, then the other way 96 times, and so on, so whichever answer ends the
  loop comes up (unit tests in `coverage.rs`). That fixed the Earth Kingdom Protectors
  game (which had Conquerors as synergy cards). The engine's handling is tested in
  `rulings/charismatic_conqueror.rs` (tap or token, the ruling that an already-tapped
  permanent gives a token, the two players' Conquerors triggering on each other's
  tokens).
- **Remaining: Charismatic Conqueror's own games** (card 4080, both games) still run
  past the 60 s watchdog. With two or more Conquerors on each side the loop can't be
  ended by any answer: only one of a player's triggers can tap the entering token, so
  the others each make a token for the other side, which triggers *their* Conquerors in
  turn. Tokens pile up (hundreds) and every action gets slower. Each trigger resolves
  correctly; what's open is how the game ends. CR 104.4b makes a loop of mandatory
  actions "with no way to stop" a draw but says loops containing an optional action
  aren't, and here the optional action (tapping) can't stop it (compare CR 733.6, "[A]
  unless [B]" loops continuing as though [A] were mandatory). The engine recognizes a
  loop only when the game state repeats (`game_end::check_mandatory_loop`), and here it
  never does (more tokens each time). Listed here so the two SLOW reports aren't chased
  again.
- **Found in review: tapping a permanent that had left the battlefield.** The old
  object keeps its zone as last known information, and `Game::tap`/`untap` checked only
  that zone, so "they may tap that permanent" on a creature already gone "tapped" it and
  the Conqueror made no token (its ruling: a permanent no longer on the battlefield
  can't be tapped, so you get a token). They now require the object to still be on the
  battlefield (`rulings/charismatic_conqueror.rs`).

### Not used, by likely reason

| Count | Reason | Typical cause |
|---:|---|---|
| 1,043 | triggered ability never triggered | Its condition needs a board the random decks seldom build. By trigger kind: enters 159 ("whenever a Gate you control enters", "if it was kicked", "if you control three or more artifacts"), cast 138 ("a spell that targets ~", multicolored, Adventure, kicked, mana value 6 or more), dies 108, beginning of a step 88 (Cases' solved abilities, "if you control an Ajani planeswalker", win-the-game upkeeps), "where" 71, attacks 54, batched 41, deals damage 34, ... |
| 342 | activated ability never activatable | Planeswalker ultimates, "Pay eight {E}", tapping five Vampires, sacrificing Foods or a creature of three named colors, specific targets (a Kavu, a face-down creature), graveyard abilities of cards that never got there (embalm, encore, scavenge), cycling lands always played as lands, abilities on the other face of a card that never transformed or flipped |
| 70 | never legal to cast | No legal targets (Aura Graft, Brace for Impact), or too expensive |
| 18 | no mana cost | Melded backs, cards cast only by other permission |
| 19 | activated ability offered, never activated | Activations that failed as their costs or targets were chosen |
| 9 | offered, never cast | Counterspells with nothing to counter; casts whose payment then failed |
| 11 | activated or triggered, never resolved | Countered, or every target gone |

Run with `--report FILE` for the full list (card, reason, ability text). The report also
has one `outcome` line per card (`outcome<TAB>index<TAB>card<TAB>cast | exempt: why |
not cast: why<TAB>failed game kinds`), clean cards included, which `mtg-tools verified`
reads for the fuzz checks of the card tiers (`docs/CARD_COVERAGE.md`). `--cards
verified|round-trip|compiled` limits the pool to cards at that tier.

Deck setup changes after this sweep (`every_card.rs`), from the commonest reasons
above: decks get enough lands for the card's most expensive activated ability, not just
its mana value (Abomination, Terrifying Titan's "Power-up — {5}{R/G}{R/G}", embalm and
encore costs; `coverage::activation_mana_value`); the cards for what its text cares
about ("whenever you cast a spell that targets ~" wants targeting spells) come before
cards for the types and keywords it names, which could crowd them out; and "dies" and
"is put into a graveyard from the battlefield" triggers get removal. Chunk 4,000–7,999
re-run with these changes and the merged newer engine (pool of 29,744): abilities used
94.8% → 95.0%, cards fully exercised 95.2% → 95.5%, and its only failures are the two
Charismatic Conqueror games described above.

### Sweep for the card tiers (Nov 20)

The sweep behind the Nov 20 refresh of `docs/verified-cards.tsv` (engine at cbf0113, pool
of 32,673 cards, 3 threads, four chunks):

| Chunk | Cards | Games | Time | Cast or played | Abilities used | Fully exercised | Failed games |
|---|---:|---:|---:|---:|---:|---:|---:|
| `--from 0` | 8,500 | 17,000 | 38.8 min | 8,426 / 8,457 | 7,257 / 7,605 | 8,146 | 2 (slow) |
| `--from 8500` | 8,500 | 17,000 | 36.1 min | 8,412 / 8,436 | 7,470 / 7,858 | 8,116 | 0 |
| `--from 17000` | 8,500 | 17,000 | 35.5 min | 8,413 / 8,431 | 7,293 / 7,677 | 8,128 | 0 |
| `--from 25500` | 7,173 | 14,346 | 30.8 min | 7,080 / 7,101 | 6,402 / 6,707 | 6,882 | 0 |
| **All** | **32,673** | **65,346** | **141 min** | **32,331 / 32,425 (99.7%)** | **28,422 / 29,847 (95.2%)** | **31,272 (95.7%)** | **2** |

Game kinds: 32,081 standard, 344 commander, 108 planechase, 69 archenemy, 30 vanguard,
22 attractions, 18 conspiracy, 1 dungeon. No panic, hang or rules violation; the two
failed games are Charismatic Conqueror's own (card 4509, both games stopped as slow:
the open loop described above; `mtg-sim --every-card --from 4509 --count 1 --game 0
--max-turns 30 --log`).

Tiers (of 32,111 cards), before → after the sweep and the regenerated tier file (with the
Hylda test below): verified 18,113 (56.4%) → 19,827 (61.7%); round-trip 10,457 → 8,901;
compiled 3,506 → 3,348; unsupported 35 → 35.

The 15 cards that dropped a tier:

- **Aang, at the Crossroads // Aang, Destined Savior and Archangel Avacyn // Avacyn, the
  Purifier** (round-trip → compiled): not a regression. The round-trip comparison stopped
  reading "at the beginning of the next upkeep" as "the next turn's upkeep" on Nov 10
  (register-sweep-1's review, `oracle/render/compare.rs`), after the previous tier file was
  made; neither card has been in `docs/roundtrip-passing.txt` since. Both wordings compile
  to one trigger (`BeginningOf { Upkeep, Any }`, the next upkeep step), which the renderer
  words "the next turn's upkeep"; the fix is a distinct trigger for "the next turn's
  upkeep" (CR 603.7b), as that review proposed.
- **Hylda of the Icy Crown** (verified → round-trip, structure): its tests made its
  trigger trigger but never resolved it, and a structure counts as exercised only when it
  resolves. `tests/cards/td_tap_causes.rs` now pays for it and resolves a mode; verified
  again. 15 structure log files is what a whole `cargo test --workspace` writes (as in the
  Nov 4 refresh); the previous tier file's 16 most likely included a log from a separate
  partial test run.
- **Twelve "never cast" cards** (verified → round-trip, fuzz-cast), each replayed
  (`--from N --count 1 --log`) with the board inspected at every main-phase priority. The
  decks and games differ from the last sweep's (the pool and the filler changed), and the
  replays show why none was castable: Aura Finesse (no Aura on the battlefield; the one
  Giant's Grasp entered face down by manifest dread), Chained to the Rocks (mono-white
  decks: no Mountain), Combust (no white or blue creature), Feast of Blood (at most one
  Vampire per player), Hex (at most five creatures at once), Humble the Brute and
  Radiant's Judgment (no creature with power 4 or more at sorcery speed), It That Betrays
  (at most 11 untapped lands: upkeep activations of Volrath's Laboratory and Animation
  Module tapped the rest), Karador, Ghost Chieftain (games over on turns 11 and 14, and no
  player ever had the lands for its cost after its reduction: 5 to 7 lands against {5}{W}{B}{G}
  less {1} for each creature card in their graveyard, 6 to 8), Lava Blister (only basic lands:
  it targets a nonbasic land). Hogaak, Arisen Necropolis was chosen many times, but each
  cast failed: the focus agent answers convoke's and delve's choices with a random number
  of creatures and cards, and Hogaak can't be paid with mana for the rest; the report's
  "offered but never chosen" doesn't tell those apart. **Inspired Ultimatum** hit an
  engine bug: in game 0 player 0 had Plains ×2, Island ×2, Mountain and two Prism tokens
  with Diamond Kaleidoscope ("Sacrifice a Prism: Add one mana of any color") from turn
  17, enough for {U}{U}{R}{R}{R}{W}{W}, but the payment planner uses a mana ability
  without {T} at most once per payment (`mana_abilities.rs`: one `ManaSource` per
  ability), so the cast wasn't legal. The same holds for Ashnod's Altar with two
  creatures paying {4}. An old bug, not a regression; open, with its repro and an approach,
  in `docs/agents/engine-gaps.md` ("a repeatable mana ability is planned at most once per
  payment").

The fuzz-cast check moves both ways between sweeps: 32 of the 75 cards this sweep never cast
were cast in the Nov 5 sweep, and 35 cards that sweep never cast were cast now, of the same
kinds (spells that need a particular board, such as Aura Graft, Break Open and Wild Ricochet).
The review replayed Chained to the Rocks, Combust, Lava Blister and Karador (both games each),
Hogaak and Inspired Ultimatum: the verdicts above hold (Karador's reason corrected).

### Sweep for the card tiers (Oct 21)

The sweep behind `docs/verified-cards.tsv` (pool of 30,222 cards, 60,444 games, 3 threads,
three chunks of about 46 minutes): 99.7% of the castable cards cast or played, 95.4% of
the activated and triggered abilities used, 95.9% of the cards fully exercised. Its four
failed games keep their cards from being verified (`fuzz-clean`): Charismatic Conqueror's
two slow games (the open loop described above), one slow Shahrazad game (subgames
inside subgames), and one Maelstrom Nexus game with a zone-consistency report ("Sight
Beyond Sight #53 is listed in Library(P0) but has become a new object", from turn 27;
replay with `mtg-sim --every-card --from 15350 --count 1 --game 0 --log`). A card a
failed game's message names as an object is charged too (`fuzz-clean (rules in a game of
Maelstrom Nexus)` for Sight Beyond Sight); the other cards of a failed game's decks
aren't, since the report doesn't list them.

The Maelstrom Nexus violation was an engine bug, since fixed: Sight Beyond Sight resolved
with Skill Borrower out (its controller may look at the top card of their library). Taking
the top card into the hand uncovered the other card, which the top-card effect saw again
and made a new object (CR 401.6), while the dig still held the old id and put that on the
bottom: the stale id stayed listed in the library and the new object stayed on top.
Library rearrangements (`library.rs`: put on top/bottom, the rest of a dig) now follow a
card to the object it is now (`tests/cards/card_flow_sight_beyond_sight.rs`). The tier
file still charges both cards until the next sweep.

The tier file was regenerated after merging newer engine work, with a fresh structure log
and this sweep's report: the 321 cards that compile since then aren't in the report, so
they fail `fuzz-swept` until the next sweep.

### Earlier sweeps

At commit 47b8f9d (pool of 23,116 cards, 46,232 games, 3 threads, 64 min): no panic,
hang, rules violation or slow game; 99.7% cast or played, 95.2% of the abilities used,
95.8% of the cards fully exercised. After merging the newer engine (pool of 23,613
cards), a one-game-per-card sweep found no panic, hang or slow game; its one rules
report was the checker's own mistake (Ancient Adamantoise's damage legitimately isn't
removed during cleanup; the check now asks the engine, `kw::keeps_damage_in_cleanup`).

## Engine problems the sweeps found and fixed

Each with a regression test in `crates/mtg-engine/tests`:

- **A land its own replacement puts onto the battlefield wasn't played** (Heart of Yavimaya,
  Lotus Vale and five more "If this land would enter, sacrifice ... instead" lands; final
  sweep, Dec 10): the land play is announced for the permanent the card's own move made,
  with the land-play cause (`cr/r305_001_land_play_replaced.rs`); and, found by its review,
  a land card exiled face down is turned face up before it's played (CR 406.3a,
  `cr/r406_003a_face_down_land_played.rs`).
- **Stale characteristics after events** (Brightspear Zealot: "+2/+0 as long as you've
  cast two or more spells this turn" didn't apply until something else changed):
  characteristics are recomputed after every batch of events
  (`cr/r611_conditions_on_this_turn.rs`).
- **Speed from "start your engines!" didn't update characteristics** (Samut, the
  Driving Force's "+X/+0, where X is your speed"): the state-based action now marks the
  game for recomputation (`keywords/k702_179_start_your_engines.rs`).
- **A loop of targeted mandatory triggers never ended** (three Faceless Devourers
  exiling and returning each other): choosing the targets the looping ability calls for
  no longer counts as an optional action breaking the loop, so the game is a draw
  (CR 104.4b, 733.5; `cr/r104_loop_with_targets.rs`).
- **Layer dependency analysis was cubic** (a game with dozens of pump effects took a
  minute): the earliest effect applies at once when it depends on nothing, the usual
  case, before the full analysis (CR 613.8b).
- **Scheme decks weren't shuffled** before the game (CR 103.3a;
  `cr/r103_stacked_starts.rs`).
- **The back face of a modal double-faced land couldn't be played** (Pathways): the
  player chooses the face (CR 712.9; `cr/r712_land_faces.rs`).
- **Triggered mana abilities' resolutions weren't counted** like other abilities'
  (CR 605.4a; `cr/r605_triggered_mana_resolution.rs`).
- **A repeatable mana ability was planned at most once per payment** (Nov 20 sweep:
  Inspired Ultimatum with Diamond Kaleidoscope's two Prisms was never castable; Ashnod's
  Altar with two creatures didn't pay {4}): the payment planner now activates a mana
  ability whose cost doesn't tap or sacrifice its permanent once per activation the cost
  needs, with what all the activations sacrifice matched to distinct objects (CR 605.3a,
  118.3; `cr/r605_003_repeatable_mana_abilities.rs`). Re-swept with `--names` (small-fixes-7):
  Inspired Ultimatum is cast.
- **"At the beginning of the next turn's upkeep" fired at an additional upkeep of the same
  turn** (it compiled like "the next upkeep", CR 603.7b; Paradox Haze): it now waits for
  the first upkeep of the next turn (`cr/r603_007b_next_turns_upkeep.rs`).

The report tells apart a cast the focus agent chose that never went through ("never cast:
chosen, but never completed": its payment failed and was reversed, CR 734.1) from one that
was "offered but never chosen", and the focus agent answers convoke, improvise and delve
choices for its card with the engine's default (paying that way as much as the rest of the
cost needs) most of the time (since small-fixes-7; Hogaak's casts failed on random answers).

Hooks added for the fuzzer, usable elsewhere: `Game::observer` (`EventObserver`, sees
every event and every reversal of an illegal action, `Game::roll_back`),
`Event::StepEnded`, and `GameConfig::top_of_library` (a stacked start, also for a
supplementary deck's top card).

Slow games found by earlier sweeps (two Enduring Scalelords answering "yes" to each
other forever; Opal Acrolith's and the Lemures' "{0}:" abilities adding an effect each
time) were the random players' doing: the focus agent now caps its uses of a card per
turn, and a yes-or-no question asked over and over in a step gets each answer in
turn for longer and longer stretches (see the latest sweep).

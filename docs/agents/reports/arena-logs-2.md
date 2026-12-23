# arena-logs-2: the Arena logs again, with Scryfall's card ids and more logs

Work item `arena-logs-2` (brief: `docs/agents/items/arena-logs-2.md`), 2026-12-23, after
`arena-logs-1` (`docs/agents/reports/arena-logs-1.md`, which describes the tool
`mtg-tools arena-replay` and its checks). No raw log, player name or account id is in the
repository or in this report; the logs are in the git-ignored `data/cache/arena-logs/`.
The numbers are those of the review's version of the tool, which compares more (section 8).

**Bottom line.** 230 recorded games (44 of arena-logs-1, 186 new) give 2,396 turn-start boards,
62,293 later states and 788 combat damage steps to compare: **all agree, and no engine bug was
found**. Every disagreement seen on the way was the replay tool's, something a record leaves out,
a creature type Arena's client of the time still had, or the test harness's (two fixes in
`TestGame::set_step`).

## 1. The card-id map

`scripts/arena_grp_map.py` downloads Scryfall's `default_cards` bulk file (two requests, one
after the other, generic User-Agent) and writes `data/cache/arena-grp-map.tsv` (`grpId`, name,
set). It isn't committed, since the script can make it again at any time.

- 120,314 printings read; **20,572 ids of 185 sets** (before: 11,681, the one printing per card
  in `data/oracle_cards.jsonl.gz`).
- One id is left out because Scryfall gives it to two cards: 69117 (Echo of Eons in `ana`,
  Goblin Gang Leader in `xana`).
- Scryfall has printings it marks as on Arena without an id: `fic` 121, `dmu` 103, `spg` 75,
  `snc` 72, `fdn` 42, `yeoe` 41, `tle` 40, `war` 36, about 30 in each Alchemy (`y*`) set, fewer
  elsewhere (the script prints the list). It has no Arena ids for tokens at all.

`arena-replay` now ends with "card ids by set": of the ids in the records, how many are mapped
and which aren't. An unmapped id's set is guessed from the nearest mapped ids on both sides
(`a..b` when they differ), since Arena numbers a set's cards together.

| Logs | Card ids mapped | Card ids not mapped | Token ids not mapped |
|---|---|---|---|
| arena-logs-1's | 299 | 21 | 20 |
| manasight-corpus | 646 | 26 | 41 |
| other new logs | 578 | 26 | 27 |

Mapped, per set:

- arena-logs-1's: `fdn` 121, `fra` 53, `dsk` 13, `lci` 9, `msh` 8, `rix` 8, `blb` 7, `sos` 7, `ana` 5, `dft` 5, `ecl` 5, `tdm` 5, `tmt` 5, `woe` 5, `eoe` 4, `otj` 4, `spm` 4, `soa` 3, `xln` 3, `akr` 2, `fin` 2, `grn` 2, `m20` 2, `m21` 2, `mom` 2, `tla` 2, `big` 1, `eos` 1, `ha4` 1, `hob` 1, `j25` 1, `khm` 1, `klr` 1, `one` 1, `rna` 1, `snc` 1, `vow` 1.
- manasight-corpus: `ecl` 120, `anb` 53, `fdn` 48, `tmt` 42, `sos` 29, `tdm` 26, `dsk` 25, `otj` 20, `eoe` 19, `lci` 19, `mkm` 19, `blb` 17, `dft` 16, `tla` 16, `fin` 14, `woe` 13, `neo` 9, `spm` 9, `ltr` 7, `yblb` 7, `grn` 6, `mh3` 6, `dmu` 5, `ktk` 5, `m21` 5, `znr` 5, `m20` 4, `rna` 4, `spg` 4, `big` 3, `dom` 3, `eld` 3, `j21` 3, `khm` 3, `mid` 3, `neo..hbg` 3, `pana` 3, `ana` 2, `bro` 2, `brr` 2, `ea2` 2, `eos` 2, `fca` 2, `hbg` 2, `j25` 2, `jmp` 2, `klr` 2, `m19` 2, `mul` 2, `one` 2, `snc` 2, `soa` 2, `xln` 2, `afr` 1, `blb..spg` 1, `ea1` 1, `exo..ha7` 1, `ha4` 1, `ha5` 1, `mh1` 1, `mh2` 1, `omb` 1, `pio` 1, `sir` 1, `sis` 1, `sta` 1, `thb` 1, `tle` 1, `usg..ulg` 1, `vow` 1, `war` 1.
- other new logs: `rna` 141, `grn` 46, `dom` 40, `xln` 35, `m19` 33, `rix` 25, `neo` 22, `ltr` 20, `anb` 17, `bro` 15, `dsk` 14, `m20` 13, `mkm` 12, `fdn` 10, `iko` 10, `trk` 10, `dmu` 7, `war` 7, `znr` 7, `ecl` 6, `m21` 6, `woe` 6, `msh` 5, `sir` 5, `blb` 4, `lci` 4, `one` 4, `fra` 3, `hbg` 3, `mh2` 3, `mid` 3, `mom` 3, `blc` 2, `eld` 2, `eoe` 2, `fin` 2, `ltr..2x2` 2, `mh3` 2, `thb` 2, `vow` 2, `ysnc` 2, `akr` 1, `ana` 1, `brr` 1, `dft` 1, `ha5` 1, `hob` 1, `j21` 1, `khm` 1, `klr` 1, `mat` 1, `mul` 1, `pana` 1, `sis` 1, `snc` 1, `soa` 1, `sos` 1, `spm` 1, `sta` 1, `tla` 1, `ydmu` 1, `ysnc..dmu` 1.

Not mapped (token ids left out), per set or between which sets:

- arena-logs-1's: `..mir` 5000, 5001, 5002, 5003, 5004; `fra` 106334, 106370, 106404; `ha4` 65491, 65497, 65527; `ha4..akh` 64833; `ha4..pa1` 65659; `ha4..pana` 65081, 65087, 65325; `hou..xln` 65883; `woe` 86933; `ymid..snc` 80001, 80002, 80004.
- manasight-corpus: `dft..j25` 95133, 95147, 95148; `dka` 43399; `dmr..onc` 99609, 99611; `fca..tdc` 96386, 96413; `fdn..ydsk` 95332; `fin` 96169; `ltc..spm` 104056, 104066, 104079; `tdm` 95569, 95702; `tle..ecc` 98812, 98822, 98823, 98854, 98860, 98866, 98868, 98875; `woe` 86787, 86812; `zen..ha2` 34952.
- other new logs: `..mir` 3; `bro` 82683, 82689; `cmr..ha4` 77780; `eld..ana` 70478; `grn` 68693; `j21` 76955; `neo..hbg` 81179, 81183; `onc..tmt` 100335; `otc..blb` 91513; `rav..ea2` 51281; `rna` 69371; `vma..ha2` 60315; `xln` 66111; `ydmu..bro` 83582, 83634; `ydmu..ybro` 84168; `ysnc..dmu` 81975, 81979, 81980, 81981, 81984, 81989, 81990; `zen..ha2` 34952.

## 2. The logs of arena-logs-1, before and after

| | Turn-start boards | Later states | Combat damage steps |
|---|---|---|---|
| arena-logs-1 (report) | 230 of 230 | 637 of 637 (each new board within a turn, with no spell on the stack and no combat) | 68 of 68 |
| now | 231 of 231 (2,708 permanents) | 6,489 of 6,489 (84,838; every state until the game ends) | 80 of 80 (1,633 values) |

44 games, 10,283 messages, 8,741 states both times. The map adds little here, because these logs
are mostly sanitized, synthetic or of sets the first map had; the twelve more combats come mostly
from combatants whose power Arena's effects changed, which used to be skipped.

These logs include arena-logs-1's `MTGArenaLogReader` logs, which have **no licence**. The item
asked for every log to be run again, so they were read locally again; nothing of them is in the
repository. Without them the row reads 145 turn-start boards, 3,998 later states and 55 combats.

## 3. New logs

Found with GitHub's code and repository search. Each clone's commit is in the cache's
`SOURCES.commits.tsv`.

| Source | Licence | What | Games | Turn-start / later states / combat, all agreeing |
|---|---|---|---|---|
| frankfaustino/manasight-corpus (`92f1c57b`) | MIT or Apache-2.0 | 38 sanitized `Player.log` sessions of 2026, 34 with game states, 449 MB unpacked | 95 | 913 / 24,596 / 220 |
| gathering-gg/parser (`64424bc2`) | MIT | client logs of 2019, up to 76 MB | 65 | 904 / 21,330 / 420 |
| mtg-arena-debug-parser (owner left out, see below; `118dce49`) | BSD-3-Clause | client logs of March 2024 | 17 | 283 / 7,993 / 54 |
| jmeyer1980/mtga-play-by-play (`9de9cf17`) | MIT | two anonymized matches of 2026 | 3 | 38 / 1,087 / 10 |
| depr-quint/mtga (`b7eb2965`) | Apache-2.0 | one log of 2019 | 1 | 14 / 378 / 3 |
| manabot-community/manabot (`307c9b33`), a cube game | MIT (the repository); the data is a 17lands replay, whose own terms couldn't be read | one game | 1 | 12 / 404 / 1 |
| Counting777Stars/mtga-tracker (`7327e23a`) | Apache-2.0 | short fixtures | 2 | 1 / 16 / 0 |
| cramt/progress-engine (`c42b0df8`) | MIT | ladder and draft fixtures | 2 | sanitized: nothing to check |
| Archer442/MTGEventManger (`64c0f200`) | MIT | no game states | 0 | — |

New logs together: 186 games, 93,127 messages, 62,284 states; 2,165 turn-start boards
(21,761 permanents), 55,804 later states (626,498) and 708 combats (14,083 values).
No game is in two files, but for two short fixtures without a combat checked (and the two
sanitized progress-engine fixtures share a match id).

Looked at and not run (excerpts or made-up messages): davidertl/MTG-Companion and Mythic-Edge
(owner left out, see below; both Apache-2.0), manasight/manasight-parser (Apache-2.0 or MIT),
mtgatracker/mtgatracker, sleepyard/MTGDeckCacu (MIT), yevbar/witchcraft (UPL),
HearthSim/LotusTracker (LGPL-3.0).

Two repositories are named without their owners (GitHub account names), as in arena-logs-1: the
handle is, or holds, a player or screen name in that repository's own fixtures.

**Not used, no licence:** Souprem/arena-detective (two Bo3 logs), ElliotRoe/MTG_AI_Bot,
ekufta0530/mtg_match_viewer, uberkie/mtga_ass, cameronetaylor6/mtga-hand-tracker,
Krenkoth/MTGA-Bot, tessprime/mtgalogreader, CantSimo/MTGArenaTracker, deltadanger/mtga-replays.

**Hosts refused by the network policy** (not worked around): `www.17lands.com` (its replay data
and terms), `huggingface.co`, `zenodo.org`, `www.kaggle.com`, `figshare.com`, `osf.io`,
`archive.org`, `codeberg.org`, `pastebin.com`. The first is the one most likely to hold more
games; the dataset hosts couldn't be searched, so whether they have any isn't known.

## 4. Disagreements, by cause

With the new map and logs, 257 checks disagreed at first; the table also has two faults that
showed up only while those were being fixed. None is our engine's. What disagreed when the review
compared more is in section 8.

| Cause | Where | What was done |
|---|---|---|
| Creature types changed since the log's client (189 permanents of the boards first compared, 1,875 over every state) | 2019 logs: Dagger Caster, Viashino Pyromancer, Rubblebelt Runner (Viashino, now Lizard); Resolute Watchdog (Hound, now Dog); Sharktocrab (Fish, now Shark); Jadelight Ranger (now also a Ranger) | Known difference by date. The old type is read as today's: always when the type no longer exists (Viashino, Cephalid, Hound), only in the 2018–19 protocol (told by its annotations) for Fish and for a missing Ranger or Bard. The tool counts these |
| Merged permanents (mutate, CR 731) | Paradise Druid under Parcelbeast, Llanowar Elves under Gemrazer | Arena marks them with a `LayeredEffect` of no other type, from the card that mutated; they are now proxies |
| Loyalty left out | Kaito, Bane of Nightmares while he is only a creature: we had him at no loyalty, so he left the battlefield | Read from his loyalty counters (counter type 7) |
| Token copy with an exception (CR 702.175a, 707.9b) | the offspring token of Pawpatch Recruit is 1/1; ours was the card's 2/1 | A combat with a copy token whose characteristics aren't the card's is skipped |
| Replacement effect of a resolved ability | The Flame of Keld's third chapter ("it deals that much damage plus 2 to that permanent or player instead"): Merfolk Trickster took 4, ours 2 | A combat under a replacement effect whose source isn't a permanent we have is skipped |
| The tool added an attacking bonus twice | Grasping Scoundrel ("+1/+0 as long as it's attacking") pumped by a resolved ability: 4 damage to Tempest Djinn, Arena 3 | Arena's power is taken after our creature is attacking (a mistake of this item's own first version) |
| Our game skipped the second damage step | 14 combats, all the regular step after a first-strike one (CR 510.4) | `TestGame::set_step(FirstStrikeDamage)` left no step after it; the combat damage step is now scheduled (since the review without a second first-strike step before it when an attacker has double strike). All of them (17 now) run and agree. Test-harness mistakes: games schedule the step themselves |

Sources for the creature types: Wizards' Oracle changes of
[April 10, 2020](https://magic.wizards.com/en/news/announcements/oracle-changes-2020-04-10)
(Shark) and [July 15, 2021](https://magic.wizards.com/en/news/announcements/oracle-changes-2021-07-15)
(Ranger, Bard), both read; Scryfall's
[errata notice for Modern Horizons 3](https://scryfall.com/blog/errata-notice-modern-horizons-3-type-changes-227)
(Viashino, Cephalid) and the Core Set 2021 change of Hound to Dog, seen in search results only.
Today's data agrees: no Viashino, Cephalid or Hound in CR 205.3m, and the 26 creature cards named
Viashino are Lizards, the 16 named Cephalid Octopuses.

12 more combats have no attacker in Arena's state just before damage. In each, the only
attackers were removed in the declare attackers or declare blockers step (Shock, Unsummon,
Blink of an Eye, ...), so there is nothing to compare; the steps still happen (CR 508.8).

## 5. Do the checks bite, and do the skips hide anything?

Measured with temporary changes to the tool, not committed:

| Change | Turn-start | Later states | Combat |
|---|---|---|---|
| No counters placed | 626 of 2,396 disagree | 19,086 of 62,293 | 281 of 788 |
| Every blocker ignored | — | — | 174 of 788 |
| Every skip of a combat for something we can't rebuild lifted (proxies fighting or bystanding with Arena's characteristics, foreign replacement effects, token copies with exceptions) | — | — | 6 of 1,120 |

Lifting the skips adds 332 combats: 326 agree, and the 6 that don't are explained by what the
skips are for:

- three with a Pawpatch Recruit offspring token (`2026-04-11_1108.log`), a 1/1 where the card is
  2/1 (CR 702.175a): ours deals 1 more each time;
- The Flame of Keld's resolved third chapter (`gg-rank-up.txt`): 4 damage in Arena, 2 in ours;
- our Moonshadow triggered as a creature card went to the graveyard and Arena's didn't
  (`mb-cube.log`): Arena exiles the opponent's dying cards with void counters, because of an
  unmapped Dauthi Rogue (#76955);
- an Arena-only Angel (#81981), to whose own ability the record puts its controller's loss of
  only 6 life for 11 damage (`ph-player.log`).

The 71 combats still skipped then have messages missing (41), no abilities or colors in the
record (18) or no attacker left (12).

## 6. The tool

- **Streaming.** A record's messages are parsed and replayed one at a time, after a first pass
  that learns title ids, tokens and the protocol. The largest single public log is 76 MB, so a
  462 MB log was made by joining manasight-corpus's sessions: the same checks as from the
  separate files, 66 s, 729 MB of memory (the file's text is held whole, its parsed messages
  aren't).
- **More rebuilt.** Tokens with only keyword abilities, keywords given by resolved effects
  (Arena numbers keyword abilities; the 18 numbers used were read off cards printed with them),
  -1/-1 counters, and combatants whose power a resolved effect changed. Since the review also:
  how much each resolved effect adds (`PowerToughnessModCreated`), "loses all abilities", a
  changed controller, a changed token that was also seen unchanged, riot's choice, the city's
  blessing, the monarch and speed, and the turn a permanent entered. Arena's power/toughness is
  taken only where an effect we don't have changes it by an amount the record doesn't give (81 of
  the 26,123 permanents at turn starts); then what the damage does is still compared.
- **More compared** (review). Keywords; loyalty and defense after damage; every permanent before
  combat damage too; and every state of a game until it ends, with spells on the stack and in
  combat, instead of one per new board.

## 7. What's left

- 403 combats are still skipped: 96 for unmapped tokens and cards, 67 for type-changing effects
  of resolved abilities, 63 for digital-only cards, 41 for missing messages, 41 for choices made
  as a permanent entered, 34 for split, prototype and Case cards, 18 in sanitized records, and 43
  others. Tokens are the largest group; no public source for their ids was found but a map of the
  Foundations tokens in SilverquiLLM-bench, which was used.
- At turn starts 955 of 26,123 permanents are proxies and 699 are tokens built from Arena's own
  characteristics or token copies: not compared.
- 17lands' replays, if the user allows the host and its terms permit it.
- Arena keeps finding no engine bug: 65,477 checks in the two items, none ours. More logs of the
  same kind would mostly repeat this; the parts it can't see (targets, choices, costs) would need
  a new kind of check.

## 8. Review (2026-12-23)

**Verdict.** The claim stands, as far as these records can show it: no disagreement is our
engine's bug, and neither the values taken from Arena nor the 332 skipped combats that can be run
at all (section 5) hide one. The first version couldn't have shown it, though: it left much
uncompared (below). With that compared, everything still agrees.

**Re-checked.** The first version's numbers were recomputed from its runs and were right (2,396
turn-start boards, 6,506 boards within turns, 712 combats, 479 skipped, 257 first disagreements,
section 1's lists, the measurements of section 5). So were the clones' commits and licences, the
logs' dates, and the id map (rerun on the saved Scryfall file: the same bytes; the download
against a local server). Section 4 was checked against the recorded states with a reader written
for it, the CR text and every ruling (all dates) of the cards:

| Row | Verdict | Evidence |
|---|---|---|
| Creature types | right | The six cards are the only ones in the older records whose types aren't today's (69 sightings at turn starts); the two Oracle pages read again (the 2021 page counts 22 new Rangers and lists 23, Jadelight Ranger among them) |
| Merged permanents | right | CR 702.140c, 702.140e, 731.2a; the annotation comes from the mutating card on the stack |
| Kaito, Bane of Nightmares | right | A creature without `loyalty` in all 81 states of his controller's turns, a planeswalker with it in the 72 others; ruling 2024-09-20 on his second ability |
| Offspring token | right | Made by Pawpatch Recruit's trigger, 1/1 in its first state; CR 702.175a; ruling 2024-07-26 ("except it's a 1/1") |
| The Flame of Keld | right | Ghitu Lavarunner, red with power 2, dealt 4 to Merfolk Trickster; the Saga's rulings of 2018-04-27 |
| Grasping Scoundrel | right | It dealt 3 to Tempest Djinn |
| Second damage step | right | CR 510.4; the same function had a second fault (below) |
| No attacker left (12) | right | Each lost its attackers to a spell or ability after they were declared (Shock 3, Unsummon 2, Grounded for Life, Bovine Intervention, Seal Away, Scorchmark, Wizard's Lightning, Blink of an Eye, Elspeth's Smite) |

**Found and fixed in the tool** (none hid an engine bug):

1. Never compared: keywords; the loyalty of an attacked planeswalker; any state with something on
   the stack or in combat. Later states compared went from 6,506 to 62,293.
2. "Our game didn't reach a combat damage step" was a reason to skip; it is a disagreement now.
3. A permanent spell's own static effect counted as a resolved ability's, since a
   characteristic-defining ability applies on the stack already (CR 604.3): Souls of the Lost's
   power and toughness was never compared.
4. Power and toughness under any resolved effect were taken from Arena, though the record gives
   each +X/+X. Combats with a combatant's taken went from 70 to 9.
5. A combat whose attacked planeswalker had left was skipped; its attacker now attacks nothing
   (CR 506.4c).
6. The older protocol's creature types (Fish, a missing Ranger or Bard) were accepted in every
   record without persistent annotations, some of them modern. The older protocol is now told by
   its own annotations.
7. What a card placed on the battlefield doesn't know, but its characteristics can depend on:
   riot's choice, the city's blessing, the monarch, speed, whether it entered this turn.
8. Tokens with only keywords were proxies once something had changed them, and so were permanents
   another player had gained control of. Control is taken from Arena, except where our own
   permanent's static ability has to give it (Mind Control); then it is compared. These records
   have no such case: every control change in them was made by an ability or spell resolving
   (Iroh, Tea Master; Harmless Offering; The Shattered States Era).
9. A counter of an unknown kind was taken to be a -1/-1 counter on a card whose text names only
   those (Moonshadow).
10. The keyword list left out double strike as never seen (it is number 3), one test could hardly
    fail, and another had the wrong source for a merge.

**Disagreements the wider comparison turned up**, all the tool's or the record's: haste chosen
with riot (Gruul Beastmaster, Rampaging Rendhorn), Skymarcher Aspirant's flying (city's blessing),
Shardmage's Rescue's hexproof ("as long as this Aura entered this turn"), trample from Balmor,
Battlemage Captain's resolved trigger (17lands exports leave such annotations out: the only
keyword now taken from Arena in the eight exports), and Knight of Grace in states Arena still
sends after the game's end (485 such states aren't compared).

**The engine-crate change.** Jumping to the first-strike damage step now also records that the
combat phase had it: before, a double striker made our game insert a second one, and Fencing Ace
dealt 2 instead of 1 (`tests/smoke.rs`, CR 510.4). Only tests and the comparison tools jump to
a step, so neither fault was an engine bug.

**Tests.** 17 new tool tests and 3 rewritten. 59 small breaks of the tool's code each fail at
least one test (five failed none at first and got assertions or a test of their own), and so do
the two of `set_step`.

**Reports.** Two repositories were named with an owner whose handle is, or holds, a player name in
their fixtures (one here, one here and in arena-logs-1); arena-logs-1 had LotusTracker's licence
wrong (LGPL-3.0).

**Not verified**: that the repositories listed without a licence have none (they weren't cloned),
the refused hosts, and the pages of the Modern Horizons 3 and Core Set 2021 type changes. Not
comparable from these records: 955 proxies and 699 tokens and token copies at turn starts, 71
combats with messages missing or nothing to compare, and abilities other than the 18 numbered
keywords. Cards outside the battlefield aren't compared.

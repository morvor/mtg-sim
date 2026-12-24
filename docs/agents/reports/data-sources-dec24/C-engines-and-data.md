# C: other rules engines, their tests, and structured card or rules data

Researched 2026-12-24. "Opened" = I fetched and read it. "Search only" = known from a web-search summary, usually of a GitHub page I was not
allowed to open; treat those numbers as unverified. Downloads are in `sources/C-dl/`, helper scripts `sources/C-*.py`.

## Verdicts

| # | Source | What it is | Size | Licence | Opened? | Verdict |
|---|---|---|---|---|---|---|
| 1 | Parun card files (parun.app) | another engine's compiled abilities per card, JSON with Oracle text | 31,615 cards, 8 MB | 0BSD (search only) | yes, all files | **use now** (static comparison) |
| 2 | Parun and Pawl scenarios (GitHub) | board + decisions + checks as JSON, rule cited | ~1,800 moved in one Pawl PR; Parun total unknown | Parun 0BSD, Pawl unconfirmed (search only) | no | **attach first** |
| 3 | Magic Turing machine | exact position of about 90 permanents plus the tape, every move forced, state known after every step | 1 position, unlimited steps | paper; we would write our own test | yes | **use now** |
| 4 | Commander Spellbook | card combos: zones, steps, stated results | 136,989 variants, 36 MB gz | code MIT; data has no stated licence | yes, whole file | **worth a trial** (popular subset) |
| 5 | XMage `Mage.Tests` | human-written tests with asserted outcomes | ~9,000 tests (search only) | MIT (search only) | no | **attach; use** |
| 6 | gorge-compliance | tapes/windows, per-card verdicts, confirmed Forge and XMage bug list | thousands of positions (its docs) | gorge Apache-2.0 (opened); this repo unconfirmed | docs yes, repo no | **attach; use bug list now, follower as a trial** |
| 7 | mtgish | every card parsed from Oracle text to typed JSON | ~33,500 cards (search only) | MIT (search only) | no | **attach**; second voter beside 1 |
| 8 | phase.rs card data | third Oracle-text parser's output, plus its own list of gaps | 36,409 entries, 30,284 "supported"; 8 MB br / 103 MB | MIT or Apache-2.0 (seen in forks, search only) | yes | **use as a third voter** |
| 9 | Wagic test suite | 719 plain-text tests: start, clicks, expected end | 0.6 MB | CC BY-NC-SA 3.0 for resource files | yes, all files | **worth a trial**, read at run time only |
| 10 | Ironsmith (npm) | Rust/WASM engine with position setup and snapshots | 84 MB wasm | **none declared** | docs and API yes; **not run** | trial, needs a go-ahead |
| 11 | Majik, Argentum | large per-card test suites (C#, Kotlin) | 20,000+ tests / one per card | Apache-2.0 (search only) / unknown | Argentum blog only | later, if 2 and 5 pay off |
| 12 | Academy Ruins API | CR text, per-rule history, diffs | JSON API, size not counted | API code AGPL-3.0; text is Wizards' | yes | small use |
| 13 | mage-go, Magarena, ManaBrew, mtg-kernel | smaller or derived engines | see below | GPL-2.0 / unconfirmed / AGPL-3.0 / unconfirmed | partly | no |
| 14 | MTGJSON | Scryfall-derived card data | daily | MIT | licence, version | no |
| 15 | Formalizations in Lean, Coq, ASP | none found in one extended search | – | – | – | no |

## How independent are the engines?

Two different things matter: whose reading of the cards, and who wrote the rules code.

| Family | Members | Card behaviour comes from |
|---|---|---|
| Forge | Forge, gorge, dirac, ManaBrew | Forge's card scripts. A script mistake is shared by all four |
| XMage | XMage | hand-written Java per card. mtg-kernel is checked against it through a bridge |
| Wagic | Wagic | its own card language, 2008-2013 |
| Magarena | Magarena | its own scripts and Groovy, 2011 on |
| Oracle-text parsers | phase.rs, Ironsmith, mtgish, **ours** | each has its own parser, no shared data that I found |
| Parun / Pawl | same author, Haskell | own card files, **partly translated from mtgish** (issue titles "Translate mtgish card ASTs into card files", "translate accepts"), so 1 and 7 are not two full votes |
| mage-go | mage-go | loads mtgish records |
| Hand-written, recent | Majik, Argentum | own C# / Kotlin per card |

(gorge's own docs give the same grouping for Forge, XMage and phase.rs, opened: https://adams-shaun.github.io/gorge/compliance/engines/ .)

**The caveat that matters most.** The 2025-26 engines are largely written by language models from the same Oracle text and CR we use. Argentum's
author says about 86% of commits are co-authored with Claude (opened); phase.rs has an AI contributor guide (search only). They can share our
misreadings although they share no code. The human-written sources, XMage, Forge, Wagic, the Turing paper and Spellbook, are fewer but worth more per
agreement. Disagreement is useful from anyone; agreement among AI-written engines is weak evidence.

## 1. Parun card files: use now

- **What**: the browser build of Parun fetches its whole card pool. Opened: https://parun.app/ (footer "Parun 0.2026.12.23"), whose
  `engine-6d05883de6cfdaff.js` names `cards-0.tar-f00b5b202b77dd48.gz` ... `cards-3.tar-76fea3215901ef89.gz`; the names change with each build. Four
  files, 1.97 + 2.02 + 1.96 + 1.96 MB. No account; parun.app has no robots.txt (404). Each tar holds one bundle of `name NUL json NUL` pairs.
- **Count (mine)**: 31,615 cards, 32,458 faces; 13,120 faces with triggered abilities, 8,161 activated, 7,290 spells, 3,640 static, 2,073 replacement.
  By file-name match, 25,642 are cards we call verified, 2,875 compiled, 1,829 round-trip, 13 unsupported, 1,256 unmatched (mostly naming).
- **Sample** (Sneak Attack, read in full): `MoveToZone{ChosenCardInHand, Battlefield, slot creature}`, then `ModifyTarget{duration Indefinite, GainKeyword Haste}`,
  then `ArmDelayedTrigger{EndStep, AnyPlayer: Sacrifice}`, the clause marked `Optional`. phase.rs encodes the same ability with `duration: null`.
- **Licence**: 0BSD for Parun's code and data, with a carve-out for card names, Oracle text and the CR (search summary of PR #9047). Confirm in
  `LICENSE.txt` once attached. If right, short excerpts could go in our repository, unlike Forge's scripts.
- **Checks**: the same fields as `forge-compare` (targets, zones, optional, amounts, players, durations, intervening ifs) against a source not built
  on Forge. Its Oracle text is included, so rows with stale text can be dropped automatically. The explicit durations and delayed-trigger scopes are
  fields where Forge relies on defaults.
- **How and effort**: a third input to `mtg-tools forge-compare` (its summary and diff stages are reusable). My estimate is one session for the reader
  and mapping, one or two for triage. Run it as a vote: Forge, Parun and phase.rs against us. A row where two or more agree against us is a lead.
- **Noise**: representation differences. forge-compare found about one bug of ours per 4,000 rows, so do not expect a flood. Voting is what makes it cheap.

## 2. Parun and Pawl scenarios: attach first

- **What** (search only): gameplay tests held as JSON under `data/scenarios/`: a setup, the players' decisions, and checks. File names carry rules, such as
  `cr-603-2-whole-card-the-bound-is-the-damage-the-event-carried.json`. Issue #12394 asks for a description citing the CR clause and checks that fail if the behaviour is
  removed. Pawl's PR #4623 converts 1,798 tests at once, and says every converted check failed when its expected value was perturbed. Pawl issue #146
  describes the format as portable to other engines by design.
- **Checks**: outcomes, not encodings, with the author's rule citation. No other source here is so close to ready to run. A JSON schema exists (PR #12053).
- **How and effort**: a small reader that maps setup, moves and checks to `TestGame`. Start with one directory (`mana/`, `mulligan/`, `meld`) and measure how
  many convert. Estimate one or two sessions for a first run; unverified until someone reads the format.
- **Noise and trust**: one author's reading, probably AI-assisted (I did not confirm). Every disagreement goes to the CR text.

## 3. The Magic Turing machine: use now

- **Opened**: Churchill, Biderman, Herrick, "Magic: The Gathering Is Turing Complete", FUN 2021, 19 pages
  (https://www.toothycat.net/~hologram/Magic/LIPIcs.FUN.2021.9.pdf ; also https://arxiv.org/abs/1904.09828). An older, different version (2012, with "may" choices) is at
  https://www.toothycat.net/~hologram/Turing/index.html .
- **What it gives**: Table 1 is the complete starting position (29 Rotlung Reanimators and 7 Xathrid Necromancers with changed text, 36 Cloaks of Invisibility,
  Wild Evocation, Wheel of Sun and Moon, Illusory Gains, two Vigors, Mesmeric Orb, Choke, ...). Table 2 is the text of each creature, i.e. the program. Section 4 says what
  happens on each turn. Alice's cycle is Infest, Cleansing Beam, Coalition Victory, Soul Snuffers; 4 turns per step, 3 when the state changes.
- **Why it is a strong oracle**: no player has a choice, so there is nothing to script. A 20-line simulation of the same (2,18) machine predicts every token's
  type, colour, size, controller and tapped state after every step, for as many steps as we like, and the winner at the halt.
- **Checks together**: text changes (612) read by triggers, phasing (702.26) with attached Auras, APNAP order, triggers held through the untap step, control change by an Aura
  moving, damage prevention replaced by counters, counters and layers over thousands of turns, state-based deaths. No test of ours mentions it (searched).
- **Cards**: all in our pool. Four are "compiled", not verified: Wheel of Sun and Moon, Wild Evocation, Vigor, Coalition Victory; the other machine cards are verified.
- **Effort and noise**: half to one session. Place the position directly rather than through the paper's setup. The paper uses 2018 rules and wording, so check
  each card's current text first (Rotlung now says "this creature"). A failure is either our bug or a rules change since 2018, both worth knowing.
- **Licence**: positions and rules are facts; write our own test and cite the paper.

## 4. Commander Spellbook: worth a trial

- **Opened**: https://json.commanderspellbook.com/variants.json.gz , 36,339,351 bytes (831 MB unpacked), rebuilt 2026-12-24 08:11 UTC, no account.
  136,989 variants (134,336 "OK", 2,653 marked "E"), 26,197 base combos, 7,601 cards, 1,095 kinds of result.
- **Sample** (2536-5674, Greenbelt Rampager + Primal Prayers, both on the battlefield): "Cast Greenbelt Ramager by paying {E} if able, or {G} otherwise. / When Greenbelt Ramager enters
  the battlefield, it triggers, returning it from the battlefield to your hand, and causing you to get {E}. / Repeat." Result: infinite creature ETB, LTB and storm count. Notable
  prerequisite: "You have less than two energy counters."
- **Structured**: cards with Oracle ids, zones, mana needed, results with quantities. **Prose**: the steps and most prerequisites.
- **Overlap (mine)**: 56,245 variants use only cards we call verified and need no "any card like this" slot. They come from 13,421 base combos. 21,960 have no prerequisite text; 8,185 have popularity
  of 100 or more.
- **Checks**: that real card interactions work as the combo's submitters and reviewers say: loops, untap triggers, copies, persist with counters, replacement effects. A failed combo points at
  a card or interaction bug, which single-card tests miss.
- **How**: don't parse all the prose. Take ~200 popular combos with no prerequisites, script one pass of the loop, and check that it returns to the start with the named
  resource increased. An agent translates steps to a script; the engine must accept every action. A wider version: a bounded search for a repeated state with a gain, no prose needed.
- **Trust**: reviewed by moderators, not judges. A failure means our bug, a wrong combo, or a wrong script, so expect most early failures to be ours in the script.
- **Terms**: "Commander Spellbook is free for personal use"; "The Commander Spellbook API is public, and you are welcome to build on it. Please use it reasonably: cache what you can ... do not crawl the whole
  database through the website" (https://commanderspellbook.com/terms/ , updated 2026-12-11). MIT covers the source code; **no licence is stated for the data**. So keep the file out
  of the repository and commit only our own tests, with combo ids.
- **Robots**: `backend.commanderspellbook.com/robots.txt` disallows everything. I fetched two variants from it in the same batch as that robots file, before reading
  it, and then stopped. Use only the bulk file.

## 5. XMage `Mage.Tests`: attach; use

- **What** (search only, except where noted): JUnit tests extending `CardTestPlayerBase`: `addCard`, `castSpell(turn, step, player, card, target)`, `setChoice`, `setStopAt`, `execute`, then
  `assertPermanentCount`, `assertLife` and so on. The README claims about 9,000 tests; the repository is labelled MIT.
- **Independence**: the best available. Human-written over 15 years, its own card code, many tests written from bug reports of real games.
- **Two uses**: (a) translate the test calls to `TestGame`; the call vocabulary is small and regular, and MIT allows porting with the notice kept. (b) Run XMage as an oracle: gorge's `ScenarioReplay` does
  it by extending the test base class, with unmodified XMage (opened: https://adams-shaun.github.io/gorge/compliance/engines/engine-notes/).
- **Effort**: (a) one or two sessions to a first thousand tests, my estimate from the API shape only. (b) more; copy the approach in 6 rather than starting over.
- **Noise**: expected results reflect the rules when written (e.g. damage assignment order), and some tests are ignored or encode XMage limits. gorge's docs warn
  that XMage answers an unexpected choice with its AI, so a result can change on a rerun.

## 6. gorge and gorge-compliance: use the bug list, then try the follower

- **Opened**: the compliance pages under https://adams-shaun.github.io/gorge/compliance/ . gorge is a Go engine (Apache-2.0, https://pkg.go.dev/github.com/adams-shaun/gorge) that compiles Forge's
  scripts. It is deprecated in favour of "gaussian", a Rust suite; nothing public found on that.
- **What is useful**: a finished three-way comparison of gorge, Forge and XMage. gorge plays a game, each turn becomes a position plus recorded decisions in JSON, and another engine replays it and returns
  snapshots. The difference is classed as a lead, a driver gap, or a known quirk. The protocol for joining is documented in detail, including board setup, decisions and snapshot fields.
- **For us**: (a) `docs/upstream-bugs.md` and the per-card verdicts, "gorge_wrong" and "xmage_wrong" with a ruling, are cards where competent engines got it wrong: test each on ours. Cheap, half a session.
  (b) Write a follower: thousands of positions with Forge's and XMage's answers beside gorge's, which replaces most of the planned Forge Phase 2. Their Forge driver took about 4,800 lines; ours should
  need less, since `TestGame` already places boards. Estimate two to four sessions.
- **Known errors of others it names** (opened): Forge skips a combat damage step when no creature is left in combat; phase.rs skips declare attackers when nothing can attack; Forge and XMage use timestamps where
  613.8a makes a dependency for a Vehicle that became a creature. Each is a ready test for us.
- **Licence**: Forge's driver and output are GPL and must stay outside our repository, as before.

## 7. mtgish: attach

`i5jb/mtgish`, search only: a Go parser that turns Oracle text (from Scryfall and MTGJSON) into typed JSON, about 33,500 cards in `data/mtgish.lines.json`, MIT. Its
grammar must match a card's whole text, so a card that is present was fully parsed. gorge-compliance uses it as an independent check that blocks its CI (opened). Same comparison as 1. Its issue #4 lists known errors, "Targets
added where the text has none". Because Parun is partly translated from it, count the two as one vote where they agree on a translated card.

## 8. phase.rs card data: third voter

- **Opened**: https://data.phase-rs.dev/card-data-0c1aa202b7a586d2.json (hash changes; current name in the app's script), 36,409 entries keyed by lower-case name with
  Scryfall Oracle id, `abilities`, `triggers`, `static_abilities`, `replacements`; and https://data.phase-rs.dev/coverage-summary.json : 30,284 of 36,409 supported (83.2%), 23 Dec 2026.
- The host's robots.txt carries only Cloudflare's explanatory text on content signals, with no rule and no signal set.
- Its parser is unrelated to Forge or XMage. It states its own gaps, so unsupported cards can be left out. The project calls itself early alpha (search only), so weight it lowest.
- phase.rs could also be *run* against us (Rust, a debug board-setup call, one action entry point, per gorge's notes). Only if the static vote pays off.

## 9. Wagic test suite: worth a trial

- **Opened**: the Google Code archive https://storage.googleapis.com/google-code-archive-source/v2/code.google.com/wagic/source-archive.zip (163 MB). I read only its index and the 0.6 MB range holding
  `trunk/projects/mtg/bin/Res/test/`: 746 files unpacked, 719 with an `[ASSERT]` part, 689 listed in `_tests.txt`. Snapshot of the SVN days (last-modified 2016); GitHub `WagicProject/wagic` is newer.
- **Sample** (`Covetous_Dragon_ASLONGAS_3.txt`): Player 1 has Bottle Gnomes, Mox Pearl, Bonesplitter, Covetous Dragon, Shatter in hand and {1}{R}; do: Shatter, Mox Pearl; expect: the other three in play,
  Shatter and Mox Pearl in the graveyard, life 20.
- **Fit**: 570 files name cards (149 use old Gatherer ids, resolvable through Scryfall's `multiverse_ids`). 523 of the 570 use only cards we call verified.
- **Checks**: end states for about 700 older cards, written by people from bug reports, and unrelated to every other engine here.
- **Effort**: one session: parse, run the clicks as actions, compare zones, life and mana.
- **Noise**: actions are clicks, sometimes ambiguous. Rules are from 2008-2013: the older tests may expect damage on the stack, mana burn or the old legend rule.
- **Licence**: `trunk/LICENSE` puts source code under BSD but says resource files differ; `Res/LICENSE` puts everything in that folder, tests included, under **CC BY-NC-SA 3.0**
  unless listed. Read them at run time from outside the repository, like Forge.

## 10. Ironsmith: promising, not run

- **Opened**: npm `ironsmith-wasm` 1.0.4 (2026-11-26, https://registry.npmjs.org/ironsmith-wasm): README, type definitions and JavaScript glue. A Rust engine that compiles Oracle text supplied by the host.
- **Why it fits**: the API can place cards in zones without triggers (`addCardToZone(..., skip_triggers)`), set life, counters, coin flips and die rolls, take commands (`dispatch`) and return the state as JSON (`snapshotJson`).
  With our Scryfall file as input it could answer "what does this board look like" for any card.
- **Not done**: I tried a small layers test (Humility and Opalescence) in a restricted Node process. The session's auto mode blocked the command, so I did not run it and claim nothing about its results.
  It needs the user's go-ahead.
- **Licence**: the package declares none, and I could not read the repository. Settle that before relying on it.
- Its claim that every legal card "works" (search only) conflicts with an earlier 96% figure for 19,359 cards.

## 11. Majik and Argentum: later

- **Majik** (search only): C#, says 20,000+ tests, Apache-2.0, a map of 3,183 rules with 956 cited by real-game tests, aimed at the 2025-11-14 CR.
- **Argentum**: Kotlin, 12,900 cards by September 2026, a scenario test per card (blog, opened: https://wingedsheep.com/blog/building-argentum-a-magic-the-gathering-rules-engine/). Its Assay tool reads
  Oracle text and prints it back, as our round-trip does, and "has found real bugs". Tests are code, not data, so porting costs more than 2 or 5.

## 12. Academy Ruins: small use

Opened https://api.academyruins.com/openapi.json . `/cr/trace/{rule}` returns a rule's changes with set names (read 702.19b), `/diff/cr` the latest change set (Reality Fracture to Star Trek, 58 changes, 242
renumberings, dated 2026-11-05), `/file/cr/{set}` old texts. Use: date a rule when an old ruling or an old engine test disagrees, and list which of our tests cite a rule that changed. It
holds no game outcomes.

## 13-15. Not useful as oracles

- **mage-go** (opened, https://pkg.go.dev/github.com/benprew/mage-go): GPL-2.0, two players, Alpha to about Onslaught, 800+ tests, cards from mtgish. Banding tests are its one rarity.
- **Magarena**: independent and human-written, but inactive as far as I found; licence and tests not confirmed.
- **ManaBrew** (`manabrew-engine` 0.14.0 on crates.io, opened): "a Rust port of Forge", AGPL-3.0-or-later. Shares Forge's cards and design; no new evidence.
- **mtg-kernel**, **managym**: small card sets for bot training. **SpellBench** (opened) rates bots; its published ledgers can't be replayed. **MTG-Causal-RL** (arXiv 2605.06066): 56 cards.
- **mage-bench**: LLM games played on XMage with published logs (208 games in season 1, search only). Better judged with the game-log sources; XMage is the only authority behind them.
- **MTGJSON** (licence opened, MIT; version 5.3.0+20261223): built from the same sources as Scryfall; I found no game outcomes in it. I did not find a public bulk copy of Wizards' own card database either.
- **Formal models**: one extended search found no Lean, Coq, Agda, Maude, Prolog or ASP model of the rules. The Turing papers are the formal work that yields a test. Biderman's follow-up (arXiv 2003.05119)
  is a second construction; I did not read it.

## Repositories to attach, in order

| Repository | Read |
|---|---|
| `parun-mtg/parun` | `LICENSE.txt`, `data/scenarios/README.md`, the JSON schema, `data/scenarios/`, how cards were made (mtgish or not) |
| `tfausak/pawl` | licence, `data/scenarios/`, `docs/scenario-burndown.md`; relation to Parun |
| `magefree/mage` | `LICENSE.txt`, `Mage.Tests/src/test/java/org/mage/test/`, `CardTestPlayerBase` and `TestPlayer` |
| `adams-shaun/gorge-compliance` | licence, `docs/upstream-bugs.md`, `docs/upstream-drafts/`, hand scenarios, committed verdicts, `oracle/xmageoracle/` |
| `i5jb/mtgish` | licence, `data/mtgish.lines.json`, `data/ignore.json5`, issue #4 |
| `phase-rs/phase` | licence, `crates/engine/tests/integration/rules/`, the misparse list |
| `WagicProject/wagic` | newer tests in `projects/mtg/bin/Res/test/`, `Res/LICENSE` |
| `Chiplis/ironsmith` | licence first, then its tests |
| `Majik-Gaming/majik`, `wingedsheep/argentum-engine` | licence, test folders |
| `SpaceCowMedia/commander-spellbook-backend` | any statement on the data's licence |

## Suggested order

1. Turing machine test (3).
2. Parun, phase.rs and (once attached) mtgish as voters beside Forge in the existing static comparison (1, 7, 8).
3. Attach 2, 5 and 6; run 50 scenarios or tests of each by hand first, and keep whichever gives real disagreements.
4. 200 popular combos (4), then Wagic (9).

## Limits of this research

- GitHub was off limits, so every "search only" number needs checking on attachment, licences above all.
- DeepWiki returned 429 for phase.rs and Parun; mage-bench's about page has no log details.
- No comparison with our engine was run. Tier overlaps are counts by card name only. Session estimates are guesses.

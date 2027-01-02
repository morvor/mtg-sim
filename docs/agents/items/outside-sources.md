# outside-sources: compare the engine with what others say (one section per session)

WHY and evidence: docs/agents/reports/data-sources-dec24/ (README.md first, then the file named in each section). Rules for every section:
- Derive the right answer from the CR in data/, the Oracle texts and the rulings **before** reading the source's answer or running the engine. Never fit an expected value to the engine.
- A difference is a lead: the engine wrong (fix it generally, with a test), the source wrong or outdated (a dated reason; `https://api.academyruins.com/cr/trace/<rule>` gives a rule's
  edits), or open (research, then a provisional entry). Never change a reading the user decided: report the evidence first in your report.
- Public repositories: `add_repo` with read access, clone outside this repository. Raw data, player names and others' texts are never committed; describe in our own words and link. MIT, 0BSD and
  Apache-2.0 code or data may be translated with its notice kept; Forge's (GPL-3.0) never. At most one request every 3 seconds per site; a refusal, by robots.txt or in answer to a request, is final.
- Record what was compared, item by item, in an index (as docs/rulesguru/index.tsv: id, status, test, note), so that nothing is done twice. Reviewer at effort max.

## xmage-tests-1 (C, section 5): a translator for XMage's tests
`magefree/mage`, `Mage.Tests/src/test/java`: 9,496 tests in a small regular vocabulary (`addCard`, `castSpell`, `attack`, `block`, `setChoice`, `addTarget`, `setStopAt`, `assert...`). Build
`mtg-tools xmage-tests <checkout>`: read each test, play it with `TestGame`'s machinery, compare every assertion; classify passed / failed / can't translate, with the construct that stops it. Then triage
the failures of the first 1,000 that translate. Skip `@Ignore`d tests. gorge-compliance's `cmd/xmageport` did this for another engine (Apache-2.0): read its method and its `known_bugs.tsv` first. Later sessions: the rest.

## xmage-tests-2 and on: the rest of XMage's tests
xmage-tests-1 (Dec 24, its review Dec 25) built the tool and triaged the first 1,000 tests played (`docs/xmage-tests/README.md`). xmage-tests-2 (Dec 25) triaged the other 156
failures (part 1), then taught the tool the classes with other seats, with commanders and with AI help, and triaged what the 727 tests gained showed (part 2).
xmage-tests-3, part 1 (Jan 1) brought the index to XMage's commit eedea43e of Dec 31: it plays 38 of the 52 rows then `harness`, tests that expect a refusal the rules define, `rollbackTurns`, planes, companions, counts of abilities and
casts and activations with other arguments (251 more tests pass), and triaged every difference.
xmage-tests-3, part 2 (Jan 1): values looked up in the game, `runCode`, cards made up for a test, the mana a player could have and payments by hand are played now (README, "What a test can ask for"), which plays 956 more tests, 926 of which
pass (custom cards and effects 238, `currentGame` 221, `getPermanent` 171, a player's own methods 155, `runCode` 83, by hand 17). Every difference is triaged: no row has status `fail`. Left, in this order:
1. What stops the other 976, by the first construct that does. To be left: the classes that play nothing of the rules (`MageTestPlayerBase`, no base class: 246), the AI's own play (167), errors about the test's own words (33), XMage's card
   database (38), its state, screen and bookkeeping (`getGameView`, `getZoneChangeCounter`, watchers, saved states, table events: about 72). Cards we don't support (56: item 3). What could be played, each for few tests: made-up cards and effects
   (88: a static ability with a duration, which no card has, 14; "until end of combat on your next turn", 7, and "as long as it's not your turn, prevent all damage ... to permanents", 3, which our compiler doesn't read; creatures
   that enter attacking 7; cards played from an opponent's hand 6; mana abilities with other costs 7; effects with a class of their own in the test); the ability with which a card is cast, `getSpellAbility` (33: what a split card or an
   Adventure costs and is called); mana of limited use among the mana a player could have (4); the Ring's emblem as an object (3); a payment given up (`MANA_CANCEL`, 3); a mount saddled this turn (3); and about 190 constructs that stop one or two tests each.
2. The rows `harness` (24) each say why: which lands pay a cost (3) or which land of several is tapped (1), none of which the test pays by hand, how XMage's screen lists choices (2) or a text only it shows (4), what only XMage asks or flips (3) or its AI
   chooses (1), what the test itself doesn't say or can't show, a misspelled name included (6), and mana a player could have that the tool can't compare (4: two with too many ways to have it, one with mana of limited use, one written so that it can't be told).
   Open: whether Lady Loki's difference is counted at all when no nonland card was exiled (register `comparison-with-a-missing-object-is-false`: here the missing card counts as 0).
3. Tests of cards we don't support yet (48, and 8 of cards the data doesn't have; `mtg-tools xmage-tests` names the card): run again when they are.

## parun-scenarios-1 (C, sections 1-2): Parun's scenarios
`parun-mtg/parun`, `data/scenarios` (42,132 files; format in its README). `mtg-tools parun-scenarios <checkout>`: the same runner behind a second reader. Triage by rule area; an AI wrote most of
them, so expect wrong ones. Start with those citing the CR on layers, replacement, copies, combat and team variants. Report how many translate, agree, differ, and why.

## other-engines-bugs-1 (C, section 6; D, section 3)
1. `adams-shaun/gorge-compliance`: `docs/upstream-bugs.md` and the verdicts with status `xmage_wrong` or `gorge_wrong`: does our engine do the same? A test for each behaviour no test of ours pins.
2. Magic Online's patch notes, https://www.mtgo.com/news/ (weekly, Oct 2022 on; about 250 fixes stating a behaviour): the same.

## wizards-answers-1 (D, section 2): the rules team's public answers
The three accounts through Bluesky's public API (no account needed). (1) Every register entry, provisional and decided: search the posts for its cards and its words; add what they say, with link and date, to its Why.
(2) The two findings of README.md: an investigator and a skeptic each. (3) The remaining testable answers, about 390, as tests. Statements made off the cuff are strong evidence, not rulings.
Part 1 (Dec 31): the index `docs/wizards-answers/` (549 statements; its README says how to go on). (1): 93 entries have what the posts say, for, against or beside them. (2): Tempt with Bunnies was the user's item 78 (Dec 24, keep); Kalitas's
entry is reworded, `state-between-the-parts-of-one-modified-event` is new and provisional, and state triggers now see the state after every action.
Test batch 1 of (3): Dec 31, its last five rows Jan 1. Part 3A (Dec 31): the researched changes on Palantír of Orthanc, Kain, Deadpool, Gandalf the White, The Ozolith and hexproof from each color. Part 3B (Jan 1): those on the monarch's successor,
Magar, The Celestial Toymaker, Avatar Aang airbent, Sagas, planeswalkers and battles that have no abilities as they enter, Caged Sun, Volrath's Shapeshifter, copied miracle triggers, Raphael, Promising Stairs, Heartwood Dryad and Archmage
Ascension. Every entry that a row names cites its post.
**Left, for fresh sessions, one batch each**: test batches 3 and 4 of (3), the rows of `docs/wizards-answers/index.tsv` with status `open`, by their `batch` column: 86 in batch 3, 95 in batch 4 (batch 1 done with part 1, batch 2 by `wizards-answers-2`, two rows of batch 3 by `rulings-notes-4`, Jan 1). How to go on:
`docs/wizards-answers/README.md`. The posts aren't in the repository: fetch the feeds again (its last section). For each row work out the answer from the CR, the Oracle texts and the rulings first and look for an older test; where the engine
differs, an investigator and a skeptic before anything changes, as in parts 3A and 3B. Never change a reading the user decided.
Left out on purpose: docs/agents/engine-gaps.md, "Left out on purpose by wizards-answers-1".

## question-sets-1 (B, sections 1-3): Name the Rule and No Mercy
110 and 64 questions, whole. Extend rulesguru-1's index, macro and coverage command to several sources (one macro naming the source) instead of adding a macro for each. Then question-sets-2 and on: the Stack Exchange dump
(archive.org; 1,279 questions whose answers quote only current rule text first), leaving out what RulesGuru has.

## turing-machine-1 (C, section 3): the forced game — done
Done: `docs/turing-machine/README.md`. **The normal test run plays 44 steps, not hundreds**: four tapes of 11 steps each (333 turns), which use the whole program between them; one halts. The 301 steps in a row (2,345 turns) are only
played when asked for (`MTG_TURING_STEPS=301`, 2 minutes in a release build), as a step takes 2 seconds in a debug build. The game found no rules bug; the blank symbol's type (Cephalid) no longer exists, so an Octopus stands for it. The review found
two older bugs next to the engine's shortcut the item changed: spells that could be cast weren't offered (Strangling Soot against Umbra Stalker, Wilt in the Heat from the graveyard).
Left: nobody runs the long tape regularly (a scheduled run could, docs/CI.md); each casting copies the whole game to be undone (`docs/agents/engine-gaps.md`); Wheel of Sun and Moon, Wild Evocation, Vigor and Coalition Victory still lack the
round trip.

Build the paper's position directly, run it for hundreds of steps, and compare with a small simulator of the (2,18) machine after each: every token's type, size, color, controller and tapped state. Check each card's current Oracle text
against the paper's (2018 wording) first. The game runs on its own test, bounded to about a minute.

## seventeen-lands-1 (A, sections 1-2): Arena's costs, triggers and combats
1. `cards.csv` and `abilities.csv` as further id maps for `arena-replay`; run the 230 logs again. 2. `mtg-tools lands17`: per card over many games, the mana totals paid against those the engine can reach; triggers missing on either
side; attacks and blocks the engine would refuse. The 16 files under 5 MB first. Attribution: 17lands, CC BY 4.0.
Done and reviewed (Jan 2): `docs/agents/reports/seventeen-lands-1.md`; every disagreement triaged is in `docs/17lands/index.tsv`. 195 of the 230 logs again and 24 replay files (160,588 games): one misreading of ours (Loot, Exuberant Explorer, a verified card; fixed), found by the fourth check, which the review added: what quiet half-turns came to (life, boards, hands). Arena charged {1} too little for one card for a week (Cayth).
Left: files of other sets (the WOE, ONE, BRO, SNC and NEO cards aren't in these), if the user wants them downloaded; a run after a new set comes out. Compare a new report with the index by check and card.

## card-votes-1 (C, sections 1, 7, 8): done Jan 2
`mtg-tools card-votes` ([docs/card-votes/README.md](../../card-votes/README.md), [report](../reports/card-votes-1.md)). Parun's cards came from mtgish's, so those two vote as one beside Forge and phase.rs. The last run's 433 leads have a row each in
`docs/card-votes/index.tsv`. 18 misreadings of ours on 56 cards, 21 of them verified. The leads gave three: "equipped creature" without an article meant any equipped creature (Bilbo's Ring, Power Artifact and 12 more), Word of Undoing could only target its caster's own
creatures, and Phantasmal Mount sacrificed nothing. The review found the others by reading what the comparison leaves out (Mimeofacture, The Cyber-Controller, Cinder Cloud, ...) and by listing one form of ours in all cards beside the texts (Galvanoth, Identity Thief,
Venom, Rose Room Treasurer, Skeletal Swarming, ...). The method finds 19 of 103 old misreadings, so that its leads gave little says nothing about our cards.
Left: no second run over the same cards; after a new set, a run over its cards. Worth an item of its own: more forms, one at a time in all our compiled cards (the report lists those done and not done). Reading the cards that only compile one by one isn't: 152 at random held
no misreading.

## Later, as trials
Forge Commander logs (A, section 4), mage-bench games (A, section 3), about 200 Commander Spellbook combos (C, section 4), Wagic's 719 tests (C, section 9), the judge forum and Cranial Insertion (B, sections 4-5).

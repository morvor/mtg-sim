# cards7-statics: Static abilities, "enters with" and replacement effects: 19 texts / 19 cards (18 unlocked alone)

SCOPE: the 19 unsupported ability texts of `cards7-statics.texts.tsv`, on 19 paper cards that the data refresh of Dec 24 brought.

READ FIRST: `docs/agents/card-support-plan-7.md` (method, order, decisions), the notes in the texts file, and the rulings of each card (`python3 scripts/rulings_batches.py card "Name"`, `python3 scripts/release_notes.py show DIR "Name"`).

FAMILIES (what fails, by the probes of Dec 24):

- `counter-replacement` (2):
  - Dr. Joseph M'Benga: "twice that many of each of those kinds of counters"
  - Lt. Cmdr. Geordi La Forge: "twice that many charge counters on that artifact instead" (with +1/+1 counters on a creature this order of words fails too)
- `enter-with` (5):
  - Zefram Cochrane, Warp Pioneer: "Artifacts you control enter with two additional charge counters on them" and "Spacecraft creatures you control enter ..." compile; "Spacecraft you control enter with" fails
  - Venser, Visionary Traveler: "that wasn't cast from your hand" on the entering creature
  - Dominion Saboteur: "If you do, it enters with additional counters": the same number and kinds the copied permanent has
  - Kira Nerys, Firebrand: "would enter while you control an attacking creature, instead it enters tapped and attacking"
  - Overflow Submatrix: the permission compiles; "enters with a finality counter on it" tied to a spell cast with it
- `trigger-doubling` (2):
  - Dr. Beverly Crusher: a doubled trigger caused by gaining life
  - Lwaxana Troi, Charming Guest: a chosen creature's triggers, for as long as ~ remains tapped
- `event-replacement` (2):
  - Dr. McCoy, Surly Surgeon: destroy replaced by removing counters and healing damage (not regeneration: no tapping, no removal from combat)
  - Flitwing, Lyev Detective: "you may create that many Clue tokens instead"
- `anthems` (5):
  - Hemmer, Fixing What Is Broken: "Spacecraft you control have hexproof" and "During your turn, Vehicles you control have hexproof" compile; the two together ("During your turn, Spacecraft") fail
  - Meatsqueak, Hoard Lord: "get +1/+1 for every seven Foods" compiles; with "For every seven Foods" first it fails
  - Nephilim Epochal: "for each other Nephilim you control and [ability]" fails, "and have flying" too: "Nephilim" is its own plural; the same sentence with Slivers or Merfolk, and "Each Nephilim you control gets ...", compile
  - Extraction Integrant: "Whenever a creature blocks ~, that creature gets ..." fails even alone; here it is quoted, beside a keyword
  - The Muckslinger Gang: "Creature cards in your graveyard get +3/+3" compiles; power and toughness of spells and of the cards in every other zone, and outside the game, fail (CR 109.2a-b, 400.11, 611.3a)
- `restrictions` (3):
  - Quark, Humble Proprietor: "You can't sacrifice": costs that need it can't be paid
  - Jace, Multiverse Architect: the unless-pays form compiles for attacking players; "can't attack Jaces you control"
  - Sulu, Heroic Helmsman: "as though its power were 2 greater" compiles for crewing; "tripled", and stationing

NOTES:

- Several compile with a small change of the words (see the notes): start with those (Zefram Cochrane, Hemmer, Meatsqueak, Jace, Sulu).
- The Muckslinger Gang needs a static ability working on cards in other zones (CR 109.2a-b, 611.3a); Dr. McCoy a replacement of destruction that isn't regeneration.

FILES THIS ITEM OWNS: replacement.rs, layers.rs, static and replacement patterns; new grammar in its own pattern files (`oracle/patterns/statics_7.rs`). Edits to shared core files stay small.

COMMON RULES: those of round 6 (`docs/agents/items/cards6-copies-casting.md`, "COMMON RULES FOR CARD ITEMS") with `docs/agents/round7/` for `round6/` and no `ManualAbility` (every ability compiles; CLAUDE.md). In short: compile first, as grammar that also takes wordings outside the list; the parser refuses what the engine doesn't do exactly; a TestGame test per card with its rulings; each newly supported card reaches the round trip where the renderer allows. Before finishing: `python3 docs/agents/round7/check_plan.py` and 300 random-deck games.

DONE when every text compiles with tested behaviour, or is listed in the report with the reason and what is missing.

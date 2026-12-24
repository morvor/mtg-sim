# cards7-names: Card names shortened to a title and a surname, and mode titles with commas: 11 texts / 11 cards (10 unlocked alone)

SCOPE: the 11 unsupported ability texts of `cards7-names.texts.tsv`, on 11 paper cards that the data refresh of Dec 24 brought.

READ FIRST: `docs/agents/card-support-plan-7.md` (method, order, decisions), the notes in the texts file, and the rulings of each card (`python3 scripts/rulings_batches.py card "Name"`, `python3 scripts/release_notes.py show DIR "Name"`).

FAMILIES (what fails, by the probes of Dec 24):

- `short-names` (9):
  - Dr. Leonard "Bones" McCoy: "Dr. McCoy": title and surname; with ~ in its place the text compiles
  - Captain James T. Kirk: "Captain Kirk"; compiles with ~
  - Commander Raffi Musiker: "Commander Musiker"; compiles with ~
  - Lieutenant Hikaru Sulu: "Lieutenant Sulu"; compiles with ~
  - Dr. Beverly Crusher: "Dr. Crusher"; the sentence splitter also stops at "Dr."; compiles with ~
  - Captain Jonathan Archer: "Captain Archer"; compiles with ~
  - Captain Michael Burnham: "Captain Burnham"; compiles with ~
  - Captain Kathryn Janeway: "Captain Janeway"; compiles with ~
  - Ensign Harry Kim, Operations: "Ensign Kim" ("than Ensign Kim"); compiles with ~
- `mode-titles` (2):
  - Test of Loyalty: mode titles with commas ("Plain, Simple Garak"); compiles without the titles
  - Dathon and Picard at El-Adrel: mode titles with commas ("Temba, His Arms Wide"); compiles without the titles

NOTES:

- CR 201.5c lets a card refer to itself by a shortened name; self_refs.rs already takes first names and words before a comma. Take a title ("Captain", "Commander", "Lieutenant", "Ensign", "Dr.", "Lt.", "Cmdr.") with the surname of the card's own name, and only of its own name. "Dr." is also a false end of a sentence.
- Cards that already compile must not change: run the round trip over docs/roundtrip-passing.txt before and after.

FILES THIS ITEM OWNS: oracle/self_refs.rs, the mode-title rule; new grammar in its own pattern files (`oracle/patterns/names_7.rs`). Edits to shared core files stay small.

COMMON RULES: those of round 6 (`docs/agents/items/cards6-copies-casting.md`, "COMMON RULES FOR CARD ITEMS") with `docs/agents/round7/` for `round6/` and no `ManualAbility` (every ability compiles; CLAUDE.md). In short: compile first, as grammar that also takes wordings outside the list; the parser refuses what the engine doesn't do exactly; a TestGame test per card with its rulings; each newly supported card reaches the round trip where the renderer allows. Before finishing: `python3 docs/agents/round7/check_plan.py` and 300 random-deck games.

DONE when every text compiles with tested behaviour, or is listed in the report with the reason and what is missing.

# cards7-trek: Star Trek mechanics in the forms that fail: assimilate from exile and libraries, differently named lands, creature types among non-Borg creatures, dilemmas counted, beam me up granted: 18 texts / 17 cards (17 unlocked alone)

SCOPE: the 18 unsupported ability texts of `cards7-trek.texts.tsv`, on 17 paper cards that the data refresh of Dec 24 brought.

READ FIRST: `docs/agents/card-support-plan-7.md` (method, order, decisions), the notes in the texts file, and the rulings of each card (`python3 scripts/rulings_batches.py card "Name"`, `python3 scripts/release_notes.py show DIR "Name"`).

FAMILIES (what fails, by the probes of Dec 24):

- `assimilate` (4):
  - Assimilation Assessor: "assimilate target creature" compiles; "a creature card exiled with it" fails (CR 701.72b: from exile onto the battlefield)
  - Borg Cube: as Assimilation Assessor; then "If you can't" (nothing assimilated)
  - Gift of Perfection: "Assimilate one of the creature cards revealed this way" (701.72b, from a library)
  - The Best of Both Worlds: "the Borg assimilated with ~": linked abilities, 701.72c
- `strange-new-worlds` (5):
  - Chief Montgomery Scott: "the number of differently named lands you control" compiles; counters by the kind of the card put onto the battlefield fail
  - Commander Spock: a cast allowed by "that spell's mana value is equal to or less than" a count
  - Ensign Pavel Chekov: the short name first ("Ensign Chekov", cards7-names); then a land card chosen for each opponent among the cards they exiled
  - Seven of Nine, Unassimilated: "unless you control five or more lands" compiles, "differently named" fails in that condition; "Activate only if you control seven or more differently named lands" fails too
  - Seven of Nine, Unassimilated: "base power and toughness become 7/9" with no duration (it lasts indefinitely, CR 611.2a); with "until end of turn" it compiles
- `federation` (4):
  - Jean-Luc, Mon Capitaine: "already control": the creatures entering at the same time aren't counted; "for each creature you control" compiles, "for each creature type among" fails in this place
  - Infinite Diversity: "Copy that card X times"; "three times" compiles
  - Sarek, Federation Ambassador: "a card for every five creature types among non-Borg creatures" (a count divided, rounded down); the count compiles
  - Starfleet Academy: an amount of mana of a chosen color equal to that count
- `dilemma` (2):
  - Captain Benjamin Sisko: "for each dilemma you've faced this turn" (CR 700.17 defines the count too)
  - The Caretaker: only the tense: "if you've faced a dilemma this turn" compiles, "if you faced" fails
- `beam-me-up` (1):
  - Scotty, Miracle Worker: grants beam me up to cards in a graveyard, its cost the card's mana cost; "can't be beamed up" (702.196b)
- `others` (2):
  - The Promise of Kahless: "If you do, return all other Klingon and Warrior creature cards": "all other Klingon creature cards" and "all Klingon and Warrior creature cards" compile; "all other" with two types fails
  - The Beacon of Kahless: mana equal to "the number of opponents you attacked this turn"

NOTES:

- CR 701.72, 702.196, 700.17; the mechanics are in the engine, tested in their plain forms.
- New rulings of Oct 26 cover most of these cards (`python3 scripts/rulings_batches.py open trk trc`); the release notes for the set are about reprints only.

FILES THIS ITEM OWNS: kwa/assimilate.rs, kw/beam_me_up.rs, kw/dilemma.rs, value and condition patterns; new grammar in its own pattern files (`oracle/patterns/trek_7.rs`). Edits to shared core files stay small.

COMMON RULES: those of round 6 (`docs/agents/items/cards6-copies-casting.md`, "COMMON RULES FOR CARD ITEMS") with `docs/agents/round7/` for `round6/` and no `ManualAbility` (every ability compiles; CLAUDE.md). In short: compile first, as grammar that also takes wordings outside the list; the parser refuses what the engine doesn't do exactly; a TestGame test per card with its rulings; each newly supported card reaches the round trip where the renderer allows. Before finishing: `python3 docs/agents/round7/check_plan.py` and 300 random-deck games.

DONE when every text compiles with tested behaviour, or is listed in the report with the reason and what is missing.

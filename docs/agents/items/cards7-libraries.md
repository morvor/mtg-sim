# cards7-libraries: Cards of other players' libraries and hands, casting them, and one-off card moves: 19 texts / 19 cards (19 unlocked alone)

SCOPE: the 19 unsupported ability texts of `cards7-libraries.texts.tsv`, on 19 paper cards that the data refresh of Dec 24 brought.

READ FIRST: `docs/agents/card-support-plan-7.md` (method, order, decisions), the notes in the texts file, and the rulings of each card (`python3 scripts/rulings_batches.py card "Name"`, `python3 scripts/release_notes.py show DIR "Name"`).

FAMILIES (what fails, by the probes of Dec 24):

- `opponents-cards` (10):
  - Brazen Bluff: "That player may exile it. If they don't,"
  - Cmdr. Troi, Outgoing Empath: the opponent's free cast compiles; the pair "If they do, ... If they don't, ..." fails, and "[you] copy that spell"
  - Kuroki, Thief of Talents: the draw compiles; casting "from their hand" fails ("from among those cards" compiles), and so does the pair "If they do, ... If they don't, ..." after "target opponent may" ("Otherwise" compiles)
  - The Ur-Sphinx: "For each player, you may cast a card that player milled this way"
  - Mohiam, Imperial Truthsayer: "the top card of two target players' libraries"; the exiled cards become plotted
  - Vulcan Mind-Meld: two players each look at and exile face down cards of the other's library; each plays the ones they exiled
  - Itazura, Lingering Wick: a secretly chosen number by each opponent (each writes it down, then all are revealed), then "an opponent with the highest number", who casts one
  - Jhoira, Weatherlight Corsair: each sentence compiles alone; "... and lose life ..." makes the last one fail, "and you lose life" makes the whole text compile
  - Alexander, Ship's Fool: "a random opponent" fails, "an opponent chosen at random" compiles
  - Dack Fayden, Helping Hand: all up to "goaded for the rest of the game" compiles; then a different opponent for each permanent, each gaining control of theirs
- `own-cards` (9):
  - Q, Stacking the Deck: a quoted ability granted to a card in exile, with "only if ~ is exiled"
  - The Holodeck: "from outside the game" (CR 100.4, 400.11) joined to the graveyard permission, which compiles
  - Case of the Lost Witness: fails as two sentences of one paragraph; compiles as two paragraphs, or with a comma before "and you may"
  - Niv-Mizzet, Ghost Counsel: "you may pay that much life"; a fixed amount compiles
  - Shai-Hulud: "For each player who controlled a permanent destroyed this way, search your library"
  - Perforator Crocodile: conjures onto the battlefield attached to each creature (`kw/conjure.rs`); see card-support-plan-7.md, Decisions needed
  - Unification: the owner of up to one target creature draws and shuffles it into their library
  - Daniels, Temporal Agent: cost: put ~ from your graveyard on the bottom of your library
  - Starfleet Communicator: a count of Equipment-carrying creatures ("other creatures you control with a Communicator attached to them") as the granted trigger's X, used twice

NOTES:

- Most fail on who does what: another player's "may", the card found for each player, the owner's order. The "an opponent chooses" policy of docs/interpretations applies (the controller picks the opponent).
- Do Case of the Lost Witness, Niv-Mizzet and Daniels first: their pieces nearly compile.

FILES THIS ITEM OWNS: casting.rs, permissions, library.rs, per_player_targets.rs, exile provenance; new grammar in its own pattern files (`oracle/patterns/libraries_7.rs`). Edits to shared core files stay small.

COMMON RULES: those of round 6 (`docs/agents/items/cards6-copies-casting.md`, "COMMON RULES FOR CARD ITEMS") with `docs/agents/round7/` for `round6/` and no `ManualAbility` (every ability compiles; CLAUDE.md). In short: compile first, as grammar that also takes wordings outside the list; the parser refuses what the engine doesn't do exactly; a TestGame test per card with its rulings; each newly supported card reaches the round trip where the renderer allows. Before finishing: `python3 docs/agents/round7/check_plan.py` and 300 random-deck games.

DONE when every text compiles with tested behaviour, or is listed in the report with the reason and what is missing.

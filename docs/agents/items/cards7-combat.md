# cards7-combat: Goading for a duration, combat choices, and players or Auras as the object of an effect: 12 texts / 12 cards (11 unlocked alone)

SCOPE: the 12 unsupported ability texts of `cards7-combat.texts.tsv`, on 12 paper cards that the data refresh of Dec 24 brought.

READ FIRST: `docs/agents/card-support-plan-7.md` (method, order, decisions), the notes in the texts file, and the rulings of each card (`python3 scripts/rulings_batches.py card "Name"`, `python3 scripts/release_notes.py show DIR "Name"`).

FAMILIES (what fails, by the probes of Dec 24):

- `goad` (2):
  - Balefang the Unslayable: "target opponent creates a tapped Baneslayer Angel token." compiles; "The token is goaded for the rest of the game." fails. Trap: "It's goaded ..." compiles after it but goads Balefang, because `token_by_card_name` (`oracle/patterns/r111_tokens.rs`) never sets "it": set `b.it` to the created tokens (`vars::CREATED`) there; "Conjure ... onto the battlefield. It ..." has the same flaw
  - Kang, Suspicious Captain: "~ and that creature are goaded" fails with "for the rest of the game" too; then "for as long as you control ~"
- `combat` (4):
  - Tuvok, Chief Tactical Officer: "reselect which player or permanent that creature is attacking" (CR 508.7)
  - T'Pring, Never Parted: "You may have the chosen creatures fight each other"; then a trigger on creatures that fought this way
  - Merciful Mandate: "you may end the combat phase" compiles alone; "If it's a combat phase" fails (ending it: CR 725.2)
  - Peace in Our Time: "they can't attack this turn" for the player whose turn it is, after their choice to draw
- `players` (5):
  - Teferi's Reproach: "your life total can't change and you gain protection from everything" compiles for you; missing: another player, the other order of the two, "until that player's next turn"
  - U.S.S. Defiant, Mirror Migrant: "it and up to one target creature you control phase out"; two subjects of "phase out" fail
  - Selenia, the Cursed Heart: a token named after its creator, an Aura Curse attached to a player, with a quoted life-loss replacement
  - Olinda the Oblivious: only the verb: 'gains "..." for as long as' compiles, 'has "..." for as long as' fails
  - The Unluckiest Planeswalker: moving Auras attached to you to an opponent of your choice (CR 303.4, 701.3)
- `returns` (1):
  - The Guardian of Forever: "Return that card" for the creature sacrificed as a cost, at the next end step

NOTES:

- Protection and a fixed life total for another player until their turn begins (Teferi's Reproach): CR 702.16, 119.7, 119.8.
- Reselecting what a creature attacks: CR 508.7.

FILES THIS ITEM OWNS: combat.rs, attach.rs, until.rs, per-player patterns; new grammar in its own pattern files (`oracle/patterns/combat_7.rs`). Edits to shared core files stay small.

COMMON RULES: those of round 6 (`docs/agents/items/cards6-copies-casting.md`, "COMMON RULES FOR CARD ITEMS") with `docs/agents/round7/` for `round6/` and no `ManualAbility` (every ability compiles; CLAUDE.md). In short: compile first, as grammar that also takes wordings outside the list; the parser refuses what the engine doesn't do exactly; a TestGame test per card with its rulings; each newly supported card reaches the round trip where the renderer allows. Before finishing: `python3 docs/agents/round7/check_plan.py` and 300 random-deck games.

DONE when every text compiles with tested behaviour, or is listed in the report with the reason and what is missing.

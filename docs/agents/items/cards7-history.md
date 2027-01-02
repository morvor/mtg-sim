# cards7-history: Turn and game history, triggers on unusual events, and spells picked out by order: 16 texts / 16 cards (14 unlocked alone)

SCOPE: the 16 unsupported ability texts of `cards7-history.texts.tsv`, on 16 paper cards that the data refresh of Dec 24 brought.

READ FIRST: `docs/agents/card-support-plan-7.md` (method, order, decisions), the notes in the texts file, and the rulings of each card (`python3 scripts/rulings_batches.py card "Name"`, `python3 scripts/release_notes.py show DIR "Name"`).

FAMILIES (what fails, by the probes of Dec 24):

- `counts` (6):
  - Guinan, Ancient Advisor: "If you put two or more +1/+1 counters on creatures this way"
  - La Forge, Thoughtful as Ever: "each permanent you control that you've put a counter on this turn"
  - First Contact: "the first spell you've cast this game"
  - All Good Things...: "If all cards exiled with ~ share a card type"
  - The Weaver King: "put there from their library this turn" (the plain form compiles)
  - H.M.S. Bounty, Unlikely Timeship: "if you control a Whale" and the extra turn compile; "haven't begun an extra turn this game" fails
- `triggers` (7):
  - Sahir, Visitor in Darkness: two events in one trigger ("and whenever"), damage or life loss of exactly 1; then "the second time this ability has resolved this turn"
  - Matoc, Lavamancer: one trigger for a source's damage at one time, "at least one permanent or player was dealt exactly 2 of that damage"
  - The Madcap Jester: a spell or ability you control exiling cards from an opponent's library; then "those cards"
  - Kai Winn, Faithless Leader: the first half compiles; "or activates an ability of a source with the chosen name"
  - Glava, Five-Advents Mage: a spell or an ability with {X}; then the value of X of an object on the stack becomes 5 (CR 107.3)
  - Chira, All In: "one or more dice" and "flip a coin" compile; "one or more coins" and the random discards, targets and modes as events fail
  - Miss Highwater: "a player who doesn't have a contract counter" and "gets a contract counter" fail; then a trigger for as long as they have one, "when they lose the game" (their permanents are leaving: CR 800.4a)
- `spells` (3):
  - Yume, Chronicler of Valor: granting assist to the first spell each turn compiles; "When you cast that spell, ..." after it fails even with "draw a card", and so does "if another player spent mana to cast it"
  - Võx, Child of the Collective: undaunted as what the next spell has fails, and so do two spells joined by "and", with convoke too (`next_spell.rs`)
  - The Unluckiest Planeswalker: only "this turn" fails: "When you spend this mana to cast an Aura spell, ..." compiles, in a loyalty ability too

NOTES:

- Chira, Glava and Matoc need events the engine doesn't emit in that form; the counts are cheaper.
- Miss Highwater's last trigger looks at what a player controlled as they lost (CR 104.3, 603.10, 800.4a).
- What "a spell or ability you control causes" (Sahir, The Madcap Jester) is `Game::event_cause` (`event_causes.rs`): what its instructions do and what paying its cost does, a mana ability's too
  (register `modified-event-caused-only-by-a-resolving-spell-or-ability`; Dunks's answer there is on Sahir).

FILES THIS ITEM OWNS: triggers.rs, history_query.rs, next_spell.rs, events.rs; new grammar in its own pattern files (`oracle/patterns/history_7.rs`). Edits to shared core files stay small.

COMMON RULES: those of round 6 (`docs/agents/items/cards6-copies-casting.md`, "COMMON RULES FOR CARD ITEMS") with `docs/agents/round7/` for `round6/` and no `ManualAbility` (every ability compiles; CLAUDE.md). In short: compile first, as grammar that also takes wordings outside the list; the parser refuses what the engine doesn't do exactly; a TestGame test per card with its rulings; each newly supported card reaches the round trip where the renderer allows. Before finishing: `python3 docs/agents/round7/check_plan.py` and 300 random-deck games.

DONE when every text compiles with tested behaviour, or is listed in the report with the reason and what is missing.

LEFT OPEN by this item (all 16 cards are verified; no text is left uncompiled):

- Three provisional readings: `random-acts-of-costs-count` (`docs/interpretations/triggers-durations.md`; Chira against the words of her release note,
  a conflict case for the coordinator), `next-a-and-next-b-spell-have-it-once` and `assist-twice-two-helpers` (`docs/interpretations/stack-casting-costs.md`).
- `RandomAgent` never answers `Decision::ChooseNumber`, so nobody helps with assist in random-deck games and Yume's second ability never triggers
  there (docs/PROPERTIES.md, "Numbers asked for"; the review played about 95 games with players who do help: 156 helped, no failure). Answering it at
  random changes the games of every sweep and seed.

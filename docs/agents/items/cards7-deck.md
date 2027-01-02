# cards7-deck: Commander deck construction (rulebreaker), the starting deck, eminence: 6 texts / 5 cards (4 unlocked alone)

SCOPE: the 6 unsupported ability texts of `cards7-deck.texts.tsv`, on 5 paper cards that the data refresh of Dec 24 brought.

READ FIRST: `docs/agents/card-support-plan-7.md` (method, order, decisions), the notes in the texts file, and the rulings of each card (`python3 scripts/rulings_batches.py card "Name"`, `python3 scripts/release_notes.py show DIR "Name"`).

FAMILIES (what fails, by the probes of Dec 24):

- `rulebreaker` (4):
  - Maular, the Next Evolution: cards of a mana value of any color identity (`commander_rules::ANY_IDENTITY` has groups of types)
  - Grizzlegom, Hurloon Hero: any land cards
  - Tolabow, Loch Rascal: a chosen color added for instant and sorcery cards
  - Whtz, the Bibliophile: no maximum deck size (CR 903.5a)
- `starting-deck` (1):
  - Whtz, the Bibliophile: "if you had 200 or more cards in your starting deck"
- `eminence` (1):
  - Sahir, Visitor in Darkness: "This ability triggers only if ~ is in the command zone or on the battlefield"

NOTES:

- `commander_rules::ANY_IDENTITY` holds the rulebreaker abilities that compile (Seluma, The Everforger, Valko Indorian): widen its data (mana value, any land, a chosen color for some card types), and `deck.rs` for the size.
- None of these cards has a ruling. The release notes for Seluma, Light of Aysen (ce634409, 78b1217f) and Valko Indorian (0426e399) are the official word on rulebreaker: read them first.

FILES THIS ITEM OWNS: commander_rules.rs, deck.rs, oracle/patterns/r903_commander_deck.rs; new grammar in its own pattern files (`oracle/patterns/deck_7.rs`). Edits to shared core files stay small.

COMMON RULES: those of round 6 (`docs/agents/items/cards6-copies-casting.md`, "COMMON RULES FOR CARD ITEMS") with `docs/agents/round7/` for `round6/` and no `ManualAbility` (every ability compiles; CLAUDE.md). In short: compile first, as grammar that also takes wordings outside the list; the parser refuses what the engine doesn't do exactly; a TestGame test per card with its rulings; each newly supported card reaches the round trip where the renderer allows. Before finishing: `python3 docs/agents/round7/check_plan.py` and 300 random-deck games.

DONE when every text compiles with tested behaviour, or is listed in the report with the reason and what is missing.

SAHIR, VISITOR IN DARKNESS: **done by `cards7-history` (Dec 31)**, which landed second: the card is verified, and `sahir_the_damage_of_the_eminence_ability` (`tests/cards/history_7_causes.rs`) plays the two abilities together. The note it worked from (for whoever lands second, this item or `cards7-history`): this item compiles only the eminence ability, tested by `tests/cr/r113_006b_triggers_only_if_command_zone.rs` on a creature with that ability alone. Once both of Sahir's texts are on the branch the card is fully supported: check `mtg-tools roundtrip` for it, sweep it (`mtg-sim --every-card --names` with its name) and refresh its row of `docs/verified-cards.tsv` as in CLAUDE.md, "Incremental refresh". A game test of the two abilities together belongs there too: the damage of the eminence ability on the battlefield is "exactly 1 damage to you" from a source you control, so it puts a +1/+1 counter on Sahir. One counter, says the release note d53e9de6 (cite it): the loss of 1 life comes from the rules, not from the ability. An unofficial blog disagrees and has it trigger twice when a spell or ability makes the source deal the damage, this ability included (S. Matthee, Nov 14, 2026, https://blogs.magicjudges.org/nametherule/uub-mbc/); it proposes an erratum for the outcome the note describes. The note is Wizards' and stands; the post is evidence for the register entry of `cards7-history`, if it makes one.

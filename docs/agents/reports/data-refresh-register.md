# Data refresh of Dec 24, 2026: what changed on cards a register entry names

Scryfall's files of 2026-12-24 against those of 2026-09-24. The cards are the ones an entry of `docs/interpretations/` names in any
field. All the changed and new rulings of the other cards (479 texts that are new, 36 card-and-text pairs withdrawn) were read too.

**Nothing contradicts a reading the user decided.** Five rulings support one, below; two Oracle texts changed, on digital-only cards.

## Rulings that bear on an entry

| Entry (status) | Card and date | The ruling | What it says about the reading |
|---|---|---|---|
| `could-produce-with-an-x-in-the-cost` (provisional; user kept it Dec 24) | Reflecting Pool, 2025-07-25, replaces the one of 2008-05-01 | "Reflecting Pool's ability checks the effects of all mana-producing abilities of lands you control, but it doesn't check their costs or legality." | Supports it: "or legality" is new, and wider than what the entry quoted. The entry now quotes this one. |
| `who-faces-a-dilemma` (decided by the user, Dec 23) | Seven of Nine, 2026-10-07 | "As long as you choose one or more modes for a spell or ability, you've faced a dilemma. It doesn't matter if that spell or ability goes on to resolve or not." | Supports part 4. Known to the entry from the release notes; now in `data/`, so tests can cite it. |
| the same | Cmdr. Troi, Outgoing Empath, 2026-10-07 | "Notably, you didn't choose a mode for the copy and this doesn't count as facing a dilemma." | Supports part 3 (copies). |
| `history-counts-players-who-left` (decided by the user, Nov 5) | Own the Day, 2026-10-07 | "Opponents you attacked this turn that left the game later in the turn are still counted by battlefront abilities." | Supports it, against Gnoll War Band's ruling. |
| `this-turn-delayed-triggers-end-with-until-end-of-turn-effects` (decided by the user) | Dr. Leonard "Bones" McCoy, 2026-10-07 | "For the second mode, if the chosen creature dies after the end step of the turn begins (including during the cleanup step of that turn), the delayed triggered ability that returns it to the battlefield will trigger at the beginning of the end step of the following turn." | Supports it: the delayed ability still works during the cleanup step. |
| `other-than-trigger-object` (decided) | Roiling Canopy, 2026-08-21 | "If it was, Roiling Canopy's count isn't affected; if it wasn't, Roiling Canopy's count goes down by one." (whether the Forest that left was the one that made the ability trigger) | Supports it. |

Withdrawn, and named by an entry:

- **Mutavault, 2008-04-01**: "Although Mutavault has all creature types while it's animated, it does not have the changeling keyword
  ability." No longer among Mutavault's rulings, on Gatherer either. The Oracle text still says the same, so nothing changes for
  `changeling-cda-only`. Logged in `docs/RULING_DISCREPANCIES.md`, "Withdrawn rulings".
- **Reflecting Pool, 2004-10-04**: "Any replacement effects are considered by Reflecting Pool when determining the types of mana a land can
  produce." 106.7 says it itself. Logged there too.

Oracle texts: Saiba Syphoner (`replacing-instructions-run-as-the-effect-applies`; now "shuffle it into its owner's library instead", which
fits the reading), Snarlfang Vermin (`that-opponent-fixed-as-it-triggers`) and Underbridge Warlock
(`once-only-delayed-trigger-waits-past-a-false-intervening-if`): digital-only cards, and the last two changes are templating.

New rulings with no bearing on the entry that names the card: Blood Crypt, Breeding Pool, Overgrown Tomb, Stomping Ground (what "two basic
land types" means), Countersculpt (empower Jace), Extrapolate the Impossible (cards from outside the game), Right of Vengeance (who creates
the token), Uldaros Theorix ({X} is 0).

## Rulings on other cards that come near an open entry

- **Draconic Visitor, 2026-08-21**, beside `entry-types-added-after-what-the-effect-says-it-is` (provisional; user: keep, unresolvable):
  "If you create a nonartifact token that will be an artifact as it enters the battlefield, perhaps because of an effect such as that of
  Mycosynth Lattice, Draconic Visitor's effect doesn't apply to that token's creation. (This is because Draconic Visitor's effect modifies
  how the tokens are created, and Mycosynth Lattice's effect doesn't apply until you consider how the tokens are entering the
  battlefield.)"
  It orders a token-creation replacement against Mycosynth Lattice, not the two parts of one entry, so it doesn't decide the entry.

## Oracle text that changed what a card does

- **Werewolf Pack Leader** (no entry): "... gains trample, and isn't a Human" is now "... gains trample, and is a Werewolf". It sets the creature types (205.1a), so a
  type the creature had gained goes too. The compiler reads "is a [type]" as a later predicate of such a sentence.

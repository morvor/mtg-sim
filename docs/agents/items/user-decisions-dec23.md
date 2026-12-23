# user-decisions-dec23: the user's answers to decisions brief 2

The user answers `docs/agents/reports/decisions-brief-2.md` in groups of five, in chat, from Dec 23, 2026.
This file records each answer as it comes in. **Not started**: new work is on hold until the user says to resume.

When it runs: for each row, implement the change (switches), mark the register entry decided "by the user"
with their words and the date, update its tests, and make the brief's "Corrections to make in the register".
Regenerate with `mtg-tools interpretations --write`.

## Answers

| Row | Entry | Answer | The user's words, date |
|---:|---|---|---|
| 93 | `damage-life-loss-per-source` | switch: one loss of life per player for all damage dealt at once, the total | "Accept all five", Dec 23 |
| 46 | `reflexive-trigger-per-specified-token` (its "If you do" remark of Nov 12) | switch: follow CR 118.12, "if you do" holds though the action was replaced; "When you do" stays as decided. Unblocks `if-you-do-replaced-action` | "Accept all five", Dec 23 |
| 104 | `land-play-replaced-into-another-zone` | switch: the land was played in both cases (exile and graveyard); "if you played a land this turn" must agree | "Accept all five", Dec 23 |
| 98 | `who-faces-a-dilemma` | keep parts 1-3; switch part 4: a triggered ability removed after its modes were chosen still counts | "Accept all five", Dec 23 |
| 95 | `together-targets-replaced-by-the-first-group` | switch: keep the first targets chosen that can fit and ask the player to complete the group | "Accept all five", Dec 23 |
| 29 | `minimum-total-cost-counts-symbols-before-the-ways-are-applied` | switch: a symbol announced as 2 life isn't mana for Trinisphere's minimum (Gitaxian Probe: {3} and 2 life); a {2/G} paid with {G} counts as one | "I accept all except 45 - a player may only shuffle their own library", Dec 23 |
| 42 | `legend-rule-groups-shared-names-transitively` | switch: by name; for each shared name one permanent is kept, and one not kept for every name it shares goes | "I accept all except 45 - a player may only shuffle their own library", Dec 23 |
| 45 | `shuffle-instead-shuffled-by-the-owner` | **keep**: the card's owner shuffles it into their library | "I accept all except 45 - a player may only shuffle their own library", Dec 23 |
| 83 | `range-player-damage-events` | switch: only the damaged player must be in range, as for permanents | "I accept all except 45 - a player may only shuffle their own library", Dec 23 |
| 82 | `range-damage-received-events` | keep (presented as confirmed by row 83) | "I accept all except 45 - a player may only shuffle their own library", Dec 23 |
| 12 | `entering-event-includes-its-controller-for-range` | switch: only the entering permanent must be in range (a battle through its protector) | "I accept all except 45 - a player may only shuffle their own library", Dec 23 |

## Notes

- **Row 45.** The reason given ("a player may only shuffle their own library") is recorded as the reason for this
  row only. It isn't true in general: CR 721.3d (an Omen spell's controller "shuffles it into its owner's
  library") and the rulings of Green Sun's Zenith (2016-06-08) and Elixir of Immortality (2011-09-22) have a player
  shuffle another player's library. So `shuffle-into-owners-library-by-the-instructions-player` (row 52) doesn't
  change unless the user says so. Told the user on Dec 23.

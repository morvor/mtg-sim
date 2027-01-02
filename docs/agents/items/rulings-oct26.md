# rulings-oct26: the rulings the data refresh of Dec 24 brought

WHY: the refresh added 486 ruling texts that no test covers (492 OPEN with the 6 there were before; `python3 scripts/rulings_batches.py summary`),
and 619 card notes that Wizards published and Scryfall lacks (`docs/release-notes/README.md`). The script regrouped every text into 230 batches, so
**a batch id (P001 ...) no longer names the texts it named before Dec 24**, and the new texts are spread over 162 of them, one to thirteen in each.
So they are worked by set, not by batch.

Each item is a rulings batch in every respect (the "Rulings batch" brief in docs/agents/worker.md). Tests go in
`crates/mtg-engine/tests/rulings/r_oct26_<n>.rs`. Its texts:

| Slug | Texts | How to list them |
|---|---:|---|
| `rulings-oct26-1` | 144 | Reality Fracture and its Commander decks: `python3 scripts/rulings_batches.py open fra frc` |
| `rulings-oct26-2` | about 117 | Star Trek, cards from A to K: `python3 scripts/rulings_batches.py open trk`, the first half |
| `rulings-oct26-3` | about 116 | Star Trek, the second half |
| `rulings-oct26-4` | 115 | Star Trek Commander and the few others: `python3 scripts/rulings_batches.py open`, what is left after 1 to 3 |
| `rulings-notes-1` | 160 | release notes, batches N01 and N02 (Marvel Super Heroes) |
| `rulings-notes-2` | 160 | N03 and N04 (Marvel Super Heroes) |
| `rulings-notes-3` | 160 | N05 (Marvel Super Heroes) and N06 (Marvel Super Heroes, Mystery Booster Commander Edition) |
| `rulings-notes-4` | 139 | N07 and N08 (Mystery Booster Commander Edition, Reality Fracture, Star Trek) |

Order: after the `cards7` items, which make the cards playable (docs/agents/card-support-plan-7.md); 1 and the notes on Marvel Super Heroes don't
depend on them.

Read first:

- `docs/agents/reports/data-refresh-register.md`: the new rulings that bear on register entries. The dilemma tests
  (`tests/cr/r700_017_dilemma.rs`) can now cite Seven of Nine's and Cmdr. Troi's rulings, and `history-counts-players-who-left` Own the Day's.
- Many of the notes repeat a ruling in new words ("If a creature has {X} in its mana cost, X is 0 ..."): cite the note in the test that covers the ruling, if
  the card's wording is the same. The wording that differs is where the bugs are: Dauthi Voidwalker's note says "own" where the ruling says
  "control", and Chaos Warp's adds battles to the permanents that can enter.
- Draconic Visitor's ruling (a token-creation replacement doesn't see what Mycosynth Lattice will make of the token) is worth a test by itself.

## Left open by rulings-oct26-1

18 texts of three cards that aren't supported yet; whoever makes the card playable takes its rulings (`python3 scripts/rulings_batches.py card "Name"`):

- Teferi's Reproach (cards7-combat): 15 texts, on protection from everything, a life total that can't change and phasing, for another player. **Cited by cards7-combat (Dec 31).**
- The Ur-Sphinx (cards7-libraries): 2 texts, a Sphinx that enters attacking and casting the milled cards as the ability resolves.
- Niv-Mizzet, Ghost Counsel (cards7-libraries): 1 text, one trigger for each creature with lifelink.

## Left open by rulings-notes-1

None: all 160 notes of N01 and N02 are cited.

The three small things the review saw next to its fixes of what is offered (a "you may exile it" about what's gone, and the numbers asked when
counters are moved) are done: rulings-notes-3, register `impossible-choice-options-not-offered`.

One note's words don't match its card: Bruce Banner // The Incredible Hulk, `3b3c2076`. It speaks of several +1/+1 counters where the Oracle text (and
the card's text in the same release notes) puts one on him. It looks like a leftover of an earlier version of the card. What it is about (the Hulk is
gone, so he gets no counters, and the additional combat phase comes all the same) agrees with the card and is tested in `r_notes1_combat.rs`; another
test there has him get one counter. `docs/RULING_DISCREPANCIES.md` takes only rulings that are in `data/`, quoted verbatim, so the note goes there once
Scryfall has it.

## Left open by rulings-notes-2

None: all 159 open notes of N03 and N04 are cited.

## Left open by rulings-notes-3

None: of the 157 notes of N05 and N06 that were open, 154 are cited and 3 exempt.

Two kinds of question are still asked though nothing can come of them, and were left, since nothing goes wrong (register
`impossible-choice-options-not-offered`; played out on Jan 1):

- "You may cast" what can't be cast, where the effect does something before the casting: Tinybones, the Pickpocket (mana of any type can be spent on
  it) and Extract Brain. `can_offer` (`draw_rules.rs`) judges only an offer that is the casting alone; for Tinybones it would have to be judged with
  that mana.
- An instruction about all of something when there is none: Absorb Identity without Shapeshifters, Fell Shepherd without such creature cards. They
  count as possible, as the exiling of an empty hand does (Moonring Mirror, Duplicity: then "if you do" holds).

## Left open by rulings-notes-4

Of the 82 notes of N07 and N08 that were open, 80 are cited, 1 is exempt (`92d79c51`, where Tsagan was first released) and 1 stays open:

- Pearl Collector, `6d0b4fcc`: how long a perpetual change lasts. "Perpetually" is deferred (`docs/DEFERRED.md`), and the Collector's last ability is the
  one part of it that isn't supported. Its other notes are tested. Whoever supports "perpetually" plays this one: a creature given lifelink by that ability
  still has it after it was discarded, died, returned to hand, or was exiled and came back.

Two cards are named Joven and Chandler: the note `a1524012` is about the Mystery Booster one, which `card("Joven and Chandler")` gives, not the playtest card of
the set `unk` (backup 2), whose text a search of `data/oracle_cards.jsonl.gz` by name finds as well.

## Left open by rulings-oct26-2

3 texts of two cards that weren't supported yet, both of cards7-history. **Cited by cards7-history (Dec 31), whose tests play the results below and the row
for Võx.** The results to expect, worked out from the rulings and the CR before any run:

- All Good Things... (2 texts). The chapter IV ability looks at the cards exiled with this Saga (607.2a) that are still in exile as it resolves:
  - 10 life with no card, with one, and with two or three that have one card type in common (Grizzly Bears, Memnite and Dryad Arbor: creature); 0 for
    Grizzly Bears, Memnite and Shock. Cards that Pull from Eternity takes out of exile in response no longer count: of Grizzly Bears, Shock and Forest,
    taking Shock out leaves 0 life, taking Shock and Forest out 10, taking all three out 10. A card exiled by anything else never counts.
  - 0 for Memnite, Nyxborn Wolf (enchantment creature) and Bow of Nylea (enchantment artifact): each two share a type, but no type is common to all three.
  - Card types only: 10 for two battles, two planeswalkers or two kindred cards of different other types (Tarfire and Bitterblossom); 0 for Isamaru and
    Karakas (legendary), Ohran Viper and Snow-Covered Forest (snow), Tarfire and Goblin Piker (Goblin), Xenobotanist (a Vulcan) and the land Vulcan.
- H.M.S. Bounty, Unlikely Timeship (1 text). With a Whale, and Stranglehold under an opponent's control, the extra turn of a hit is skipped (614.10), and the
  opponent's turn comes next; so it goes for a second hit. With Stranglehold gone, the next hit gives an extra turn, which begins; from then on hits (in the
  extra turn, and in later turns) only draw the card.

Also: Võx, Child of the Collective (cards7-history) shares the ruling on total costs that is cited with Cloak and Phaser and six other cards
(`tests/rulings/r_oct26_2_spells.rs`, `increases_come_before_reductions_and_the_mana_value_stays`), with a reduction worded in its own way (undaunted
given to the next spells). Once Võx compiles, add a row to that test: in a game with two opponents, Steel Golem ({3}) costs {1}, and {2} with Sphere of
Resistance; its mana value stays 3.

## Left open by rulings-oct26-3

2 texts of one card that isn't supported yet; whoever makes the card playable takes its rulings:

- Peace in Our Time (cards7-combat): 2 texts, the intervening "if" checked at the beginning of the upkeep and again on resolution, and the counters it had
  when it was last on the battlefield if it left in response. **Cited by cards7-combat (Dec 31).**

## Left open by rulings-oct26-4

Nothing of its own. Star Trek Commander's texts are all cited (Merciful Mandate's and U.S.S. Defiant's by cards7-combat, with further situations in
`tests/rulings/r_oct26_4_mandate.rs`), and so is Oracle of the Alpha's joke about Yargle. The review found the cards' neighbours less right than the cards:
copies of merged, flipped and double-faced permanents (`tests/cr/r731_merging_and_copying.rs`, `tests/rulings/r_oct26_4_review.rs`), of Rooms (a door unlocked later) and with a Room or a flip card under another
component (`card_parts.rs`), and cards revealed instead of a draw (`tests/actions/a701_020_reveal.rs`). The 6 texts still OPEN are older ones, each with its
reason in `docs/rulings-uncovered.tsv`: Attempted Murder, Clown Car, Drop Tower, Invoke the Firemind, Lore Seeker and Tenacious Pup.

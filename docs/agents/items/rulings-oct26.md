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

- Teferi's Reproach (cards7-combat): 15 texts, on protection from everything, a life total that can't change and phasing, for another player.
- The Ur-Sphinx (cards7-libraries): 2 texts, a Sphinx that enters attacking and casting the milled cards as the ability resolves.
- Niv-Mizzet, Ghost Counsel (cards7-libraries): 1 text, one trigger for each creature with lifelink.

## Left open by rulings-oct26-2

3 texts of two cards that aren't supported yet, both of cards7-history; whoever makes the card playable takes its rulings. The results to expect, worked
out from the rulings and the CR before any run:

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
  when it was last on the battlefield if it left in response.

## Left open by rulings-oct26-4

6 texts of two cards that aren't supported yet, both of cards7-combat; whoever makes the card playable takes its rulings (and removes their rows from
`docs/rulings-uncovered.tsv`):

- Merciful Mandate (4 texts). `tests/rulings/r_oct26_4_mandate.rs` already plays them out with a custom card worded "Untap all creatures you control. You may
  end the combat phase.": make `the_card` return the real card and add the `ruling!` lines. The process step by step is
  `merciful_mandate_ends_the_combat_phase_step_by_step`; triggers during it `what_triggers_as_the_phase_ends_waits_for_the_next_phase`; "at end of combat"
  `abilities_that_trigger_at_end_of_combat_dont`; the later combat, main phase and end step `the_phase_after_an_ended_combat_phase`; the skipped main phase
  and end step `a_skipped_main_phase_after_the_ended_combat_phase`. Outside a combat phase the player must not even be asked (the real card's "If it's a
  combat phase"); the test only checks that nothing ends.
- U.S.S. Defiant, Mirror Migrant (2 texts). The results to expect:
  - Its ability goes on the stack without a target if none is chosen, and only the Defiant phases out. With a target (Grizzly Bears), both do, with what is
    attached to them. If the Bears are gone, or P0 doesn't control them any more, as it resolves, the Defiant stays phased in; with no target it can't fail
    that way. If the Defiant has left in response, the Bears phase out alone.
  - No "leaves the battlefield" or "enters" ability triggers for either as they phase out or in: not the Defiant's own, nor Soul Warden's or Elvish
    Visionary's, nor that of an Oblivion Ring that is phased out (the card it exiled stays in exile). A token comes back.

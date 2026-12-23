# engine-fixes-dec23-2: what the online research turned up in the engine

The research on brief 2's rows (docs/agents/reports/online-research-dec23.md, by row) named these. The first two were confirmed by reading the code, the rest are suspicions: reproduce
each with a test on real cards first; if the engine is already right, keep the test and say so. Cite the rule and the rulings.
1. Row 19, Ogre Enforcer: `survives_lethal_damage` (crates/mtg-engine/src/game_rules.rs) sums each source's damage from events and counts wither and infect damage, which is never marked
   (120.3d, 702.80a), so 2 wither damage from one source plus 1 each from two others wrongly kills it. Track the damage marked by each source exactly (regeneration, damage that stays past cleanup,
   healing), and update the entry `single-source-lethal-damage-from-this-turns-damage`: the exact count is what the card says, so no shortcut is left to decide.
2. Row 26, Word of Command: `choose_lands_to_tap` (crates/mtg-engine/src/player_control.rs) keeps offering lands although the mana of those already tapped isn't spent. The Oracle text allows a mana
   ability only if its mana is spent on the card or on another land's mana ability. Callum Milne's answer (in the report) gives what is legal: two Mountains under Gauntlet of Might for Blood Knight,
   five Swamps for Crystal Quarry. The policy entry itself stays.
3. Row 90's check: Vesuva (or Thespian's Stage's like that enters as a copy) copying Lotus Vale or Heart of Yavimaya: the "sacrifice ... instead" effect mustn't lose the copy. (Row 90's own question
   waits for the user: don't change it.)
4. Row 106's check: a player who looked at library cards stops seeing them in mtg-api observations once the library is shuffled or the cards are moved out of their sight.
5. Row 4's check: excess damage from a noncombat source with deathtouch (Aegar, the Freezing Flame and similar): 120.4a and 702.2c against the cards' rulings.
6. Row 8's check: cipher (702.99c) once the card has left exile, against Daniel Kitachewsky's 2013 answer in the report. If the CR text leaves it open, register it provisional; don't switch.
7. Row 9's check: with an opponent's Vorinclex, Monstrous Raider, a creature chosen to get one +1/+1 counter "and is kept" (the entry's cards) stays although no counter is put on it.
8. Row 77's check: You Will Know True Suffering makes one choice of commander for its mana value, for all the creatures it damages (2024 ruling).
9. Row 44's check: Genesis Ultimatum, Knickknack Ouphe and other choices of several cards don't offer an Aura that couldn't enter (rulings in the report; 608.2d).
10. Row 84's check: `claim_damage` (crates/mtg-engine/src/simultaneous.rs) gives a whole increase to the first player's part (4, 1, 1 for Furnace of Rath instead of 2, 2, 2). If no card reaches it,
   fix it only if it's small.
Don't implement any switch the report recommends for the rows themselves: those wait for the user. Reviewer at effort max on every fix. Re-sweep the cards touched (`--names`, --threads 2). Notify.

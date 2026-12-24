# engine-fixes-dec23-6: what engine-fixes-dec23-4 and verified-gap-4 left

From docs/agents/engine-gaps.md. Each with a regression test on real cards (rule and rulings cited); strike it from its list when done.
1. "Destroyed this way" counts a melded permanent as two (713.8e): Fumigate, Fracturing Gust, Multani's Decree, Hellion Eruption, God-Eternal Bontu. Check all 213 cards that count this way: objects or cards.
2. Kusari-Gama's defending player when the equipped creature isn't attacking and there are several (508.5a: the controller chooses). (engine-fixes-dec23-5, which changed defending_player.rs, has landed.)
3. A discarded card Library of Leng puts on top of the library has undefined characteristics (701.9c) for the spell or ability that had it discarded too (about 80 cards).
4. Cursed Mirror that copied Primal Clay or Primal Plasma: the choice's card type. Whether the choice outlasts the copy effect: read the rulings and research online first; provisional if open.
5. Draws replaced: Trade Route Envoy, Mr. Foxglove, Transcendent Archaic; the same reading for Puppet Master, Courier of Comestibles (Expand the Sphere done, Dec 24; register `put-a-card-this-way-asks-where-it-went`, item 39 of
   the user's list: don't change the reading).
6. Kynaios and Tiro of Meletis with Worms of the Earth; a merged permanent with a double-faced token component turned face down (731.2j, 712.13); the two effect lists that can drift apart
   (`as_enters_moves_objects`, `effect_reach`).
7. Speed only: Morphic Tide and Over the Top compile slowly in debug builds.
8. "Left by engine-fixes-dec23-3": Vega, the Watcher and similar ("from anywhere other than your hand") with a spell cast from an opponent's hand.
9. "Left by engine-fixes-dec23": two Basal Slivers (a spell offered whose cast is reversed), and the payable spells not offered, the ones that ordinary cards meet first (Izzet and Golgari Signet together).
10. "Left by engine-fixes-dec23-5": the first five, which can make mtg-api miss or fail a castable spell.
Reviewer at effort max. Re-sweep the cards touched (`--names`, --threads 2). Notify.

# engine-fixes-dec24-2: what leftovers-dec23-1 left

From docs/agents/engine-gaps.md, "Left by leftovers-dec23-1 (Dec 23)" (read it for the details). Each with a regression test on real cards (rule and rulings cited); strike it from the list when done.
1. Harmonize and "its mana cost reduced by {2}" try each half of a monocolored hybrid symbol (Songcrafter Mage with Flame Javelin; Flash with Magmablood Archaic), as `hybrid_halves::reduced` does
   (`hybrid-half-for-a-reduction`, decided by the user).
2. Improvise, delve and assist can pay the generic half of such a symbol (Spectral Procession with Inspiring Statuary; Flame Javelin with Teval). 107.4e, 702.126a, 702.66a.
3. Atalya, Samite Master: the greatest X offered. 4. Crypt of Agadeem counts the card being cast from the graveyard. 5. Foraging under Yasharn and with Thornvault Forager; one creature both tapped and sacrificed for a cost.
6. The costs reference (a clean-room subagent with a rules-only brief): 601.2g for a cost without mana; a great X makes it slow (costs-diff over the tests takes about 19 minutes: aim for under 5).
7. Slow or endless games with Horn of Gondor and Nethergoyf (M).
Then costs-diff over the engine's tests on the final code (not repeated after leftovers-dec23-1's last merges).
8. From rulesguru-1: the `Effect::Move` arm in simultaneous.rs lacks the filter the other arms got (no card reaches it: fix it or remove the arm); Magister of Worth with Hidden Horror, a sacrifice-and-return loop past the
   60-second limit in the sweep (a registered known loop, or a bug?); docs/verified-cards.tsv for Phyrexian Ingester and Bioplasm, which now pass the round trip.
9. From docs/agents/engine-gaps.md, "Left by judge-audit-3": Mutalith Vortex Beast flips, draws and deals damage opponent by opponent; two errors in Grand Melee about the other turn markers' stacks when a player leaves. (Starving
   Revenant waits for item 78 of user-list-dec23.md.)
10. From docs/agents/engine-gaps.md, "Left by the review of data-refresh": a targeting restriction takes a "When you cast this spell" trigger for a spell (Spectral Shield wrongly stops Ulamog's trigger; Shanna wrongly allows it).
11. From research-settled-1 (docs/agents/reports/research-settled-1.md, "Left"): `Game::ask_entities_together` asks when only one choice is possible, against `questions-only-for-a-choice` (decided): engine-wide; Sword-Point Diplomacy's
   controller orders its cards (its ruling).

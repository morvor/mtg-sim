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
   Revenant: done by deep-review-dec24.)
10. From docs/agents/engine-gaps.md, "Left by the review of data-refresh": a targeting restriction takes a "When you cast this spell" trigger for a spell (Spectral Shield wrongly stops Ulamog's trigger; Shanna wrongly allows it).
11. From research-settled-1 (docs/agents/reports/research-settled-1.md, "Left"): `Game::ask_entities_together` asks when only one choice is possible, against `questions-only-for-a-choice` (decided): engine-wide; Sword-Point Diplomacy's
   controller orders its cards (its ruling).
12. From rulesguru-3 (docs/agents/items/rulesguru.md, its note): a permanent entering together with one whose "as this enters" effect pays life or discards triggers on that (Vilis, Broker of Blood with Phyrexian Processor; Bone Miser
    with Heightened Awareness). No test or entry pins it: 603.6d and 603.10 for it, Shimatsu the Bloodcloaked's ruling perhaps against. Research it online, then a test and an entry (provisional unless a source settles it).
13. No re-sweep followed rulesguru-3's two engine fixes (batches of entering permanents; Phylactery Lich): sweep the cards with "as ~ enters" effects and "one or more ... enter" triggers.
14. From diff-triage-3 (last section of docs/agents/engine-gaps.md): a mana ability that costs mana is planned only when nothing else pays (Zealous Persecution with Plains, Fetid Heath and Blood Pet sacrifices the Pet); City of Brass's damage
    isn't counted as a price; two permanents sacrificed where a third alone would do (Night's Whisper with two Blood Pets and Blood Vassal); the clumsy questions listed there. The layer, combat, stack and replacement comparisons over
    the whole suite's records weren't rerun after its last merge.
15. From user-decisions-dec23-d (docs/agents/engine-gaps.md): the layer code's time grows with the cube of many equal copies (Primal Vigor with Chrome Dome, a hang in the sweep; the note has a proposal): fix it, re-sweep the card, layers-diff.
16. From the same: Lim-Dûl the Necromancer's returned creature isn't a Zombie as it enters (611.2e; after deep-review-dec24, whose point 1 changes that code); activated abilities whose cost depends on the target aren't narrowed to targets that can be
    paid for, nor is Urgent Necropsy's evidence.
17. From other-engines-bugs-1: Dance with Calamity with an empty library keeps asking (about 100 times); Eye of the Storm asks twice whether to cast a copy; Taskmaster copying the same creature again: whether its power-up ability can be used once more
    (602.5c supports that it can't): research it online, then a test and an entry (provisional unless a source settles it).
18. From docs/agents/engine-gaps.md, "Left by the review of engine-fixes-dec24-1" (points 1-5 there): "If damage would be dealt to you/~, ... instead" is applied for each source, against Force Bubble's (2004-10-04) and Pariah's (2024-04-12) rulings (18
    cards); life paid isn't offered to effects that replace losing life (119.4, 118.11); Rain of Gore misses life gained through an effect a resolved spell left; `players_win` clears `losing_simultaneously` inside an outer scope; clumsy questions. Point 6
    there, a nightly property "the same damage in two orders", if it's cheap.

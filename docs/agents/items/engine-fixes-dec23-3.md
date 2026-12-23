# engine-fixes-dec23-3: bugs the second research round suspects

Found by reading the code while researching the register (Dec 23), not by running it. None depends on a reading the user still has to decide. Reproduce each with a test on real cards first; if the
engine is right, keep the test and say so. Cite the rule and the rulings; the links are where the researcher read the answer: read them yourself before relying on one.
1. **Crash.** Two Comeuppances, one on each side (also two Channel Harms with both players always saying yes): `deal_damage_batch` and `run_post_replacement_effects` call each other without a bound,
   probably a stack overflow. A mandatory endless loop is a draw (104.4b); an optional one must end by a choice.
2. **Surveil (and scry-like "keep on top").** Surveil 3, put Nexus of Fate into the graveyard, keep two on top: Nexus shuffles itself into the library and the kept cards are shuffled with it, because
   `perform` in crates/mtg-engine/src/scry_rules.rs calls `put_on_top` before the move to the graveyard. They stay on top (701.24g; https://apps.magicjudges.org/forum/topic/46286/ and /32312/). Same for
   Progenitus, Darksteel Colossus, Blightsteel Colossus, Legacy Weapon.
3. Guardian Beast: a theft it stopped takes effect later, once the Beast is tapped or gone (`gain_control`, `apply` in control_change.rs create the effect anyway, and "if they do" counts it as done); and
   `exchange` never checks the prohibition, so half an exchange happens, against 701.12a.
4. Comet, Stellar Pup: the two extra activations after a 6 are only for Comet's own ability (2022 ruling). Elspeth's Talent, Liliana's Talent and Ichormoon Gauntlet give it another loyalty ability:
   correct docs/rulings-uncovered.tsv, which says no supported card does.
5. Ice Cauldron with Suppression Field: only the mana spent on {X} is noted, not the extra {2}.
6. Several players' permanents destroyed together: choices among replacement effects are made in APNAP order (616.1), not battlefield order.
7. Two-Headed Giant, "whenever an opponent attacks you ... that player" (Emberwilde Captain, the Curses, Breena): the trigger must know which player attacked (508.3e). Whether 805.10c widens "that player"
   is being checked: leave that part as it is, fix only the case of an opponent who attacked only the teammate.
8. Uldaros Theorix: when one target loses the card type it was chosen for, only that target is illegal.
9. Phyrexian mana: a coloured cost reduction mustn't remove a symbol the player announced paying with 2 life (601.2b, 601.2f, 118.7).
10. `attach::could_enter_unspecified` rejects only Auras: with Worms of the Earth out, a land can still be chosen for Show and Tell. In Thieves' Auction the loop can end early if nobody's pick can enter.
11. Keyword counters of a variant (Kathril, Indominus Rex): only hexproof's variants are handled. Trample over planeswalkers is a variant of trample (702.19c, 702.1c; Thrasta).
12. Token copies of "the exiled card" (Osgir, Dollhouse of Horrors, Tawnos, Back from the Brink, The Miniaturizer): `token_copy_sources` makes the copy although the card has left exile. Check each card's
   rulings and the entry `exiled-cards-copied-only-while-in-exile`; make them consistent, or say why they differ.
13. Wild Swing and Capricious Efreet: "one of them at random" picks among the targets, indestructible ones included (Metzali's 2018-01-19 ruling); Haphazard Bombardment's 2018-04-27 ruling is about its own
   wording. See `one_of_them_at_random` in choice_grammar_random.rs.
14. Season of the Witch: a creature that can't attack alone (Mogg Flunkies, Ember Beast, Orcish Conscripts) or "unless N others attack" and whose companions couldn't attack either couldn't have attacked.
   user-decisions-dec23-b changes the same function: merge it first.
15. Limited: "a card you own from outside the game" includes any number of basic lands (the rulings since 2021; Tournament Rules 7.2). See deck.rs.
16. `repeat_process.rs` stops after 1,000 passes and the register doesn't say so: add an entry (deviation, provisional) with the case where it shows (Painter's Servant and Grindstone against two Progenitus).
Leave alone, they wait for the user or a check: hybrid cost reductions, Priority Boarding, bolster, "enters tapped" with Lotus Vale and Mox Diamond, Helm of Obedience, reversing mana abilities.
Reviewer at effort max on every fix. Re-sweep the cards touched (`--names`, --threads 2). Notify.

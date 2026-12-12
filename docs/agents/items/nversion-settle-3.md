# nversion-settle-3: close the settle comparison's gaps, and the Aboleth Spawn engine gap

WHY: nversion-settle-2 (dbac7c6; docs/agents/reports/nversion-settle-2.md, "Remaining gaps") compared 52,707 settle
loops with the clean-room reference (crates/mtg-settle-ref) and its review found 2 engine bugs in the cases the
harness couldn't reach. 2,222 whole loops in the test suite weren't compared (untranslated abilities 1,271, mostly
Urza's-block enchantments 1,005), and ~750 steps were skipped.

## Work
1. ENGINE GAP first: the engine sees an ability that triggers on another ability triggering (Aboleth Spawn, Strict
   Proctor, Historian's Boon, Firebender Ascension) as that ability is put on the stack or removed, not as it triggers;
   one never put on the stack because its controller left the game (800.4d) triggers nothing, where by 603.2 an
   opponent's Aboleth Spawn could still copy it. Fix it with last known information for a trigger that never reached
   the stack (a hook, not a special case), with a regression test on real cards in a multiplayer game citing 603.2,
   800.4d and every ruling of the cards involved that bears on it; `--names` re-sweep of the affected cards.
2. Widen the reference (clean-room rules: the reference's code reads only the CR, the rulings and Oracle text — never
   crates/mtg-engine/src, other *-ref crates, docs/interpretations or engine reports; its tests cite the CR/rulings)
   and the translation, by class not by card, largest first: the untranslated trigger kinds that stop whole loops
   (the Urza's-block enchantments' kind, batches "one or more ... die", intervening "if" clauses given as values,
   "dealt damage by ~ this turn", graveyard abilities, more state-trigger conditions), then skipped steps (static
   regeneration, additional-trigger effects other than Teysa's, loss replacements other than Lich's Mirror's, bestowed
   Auras and Auras on cards in graveyards, limited range of influence).
3. Triage every new disagreement as nversion-settle-2 did: our bug (regression test on real cards, `--names` re-sweep
   with --threads 2), reference bug (test), reading (cite a decided entry or register provisional with every ruling of
   the cards quoted verbatim with dates), harness limit.
Report: loops/steps compared and skipped per reason before and after, disagreements by class, bugs fixed, entries.
Effort high; every classification as our bug or a reading reviewed at max. Merge the branch before landing.
`cargo test --workspace` passes; yield row; notify.

STATUS (implementer, Dec 11): done, awaiting review. Step 1: a triggered ability never put on the stack because its
controller left (800.4d) is still seen as having triggered (Aboleth Spawn copies it from last known information,
Strict Proctor triggers; register `copy-of-a-trigger-never-put-on-the-stack`, provisional). Steps 2-3, harness: the
export speaks the reference's new vocabulary (general state triggers, intervening "if" values, "one or more",
damage records, graveyard abilities, static regeneration, additional triggers, loss replacements, bestow, Auras on
cards, range of influence, Emperor) and replays its two new decisions. Corpus (a): steps skipped 591 -> 97, whole
loops not compared 2,222 -> 920, 0 unexplained. (b, c, d): 0 unexplained. Two engine bugs found and fixed:
state triggers ignored their intervening "if" (603.4: the Urza's-block enchantments retriggered forever) and
bestowed Auras were unattached a check early (702.103f). No reference bug. Report:
docs/agents/reports/nversion-settle-3.md.

STATUS (review, Dec 11): done, landed. Round 1 reverted the implementer's bestow change (it
agreed with a reference bug, reading 33, which the clean-room agent fixed in 522627a), fixed
"only once each turn" not capping additional triggers (register
`once-each-turn-caps-additional-triggers`, provisional) and three test errors. Round 2 reviewed
522627a (right by 701.3d and 702.103f) and fixed three engine bugs: an Aura or Equipment stayed
attached to an object that had left until the next check (701.3d: Grafted Wargear's trigger and
reconfigure a check late, Lizard Blades a noncreature for the rest of the spell that destroyed
its creature), state triggers weren't looked for in the state the settle loop starts from or
between two checks (603.8: Emperor Crocodile with Ambush Commander and a bestowed Aura), and an
Equipment with reconfigure became a creature while still attached to a permanent that had
stopped being one (702.151b). Corpora with the final binaries: (a) 45,794 loops, all
agree (135 explained); (b, c) 2,259, all agree; (d) 50, all agree. Report:
"Review" in docs/agents/reports/nversion-settle-3.md.

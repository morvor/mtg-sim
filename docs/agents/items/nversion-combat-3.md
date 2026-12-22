# nversion-combat-3: close the combat comparison's skips

WHY: nversion-combat-2 (1cc1510; docs/agents/reports/nversion-combat-2.md) compared 38,528 combat decision points with
the clean-room reference (crates/mtg-combat-ref) and found 1 engine bug, but 176 random-game and 411 test-suite records
were skipped because the reference's vocabulary lacks the construct, and results/offers were compared only where nothing
else could change them.

## Work
1. Extend the reference (clean-room rules: the reference's code reads only the CR, the rulings and the cards' Oracle
   text — never crates/mtg-engine/src, other *-ref crates, docs/interpretations or the engine's reports; its tests cite
   the CR/rulings) and the harness translation to the largest skip reasons first, by class not by card:
   requirements about a specific player/permanent avoidable by attacking something else (124), "blocks as though the
   attacker lacked evasion" (63), "attacks if another attacks"/attack-together (58), non-mana/colored/X costs to attack
   or block (64), "must be blocked by [filter]" and "by N if able" (47), damage assigned by another player (Defensive
   Formation, Cunning Giant, 24), "can attack only some players"/"players can't be attacked" (43), Grand Melee/sectors.
2. Compare results under prevention/replacement where the change is one the harness can model (damage prevention
   shields, damage doubling), and offered options where sources share a permanent (1,038).
3. Random games with more than two players (free-for-all, Two-Headed Giant) and a combat-heavy deck mix that makes
   agents block with several creatures and face requirement boards.
4. Triage every new disagreement as nversion-combat-2 did: our bug (regression test on real cards citing the rule,
   `--names` re-sweep with --threads 2), reference bug (test), reading (cite a decided entry or register provisional
   with every ruling of the cards quoted verbatim with dates), harness limit.
Report: records compared/skipped per reason before and after, disagreements by class, bugs fixed, entries registered.
Effort high; every classification as our bug or a reading reviewed at max. Merge the branch before landing.
`cargo test --workspace` passes; yield row; notify.

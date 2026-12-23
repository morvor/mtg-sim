# diff-triage-1: two disagreements ci-5 found in the nightly comparisons

WHY: ci-5 (01fb6d504; docs/agents/items/ci-5.md STATUS) measured the new nightly jobs and found two disagreements it
didn't triage. The nightly costs-diff would fail on its first night.

## Work
1. costs-diff, game seed 1,000,674 (records 9 and 12, Sarevok's Tome `paid`; repro
   `cargo run --release -p mtg-tools -- costs-diff --games 1 --seed 1000674`): the automatic payer
   (`mana_abilities::pay_mana`) tapped Victory Chimes ("a player of your choice adds {C}"), the random agent gave the
   mana to the opponent, and the payment then failed with {R}{B}{B} floating and an untapped Mountain left. Decide: an
   engine bug (the auto-payer shouldn't plan mana another player may receive — 106.4, 605, 601.2g–h; or the cast should
   still have been completed with the Mountain), or a choice the harness should treat as the player's (then leave it
   uncompared with a named reason). Read Victory Chimes' rulings and every ruling of the cards involved; fix with a
   regression test, or register a provisional reading.
2. combat-diff `--2hg --mix requirements --brawl`, game seed 1,000,235 record 23 (repro
   `cargo run --release -p mtg-tools -- combat-diff --games 1 --seed 1000235 --2hg --mix requirements --brawl`): the engine
   says Funnel-Web Recluse attacking alone is illegal, the reference says legal (Phyrexian Marauder's attack cost,
   magnet counters via Magnetic Web). Triage as nversion-combat-3 did: our bug (regression test on real cards citing the
   rule, `--names` re-sweep --threads 2), reference bug (fix written from the CR/rulings only — clean-room rule for
   crates/mtg-combat-ref), reading (cite or register provisional with every ruling quoted verbatim with dates), harness
   limit.
3. Re-run both nightly commands at the first night's seed and a few others and confirm they exit 0.
Effort high; reviewer at max on every classification. Merge the branch before landing; run scripts/fmt.sh (ci-5).
`cargo test --workspace` passes; yield row; notify.

STATUS (Dec 23): done. Both were engine bugs, and re-running the nightly commands at more seeds found two more and a
gap in the costs export; the review found ten more engine bugs in the same code. Each is fixed with tests on real cards
(docs/CI.md lists the triaged ones with their seeds, docs/agents/yield.tsv all fourteen).
(1) `costs-diff` 1,000,674: the automatic payment gives mana it planned to the player paying (`choices.rs`,
`mana_abilities::planned_for_a_payment`; provisional `planned-mana-goes-to-the-player-paying`;
`tests/cr/r601_002g_planned_mana_goes_to_the_payer.rs`).
(2) `combat-diff --2hg --mix requirements --brawl` 1,000,235: a declaration of attackers is judged by the conditional
requirements whose condition it meets (`combat.rs`; provisional `conditional-attack-requirements-in-force`;
`tests/cr/r508_001d_conditional_requirements_of_creatures_that_cant_join.rs`,
`r508_001d_every_declaration_on_small_boards.rs`).
(3) Found at seed 2,000,000: a permanent sacrificed for mana may then be exiled for delve (`kw/delve.rs`, the planner in
`mana_abilities.rs`; `tests/cr/r702_066a_delve_*.rs`).
(4) Found at seed 8,000,000: convoking creatures pay what the lands can't (`kw/convoke.rs`;
`tests/cr/r702_051a_convoke_*.rs`).
(5) The export says which cards the payment put into the graveyard and then exiled (`fed_gone`; seeds 1,000,000 and
6,000,000).
(6) From the review: what gives a spell convoke, delve or improvise isn't sacrificed to pay for it
(`tests/cr/r601_002g_mana_keeps_what_grants_a_keyword.rs`), and one X is judged for an action's limits, targets and cost
(`tests/cr/r601_002b_x_is_announced_before_targets.rs`, `r601_002b_x_on_small_boards.rs`).
Both nightly commands exit 0 at every seed run (docs/CI.md). LEFT: docs/agents/engine-gaps.md "Left by diff-triage-1";
the clean-room combat reference's reading 24 is wider than (2) (explained in `combat_diff/known.rs`), for a clean-room
follow-up once the user has decided (2).

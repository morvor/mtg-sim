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

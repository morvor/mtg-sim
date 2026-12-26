# mana-payment-question: ask the player before a payment that costs more than tapping (item 101)

The user, Dec 24, on "Disfigure with Caves of Koilos and Blood Pet: take 1 damage or sacrifice the Pet?" (recommended: the damage first, unless it would kill the player; Treasures before the damage): "agreed, but it should still ask the user
whenever its a non-trivial cost". Entry: `automatic-mana-payment` (docs/interpretations/stack-casting-costs.md), decided; its "there is no decision for it in the agent interface" ends here.

1. **The default order** (`cost_rank`, `cheapest` in crates/mtg-engine/src/mana_abilities.rs, filters.rs): tapping; then sacrificing what exists to be sacrificed for mana (Treasure and the like); then damage or life the player survives; then sacrificing,
   exiling or discarding anything else. Damage that would bring the player to 0 life or less only as a last resort. City of Brass's damage counts as a price (engine-gaps.md, "Left by diff-triage-3"). Exertion stays never automatic
   (`never-exerted-for-mana-automatically`, decided).
2. **The question.** A payment is trivial if it only taps permanents for mana (summoning-sick or not; damage, life, sacrifice, exile, discard, counters, returning a permanent and tapping other permanents aren't) or spends the pool. When a trivial payment exists the
   engine pays as today, without asking. When every payment has a non-trivial cost and there is more than one that differs in what it costs, ask the player which: a new `Decision` with each distinct payment described by its price ("1 damage from Caves of Koilos",
   "sacrifice Blood Pet"), equal ones merged, the default first; `Answer::Default` and invalid answers take the default. One possible payment: no question (`questions-only-for-a-choice`, decided). Bound the number offered (a policy entry, provisional) and
   keep the search's time bound.
3. Everywhere a payment is planned: spells, abilities, special actions, attack and block taxes, "unless [player] pays", filters, convoke/delve/improvise beside mana, costs paid while resolving. The rollback of an illegal cast (734.1) covers it.
4. Interface: `mtg-api` observations, options and docs/AGENT_PROTOCOL.md (a protocol version note), `Session`, `RandomAgent` and `ScriptedAgent` (tests that don't script it get the default); the properties (determinism, replay, rollback) and the costs reference
   (`mtg-costs-ref` checks the total and that the payment pays it: does costs_export need the choice?). Benchmarks: no slower for trivial payments.
5. Tests: Disfigure as above, each answer; at 1 life; a Treasure beside the pain land; a trivial payment asks nothing; a tax; a payment while a spell resolves; the API's options. A sweep of the cards with such mana abilities, random decks, costs-diff.
Run it after engine-fixes-dec24-2 (same files). If the user's words turn out to cover something not decided here (is a Treasure non-trivial when it is the only way?), take the reading above and report it as provisional.
**One question, not two** (the user, Dec 25, item 115, `mana-paid-last-asked-where-unspent-mana-counts`: keep, now decided). The engine already asks "Pay the mana first" or "Pay the mana last" where the player's unspent mana shapes a permanent of theirs
(`pays_mana_last` in crates/mtg-engine/src/casting.rs), and only when the mana in the pool pays for everything. That is a payment with nothing but the pool, which is trivial here, so the two questions shouldn't meet: test that a cost never brings both. If a
payment can (mana in the pool for all of it, and a source with a price used all the same), offer the payments and the order in one decision.

From engine-fixes-dec24-2 (Dec 25), left to this item: the default order of automatic payments (its point 14); convoke, improvise and delve are used by default only when mana can't pay; Stoke the Flames with Inspiring Statuary and Birds of Paradise (engine-gaps.md, "Left by ... engine-fixes-dec24-2"). engine-fixes-dec23-6 and it reworked the planner: read both yield rows first.

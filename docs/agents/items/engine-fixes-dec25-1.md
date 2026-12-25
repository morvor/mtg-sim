# engine-fixes-dec25-1: what the landings of Dec 25 left

After engine-fixes-dec24-2. Each with a regression test on real cards; strike it from the list when done.
1. From rulings-oct26-1: a spell that seems impossible to cast while something in play reads a hand, graveyard or library is judged again on a copy of the game (legal actions). Its cost wasn't measured: benchmark it (docs/BENCHMARKS.md) on boards with such
   cards and on ordinary ones; if ordinary games slow by more than 1%, or such a board by more than twice, find a cheaper way.
2. From the same: Proft, Sinister Mastermind fell from verified to round-trip ("never legal to cast" in two seeded sweep games): does the sweep's deck builder need cards that fill the graveyard for "cast this spell only if" cards? List how many cards are in that case.
3. The comparisons with the clean-room references were not run after rulings-oct26-1's fixes (tokens, casting restrictions): costs-diff and stack-diff with scenarios, layers-diff --stress.
4. From cards7-statics: `render/compare.rs`, the older `CHOOSE_TARGET` equivalence has no guard; many Academy Manufactors with thousands of tokens are slow (docs/agents/engine-gaps.md; see point 15 of engine-fixes-dec24-2, perhaps the same cause).
5. From deep-review-dec24, by a clean-room subagent: the replacement reference applies effects on "a permanent or player" to counters put on a card in exile (done with rulesguru-rg08, Dec 25: only the comparison's translation was wrong, the reference needs nothing); and register-followups-dec24.md, point 5 (README lines of the
   combat and layers references). The older register entries that still cite tumblr.com or tappedout.net: drop each such citation where another source carries the reading, and list the entries where none does.
6. From xmage-tests-1 (docs/agents/engine-gaps.md): assist with an opponent's mana (702.132a); no bound on the tokens one effect creates (as `mana-made-at-once-capped`; a policy entry, provisional); triggers on activating a mana ability (Magus Lucea Kane, Unbound Flourishing, Vazi); one mana ability that costs mana per payment
   (Shire Scarecrows); what made a mana is judged when it's spent (Myr Superion). The settle, stack and full costs comparisons weren't repeated after its review (38 engine bugs fixed in all), nor layers and combat run: run all five on the engine's tests' records and with scenarios.

Added Dec 25, from engine-fixes-dec23-6: point 6 need not cover Shire Scarecrows any more: run XMage's LimitPerTurnTest#test_MultipleScarecrows again and correct its row in docs/xmage-tests/index.tsv. That item regenerated no tiers and ran neither the benchmarks nor the comparisons over the engine's recorded tests; what it left is in engine-gaps.md, "Left by engine-fixes-dec23-6".

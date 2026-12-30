# engine-fixes-dec25-1: what the landings of Dec 25 left

After engine-fixes-dec24-2. Each with a regression test on real cards; strike it from the list when done.
1. From rulings-oct26-1: a spell that seems impossible to cast while something in play reads a hand, graveyard or library is judged again on a copy of the game (legal actions). Its cost wasn't measured: benchmark it (docs/BENCHMARKS.md) on boards with such
   cards and on ordinary ones; if ordinary games slow by more than 1%, or such a board by more than twice, find a cheaper way.
2. From the same: Proft, Sinister Mastermind fell from verified to round-trip ("never legal to cast" in two seeded sweep games): does the sweep's deck builder need cards that fill the graveyard for "cast this spell only if" cards? List how many cards are in that case.
3. The comparisons with the clean-room references were not run after rulings-oct26-1's fixes (tokens, casting restrictions): costs-diff and stack-diff with scenarios, layers-diff --stress.
4. From cards7-statics: `render/compare.rs`, the older `CHOOSE_TARGET` equivalence has no guard; many Academy Manufactors with thousands of tokens are slow (docs/agents/engine-gaps.md; see point 15 of engine-fixes-dec24-2, perhaps the same cause).
5. ~~From deep-review-dec24: the README lines of the combat and layers references (register-followups-dec24.md, point 5), and the register entries that cited tumblr.com or tappedout.net.~~ Done: a clean-room agent corrected the README lines, and every such citation was
   dropped where another source carries the reading; the two entries where none does are listed in docs/agents/engine-gaps.md ("Register entries that rest on tumblr.com or tappedout.net").
6. From xmage-tests-1 (docs/agents/engine-gaps.md): assist with an opponent's mana (702.132a); no bound on the tokens one effect creates (as `mana-made-at-once-capped`; a policy entry, provisional); triggers on activating a mana ability (Magus Lucea Kane, Unbound Flourishing, Vazi); one mana ability that costs mana per payment
   (Shire Scarecrows); what made a mana is judged when it's spent (Myr Superion). The settle, stack and full costs comparisons weren't repeated after its review (38 engine bugs fixed in all), nor layers and combat run: run all five on the engine's tests' records and with scenarios.

Added Dec 25, from engine-fixes-dec23-6: point 6 need not cover Shire Scarecrows any more: run XMage's LimitPerTurnTest#test_MultipleScarecrows again and correct its row in docs/xmage-tests/index.tsv. That item regenerated no tiers and ran neither the benchmarks nor the comparisons over the engine's recorded tests; what it left is in engine-gaps.md, "Left by engine-fixes-dec23-6".

Added Dec 26: two scheduled runs on `main` (eeb81695a, the code of Dec 24) failed. Triage both first; each needs a fix or an entry, and a test.
7. Weekly comparisons (run 51944116936, artifact `replace-compare`), source "corpus-biased random decks" (`sim pool`, 300 games), one disagreement of 3,655: with Rest in Peace, Belbe's Portal, Chaotic Goo, Marble Diamond, Orcish Mine and Amulet of Kroog about, object 296 went to the graveyard for us and applied nothing; the reference
   has Rest in Peace exile it. Maybe a real bug, not diagnosed. The game depends on the card pool, so it's replayed only with the code of eeb81695a (scripts/replace_compare.sh's `pool` source); find what the object was and what moved it. Not seen since in the comparisons engine-fixes-dec24-2 ran.
8. Nightly (run 51933140135, artifact `layers-diff`), one kind, 12 states of one game (seed 4000861): a token that's a copy of Toralf's Hammer "except it's 1/1" and no creature: our copiable values have power and toughness 1, the reference's none. Its actual power and toughness are none in both (208.3), so nothing shows in play unless it
   becomes a creature. Decide by 707.9b and 208.3 which copiable values are right, then correct the engine, or the reference by a clean-room agent.

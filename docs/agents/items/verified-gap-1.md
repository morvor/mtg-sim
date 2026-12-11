# verified-gap-1: raise the verified share by testing the unexercised ability structures that block the most cards

WHY (user approved, Dec 10): verified is the headline number, 19,913 of 32,111 (62.0%). 28,780 cards round-trip; most
of the ~8,867 round-trip cards that aren't verified fail only because one or more of their ability structures is
exercised by no test (docs/STRUCTURE_COVERAGE.md: 10,095 of 28,785 structures unexercised; docs/verified-cards.tsv:
"structure (n of m unexercised)").

## Work
1. Rank unexercised structures by the number of round-trip cards each would make verified (a card counts only when all
   its unexercised structures are covered; prefer structures that complete cards). `mtg-tools structure-coverage
   --card X --show-fingerprints` shows a card's structures.
2. For each structure in that order, write a test on a real card with that structure that checks the behavior the
   Oracle text and CR give — not just that it runs. A test that only exercises a structure without asserting its
   result games the metric and is a test error. Cite the rules (`cr!`) and quote rulings (`ruling!`) where one
   applies. Group tests by family in `tests/cards/` or `tests/cr/` files.
3. Where one family has many structures differing only in the shape the fingerprint keeps (e.g. trigger event ×
   effect), a table-driven test over several real cards is fine, as long as each row asserts that card's own result.
4. Every test that fails is a finding: an engine or compiler bug (fix, regression test) or a test error. Record both.
5. Re-run the tier computation (structure logs + `verified --fuzz-from docs/verified-cards.tsv` with the committed
   sweep results; re-sweep with `--names` any card a fix touches) and commit docs/verified-cards.tsv,
   docs/CARD_COVERAGE.md and docs/STRUCTURE_COVERAGE.md at the end.
Aim for the largest gain in verified cards in the session; stop at a clean landing point. Report: structures covered,
cards newly verified, bugs found, and the next ranking for verified-gap-2.

Effort high; reviewer at max checks that every new test asserts the right behavior (sample at least 30 tests against
Oracle text and CR). Parallel sessions: several. Merge the branch before landing. `cargo test --workspace` passes;
yield row; notify the coordinator.

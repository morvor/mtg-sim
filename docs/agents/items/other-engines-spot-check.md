# other-engines-spot-check: a second look at other-engines-bugs-1's tests

Part 2 (Magic Online's patch notes, tests/rulings/other_engines_mtgo_1..8.rs) landed after a review that corrected 82 of its 256 tests: wrong or unexercised citations (40), or not the note's situation (47). A fresh session, effort max, takes a random
sample (seeded, the script kept as judge-audit-3's is) of 60 tests of part 2 and 20 of part 1 (other_engines_xmage_*.rs): from the row of docs/other-engines/index.tsv and the source's own note alone, write down what the engine must do and by which rules, then
compare with the test: the right situation? every claim of the note asserted? each citation exercised? Report the error rate with its interval; over 5%: go through all of them. Also rows called "covered" (20 sampled): does the named test assert the entry?
And gorge's oracle/xengine/diagnosed*.tsv (about 250 rows, not indexed): worth indexing, or a repeat of what is there? Never copy XMage's, Forge's or Magic Online's texts.

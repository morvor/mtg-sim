# verified-gap-3: the next unexercised structures — spell, triggered and static structures (the ~5,000 single-card structures, by payoff family)

WHY (user approved #3, Dec 10): verified-gap-1 (93a9b178) raised verified from 19,913 to 21,102 (65.7%) by testing
938 structures, with 0 engine bugs and 95 test errors caught in review. Its "Next ranking" section in
docs/agents/items/verified-gap-1.md lists what's left: 7,678 round-trip cards, nearly all blocked by a single
structure. This item takes the spell, triggered and static structures (the ~5,000 single-card structures, by payoff family) part of that ranking; verified-gap-2 takes the other part (it may run at the
same time; stay in your part).

## Work
Same method and rules as docs/agents/items/verified-gap-1.md (read it and its report sections): rank by cards
completed (`mtg-tools verified --gain N --gain-tsv`, `mtg-tools structure-coverage --dump`), test real cards, every test asserts the
result the Oracle text and CR give with a decoy where a filter, restriction, cost or choice could be wrong (the review
of verified-gap-1 found 95 tests that didn't — read its list of test-error kinds and avoid them), cite rules and
quote rulings. Group by family (pumps, tokens, counters, bounce, destroy, draw with riders, search, prevent, exile,
tap/untap, life, counterspells, regenerate, ...). Families verified-gap-1 skipped (echo, cumulative upkeep, madness,
squad, blitz, sneak, warp, escape, devour, replicate, splice, champion, equip, firebending X, combat-only abilities,
prepare, venture, morph turned face up, commander triggers) may be taken if they're in your part. Every failing test
is a finding (engine/compiler bug with a regression test, or test error). At the end regenerate the tier file and
coverage reports (structure logs + `verified --fuzz-from docs/verified-cards.tsv`; `--names` re-sweep any card a fix
touches) and write the next ranking.

MEMORY (verified-gap-1 was OOM-killed once): one full cargo build at a time in the whole session, subagents included;
CARGO_BUILD_JOBS=1 whenever a subagent may build while another does.

Effort high; reviewer at max samples at least 30 tests per family against the Oracle text, the CR and the rulings,
and mutates expected values to show tests can fail. Parallel sessions: several. Merge the branch before landing; the
tier files may conflict with verified-gap-2: regenerate rather than hand-merge. `cargo test --workspace`
passes; yield row; notify the coordinator.

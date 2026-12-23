# verified-gap-5: raise the verified count, spells and static abilities

Verified is 24,114 of 32,111 (75.1%). Method, rules and pitfalls: docs/agents/items/verified-gap-1.md and verified-gap-2.md (read both, and verified-gap-2's
"Next ranking"). This item takes the **spell, static, activated and mana** structures of that ranking, largest families first (pumps, keyword grants, damage, tokens, counters);
verified-gap-4 takes the triggered abilities at the same time. Stay in your part. Rank again first: the list is from Dec 11.

Work in chunks of 200-400 cards, each reviewed and landed on its own. Every test uses a real card, asserts what the Oracle text and the CR give, and has a decoy where a filter, condition
or choice could be wrong. A failing test is a finding: fix the engine or the test. Every ruling of a card is read before a reading is called open.
At the end regenerate the tier file and coverage reports (don't hand-merge them against verified-gap-4) and write the next ranking. Memory: verified-gap-1 was OOM-killed
once; one full build at a time. Reviewer at effort max samples at least 30 tests a family and mutates expected values. Yield row; notify after the last chunk.

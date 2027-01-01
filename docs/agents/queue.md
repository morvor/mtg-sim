# The coordinator's queue

The state of the work, kept by the coordinator (session_012W2MbEm6CBbHkDdCXqJdaZ); workers read it and don't edit it. Items are in docs/agents/items/<slug>.md unless noted; "outside-sources" and "rulings-oct26" name a section of that file.
**HOLD. The user, Jan 1, 2027, about 23:30 UTC: "Let current workers finish but don't start any new. I will review these decisions shortly". Start no new worker session and no new research until the user says so; this replaces "keep about 8" below.**
The user, Dec 31: "Tone down the workers as new ones finish - go down to like 8ish". Start nothing new until fewer than 8 sessions run, then keep about 8 (this replaces the 15 of Dec 30). The hold of Dec 25 is over. The user, Dec 31, 08:11 UTC: "We're extremely low on usage. Help existing workers to pause gracefully": all paused until the weekly reset (Jan 1, 09:00 UTC). Each paused worker's unfinished work is also on a `backup/` branch on GitHub (the user: "Push backup branches"); ask the user before deleting them.

## Running (resumed Jan 1, 09:15 UTC)
merged-permanents-second-look (woken Jan 1, 12:17 UTC) | rulings-notes-4 (rulings-oct26; started Jan 1, 15:40 UTC) | xmage-tests-3 (outside-sources; started Jan 1, 16:15 UTC) | seventeen-lands-1 (outside-sources; started Jan 1, 17:50 UTC) | rulesguru-8 (rg-13; started Jan 1, 19:50 UTC) | card-votes-1 (outside-sources; started Jan 1, 20:15 UTC) | wizards-answers-2 (test batch 2; started Jan 1, 21:50 UTC)

## Paused (wake one as a running one finishes, before anything new)
deep-review-dec30 (without its questions for the user; its session waits for the user's own yes to two reviewers) | engine-fixes-dec25-1's part C (the same: a reviewer) | verified-gap-6 (the same: its session asks for the user's yes to new agents for chunks 2 to 4) | parun-scenarios-1 (outside-sources; the same: up to four agents, one after another) | question-sets-1 (outside-sources) | deep-review-dec25-2's session has a small unreviewed commit left (2333d03a, counter scenarios for the comparison)

Landed: wizards-answers-1's part 3B, its last (6bfe6ab5), deep-review-jan1-a (54c9dfb9), rulesguru-7 (ea792f43), mana-payment-question (d0269f8d), replace-ref-614-16 (a570ca64), nightly-dec31 (ce79814d), rulings-notes-3 (f8fe153f, 50cf548a), wizards-answers-1's batch 1 and part 3A (919bcf9d), rulings-notes-2 (6d2e2b07), rulings-oct26-4 (96a14719), verified-gap-6's chunk 1 (ae02ada6), engine-fixes-dec25-1's points 1, 2, 4 and the token cap (3f9a2bfd), cards7-history (e27bb4fc), cards7-deck (78dcb4e4), rulings-oct26-3 (8694a77e), rulesguru-6 (c036598b, 9faee0e8), rulings-oct26-2 (bb2e9b01), cards7-combat (807a04e5), rulings-notes-1 (6cb24704), deep-review-dec25-3 (7c103ae3), wizards-answers-1's first part (2774918c), points 5, 7 and 8 of engine-fixes-dec25-1 (3506c214), turing-machine-1 (a7bb881f), deep-review-dec25-2 (841bbafa)


## Next, in order
deep-review-jan1's points 1, 5 and 6 with deep-review-jan1-b (with the user's answers, asked Jan 1);
deep-review-dec31 (after deep-review-dec30 lands; with the user's answers on everything below, 123 and 124 included, whose session is over);
rulesguru-9 and on (one batch each, one session at a time); wizards-answers-3 and -4 (test batches 3 and 4);
roundtrip-pairs-7 (to be written); register updates from the research; the tier refresh after round 7 (docs/verified-cards.tsv, CARD_COVERAGE.md); benchmarks after the planner changes (mana-payment-question measured its own 30-45% slower than on Dec 31, and combat, which it doesn't touch, 21%, after a machine restart: measure base and head in one run).
LAST: final-decision-review.

## Waiting for the user
Library of Leng and a discard that a resolving spell or ability asks for as a cost (engine-gaps.md; asked Jan 1). 182 (Aang triggered twice) and the payment preferences 184-187 (asked Jan 1). 188 (Gemrazer on a disguised creature), 189 (Inkmoth Nexus's creature types), 190 (Banisher Priest phased out as its controller leaves): asked Jan 1. Three decided readings with posts of Wizards' staff against them (The Darkness Crystal with Rampaging Ferocidon, Deadpool with Containment Priest, Gideon Jura with Norn's Annex; deep-review-jan1-b, 10): asked Jan 1. 123 (madness, recommended: change) and 124 (the cap on mana made at once, recommended: keep): items/deep-review-dec25-3.md. 132, 136, 129 (second part), 130 (players and creatures): items/deep-review-dec30.md. 159 (changeling on an animated land) and 72 (Arixmethes, new evidence): items/deep-review-dec31.md. MTG_SIM_KEY: to be replaced.

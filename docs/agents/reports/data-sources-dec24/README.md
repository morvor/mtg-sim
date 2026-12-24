# Outside sources to check the engine against (Dec 24, 2026)

The user: "have some subagents working to find any additional data sources that could help you verify (things like game logs to comapare against, etc.)". Four
agents each opened what they could: A game records, B question collections, C other engines and data, D official statements (the files beside this one;
paths like `scratchpad/` are the finding session's and aren't kept). The coordinator then cloned four repositories and corrected or confirmed what was known only
from searches:

- `parun-mtg/parun` (the same repository as `tfausak/pawl`; c11cab2a4): 0BSD for its code and data (card names, Oracle text and the CR excepted). **42,132 JSON
  scenarios** in `data/scenarios` (format in its README): 196,636 moves and answers and about 160,000 checks; about 35,000 cite the CR. Written largely by AI agents (its CLAUDE.md).
- `magefree/mage` (81dbdc23): MIT. `Mage.Tests` has 2,402 test files and **9,496 `@Test`s**, written by people.
- `adams-shaun/gorge-compliance` (7eb242e): Apache-2.0. `docs/upstream-bugs.md` lists confirmed bugs of XMage and Forge with the rule each breaks; 13,821 per-card
  verdicts; `cmd/xmageport/known_bugs.tsv` has 174 of XMage's tests triaged, some because XMage's expectation is wrong.
- `GregorStocks/mage-bench` (cbc30e40): "MageBench code and data" is MIT, so its 345 XMage games may be used.

## Ranking (work items: docs/agents/items/outside-sources.md)

| | Source | Checks what nothing here does yet | Trust | Licence |
|---|---|---|---|---|
| 1 | Newer rulings: Scryfall's current file (508 new texts) and three release notes Scryfall lacks (about 680 texts) | official answers on the newest cards | official | as today's rulings; notes by link |
| 2 | Wizards' rules people on Bluesky (about 390 testable answers) | official opinions on exactly the open kind of question | strong, informal | link and date only |
| 3 | XMage's tests (9,496) | thousands of interactions with outcomes people asserted | the most independent program | MIT |
| 4 | Bugs others had: gorge's list, Magic Online's patch notes (about 250) | where competent implementations go wrong | derive each from the CR | Apache-2.0; link |
| 5 | Parun's scenarios (42,132) | breadth: many boards, choices, multiplayer, variants | AI-written: a disagreement is a lead, agreement means little | 0BSD |
| 6 | Question sets: Name the Rule (110), No Mercy (64), Stack Exchange (2,710 answers citing rules) | reasoned answers to hard interactions | judges and experts | reword and link |
| 7 | 17lands (about 23 million Arena games, aggregated by turn) | costs really paid, triggers, legal attacks and blocks | Arena's engine | CC BY 4.0 |
| 8 | The Magic Turing machine | thousands of forced turns with a known state after each | a proof | facts; cite the paper |
| 9 | Card scripts of Parun, phase.rs and mtgish as votes beside Forge | misread cards | AI-written, partly related | per source |
| 10 | Forge Commander logs (37,010), mage-bench (345), Commander Spellbook (136,989 combos) | behaviour in long games; loops | programs; players | MIT; MIT; no data licence (don't commit) |

Not usable without someone's consent: 17lands' per-game histories and Penny Dreadful's Magic Online logs (robots.txt refuses), MTG Arena's 90 patch notes (the site refuses
automated reads: the user would have to save the pages), Ironsmith (no licence). Judge exams are confidential: never use them.

## Two findings against readings we have (to be researched, then put to the user)

- **Tempt with Bunnies** (`for-each-tokens-counters-life-one-event`, decided by the user on Nov 20). Jess Dunks, Magic's Game Rules Architect, Aug 2, 2026
  (https://bsky.app/profile/wotcjess.bsky.social/post/3ms4ptrpyuc2d): "The controller of Tempt with Bunnies does the whole series of instructions once for each opponent. ... Since that set
  of actions cant be performed simultaneously, it must be a sequence." The engine makes one creation of all the Rabbits. On Tempt with Reflections, one action only, the same day
  (post 3ms4skozol22d): "Off the top of my head, that looks like it should be a simultaneous event", which supports item 22 of the user's list; on Aug 3, of another card's answer: "One of these answers
  is probably wrong."
  **Correction, later the same day** (found by judge-audit-3; read by the coordinator): Matt Tabak had answered the same question the other way: Feb 19, 2025 (post 3likcn5ciis2a), "Once for the original
  Rabbit, and then again if any opponent created a Rabbit, no matter how many opponents did.", and Feb 20 (3limcwq7syc2f), "the tokens enter as one just before", citing 608.2f. So did Dunks of a like card, Braids, Arisen Nightmare,
  on Feb 20, 2026 (3mfdcrygxu22g): "you draw two cards", "maybe a bit ambiguous". The official answers conflict, and Dunks has said it needs another look.
- **Kalitas and Thalia** (`replacing-instructions-run-as-the-effect-applies`, decided by the rules, not by the user). Matt Tabak, June 27-28, 2025 (posts 3lsmaq6bfmk22, 3lsmaq6hrps22,
  3lso7qawu3c2w): exile and create happen "sequentially, just like everything else", yet are "still part of the same event", with replacements applied "before anything actually
  happens". The tapped Zombie agrees with the engine; "simultaneously" doesn't.

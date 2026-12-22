# decisions-brief-1: one brief for the user covering every open decision, answerable in one pass

WHY: 45 provisional register entries and about a dozen other questions now wait for the user, relayed one landing at
a time over Dec 2–3. The user needs one document to answer them in a batch (and to show other people, as the user
asked on Nov 20). Investigation item at effort max; changes no engine behavior and no register decision.

## Produce docs/agents/reports/decisions-brief-1.md

1. **Every provisional entry** (`mtg-tools interpretations --check` lists them; docs/INTERPRETATIONS.md "Provisional
   entries"), grouped by area, each with: its id; one plain-English sentence of the question; what the engine does now;
   the alternative(s); the deciding CR rule(s) and every ruling of the cards involved, quoted verbatim with dates (copy
   from the entry's Rules field; check against data/rulings.jsonl.gz that none is missing — after the Kefnet miss the
   user's rule is: never say "no ruling covers it" unless the Rules field and a grep of the cards' rulings both show
   none); the recommendation and its confidence (keep / switch / close call), taking it from the entry, the item
   reports and the coordinator's relays (docs/agents/reports/*, docs/agents/items/*); and the cards affected.
   Put first a table of all of them (id, one line, recommendation, confidence) so the user can answer "accept all
   recommendations except ...".
2. **The other open questions**, each with its sources quoted verbatim:
   - `reflexive-trigger-per-specified-token` vs CR 118.12 (docs/agents/items/if-you-do-replaced-action.md; judge-audit-2);
   - the extension of the decided `for-each-tokens-counters-life-one-event` to one "create" naming several kinds (gaps-fixes-2);
   - Krenko's Buzzcrusher: decided `choices-for-each-player-made-in-turn` vs provisional `processes-of-several-players-one-after-another`;
   - Thieves' Auction's two rulings (2004-10-04 vs 2005-08-01) on an Aura with nothing to enchant;
   - the "each player" rulings (Rootweaver Druid, Círdan the Shipwright vs Pir's Whim, Collision of Realms), ruling-conflicts-15 yes/no;
   - judge-audit-3 yes/no (docs/agents/reports/judge-audit-2.md, "Recommendation");
   - the five entries naming no decider (register-sweep-3's report);
   - the older ones in docs/agents/reports/finish-line-review-1.md: rulings stopping signal, D3, D6 (data refresh to the CR
     effective 2026-11-06), the 4 deviations without a recorded review, Charismatic Conqueror vs C6, unparking
     roundtrip-probe-1 / property-tests-3, the C5 wording, D2, the "Revisit later" list.
3. Check every quotation by script against data/ and the register; list any entry whose Rules field misses a ruling
   (and fix the entry, regenerating with `mtg-tools interpretations --write`).

Keep it readable: short sentences, no jargon without a gloss. `cargo test -p mtg-data` passes; yield row; follow
worker.md's one-item-per-session rule and notify the coordinator.

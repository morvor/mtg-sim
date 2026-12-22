# nversion-layers-1: a clean-room reference implementation of the layer system (CR 613), written from the rules alone

WHY (user approved, Dec 10): independent implementations of the riskiest core parts, built without seeing ours, then
fuzzed against ours, catch rule misreadings that tests written from the same reading can't. This item builds the first
reference: continuous effects and characteristics (CR 613, with 611, 612, 205, 208, 305.7, 707 where they feed it).
A later item (nversion-layers-2) writes the differential harness against crates/mtg-engine.

## Clean-room rule (hard)
Do NOT read crates/mtg-engine/src (in particular layers.rs, copy*.rs, text_change.rs, eval.rs, ability.rs) or its tests,
docs/interpretations, or docs/agents reports about layers. Work only from data/comprehensive-rules.txt (and its
examples), card rulings (data/rulings.jsonl.gz) and Oracle text. The reviewer subagent checks the same.

## Work
- A new crate `crates/mtg-layers-ref` with its own small model: objects (copiable values, counters, attachments,
  face-up/down, phased), continuous effects (source, layer and sublayer, timestamp, duration, which objects it applies
  to — fixed set or a characteristic-defined condition, what it changes), and a function computing every object's
  characteristics per CR 613.1–613.11 including timestamps (613.7), dependencies (613.8) with dependency loops,
  characteristic-defining abilities (604.3, 613.3), copy effects (707), counters and switching (613.4), text-changing
  (612), type-changing that removes abilities, and effects that start applying mid-resolution (613.6, 613.10).
- Its own tests: every example in CR 613 and 707, plus cases built from card rulings of layer-heavy cards (Humility,
  Opalescence, Blood Moon, Urborg, Conspiracy, Painter's Servant, Mycosynth Lattice, Darksteel Mutation, Mirrorweb,
  Volrath's Shapeshifter, Life and Limb, March of the Machines, Ensoul Artifact, Starfield of Nyx, Arcane Adaptation)
  with the ruling quoted (`ruling!`). Cite rules with `cr!`.
- A clear input format (serde JSON) so nversion-layers-2 can feed it states extracted from our engine.
- Where the CR is ambiguous, write down the reading you took in the crate's README (not the register; the harness
  will compare those with ours).
Report (docs/agents/reports/nversion-layers-1.md): what it covers, what it doesn't, and its readings.

Effort high; reviewer at max checks the clean-room rule and the rules reading. Parallel sessions: several (touches no
engine file). Merge the branch before landing. `cargo test --workspace` passes; yield row; notify the coordinator.

STATUS (review, Dec 11, landed): done. `crates/mtg-layers-ref` with 110 tests; the review fixed
10 defects in the reference (granted abilities taken as CDAs, a Volrath's Shapeshifter hang,
707.9f judged on copied values instead of the resulting permanent, listed static effects'
"you", hexproof variants in "can't have" and "has" filters, counters on noncreature cards,
CDA criteria, plural text swaps, arithmetic overflow) and 19 tests' citations or setups. Readings 2, 5 and 11 are flagged debatable in the crate README.
Report: docs/agents/reports/nversion-layers-1.md (Review section).

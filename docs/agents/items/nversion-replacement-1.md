# nversion-replacement-1: a clean-room reference implementation of replacement and prevention effects (CR 614–616)

WHY (user approved #4, Dec 10): independent implementations of the riskiest core parts, built without seeing ours,
then compared with ours, catch misreadings that tests written from the same reading can't. The layer reference
(nversion-layers-1, df9320a) is being compared now (nversion-layers-2). Replacement and prevention are the next
riskiest area: the last week's items found several bugs there (rider queue scope, land-play replacements, ordering
of "enters tapped" terms). This item builds the reference; a later item (nversion-replacement-2) compares it.

## Clean-room rule (hard)
Do NOT read crates/mtg-engine/src or its tests, crates/mtg-layers-ref, docs/interpretations, docs/agents reports or
item files about replacement effects, or docs/agents/engine-gaps.md. Work only from data/comprehensive-rules.txt (and
its examples), card rulings (data/rulings.jsonl.gz) and Oracle text (data/oracle_cards.jsonl.gz). The reviewer
subagent checks the same; tell every subagent this rule.

## Work
- A new crate `crates/mtg-replace-ref` with its own small model: an event (zone change with origin/destination and
  how it's moving, damage with source/recipient/amount/combat flag, life gain/loss, counters placed/removed, draw,
  tap/untap, token creation, discard, mill, sacrifice/destroy, "enters" with status and choices), the objects and
  players it affects with their controllers/owners, and the replacement and prevention effects that exist (source,
  timestamp, which events they apply to, what they do: replace with another event, modify the event, prevent some
  or all damage, add a rider instruction, "instead" with "if you do"), plus who controls the affected object.
- A function that applies CR 614–616 to an event and returns the resulting event(s), in order, with every choice the
  rules give a player recorded as a decision point (who chooses, among which effects — 616.1a–f: self-replacement
  effects first, then control-changing enter effects, then copy enter effects, then the rest; the affected object's
  controller or owner or the affected player chooses; APNAP for simultaneous choices), including: 614.5 (one
  opportunity per effect), 614.6 (the modified event, impossible instructions ignored), 614.7 (a replacement that
  can't apply), 614.8 (regeneration), 614.9 (redirection of damage), 614.10 (skips), 614.11 (draws replaced, with
  multiple draws), 614.12 (enters modifications and what can see the entering permanent), 614.13 (characteristics
  for "as it enters"), 614.15 ("instead" where the event is unchanged), 614.16 ("if you do"), 615 prevention (amounts,
  shields used in order the player chooses, "prevent the next N"), 616.2 (effects becoming applicable after
  another applies), 616.3–616.5.
- Decision points are returned, not answered: the caller passes a policy (first listed, or an explicit choice list) so
  a harness can replay our engine's choices.
- Its own tests: every example in CR 614, 615 and 616, plus cases from rulings of replacement-heavy cards (Rest in
  Peace, Leyline of the Void, Doubling Season, Hardened Scales, Panharmonicon is a trigger — skip it, Platinum
  Angel is not a replacement — skip it; Furnace of Rath, Torbran, Fog-type prevention, Circle of Protection, Worship
  is a static — check, Containment Priest, Spelunking, Amulet of Vigor is a trigger — skip it, Laboratory Maniac,
  Notion Thief, Underrealm Lich, Anafenza, Kalitas, Darkest Hour is layers — skip it, Hushwing Gryff is a trigger
  stopper — skip it, Clone and Phyrexian Metamorph's "as enters" choices, Heart of Yavimaya, Land Equilibrium,
  Lotus Vale, Mox Diamond, Sheltered Valley, Words of Wind and the other "Words of", Pariah, Stuffy Doll,
  Boros Reckoner is a trigger — skip it, Gisela, Blade of Goldnight, Kor Firewalker is a trigger — skip it,
  Solemnity, Vizier of Remedies, Melira) — check each card's Oracle text first and use the ones that are
  replacements or preventions, with the ruling quoted (`ruling!`). Cite rules with `cr!`.
- A clear serde JSON input format so nversion-replacement-2 can feed it events extracted from our engine.
- Where the CR is ambiguous, write the reading you took in the crate's README (not the register).
Report (docs/agents/reports/nversion-replacement-1.md): what it covers, what it doesn't, its readings, and what the
comparison harness will need.

Effort high; reviewer at max checks the clean-room rule and the rules reading. Parallel sessions: several (touches no
engine file). Merge the branch before landing. `cargo test --workspace` passes; yield row; notify the coordinator.

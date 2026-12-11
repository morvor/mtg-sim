# nversion-combat-1: a clean-room reference implementation of combat (CR 506–511), written from the rules alone

WHY (user approved #4, Dec 10): the layer reference (nversion-layers-1/2) found 1 engine bug our tests had missed (a
dependency-loop ordering, 613.8b) and the replacement reference is being compared now. Combat is the next core area:
declare attackers/blockers with requirements and restrictions, evasion, damage assignment and division (510.1c/d:
no damage assignment order any more), first/double strike, trample (and trample over planeswalkers), deathtouch with
trample, banding, removal from combat, battles and planeswalkers as attack targets. This item builds the reference;
a later item (nversion-combat-2) compares it with crates/mtg-engine.

## Clean-room rule (hard)
Do NOT read crates/mtg-engine/src or its tests, crates/mtg-layers-ref, crates/mtg-replace-ref, docs/interpretations,
docs/agents reports or item files about combat, or docs/agents/engine-gaps.md. Work only from
data/comprehensive-rules.txt (and its examples), card rulings (data/rulings.jsonl.gz) and Oracle text
(data/oracle_cards.jsonl.gz). The reviewer subagent checks the same; tell every subagent this rule.

## Work
- A new crate `crates/mtg-combat-ref` with its own small model: players (teams, ranges of influence optional),
  creatures/planeswalkers/battles with the characteristics combat reads (P/T, keywords with parameters: flying,
  reach, menace, trample, first/double strike, deathtouch, lifelink, vigilance, banding, "bands with other",
  horsemanship, shadow, fear, intimidate, landwalk, protection, skulk, "can't be blocked except by", "must be blocked",
  "attacks each combat if able", "can block additional creatures", "can block only creatures with", lure-type
  requirements, costs to attack/block as data), tapped status, summoning sickness, controller/protector.
- Functions: (1) legality of a proposed attack declaration and block declaration (CR 508.1, 509.1 with requirements
  and restrictions: maximize requirements obeyed without violating restrictions, 508.1d/509.1c), returning why an
  illegal one is illegal and, for a legal one, which requirements it obeys; (2) combat damage: the first-strike step
  decision (510.4), each attacker's and blocker's assignment options per 510.1 (510.1c–d: divide freely among blockers
  as the controller chooses, with lethal damage for trample checked per 702.19, deathtouch making 1 lethal 702.2c,
  damage already marked counted), banding's assignment choice (702.22), damage to planeswalkers/battles, and the
  results (damage, lifelink life gain as one event, deathtouch marks). Choices are returned as decision points with a
  Policy (first legal, or scripted) so a harness can replay our engine's choices.
- Its own tests: every example in CR 506–511 and the combat keywords' rules in 702 it covers, plus card rulings of
  combat-heavy cards (check each card's Oracle text first): Lure, Gaea's Protector, Propaganda-type costs, Ghostly
  Prison, Master of Cruelties, Archangel of Tithes, Crashing Boars, Silent Arbiter, Crawlspace, Kami of False Hope,
  Odric, Master Tactician, Tromokratis, Ensnaring Bridge, Bloodcrazed Hoplite, Two-Headed Sliver, Goblin War Drums,
  Guardian of the Gateless, Hundred-Handed One, Brave the Sands, Palace Guard, Mirri the Cursed, Varchild's War-
  Riders, Brothers of Fire, Benalish Hero (banding), Shelkin Brownie, Mammoth Spider, Huatli's Raptor, Phage the
  Untouchable — use the ones whose rulings are about combat, quoting them with `ruling!`. Cite rules with `cr!`.
- A clear serde JSON input format so nversion-combat-2 can feed it states extracted from our engine.
- Where the CR is ambiguous, write the reading you took in the crate's README (not the register).
Report (docs/agents/reports/nversion-combat-1.md): what it covers, what it doesn't, its readings, and what the
comparison harness will need.

Effort high; reviewer at max checks the clean-room rule and the rules reading. Parallel sessions: several (touches no
engine file). Merge the branch before landing. `cargo test --workspace` passes; yield row; notify the coordinator.

STATUS (review, Dec 11): done. `crates/mtg-combat-ref` with 111 tests (8 added in review); the
review fixed 5 defects in the reference (a creature whose attack or block cost was paid
escaping its requirements, the requirement search failing on large boards with nothing to
obey, an attacked battle's controller change not removing it from combat, loyalty and
defense below 0, per-player instead of per-team damage announcements under shared team
turns) and 9 tests' citations or setups. Readings 1, 4, 5 and 7 are debatable (README).
Report: docs/agents/reports/nversion-combat-1.md (Review section).

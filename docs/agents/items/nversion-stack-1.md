# nversion-stack-1: a clean-room reference for targets and resolution (CR 115, 601.2c, 602.2b, 608.2b–c, 608.3, 701.6, 707.10)

WHY (user approved #4, Dec 10): the clean-room references so far (layers, replacement/prevention, combat, state-based
actions and trigger stacking, costs) each found engine bugs. Targets and resolution are the next rule-dense unit the
engine's own tests alone check: legal targets at announcement (115.1–115.10, 601.2c: "any target", "another",
"different", targets of different kinds, the same object for several "target" words, divided amounts 601.2d), the
check on resolution (608.2b: illegal targets, partially illegal spells and abilities doing what they can, "fizzling" when
every target is illegal, parts of the effect that refer to an illegal target), changing targets (115.7: "change the
target", "choose new targets", Redirect/Deflection/Misdirection rules), copies' targets (707.10c), countering (701.6),
and modal/split/Aura spells' targets (303.4d, 700.2). A later item (nversion-stack-2) compares it with the engine.

## Clean-room rule (hard)
Do NOT read crates/mtg-engine/src or its tests, the other *-ref crates, docs/interpretations, docs/agents reports or
item files about targets, the stack or resolution, or docs/agents/engine-gaps.md. Work only from
data/comprehensive-rules.txt (and its examples), card rulings (data/rulings.jsonl.gz) and Oracle text
(data/oracle_cards.jsonl.gz). The reviewer subagent checks the same; tell every subagent this rule.

## Work
- A new crate `crates/mtg-stack-ref` with its own small model: objects with the characteristics targeting reads
  (types, colors, controller, zone, protection/hexproof/shroud/ward as data, "can't be the target of"), players
  (hexproof/shroud), spells and abilities with target requirements as data (count ranges, "up to", "any number",
  "another", "different", same-object rules, dependent targets "target creature that player controls"), divided
  amounts, modes, and an effect as an ordered list of instructions naming targets.
- Functions: (1) legal target sets and the legality of an announced set (601.2c, 115); (2) resolution: which targets
  are still legal, whether the spell/ability resolves, which instructions are carried out and on what (608.2b–c);
  (3) changing targets (115.7a–d) and copies choosing new targets (707.10c); decision points with Policy
  First/Scripted so a harness can replay the engine's choices.
- Its own tests: every example in CR 115, 601.2c–d, 608.2b–c, 707.10 it covers, plus rulings of target-heavy cards
  (check each card's Oracle text first): Electrolyze, Decimate, Fiery Justice, Fireball (divided, X), Arc Lightning,
  Hex, Seeds of Strength, Swords to Plowshares (an illegal target), Fling, Psionic Blast, Bounce/regrowth with "up to",
  Redirect, Deflection, Misdirection, Willbender, Spellskite, Bolt Bend, Twincast, Reverberate, Kicker spells that add
  targets (Gatekeeper's... check names), modal "choose one or both" (Abzan Charm, Cryptic Command), Aura spells (303.4d),
  Ward, Leyline of Sanctity, Shroud vs hexproof, protection, Odric, Lunarch Marshal (no targets), "another target".
- README: what the model covers, what it leaves out, and every reading the reference had to choose (a numbered list).
Report: constructs covered, tests, readings, reference bugs found by the review. Effort high; reviewer at max (checks
the clean-room rule and every citation). Merge the branch before landing. `cargo test --workspace` passes (the crate is
excluded from cr-coverage by its -ref suffix); yield row; notify.

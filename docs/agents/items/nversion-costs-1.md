# nversion-costs-1: a clean-room reference for determining and paying the total cost of spells and abilities (CR 601.2b–h, 602.2, 118, 107.3, 202.3)

WHY (user approved #4, Dec 10): the clean-room references so far cover layers, replacement/prevention, combat and
state-based actions/trigger stacking; each found engine bugs. Costs are the next high-risk area: ci-2 found the Chorus
of the Conclave amount clamped (convoke and cost reductions couldn't pay it), coverage-fuzz-1 found X overflow. The
order of cost determination (alternative cost, additional costs, increases, reductions, the {1}-floor and colored
reductions, X, then payment with convoke/delve/improvise/emerge-style reductions and mana abilities) is a compact,
rule-dense unit. A later item (nversion-costs-2) compares it with the engine.

## Clean-room rule (hard)
Do NOT read crates/mtg-engine/src or its tests, the other *-ref crates, docs/interpretations, docs/agents reports or
item files about costs or casting, or docs/agents/engine-gaps.md. Work only from data/comprehensive-rules.txt (and its
examples), card rulings (data/rulings.jsonl.gz) and Oracle text (data/oracle_cards.jsonl.gz). The reviewer subagent
checks the same; tell every subagent this rule.

## Work
- A new crate `crates/mtg-costs-ref` with its own small model: a spell or ability being cast/activated (mana cost with
  generic, colored, hybrid, Phyrexian, snow, {C}, {X}; alternative costs offered; additional costs mandatory and
  optional — kicker/multikicker, buyback, offered "pay any amount", sacrifice/discard/exile/tap/life/counters),
  cost-changing effects as data (increases; generic and colored reductions; "costs {N} less for each"; "can't cost less
  than"; reductions that apply only to some costs; effects that set the cost, 601.2f's order), and payment resources
  (a mana pool with restrictions on mana use, untapped permanents with mana abilities as data, creatures for convoke,
  artifacts for improvise, cards in graveyard for delve, life, counters).
- Functions: (1) the total cost (601.2f) from the announced choices (601.2b: mode, X, alternative/additional costs),
  with the resulting mana value on the stack (202.3, X); (2) whether that total can be paid and every legal payment
  shape, with decision points (Policy: first listed or scripted) so a harness can replay the engine's choices; (3) the
  activation equivalents (602.2b, restrictions like "activate only once each turn" as data, loyalty abilities 606).
- Its own tests: every example in CR 601.2, 118, 107.3, 202.3 it covers, plus rulings of cost-heavy cards (check each
  card's Oracle text first): Chorus of the Conclave, Thalia Guardian of Thraben, Trinisphere, Defense Grid, Sphere of
  Resistance, Goblin Electromancer, Helm of Awakening, Animar, Ugin's Conjurant-style X, Fireball's per-target
  increase, Blasphemous Act, Ghalta, Treasure Cruise (delve), Thoughtcast (affinity), Stoke the Flames (convoke),
  Reckless Charge-style flashback costs, Force of Will, Snapcaster Mage, Kicker/multikicker cards, Phyrexian mana
  (Gitaxian Probe), hybrid (Kitchen Finks), Lodestone Golem, Jodah, Omniscience, Fist of Suns.
- README: what the model covers, what it leaves out, and every reading the reference had to choose (a numbered list, for
  the comparison item to check).
Report: constructs covered, tests, readings, reference bugs found by the review. Effort high; reviewer at max (checks
the clean-room rule and every citation). Merge the branch before landing. `cargo test --workspace` passes (exclude the
crate from cr-coverage as the other *-ref crates are); yield row; notify.

# forge-compare-1: Forge as an independent oracle — feasibility and the static card-by-card comparison

WHY (user, Dec 10: "I agree with proceeding with forge testing"): our tests and engine are written by the same kind of
agent, so a misreading shows up in both. Forge (https://github.com/Card-Forge/forge, Java, GPL-3.0) scripts each card by
hand (~34,500 scripts in forge-gui/res/cardsfolder) independently of our Oracle-text compiler, so its errors should be
mostly uncorrelated with ours. Forge is NOT an authority: every disagreement is adjudicated against the CR and the
card's rulings, exactly as our other investigations are.

LICENSE (hard rule): our repository is MIT, Forge is GPL-3.0. Never copy Forge code, card scripts or puzzle files into
this repository. Clone Forge outside the tree (e.g. `$HOME/forge` or `target/forge`, which is git-ignored) and read
its files at run time. Our own comparison code (Rust, in `crates/mtg-tools` or a new `crates/mtg-forge-compare`) is
ours. Commit only findings: card names, our summary of each side's behavior, the classification, and short quotes
of single script lines where needed to explain a finding.

## Phase 0: feasibility (report it before Phase 1)
- Shallow-clone Forge (`--depth 1`). Build it headless with Maven if the build fits the machine (4 cores, 15 GB; use
  `-T 2`, `MAVEN_OPTS=-Xmx4g`; stop and report if it doesn't). Confirm `forge-gui-desktop`'s `SimulateMatch` and the
  puzzle loader (forge-gui/res/puzzle/*.pzl) run. If the build is too heavy, Phase 1 doesn't need it: say so and go on.
- Hand-compare ~20 cards across mechanics (a vanilla creature, an ETB trigger, a modal spell, an aura, an equipment,
  a planeswalker, a saga, a land with an "instead" replacement such as Heart of Yavimaya, an X spell, a cost reducer,
  a copy effect, a lord, a "for each" count, a delayed trigger, a split/adventure card, a DFC).

## Phase 1: static comparison of every card both engines have
1. A parser for Forge card scripts (`Name`, `ManaCost`, `Types`, `PT`, `K:`, `A:` abilities, `T:` triggers, `S:`
   statics, `R:` replacements, `SVar:` sub-abilities, `AlternateMode`/faces) into a neutral per-card summary: per
   ability its kind (spell/activated/triggered/static/replacement/keyword), cost parts, trigger event and conditions,
   target restrictions, effect kinds in order, numbers (fixed or what they count), durations, optional/"you may".
2. The same summary from our compiled AST (structure.rs and ability.rs are the starting point).
3. Match cards by name (faces too) and diff the summaries. Build the mapping between the two vocabularies
   iteratively; record representation-only differences as mapping rules, not findings.
4. Classify every remaining difference: (a) our bug, (b) Forge bug, (c) same behavior written differently (→ mapping
   rule), (d) a judgment call (→ register entry, provisional, if a reading is chosen). Start with the classes most
   likely to hide real bugs: numbers and what they count, target restrictions, trigger events/conditions, durations,
   optional vs mandatory, who chooses.
5. Fix (a) where small with a regression test on the real card citing the rule and quoting rulings; list larger ones
   in engine-gaps.md. Record (b) in docs/agents/reports/forge-compare-1.md (not in our register). Every (d) entry quotes
   every ruling of the cards involved.
Report coverage: cards compared, differences found per class and per ability kind, fixes, and the mapping-noise rate,
so the coordinator can size Phase 2 (running Forge puzzles/scenarios in both engines). Write a tool command
(`mtg-tools forge-compare --forge <path> [--card X]`) so the comparison can be re-run.

Effort high for the build and parser; each classification of a difference as (a) or (d) reviewed at max. Check EVERY
ruling of the cards involved before calling anything provisional; standing user policies apply (worker prompt).
Parallel sessions: several (register sweep, gap fixes, verified-gap, arena logs, a clean-room layers crate). Merge the
branch before landing. `cargo test --workspace` passes; yield row; notify the coordinator.

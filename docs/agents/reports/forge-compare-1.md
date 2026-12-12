# forge-compare-1: Forge as an independent oracle — Phase 0 hand comparison and Phase 1 static comparison

Item: `docs/agents/items/forge-compare-1.md`. This report covers Phase 0's hand comparison and
Phase 1 steps 1–4 (the tool, the vocabulary mapping and the triage). The Forge build (Phase 0's
first bullet, below), fixes (step 5), review and landing are the coordinator's.

Forge checkout compared: Card-Forge/forge at `7218d755` (2026-12-11), read at run time from
outside the repository. Nothing of Forge's is in this repository: the tool reads its card scripts
from the path given on the command line; this report contains card names, our own summaries of
what each engine does, classifications, and a few short parameter fragments of single script lines
where a finding needs them (Forge is GPL-3.0, this repository MIT).

## How to run

```sh
export CARGO_BUILD_JOBS=2
cargo run --release -p mtg-tools -- forge-compare --forge <forge checkout> --summary
cargo run --release -p mtg-tools -- forge-compare --forge <forge checkout> --card "Heart of Yavimaya" --dump
cargo run --release -p mtg-tools -- forge-compare --forge <forge checkout> --examples target:20 --tier verified
cargo run --release -p mtg-tools -- forge-compare --forge <forge checkout> --raw --summary   # no representation rules
cargo run --release -p mtg-tools -- forge-compare --forge <forge checkout> --without forge-default-duration --report target/fc-no-duration.tsv   # what one rule absorbs
```

`--forge` takes the repository root or its `forge-gui/res/cardsfolder`. The remaining differences
go to `target/forge-compare.tsv` (git-ignored; `--report PATH` to change it), one row per
difference: card, tier, face, ability label, ability kind, field class, ours, Forge, our ability
text, Forge's description. A full run (load and summarize 34,480 Forge scripts, compile and
summarize our 32,159 cards, diff, and re-diff once per representation rule for the absorption
counts) takes about 30 seconds in release.

## Phase 0: build and runtime feasibility

- Shallow clone (`git clone --depth 1`, outside the repository): 15 seconds, 34,485 card
  scripts, 383 puzzle files.
- Headless Maven build, `MAVEN_OPTS=-Xmx4g mvn -B -T 2 -pl forge-gui-desktop -am -DskipTests
  package`: succeeds in about 4 minutes on a build machine (4 cores, 15 GB); Maven Central is
  reachable through the proxy (about 130 MB of dependencies in `~/.m2`). The result is a
  `forge-gui-desktop-*-jar-with-dependencies.jar` of 34 MB.
- `SimulateMatch` runs headless. Forge's assets directory is the working directory (unless the
  version string contains "git"), so run it from `forge-gui/`:
  `java -jar ../forge-gui-desktop/target/forge-gui-desktop-<ver>-jar-with-dependencies.jar sim -D <deck dir> -d a.dck b.dck -n 2 -s 1`
  plays AI-vs-AI games (about 1.2 s each) and prints the full game log. Forge's `Main` sets up
  Sentry crash reporting to an external host before it dispatches on the mode, so a Phase 2
  harness should call the game classes itself rather than go through `Main`.
- Puzzle loader: Forge has no command-line puzzle mode. A driver of about 40 lines of our own
  Java, kept outside this repository (it links Forge's GPL code), initialises the model, loads
  the puzzles with Forge's puzzle reader (all 383 load) and starts a game whose start hook
  applies a puzzle's state: each runs headless in 0.2–0.4 s. With two AI players and no goal
  enforcement the outcome means nothing (the first AI "wins" on turn 2), and some runs log
  index errors from game threads on exit. Puzzles are board states plus a goal, so Phase 2 needs
  a driver that applies scripted actions to a loaded state and dumps the result, not AI play.

## Phase 0: hand comparison

Twenty-two cards, one or more per mechanic the item lists, compared by reading each Forge script
next to our compiled AST (`mtg-tools roundtrip --card X --ast`) and the tool's two summaries
(`--dump`). "Same" means the two engines encode the same behaviour; the notes say how the
encodings differ, since those differences became the first mapping rules.

| Card (mechanic) | Ours | Forge | Verdict |
|---|---|---|---|
| Grizzly Bears (vanilla) | no abilities | no abilities | same |
| Elvish Visionary (ETB trigger) | `EntersBattlefield(Source)` → draw 1 | zone-change trigger (any zone → battlefield, the card itself) → draw 1 | same |
| Cryptic Command (modal) | modal, min = max = 2 of 4 modes | a "charm" with a choice count of 2 over four sub-abilities | same |
| Rancor (aura) | Enchant creature keyword; static +2/+0 and trample to the enchanted creature; dies trigger returns it to hand | Enchant keyword; continuous static with power +2 and trample; battlefield → graveyard trigger returning the last-known card | same |
| Bonesplitter (equipment) | static +2/+0 to equipped; Equip {1} keyword | same, Equip as a keyword with a cost parameter | same |
| Liliana of the Veil (planeswalker) | +1 each player discards; −2 target player sacrifices a creature; −6 piles: you separate, the target player chooses, sacrifice the chosen pile | the same three loyalty abilities (the −6 as a two-piles effect separated by you, chosen by the targeted player) | same |
| The Eldest Reborn (saga) | three chapter triggers (`chapter:1..3`) | a chapter keyword naming three sub-abilities | same (representation: chapters are a keyword in Forge) |
| Heart of Yavimaya ("instead" replacement) | replacement of its own entering: sacrifice a Forest, then if one was sacrificed put it onto the battlefield, otherwise into the graveyard | replacement of the move to the battlefield with the same sacrifice / conditional moves | same |
| Fireball (X spell, cost increase) | 0..any number of targets, X divided evenly rounded down; static "costs {1} more for each target beyond the first" | same: minimum 0 targets, X divided evenly rounded down; a cost-raising static counting targets minus one | same (both allow zero targets) |
| Etherium Sculptor (cost reducer) | artifact spells you cast cost {1} less | cost-reducing static, artifact spells, activator you, amount 1 | same |
| Clone (copy) | optional "enter as a copy" replacement | an "ETB replacement" keyword (copy, optional) choosing another creature | same (Forge's "other" is moot: Clone isn't on the battlefield yet) |
| Lord of Atlantis (lord) | other Merfolk get +1/+1 and islandwalk | same | same |
| Blanchwood Armor ("for each") | +X/+X, X = number of Forests you control | same, X an SVar counting Forests you control | same |
| Sneak Attack (delayed trigger) | put a creature card from hand onto the battlefield; it gains haste; delayed trigger sacrifices it at the next end step | the same, with the sacrifice written as an "at end of turn: sacrifice" parameter of the haste effect | same — **mapping rule found**: Forge's `AtEOT$` is a delayed trigger |
| Fire // Ice (split) | Fire: 2 damage divided among one or two targets; Ice: tap target permanent, draw a card | same; faces separated by `ALTERNATE` | same |
| Bonecrusher Giant // Stomp (adventure) | "becomes the target of a spell" → 2 damage to that spell's controller; Stomp: damage can't be prevented this turn, 2 damage to any target | same (Forge's description says "When", the Oracle "Whenever"; the trigger mode behaves as "Whenever") | same |
| Delver of Secrets // Insectile Aberration (DFC) | upkeep: look at the top card, you may reveal it, transform if an instant or sorcery is revealed | same, with the "may" as a reveal-optional parameter | same — **mapping rule found**: Forge's `RevealOptional$` is optional |
| Llanowar Elves (mana) | mana ability {T}: Add {G} | an activated ability whose effect is mana | same (representation: Forge has no mana-ability kind) |
| Counterspell, Lightning Bolt, Swords to Plowshares | counter target spell; 3 damage to any target; exile target creature, its controller gains life equal to its power | same | same |
| Shivan Dragon (firebreathing) | {R}: +1/+0 until end of turn | a pump with no stated duration (Forge's pump lasts until end of turn by default) | same — **mapping rule found**: Forge's default duration |
| Mulldrifter (evoke) | Evoke keyword; ETB draw 2 | same | same |

Phase 0 found no behavioural difference on these cards. It did fix the shape of the comparison:
Forge's defaults (until end of turn for pumps, optional hidden-zone searches, mana abilities as
plain activated abilities) and shorthands (chapter, ETB-replacement and enters-with-counters
keywords, `AtEOT$`) are where most raw differences come from, which Phase 1 confirmed.

## Phase 1: method

The tool is `crates/mtg-tools/src/forge_compare/`:

* `forge.rs` reads each script (`Name`, `ManaCost`, `Types`, `K:`, `A:`, `T:`, `S:`, `R:`, `SVar:`,
  faces split at `ALTERNATE`) and follows sub-abilities through SVars (`SubAbility$`, `Execute$`,
  a charm's choices, branch/repeat/pile/coin/vote outcomes, and any parameter naming a `DB$`
  SVar). A card scripted twice keeps the non-rebalanced (non-Alchemy) script.
* `ours.rs` serializes our compiled abilities through `tree.rs`, a small serde serializer that
  keeps each enum's type name (so `Effect::Exile` is never confused with `ZoneKind::Exile`), and
  walks the tree.
* Both produce the neutral summary of `summary.rs`, per face and per ability: kind (spell,
  activated, mana, loyalty, triggered, static, replacement, keyword), cost parts, trigger event
  (with "self" when the subject is the object itself) and intervening-if, the zone it functions
  from, targets (`kinds[min..max]` per instance of "target"), effect kinds, numbers (literals ≥ 2,
  X, and the kind of a variable number: count / property of an object / reference to an earlier
  result), durations, "you may", and granted keywords.
* `mapping.rs` holds the vocabulary (each engine's names → one canonical token; an untranslated
  name passes through as `forge:Name` / `ours:Name` and shows up as a difference) and the
  representation rules (whole-ability rewrites, each switchable, see below).
* `diff.rs` aligns abilities (same kind and keyword first, best match by effect overlap, trigger,
  cost and targets; then across kinds when effects overlap) and diffs field by field into typed
  differences: `missing-ours`, `missing-forge`, `kind`, `cost`, `trigger-event`,
  `trigger-condition`, `zone`, `target`, `effect-kinds`, `number`, `number-kind`, `duration`,
  `optional`, `grants`.

The vocabulary was built iteratively: run over every card, read the most frequent differences,
and translate a name or add a rule whenever a difference was the same behaviour written
differently. About 15 rounds.

## Counts

(The implementer's run. The review fixed bugs in the tool and the counts changed: see
"Review" at the end for the corrected numbers.)

Cards: Forge 34,480 scripts; ours 32,159 cards (paper cards legal in some format, the pool of
`docs/verified-cards.tsv`); 32,121 matched by name (38 of ours have no Forge script: mostly meld
results and a few Commander Legends/Battlebond-era names Forge files differently; 2,359 Forge
scripts have no card in our pool: Alchemy, digital-only, un-sets and tokens). 32,966 faces
compared, every matched face found.

| tier | cards matched | differing cards | differences |
|---|---|---|---|
| verified | 19,905 | 2,794 | 3,724 |
| round-trip | 8,850 | 1,314 | 1,744 |
| compiled | 3,283 | 1,412 | 2,076 |
| unsupported | 35 | 35 | 55 |
| not in the tier file | 48 | 0 | 0 |

26,566 of 32,121 matched cards (83%) have no difference at all.

Differences: **24,026 raw** (vocabulary only, no representation rule) → **7,599 remaining**
(all rules); the rules absorb 16,427 (68.4%).

| field class | raw | remaining |
|---|---|---|
| missing-ours (Forge has an ability we don't) | 2,680 | 382 |
| missing-forge | 3,068 | 549 |
| kind | 2,034 | 10 |
| cost | 492 | 343 |
| trigger-event | 1,058 | 439 |
| trigger-condition | 543 | 71 |
| zone | 79 | 93 |
| target | 355 | 312 |
| effect-kinds | 3,806 | 2,456 |
| number (literals, X) | 679 | 607 |
| number-kind (what a variable counts) | 1,355 | 1,393 |
| duration | 6,519 | 166 |
| optional | 725 | 467 |
| grants | 633 | 311 |

Remaining by ability kind: triggered 2,880, spell 1,641, static 1,271, activated 893, replacement
369, keyword 276, loyalty 181, mana 88.

## Triage

Every disagreement was adjudicated against the Oracle text, the CR and the card's rulings, not
against Forge. Counts examined per class (a "group" is a set of rows with the same ours/Forge
values; the tool prints the largest groups with `--summary`):

| class | remaining | examined | (a) ours | (b) Forge | (c) representation | (d) judgment |
|---|---|---|---|---|---|---|
| number | 607 | all 85 two-sided rows + ~40 one-sided | 0 | 0 | all | 0 |
| number-kind | 1,393 | ~40 rows in the top 10 groups | 0 | 0 | all | 0 |
| target | 312 (1,055 before the last fixes) | the top 60 groups (~400 rows) | 0 | 0 | all (one was our summarizer's bug, fixed) | 0 |
| trigger-event | 439 | the top 40 groups (~550 rows before the last fixes), all 124 self/non-self rows | 0 | 0 | all | 0 |
| trigger-condition | 71 | 18 sampled | 0 | 2 (pattern) | 16 | 0 |
| duration | 166 | every group (all 166 rows) | 0 | 5 cards in 3 patterns | rest | 0 |
| optional | 467 | 32 sampled + all 43 "Oracle says you may, ours not optional" rows | 0 | 0 | all | 0 |
| effect-kinds | 2,456 | all ~80 rows where ours lacks an effect Forge has; 20 of the rest | 0 | 0 | all | 0 |
| cost | 343 | the top 40 groups (~250 rows) | 0 | 0 | all | 0 |
| missing-ours / missing-forge | 382 / 549 | the top 40 groups of each (~650 rows) | 0 | 0 | all | 0 |
| grants, zone | 311 / 93 | all 17 two-sided grants rows; every zone group | 0 | 0 | all | 0 |

### (a) candidate bugs in our engine

(The review found one, Planar Nexus, in the `zone` class: see "Review".)

**None confirmed.** No sampled difference showed our engine behaving against the Oracle text, the
CR or a ruling. Places where it first looked like it did, and why it doesn't:

* "You may cast an instant or sorcery spell from among them" (Mindclaw Shaman and ~40 more):
  our `CastCard` has `optional: false`, but the card is chosen with `Sel::Choose { up_to: true }`,
  so choosing none is the "may" (`resolve.rs`, `Effect::CastCard`); `optional: false` there means
  "cast if able" for the card chosen.
* Tidebinder Mage, Extraction Specialist ("for as long as you control ~"): ours ends the effect
  when control of the source changes and doesn't restart it (`layers.rs`,
  `Duration::WhileYouControlSource`; already pinned by
  `tests/rulings/r_ruling_research_1_for_as_long_as.rs`). Forge is the one that differs (b1).
* "Whenever ~ deals damage" (Exalted Angel, Mourning Thrull, Drinker of Sorrow): ours is a batched
  trigger (`TriggerCond::Batched`), once per simultaneous damage event, as Vessel of the
  All-Consuming's ruling (2022-02-18) says: "If it deals damage to multiple players and/or
  permanents at the same time ..., that ability triggers only once"; Forge's `DamageDealtOnce`
  agrees.
* Goblin Cadets, Witch Engine (an opponent gains control of the creature): Forge writes an explicit
  removal from combat; CR 506.4 does this as a rule, so the missing effect on our side is
  representation only (it may be worth one test that our control change removes the creature from
  combat, if none exists). (Review: it exists, `tests/cr/r506_removal_from_combat.rs`,
  `control_change_removes_from_combat`.)

The honest reading: at this granularity (effect kinds, literal numbers, target kinds, trigger
events) the two engines agree on every card sampled; remaining differences are representation
and the tool's own blind spots (listed below), not behaviour. Finding bugs of the kind the
round-trip and the rulings tests already miss needs finer fields (which player is affected,
filters' qualifiers, exact counts of each effect) or Phase 2's dynamic comparison.

### (b) Forge bugs

Recorded here only (not in our register). Each was checked against the Oracle text, the CR and
every ruling of the card.

1. **"For as long as you control ~" ends only when ~ leaves the battlefield.** Tidebinder Mage
   (its untap-prevention effect has `Duration$ AsLongAsInPlay`), Extraction Specialist ("That
   creature can't attack or block for as long as you control Extraction Specialist": `Duration$
   UntilHostLeavesPlay`). If another player gains control of the source, Forge's effect goes on.
   Tidebinder Mage's rulings (2013-07-01): "If another player gains control of Tidebinder Mage, the
   creature will no longer be affected by the ability preventing it from untapping, even if you
   later regain control of Tidebinder Mage." and "If you lose control of Tidebinder Mage between
   when it entered the battlefield and when the ability resolves, the target creature will become
   tapped. However, it won't be affected by the other effect and will untap as normal during its
   controller's untap step." CR 611.2b (a "for as long as" duration that ends doesn't begin again).
   Extraction Specialist's only ruling (2022-04-29) covers it leaving the battlefield, which both
   engines handle.
2. **A stated-duration-less effect lasts only until end of turn.** "It gains haste. Sacrifice it at
   the beginning of the next end step." (Balduvian Atrocity, Emperor of Bones: a pump with the
   haste keyword and no `Duration$`, which Forge ends at end of turn) and Depthshaker Titan ("any
   number of target noncreature artifacts you control become 3/3 artifact creatures. Sacrifice
   them at the beginning of the next end step.": an animate with no `Duration$`). CR 611.2a: "If no
   duration is stated, it lasts until the end of the game." The difference shows only when the
   sacrifice doesn't happen (the delayed trigger is countered, say by Stifle, or kept from
   triggering), so it is rare in play. None of
   these cards has a ruling about the duration. The pattern (Forge's pump/animate default where the
   Oracle states no duration) likely recurs on other cards; the tool's `duration` class lists the
   ones it sees (`ours - | forge eot`).
3. **"Must be blocked this combat if able" lasts the turn.** Neyith of the Dire Hunt: the
   requirement is a hidden keyword on a pump with the default (end of turn) duration; the Oracle
   says "That creature must be blocked this combat if able." The difference shows with an
   additional combat phase. Neyith's rulings (2020-06-23) don't address the duration.
4. **Intervening "if" conditions not in the Oracle text.** Eiganjo Free-Riders ("At the beginning of
   your upkeep, return a white creature you control to its owner's hand.") has an `IsPresent$`
   condition on a white creature you control, so with none the ability doesn't trigger; Sun
   Droplet's upkeep trigger likewise requires a charge counter. CR 603.4 makes a trigger conditional
   only through an "if" clause in its text; without one the ability triggers and does what it can.
   Observable only through things that see triggered abilities on the stack (Stifle, "whenever an
   ability triggers"). Not counted further: Forge uses such conditions as AI/performance shortcuts
   on many cards (the `trigger-condition` class's `- | intervening-if` rows).

Forge's descriptions also differ from the Oracle text in places (Bonecrusher Giant "When" for
"Whenever", Imaginary Threats "target player" for "target opponent"); the scripts' parameters
behave per the Oracle text, so these aren't counted as bugs.

### (d) judgment calls

None found where the CR and rulings leave the question open and the engines chose differently.
Two places where both engines made the same choice, for the record: Fireball (and every "any
number of targets") may be cast with zero targets in both; a search for a card with a stated
quality may find nothing in both (CR 701.23b), whether or not the text says "you may search".

## Mapping rules and the noise rate

Representation rules (in `mapping.rs`, `RULES`), with the differences each absorbs (the count that
reappears when only that rule is switched off; rules overlap, so the column sums to more than the
16,427 absorbed together):

| rule | absorbed | what |
|---|---|---|
| forge-default-duration | 6,202 | Forge's pump/animate/effect/protection effects last until end of turn unless `Duration$` says otherwise |
| forge-mana-ability | 2,057 | a Forge activated ability that adds mana and has no target is a mana ability (CR 605.1a) |
| forge-etb-keywords | 1,631 | Forge's enters-with-counters and ETB-replacement keywords are replacement effects (CR 614.1c) |
| spell-paragraphs | 1,163 | an instant or sorcery's paragraphs are one spell ability (we compile one per paragraph) |
| trigger-alternatives | 1,056 | "When ~ enters or attacks" is one ability with alternative events for us, one line per event for Forge; also chapter lists ("I, II —") and "blocks or becomes blocked" |
| opaque-custom-effects | 802 | our named custom behaviors aren't compared on effect kinds |
| additional-cost | 576 | "As an additional cost to cast ~": our static, Forge's spell `Cost$` or cost-raising static |
| forge-cant-happen-replacements | 513 | Forge writes "doesn't untap" and "can't be countered" as replacements; ours are restrictions |
| forge-trigger-qualifiers | 477 | Forge writes many intervening-if conditions as qualifiers of the trigger's parameters |
| forge-spell-cost | 442 | Forge's `SP$` line carries the card's mana cost; `SP$ PermanentCreature` is the permanent spell |
| forge-hidden-keywords | 418 | Forge grants restrictions as hidden text keywords |
| optional-cost-effects | 297 | "You may [pay a cost]. If you do": our optional payment, Forge's sub-ability cost or unless-cost |
| one-paragraph-abilities | 252 | one Oracle paragraph we compile into several abilities of a kind ("... instead as long as ...") |
| class-levels | 204 | Class levels aren't compared (Forge's are keyword lines) |
| forge-text-keywords | 188 | Forge's rules-text keyword lines ("CARDNAME must be blocked if able.") are statics or replacements |
| permanent-is-default | 185 | an effect with no duration lasts indefinitely on both sides |
| forge-bookkeeping | 175 | Forge's internal cleanup triggers and (deferred) sticker sheets |
| deck-construction | 154 | partner variants, backgrounds, companions-of-the-Doctor, deck limits: not part of a game |
| choice-up-to | 151 | "You may choose/cast a card from among them": our choice of up to one |
| hidden-zone-choice | 131 | Forge's hidden-zone search lets the player find nothing unless `Mandatory$` |
| forge-alternate-additional-cost | 78 | Forge's alternate-additional-cost keyword |
| changeling-static | 63 | our Changeling keyword comes with its characteristic-defining static |
| backup-keyword | 54 | Backup expands to a triggered ability for us |
| cast-restrictions | 51 | "Cast ~ only during combat": our static, Forge's activation restrictions on the spell line |
| strive | 37 | Forge's Strive keyword, our cost-increasing static |

The vocabulary (translation of names, not counted above) covers about 160 Forge effect APIs, 28
static modes, 27 cost parts, the common trigger modes, replacement events and durations, and on
our side about 146 `Effect` variants, 30 cost parts and the common `TriggerCond`, `StaticEffect`,
`Restriction`, `Duration` and replacement-action variants. It is our own table of the key names the
comparison needs (no Forge source copied).

**Noise rate.** Of the 24,026 differences after vocabulary translation, 68.4% are absorbed by the
representation rules; of the 7,599 that remain, the triage found no behavioural difference in our
engine and 5 cards with Forge bugs in the ~2,500 rows examined (about a third of the remainder).
Extrapolating: the remaining static differences are essentially all representation or the tool's
blind spots, i.e. a static comparison at this granularity is close to 100% noise for finding our
bugs, while it does surface Forge-side deviations at a rate of roughly 1 per 500 remaining rows.

The tool's known blind spots (where it reports differences that aren't, or can't see ones that
are): which player is affected or chooses (`optional` mixes "you may" with another player's
choice on our side; Forge's `Defined$` isn't compared); filters' qualifiers (power, colour,
"you control") aren't compared, only base types; counts of repeated effects (three copies vs
"copy it three times"); granted abilities other than keywords; numbers in Forge's conditional
SVars beyond the common `Count$...N.M` forms; level-up and Class abilities; abilities inside
created effects (Forge's `Effect` with static/trigger SVars, our `AddRestriction`/`AddPlayerEffect`).

## Phase 2 estimate (running Forge scenarios in both engines)

Forge ships 383 puzzle files (`forge-gui/res/puzzle/*.pzl`: a board state per player — life, hand,
library, graveyard, battlefield with counters/attachments/ids — plus a goal such as "win this
turn") and about 300 Java test files, several of them game-simulation tests that set up a state,
perform actions and assert the result. The puzzles' goals need a solver, so they aren't directly
comparable; their states are useful as setups.

What Phase 2 needs:

1. A Forge-side headless driver (Java, outside this repository): load a state (a puzzle's
   `[state]` section or our own scenario file), apply a scripted sequence of actions (cast X
   targeting Y, choose Z), run to a stopping point, dump the resulting state as JSON. Depends on
   the Maven build working on these machines (the coordinator's Phase 0 step). 1–2 sessions.
2. Our side: an importer of the same scenario format into `TestGame` (cards by name, zones,
   counters, attachments, life) and the same state dump. The `.pzl` state format is simple
   `key=value; card|Modifier:...` lists. 1 session.
3. Scenario authoring: the static comparison doesn't produce scenarios on its own. Start from the
   classes where the engines encode things differently and a rule decides (durations of effects
   with no stated duration, "for as long as you control", optional choices, replacement effects
   of entering, batched triggers) and from Forge's own simulation tests' setups: 50–100 scenarios,
   1–2 sessions, then adjudication of each disagreement at the cost seen here (most will be
   choice-order or AI-choice differences, so the drivers must script every choice).

Roughly 4–6 agent sessions to a first useful run, plus adjudication. Given this report's result
(no static difference found an engine bug of ours), Phase 2's expected yield is in behaviour the
static summary can't see: interactions (layers, replacement ordering, triggers during resolution),
timing, and choices.

## Review (reviewer, Dec 11)

### Problems in the tool, fixed

The tool's structure is sound: the Forge reader follows `SubAbility$`, `Execute$`, charm
choices, branch/repeat/pile/vote outcomes and any parameter naming a `DB$` SVar (with a
cycle guard), splits faces at `ALTERNATE`, and pairs faces by name; `ours.rs` walks the
serialized AST with enum type names kept. No panics on odd input (missing SVars, empty
names, unmatched angle brackets are tolerated); the build is warning-free. Bugs found and
fixed (each with a unit test on made-up script lines or a real card on our side):

* Forge's `EndOfTurn` API was read as "end the turn"; it only carries an `AtEOT$`
  ("sacrifice it at the beginning of the next end step") — 10 scripts, false `effect-kinds`
  rows (Slave of Bolas, Dragon Whelp, Brackwater Elemental, ...).
* A sub-ability cost marked `Mandatory` ("Sacrifice ~. If you do, ...", 29 lines) was read
  as optional; `XMin1` ("X can't be 0") was read as a cost part.
* Keyword parameters: `Casualty:X` parsed `X` as a mana cost; Teamwork and Impending weren't
  number-first; Splice's cost is its second parameter; costs with spaces inside angle
  brackets (`ExileFromGrave<5/Card.Other/other card>`) didn't parse.
* Ours: `CountersFromAmong` (remove, or move with `to`) was tagged "counters+"; replacement
  actions nested in `Then` ("exile it instead. When you do, ...") weren't tagged; the energy
  payment check looked for an enum variant but the counter kind is a string (about 50
  false `cost` rows); "When you sacrifice ~" lost `:self`; "whenever one or more creatures
  attack" (`Batched` per batch) is one trigger per declaration (Forge's
  `AttackersDeclared`); "whenever a source deals damage to ~ / to you" is the recipient's
  event; poison/rad counters, convert, ring-tempts, vote and open-attraction names aligned.
* Rule order: `forge-text-keywords` ran before `deck-construction` and turned "~ can be your
  commander" / "A deck can have any number of cards named ~" into statics it no longer
  matched (15 `missing-ours` rows). Forge statics that only add an AI hint (`AddSVar$ AE`,
  `AITap`) are now bookkeeping (about 45 rows).
* New option `--without RULE[,..]`, to list exactly what a rule absorbs.

### What the big rules absorb (checked row by row with `--without`)

* `forge-default-duration` (6,147 distinct rows): 6,108 are ours "until end of turn" vs
  Forge's absent `Duration$`; only 2 of those abilities have no duration words in the
  Oracle text, and both are "during that turn" of an extra turn (Alchemist's Gambit, Kang
  the Conqueror), which ours applies at the start of that turn. The rule fires only on
  Forge's side, so ours "-" vs Forge default stays a difference (the Forge bugs below).
* `forge-trigger-qualifiers` (476): every absorbed row's Oracle text has an intervening
  ", if" (CR 603.4); conversely every Oracle intervening if is an intervening if of ours
  in the remaining `trigger-condition` rows.
* `hidden-zone-choice` (141): every absorbed "may" is in the Oracle text.
* `opaque-custom-effects` (802): the 103 rows where ours has concrete effects besides the
  custom were read against the Oracle text; all are in it.
* `forge-mana-ability`, `forge-etb-keywords`, `spell-paragraphs`, `trigger-alternatives`:
  read the definitions; they only re-shape, and a missing or extra part still shows as
  `effect-kinds`, `missing-*` or `kind` (the 10 `kind` rows below are such).

### Rows re-examined

Fresh random samples (seeds noted, `fc` helper in the review's scratchpad) plus full scans
of the patterns most likely to hide a bug of ours, each against the Oracle text, the CR
and every ruling of the cards involved; ASTs read where the summary couldn't tell:

| class | sampled | scanned in full | result |
|---|---|---|---|
| number-kind | 45 | the 210 rows where ours has no variable number; 11 ASTs | all (c) |
| effect-kinds | 45 | the ~250 rows where Forge has an effect ours lacks; 103 opaque rows; ~25 ASTs | all (c); 3 tool bugs |
| optional | 45 | the 121 rows "ours - / Forge may" (92 with "may" in the text: another player's choice, an amount, an up-to choice, or a custom/procedure that asks) | all (c) ours; 1 (b) |
| missing-ours | 45 | the ~100 triggered/activated/spell/mana/loyalty rows | all (c) or deferred stickers |
| cost | 45 | all 343 for tap/untap/mana/sacrifice-self disagreements | 4 (b) |
| trigger-event | 40 | the 46 "attacks / attackwith" and 62 rows of the suspect patterns (dies or exile, sacrifice ~, damage direction, leaves without dying, from anywhere other than) | all (c) |
| kind | — | all 10 (unclassified before) | all (b) |
| zone | — | all 93 | 1 (a); rest (c) |
| grants | — | the top 25 patterns ("loses flying", player hexproof, level/station lines) | all (c) |

### (a) bugs of ours: one, fixed

**Planar Nexus** ("This land is every nonbasic land type."): compiled as a battlefield-only
static. It defines its subtypes, is printed on the card, affects nothing else and isn't
conditional, so it is a characteristic-defining ability (CR 604.3a), which "function[s] in
all zones" (CR 604.3, 113.6a): in the library, hand or graveyard it is a Gate, Desert, Cave,
Urza's, ... card, so Gatecreeper Vine's "search your library for a basic land card or a Gate
card" must be able to find it. Its two rulings (2024-06-07: "Since Planar Nexus has the
subtypes Urza's, Mine, Power-Plant, and Tower, it will satisfy all of the requirements for
the abilities of Urza's Mine, Urza's Power Plant, and Urza's Tower to add additional mana.
...", "The list of nonbasic land types in the reminder text is exhaustive as of the release
of Modern Horizons 3. ...") don't touch the zones. Found through the `zone` class (Forge:
characteristic-defining). Fix: `oracle/patterns/r604_every_nonbasic_land_type_cda.rs` (the
only self-referential land-type text in the pool); test
`tests/rulings/r_p057_land_types.rs::planar_nexus_is_every_nonbasic_land_type_in_every_zone`
(fails before the fix).

### (b) Forge bugs, verified

The four claims hold; the durations were confirmed in Forge's own source, read at run time
(its `addUntilCommand`: `AsLongAsInPlay` ends on leaving play or phasing out,
`UntilHostLeavesPlay` on leaving play; only `UntilLoseControlOfHost`/`AsLongAsControl` end on
a change of controller; Pump and Animate end at end of turn unless `Duration$ Permanent`).
Our side of each is now pinned by a test.

1. "For as long as you control ~": Tidebinder Mage, Extraction Specialist. CR 611.2a, 611.2b;
   Tidebinder Mage (2013-07-01): "If another player gains control of Tidebinder Mage, the
   creature will no longer be affected by the ability preventing it from untapping, even if
   you later regain control of Tidebinder Mage." Extraction Specialist's only ruling
   (2022-04-29) covers it leaving. Tests: `r_p086_untap_locks.rs` (existing),
   `r_p098_returns.rs::extraction_specialist_restriction_ends_for_good_when_another_player_gains_control_of_it`.
2. No stated duration: Balduvian Atrocity, Emperor of Bones ("It gains haste."), Depthshaker
   Titan ("become 3/3 artifact creatures"). CR 611.2a: "If no duration is stated, it lasts
   until the end of the game." Their rulings (Balduvian Atrocity's six of 2024-11-08 on
   kicker, Emperor of Bones's six of 2024-06-07 on finality counters and adapt, Depthshaker
   Titan's two of 2025-07-25 on Vehicles and station) don't address it. Tests:
   `r_forge_compare_1.rs` (Stifle counters the delayed sacrifice; still hasty / still a 3/3
   artifact creature on the next turn).
3. Neyith of the Dire Hunt, "must be blocked this combat if able": a requirement with the
   pump's end-of-turn duration. CR 509.1c, 611.2a; its eight rulings (2020-06-23) don't
   address the duration. Test:
   `r_residue_hate_attack_block_block.rs::neyith_requirement_lasts_only_this_combat`
   (additional combat phase from Relentless Assault).
4. Trigger conditions not in the Oracle text: Eiganjo Free-Riders (`IsPresent$
   Creature.White`), Sun Droplet (`IsPresent$ Card.Self+counters_GE1_CHARGE`). CR 603.2, 603.4
   ("this rule only applies to an 'if' that immediately follows a trigger condition"), 609.3.
   Eiganjo Free-Riders has no rulings; Sun Droplet's one (2006-05-01, Two-Headed Giant) doesn't
   bear on it. Tests: `r_forge_compare_1.rs`.

New:

5. **{T} left out of "{T}, Sacrifice this artifact" costs**: Orzhov Locket (`Cost$ WB WB WB
   WB Sac<1/CARDNAME>`), Moratorium Stone (its second ability), Myr Incubator, Letter of
   Acceptance: in Forge an artifact tapped for mana can still be sacrificed for its other
   ability. CR 107.5, 118.3. Test: `r_forge_compare_1.rs::orzhov_locket_tapped_for_mana_cant_pay_its_draw_abilitys_tap_cost`.
6. **CR 605.1a's library criterion** (all 10 `kind` rows): Chromatic Sphere, Skycloud,
   Mossfire, Sungrass, Shadowblood and Darkwater Egg, Millikin, Deranged Assistant, Charmed
   Pendant, Selvala, Explorer Returned are mana abilities in Forge; CR 605.1a now requires
   that an ability's "cost and effect don't move any card to or from a library". Rulings
   (2026-08-05) on Chromatic Sphere, Millikin and Selvala: "... is not a mana ability.
   Players can respond to it, and it can't be activated in the middle of paying for a cost. A
   recent update to rule 605.1a has made any abilities that move cards to or from libraries
   no longer mana abilities." Ours: `r_p219_mill_resolution.rs` and the entries in
   `docs/RULING_DISCREPANCIES.md`.
7. **Garruk, the Veil-Cursed's −1** (likely; read from parameters, not run): `UnlessCost$
   Sac<1/Creature> | UnlessSwitched$ True | UnlessPayer$ You` makes the sacrifice the
   player's choice; ruling (2011-09-22): "... when that ability resolves, you must sacrifice
   a creature if you control one." Ours is pinned in `r_residue_misc_2b_restatements.rs`.

Not a bug: Spectral Force's description says "nontoken", its parameter doesn't.

### (c) and (d)

Everything else re-examined is representation or the tool's blind spots. (d): none.

### Corrected counts (after the review's fixes)

32,121 cards matched; 26,904 with no difference (was 26,566). Raw 23,605 (was 24,026: the
vocabulary fixes), remaining **7,102** (was 7,599), absorbed 69.9%.

| field class | raw | remaining |
|---|---|---|
| missing-ours | 2,680 | 323 |
| missing-forge | 3,068 | 551 |
| kind | 2,034 | 10 |
| cost | 331 | 180 |
| trigger-event | 1,012 | 391 |
| trigger-condition | 543 | 71 |
| zone | 78 | 92 |
| target | 355 | 312 |
| effect-kinds | 3,630 | 2,264 |
| number | 659 | 587 |
| number-kind | 1,355 | 1,393 |
| duration | 6,519 | 166 |
| optional | 708 | 451 |
| grants | 633 | 311 |

Final classification of everything examined (implementer's ~2,500 rows and the review's
~1,600): (a) 1 (Planar Nexus, fixed), (b) 23 cards in 7 patterns, (c) the rest, (d) 0.

More blind spots, beyond the implementer's list: cost amounts ("sacrifice two creatures"
and "a creature" are both `sac`), keywords lost ("loses flying") vs granted, Forge splitting
one Oracle ability into one line per zone or per choice (Eminence, Phyrexian Splicer,
Cadaverous Bloom), and abilities granted by copy exceptions or created triggers.

### Phase 2: the review's view

The implementer's estimate stands (4–6 sessions to a first useful dynamic run, plus
adjudication). The review's numbers add one point: the static comparison found one bug of
ours in ~4,000 examined rows, and it came from a field (functioning zones) the summary
already compares, while Forge deviates from the Oracle text about once per 200 rows. A
dynamic comparison will be dominated by adjudicating Forge's own deviations and AI-choice
differences. Before Phase 2, a cheap Phase 1.5 (one session) is likely the better yield:
compare cost amounts and "which player" (Forge's `Defined$`, our `who`), and sweep the
characteristic-defining and zone fields across the pool. Then, if Phase 2 goes ahead, keep
it to 30–50 scripted scenarios on the classes where a rule decides (durations without a
stated end, "for as long as", requirements' durations, mana-ability status, intervening
ifs), each with every choice scripted on both sides.

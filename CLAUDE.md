# mtg-sim — Magic: The Gathering rules engine

A Rust rules engine for simulating Magic games, built on the Comprehensive Rules
(`data/comprehensive-rules.txt`, effective 2026-11-06) and Scryfall bulk data
(`data/oracle_cards.jsonl.gz`, `data/rulings.jsonl.gz`, `data/oracle_tags.jsonl.gz`).
No UI. The data files are the source of truth — the CR text in this repo is newer than
most training data, so **read the actual rule text** (`grep -n "^702.19" data/comprehensive-rules.txt`)
instead of relying on memory. Notably: combat damage assignment order no longer exists
(510.1c/d: divide freely), "tribal" is now "kindred", and there are many new mechanics.

## Crates

- `crates/mtg-data` — loaders: Scryfall cards/rulings/tags, CR parser. Defines the
  `cr!`, `ruling!`, `interp!`, `rulesguru!` and `release_note!` citation macros and the interpretation-register check.
- `crates/mtg-engine` — the engine.
- `crates/mtg-api` — external decision interface: per-player observations, every legal
  option for every decision, the JSON agent protocol (`docs/AGENT_PROTOCOL.md`),
  `ExternalAgent` (child process) and `Session` (pull-style embedding).
- `crates/mtg-sim` — CLI simulator (`cargo run --release -p mtg-sim -- --games 100`);
  `--random-decks` fuzzes the engine with random decks of fully supported cards;
  `--properties` checks the metamorphic properties of `docs/PROPERTIES.md` (seat
  symmetry, snapshots, rollback, determinism and replay) over random games.
- `crates/mtg-tools` — coverage reports (`cr-coverage`, `card-coverage`,
  `rulings-coverage`, `unsupported`, `verified`).

Card tiers (`card_tiers.rs`): unsupported < compiled (fully supported) < round-trip <
verified (round-trip + every ability structure exercised by a test + clean in the
every-card sweep). `docs/verified-cards.tsv` records each card's tier and failed checks;
verified is the headline number, and `mtg-sim`/`mtg_api::Session` use only verified cards
by default (`--cards`, `ProtocolOptions::min_card_tier`). `TestGame` and `Game` don't check
tiers.

## Engine map (`crates/mtg-engine/src`)

| File | What |
|---|---|
| `game.rs` | `Game` state, players, effect registries, `ask()` for decisions |
| `object.rs` | `GameObject`, `Characteristics`, zones, stack info |
| `ability.rs` | The ability language (Effect, Sel, Filter, Value, Condition, Cost, TriggerCond, StaticEffect, Modification, ReplacementDef, Restriction, ...) |
| `eval.rs` | Evaluating Filter/Value/Condition/Sel/PlayerRef against the game (`Ctx`) |
| `resolve.rs` | Effect interpreter (`Game::exec`) |
| `layers.rs` | Characteristic computation, layers 1–7 with timestamps/dependencies (CR 613); collects active statics |
| `replacement.rs` | Replacement/prevention pipeline (CR 614–616) |
| `actions.rs` | Primitive actions: zone moves, draw, damage, life, counters, tokens, destroy, sacrifice, tap, attach |
| `triggers.rs` | Trigger detection from events, look-back (CR 603.10), APNAP stacking, delayed & state triggers |
| `sba.rs` | State-based actions (CR 704) and the settle loop (CR 117.5) |
| `stack.rs` | Targets (CR 115), modes, resolution (CR 608), countering |
| `casting.rs` | Casting (CR 601), activation (CR 602/605/606), costs (CR 118), legal actions, land play |
| `mana.rs`, `mana_abilities.rs`, `mana_abilities/` | Mana, costs, pools, payment solver, auto-tapping; `filters.rs`: payments with a mana ability that itself costs mana; `price.rs`: what a payment costs beside tapped permanents, the cheapest first; `payments.rs`: which one the player is asked for (`Decision::ChoosePayment`), each seen by making it on a copy of the game (`as_made.rs`) |
| `combat.rs` | Combat (CR 506–511), evasion, requirements/restrictions, damage assignment |
| `turn.rs` | Turn structure, steps, priority loop, main game loop |
| `keyword_impls.rs` | Hook points for keywords + a few built-in keyword expansions |
| `kw/` | **Keyword registry**: one file per keyword (family), `impl KeywordRules`, `inventory::submit!` |
| `keyword_actions.rs`, `keyword_actions_impl.rs` | Keyword actions (CR 701) |
| `oracle/` | Oracle text compiler (normalize → split → parse). `oracle/patterns/` is the **pattern registry** |
| `card.rs` | `CardDef` from Scryfall, `CardDb`, `card("Name")` |
| `card_tiers.rs` | Card tiers (unsupported < compiled < round-trip < verified), the `docs/verified-cards.tsv` loader, the strict-mode deck check |
| `testing.rs` | `TestGame` harness + `ScriptedAgent` |
| `properties/` | Metamorphic properties of whole games (seat symmetry, snapshots, rollback, determinism; copies, payments, combat damage, layer order; `docs/PROPERTIES.md`; legal actions and hidden cards shown: `mtg-api`'s `exact.rs`, `shown.rs`), tested by `tests/properties/` |
| `agents.rs` | `RandomAgent` |
| `cards/` | **Hand-written card abilities**, a staging area being emptied by compiling them (`ManualAbility`, one file per card; policy in `cards/mod.rs`) |
| `kwa/` | **Keyword action registry** (CR 701): one file per action; see also `keyword_actions*.rs` |
| `decision.rs`, `events.rs`, `types.rs`, `keywords.rs` | `Agent` trait and `Decision`/`Answer`; game events; basic vocabulary (ids, colors, types); the `Keyword` enum |
| Rule topics | `zones.rs` (CR 400–408), `target_rules.rs` (115), `special_actions.rs` (116), `cost_rules.rs`, `spell_costs.rs`, `cost_choices.rs`, `next_spell.rs` (118, 601.2), `cast_faces.rs` (a card's faces with the abilities granted to them, 601.3e), `life_totals.rs` (119), `excess_damage.rs` (120), `draw_rules.rs` (121), `counter_rules.rs` (122), `stickers.rs` (123), `names.rs` (201), `mana_value.rs` (202.3), `game_terms.rs` (700), `piles.rs` (700.3), `apnap.rs` (101.4), `as_though.rs` (609.4), `prevention.rs` (609.7, 615), `until.rs` (610.3), `skip.rs` (614.10), `copy.rs`, `copy_rules.rs` (707), `shortcuts.rs` (733), `modal_history.rs` |
| Keyword-action rules (CR 701) | `create_rules.rs`, `discard_rules.rs`, `exchange.rs`, `mill_rules.rs`, `reveal.rs`, `scry_rules.rs`, `search_rules.rs`, `shuffle_rules.rs`, `transform_rules.rs`, `behold.rs`; `dice.rs` (coins and dice, 705–706), `random_acts.rs` (discards, targets and modes at random); `splice.rs` (702.47) |
| Card and permanent kinds | `attach.rs`, `battle.rs` (310), `dfc.rs`, `flip.rs` (710), `adventure.rs` (716, 721), `classes.rs` (717), `attraction_cards.rs` (718), `cases.rs` (720), `rooms.rs` (709.5), `merge.rs` (731), `saga.rs` (715), `dungeons.rs` (309), `facedown.rs` (708), `tokens.rs`, `tokens_predefined.rs` (111, 114), `radiation.rs` (729), `monarch_initiative.rs` (726–727), `designations.rs`, `text_change.rs` |
| Game flow | `start.rs`, `opening_hand.rs`, `mulligan.rs` (103), `game_end.rs` (104), `restart.rs` (728), `turn_structure.rs` (500–505), `untap_choice.rs`, `untap_limits.rs` (502.3), `end_turn.rs` (725), `player_control.rs` (724), `subgame.rs` (730), `library.rs`, `choices.rs` |
| Formats and variants | `deck.rs` (100.2), `match_play.rs` (100.6), `ante.rs` (407), `multiplayer/` (800–811), `teams.rs` (805), `casual.rs` (900–905), `planechase.rs` (901), `commander_rules.rs` (903), `draft.rs` (905), `variants.rs` |
| Extension points | `custom.rs` (named custom behaviors), `oracle_ext.rs` (pattern registry dispatch) |
| Moves and entries | `entry_actions.rs` (what players do as a permanent enters: 614.12–614.13), `one_move.rs` (one verb moves all its cards at once: 608.2c, 608.2f), `simultaneous.rs` ("each player ..." and "for each ..." instructions: 101.4, 608.2e–f), `dig_steps.rs` (cards looked at or revealed from the top of a library) |
| Tooling | `structure.rs`: structural fingerprints of abilities (AST with literal parameters abstracted) and the structure log written when `MTG_STRUCTURE_LOG=<dir>` is set (abilities exercised in games), read by `mtg-tools structure-coverage`; `layers_export.rs`: a game's layer-relevant state in the clean-room layer reference's JSON (`crates/mtg-layers-ref`) with what the engine computed, for `mtg-tools layers-diff`; `TestGame`s write their final boards with `MTG_LAYERS_SNAPSHOT=<dir>`; `combat_export.rs`: combat decision points (declarations, damage steps) in the clean-room combat reference's JSON (`crates/mtg-combat-ref`) with what the engine decided, for `mtg-tools combat-diff` (`MTG_COMBAT_SNAPSHOT=<dir>` records the engine's tests); `costs_export.rs`: each spell cast and ability activated, once its total cost is determined, in terms of the clean-room costs reference (`crates/mtg-costs-ref`) with the engine's total, payability and payment, for `mtg-tools costs-diff` (`MTG_COSTS_SNAPSHOT=<dir>` records the engine's tests); `settle_export.rs`: the settle loop recorded step by step in the clean-room settle reference's JSON (`crates/mtg-settle-ref`), for `mtg-tools settle-diff`; every settle writes its record with `MTG_SETTLE_SNAPSHOT=<dir>`; `stack_export.rs`: targets announced and resolutions, for the clean-room stack reference (`crates/mtg-stack-ref`) and `mtg-tools stack-diff` (`MTG_STACK_SNAPSHOT=<dir>` records the engine's tests) |

Key invariants:
- Every zone change creates a new `ObjectId` (CR 400.7); the old object keeps its last
  known information. Use `game.current(id)` to follow an object; `is_live(id)` to check.
- Characteristics are recomputed by `recompute()` whenever `dirty`; mutate objects via
  primitives in `actions.rs` (they emit events and set `dirty`).
- Anything replaceable goes through `replace()`; anything that can trigger emits an
  `Event`; `flush_events()` detects triggers; `settle()` runs SBAs + puts triggers on the stack.
- Decisions go through `game.ask(player, Decision)`; always validate answers and fall back
  to a sensible default on `Answer::Default` or invalid answers.

Out of scope for now: `docs/DEFERRED.md` lists what the project has decided not to support
yet (Contraptions, host/augment, sticker sheets, digital-only cards, cards not legal in
any format, the dexterity cards Chaos Orb and Falling Star, the Conspiracy face-down
draft cards Illusionary Informant, Whispergear Sneak, Archdemon of Paliano, Agent of
Acquisitions and Deal Broker). Don't implement those; note anything new you run into there.

## Extending — prefer adding files over editing shared code

- **Keywords (CR 702)**: add `src/kw/<keyword>.rs` implementing `KeywordRules` and
  `inventory::submit! { KeywordRegistration(&X) }` (see `src/kw/bushido.rs`). Files in
  `src/kw/` are auto-included by `build.rs`.
- **Oracle patterns**: add `src/oracle/patterns/<topic>.rs` registering `EffectPattern`,
  `TriggerPattern`, `StaticPattern`, `ConditionPattern`, or `AbilityPattern` via
  `inventory::submit!` (see `src/oracle/patterns/mod.rs`). Auto-included.
- **Hand-written card abilities** (`src/cards/`): a staging area to be emptied — every
  `ManualAbility` is to become compiler-supported, and the hooks hand-written cards added
  become constructs any card can use (`docs/agents/compile-manual-plan.md`; remaining list:
  `docs/agents/items/MANUAL.texts.tsv`, `mtg-tools manual-list --write`). **Compile first,
  one-offs included**: compile an ability as grammar (patterns, an AST node, a named custom
  behavior or hook), even if only one card has it. A new hand-written ability is allowed only
  temporarily, when compiling it needs an engine construct beyond the work at hand: add
  `src/cards/<card>.rs` registering a `ManualAbility` (card, face, the exact normalized block
  from `mtg-tools unsupported --card "Name" --raw`, a `build` fn returning AST abilities, and
  a reason naming that construct), find its sources by the custom ability, never by name,
  and add a follow-up work item that compiles it. Every manual card needs a test in
  `tests/cards/m_<card>.rs` (kept as the behaviour test when the card is compiled);
  `mtg-tools manual-check` (also run by `cargo test`) fails on stale, now-compilable,
  duplicate or untested entries. See `src/cards/mod.rs`. The Oracle round-trip renderer
  reports these abilities as "manual" (verified by their tests).
- **Tests**: add files to `crates/mtg-engine/tests/{cr,keywords,actions,rulings,cards,properties}/`.
  Every `.rs` file there is auto-included into that directory's test binary. Name files by
  rule: `tests/cr/r704_state_based_actions.rs`, `tests/keywords/k702_019_trample.rs`,
  `tests/actions/a701_034_proliferate.rs`, `tests/rulings/<card_or_mechanic>.rs`.
- Edit core files only when the core is wrong or lacks a needed hook; keep such edits
  minimal and focused, and add a hook rather than special-casing.
- If you add an AST variant (`ability.rs`), handle it everywhere it's matched (the compiler
  will tell you) — never leave `todo!()`/`unimplemented!()` in engine code paths.

## Tests: citing rules and rulings

- Every rules test must cite the rule(s) it verifies: `cr!("704.5a", "704.5b");` at the
  top of the test. The macro fails the test if the rule doesn't exist, and
  `mtg-tools cr-coverage` counts citations. Only cite a rule if the test actually
  exercises that rule's behavior.
- Tests encoding a Scryfall ruling cite it: `ruling!("Card Name", "distinctive substring");`
  — fails if the card has no such ruling (so citations can't be invented). Copy the
  substring from the real ruling text (`zcat data/rulings.jsonl.gz | grep ...`).
- Rulings coverage counts ruling texts: a text shared by several cards is covered by a
  test on any card it applies to. Pick a card with typical wording, and when the cards
  word the relevant ability differently, test each wording (cards worded slightly
  differently can compile and behave differently). The `ruling!` macro needs literals,
  so a test looping over cards has one `ruling!("Card", "...")` line per card.
  `python3 scripts/rulings_batches.py summary|list|show P042|card "Name"` reports every
  ruling text as CITED, EXEMPT or OPEN and splits them into batches of similar rulings.
- Use `mtg_engine::testing::TestGame` (see its docs and `tests/smoke.rs`). Use real cards
  via `t.battlefield(P0, "Card Name")` etc. For rules that need a custom object, build a
  `CardDef::custom(...)`.
- Judgment calls (an ambiguous or silent rule you chose a reading of, a knowing deviation from
  the CR, or a policy for a choice the rules leave to players) go in the interpretation
  register, `docs/interpretations/<area>.md` (index: `docs/INTERPRETATIONS.md`, regenerate with
  `mtg-tools interpretations --write`): add an entry, or cite an existing one, with
  `interp!("<id>")` in the tests that pin it (`cargo test -p mtg-data` checks the register).
- Tests playing out a RulesGuru question cite its id, `rulesguru!(1234);`, and never its text (`docs/rulesguru/README.md`).
- Bugs that other Magic programs (XMage, Forge) had are indexed in `docs/other-engines/index.tsv`, each with the test that checks the
  situation here (`docs/other-engines/README.md`; `cargo test -p mtg-data` checks the rows). Never copy their code or texts.
- What people of Wizards' rules team answered on Bluesky is indexed in `docs/wizards-answers/index.tsv`, each with the test or register entry it bears on (`docs/wizards-answers/README.md`): strong evidence, not rulings. Cite a post by link and date, never copy it.
- A note of Wizards' release notes that Scryfall doesn't have as a ruling is cited by card and id, `release_note!("Card", "1a2b3c4d");`, never by its text
  (`docs/release-notes/README.md`; `scripts/release_notes.py` lists them). Once Scryfall has it, `ruling!` replaces it.
- Rules that have genuinely no engine-testable behavior (purely informational text,
  physical-card presentation, tournament/draft procedures) may be listed in
  `docs/cr-exemptions/<area>.tsv` as `rule<TAB>reason` (one file per area, to avoid merge conflicts). Be conservative: deck-construction rules,
  for example, are testable via deck validation code.
- Rulings with no engine-testable content (release notes, presentation, tournament policy)
  may be listed in `docs/rulings-exemptions/<batch>.tsv` as `Card<TAB>substring<TAB>reason`.
  `mtg-tools rulings-coverage --card "Name"` / `--text "substring"` shows per-ruling status.
- A ruling whose words contradict the card's Oracle text with no dated change to explain it
  gives way to the Oracle text (register `ruling-contradicting-oracle-gives-way`: exempt that
  part, keep citing the rest), and a ruling the data attaches to the wrong card is tested on
  the card it describes and cited under the card it's attached to (never exempt). Every such
  ruling, and every outdated or inconsistent one, gets an entry in `docs/RULING_DISCREPANCIES.md`
  (checked by `cargo test -p mtg-data`); see the rulings brief in `docs/agents/worker.md`.

## Commands

```sh
cargo build -p mtg-engine
cargo test -p mtg-engine                       # all engine tests
cargo test -p mtg-engine --test cr             # one test binary
cargo run --release -p mtg-tools -- cr-coverage
cargo run --release -p mtg-tools -- card-coverage
cargo run --release -p mtg-tools -- manual-check   # hand-written abilities: current, compiled-first, tested
cargo run --release -p mtg-tools -- interpretations --write   # judgment-call register index docs/INTERPRETATIONS.md
cargo run --release -p mtg-tools -- rulings-coverage --card "Tarmogoyf"
cargo run --release -p mtg-tools -- rulesguru-coverage   # RulesGuru's questions by status and batch (docs/rulesguru/README.md)
cargo run --release -p mtg-tools -- unsupported --limit 50 --filter "enters"
cargo run --release -p mtg-tools -- roundtrip --probe --limit 50   # round-trip mismatches likeliest to be misreadings first (docs/ROUNDTRIP.md, "The probe"; --known: its recall)
cargo run --release -p mtg-tools -- roundtrip --mutate --sample 500 --seed 1   # changed compiled forms the round trip wouldn't notice (docs/ROUNDTRIP.md, "The mutations")
rm -rf target/structlog && MTG_STRUCTURE_LOG=$PWD/target/structlog cargo test --workspace
cargo run --release -p mtg-tools -- structure-coverage --write docs/STRUCTURE_COVERAGE.md   # structures no test exercises
cargo run --release -p mtg-tools -- structure-coverage --card "Fetid Heath" --show-fingerprints
cargo run --release -p mtg-sim -- --games 200
cargo run --release -p mtg-sim -- --random-decks --games 1000   # fuzz: random decks; panics/hangs print a repro command
cargo run --release -p mtg-sim -- --properties --games 200 --jobs 3   # metamorphic properties (docs/PROPERTIES.md)
cargo run --release -p mtg-tools -- verified --card "Shock"      # a card's tier and failed checks
cargo bench -p mtg-engine --bench engine         # benchmarks, baseline in docs/BENCHMARKS.md (--bench card_pool: the slow ones)
# A new card set (docs/NEW_SET.md): download the Scryfall data and the CR into data/, then report the
# tiers before/after, the new cards by tier (swept with --names) and new CR rules without tests, in
# target/new-set/REPORT.md. --offline uses data/ files replaced by hand.
scripts/new-set.sh
scripts/new-set.sh --offline
python3 -I scripts/arena_grp_map.py   # Arena's card ids by printing, from Scryfall, into data/cache/arena-grp-map.tsv
cargo run --release -p mtg-tools -- arena-replay data/cache/arena-logs/<dir>/<log> --grp-map data/cache/arena-grp-map.tsv --every-state   # compare with MTG Arena logs (docs/agents/reports/arena-logs-1.md, arena-logs-2.md)
cargo run --release -p mtg-tools -- arena-replay data/cache/arena-logs/<dir>/<log> --grp-map data/cache/arena-grp-map.tsv --grp-map data/cache/17lands/cards.csv --grp-map data/cache/17lands/abilities.csv --every-state   # the same with 17lands' ids: tokens, abilities by text (docs/17lands/README.md)
cargo run --release -p mtg-tools -- lands17 data/cache/17lands/replay/*.csv.gz --report target/lands17   # costs, triggers, combats and quiet turns' outcomes of 17lands' public replay data, per card (docs/agents/reports/seventeen-lands-1.md)
cargo run --release -p mtg-tools -- layers-diff --stress --games 50 --jobs 2   # layer system vs the clean-room reference crates/mtg-layers-ref (its README: how to run)
cargo run --release -p mtg-tools -- combat-diff --scenarios --games 50 --jobs 2   # combat vs the clean-room reference crates/mtg-combat-ref (its README: how to run)
cargo run --release -p mtg-tools -- costs-diff --scenarios --games 200 --jobs 2   # casting/activation costs and payments vs crates/mtg-costs-ref (its README: how to run)
MTG_COSTS_SNAPSHOT=$PWD/target/costsnap cargo test --workspace && cargo run --release -p mtg-tools -- costs-diff --snapshots target/costsnap && rm -rf target/costsnap
cargo run --release -p mtg-tools -- settle-diff --stress --games 50 --jobs 2   # state-based actions and trigger stacking vs crates/mtg-settle-ref (its README: how to run)
MTG_SETTLE_SNAPSHOT=$PWD/target/settle-snap cargo test -p mtg-engine && cargo run --release -p mtg-tools -- settle-diff --snapshots target/settle-snap
cargo run --release -p mtg-tools -- stack-diff --scenarios --games 50 --jobs 2   # targets and resolution vs crates/mtg-stack-ref (its README)
MTG_STACK_SNAPSHOT=$PWD/target/stack-snap cargo test -p mtg-engine && cargo run --release -p mtg-tools -- stack-diff --snapshots target/stack-snap && rm -rf target/stack-snap
cargo run --release -p mtg-tools -- card-votes --forge <checkout> --mtgish <file> --parun <checkout> --phase <file> --summary   # where two unrelated projects' card data disagree with our compiled cards (docs/card-votes/README.md)
cargo run --release -p mtg-tools -- xmage-tests <checkout> --jobs 4 --index   # play XMage's own tests, from a checkout outside this repository (docs/xmage-tests/README.md)
# Regenerate docs/verified-cards.tsv and docs/CARD_COVERAGE.md (before each milestone, after a
# new card set or CR update). The sweep takes ~2.5 hours with 3 threads, so run it in four
# chunks (one command each, ~40 min; they cover 34,000 cards, the pool is 32,672) and run
# nothing else heavy alongside (a chunk exits 1 when some games failed, which the report records,
# and 2 when it stopped early on hung games: that report is partial, so rerun the chunk):
rm -rf target/structlog && MTG_STRUCTURE_LOG=$PWD/target/structlog cargo test --workspace
cargo run --release -p mtg-sim -- --every-card --threads 3 --from 0 --count 8500 --report target/every-card-0.tsv
cargo run --release -p mtg-sim -- --every-card --threads 3 --from 8500 --count 8500 --report target/every-card-1.tsv
cargo run --release -p mtg-sim -- --every-card --threads 3 --from 17000 --count 8500 --report target/every-card-2.tsv
cargo run --release -p mtg-sim -- --every-card --threads 3 --from 25500 --count 8500 --report target/every-card-3.tsv
cat target/every-card-[0123].tsv > target/every-card.tsv
cargo run --release -p mtg-tools -- verified --logs target/structlog --report target/every-card.tsv --write
cargo run --release -p mtg-tools -- card-coverage --write docs/CARD_COVERAGE.md
# Incremental refresh: sweep only the cards a file names (one per line; indices stay the full
# pool's) and merge those results over the ones carried over from the committed tier file:
cargo run --release -p mtg-sim -- --every-card --threads 3 --names target/names.txt --report target/every-card-partial.tsv
cargo run --release -p mtg-tools -- verified --logs target/structlog --fuzz-from docs/verified-cards.tsv --report target/every-card-partial.tsv --write
```

Build machines are small (4 cores, ~15 GB RAM) and running out of memory restarts the whole
machine, killing every agent on it: `export CARGO_BUILD_JOBS=2`, never run two cargo builds
at the same time in one worktree, and never build a second checkout just to compare
before/after numbers (report the after number and the base from an earlier measurement).

Before committing: `cargo build --workspace --all-targets` must be warning-free enough to
read, and `cargo test --workspace` must pass. Run `scripts/fmt.sh` (rustfmt on every Rust
file, since `cargo fmt` misses the test and registry directories `build.rs` includes;
`scripts/land.sh` checks it). CI (`.github/workflows/`, docs/CI.md) runs the build, the tests
and `scripts/fmt.sh --check` on every landing (through the development branch's pull
request). Scheduled runs test `main` as of its last merge, so a fix on the development branch
reaches them only when the user merges the pull request: nightly properties, random decks,
fuzz and the layers, combat, settle, costs and stack comparisons; the comparisons over the
engine's recorded tests on Saturdays; the every-card sweep on Sundays.

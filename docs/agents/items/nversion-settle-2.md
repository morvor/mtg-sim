# nversion-settle-2: compare our state-based actions and trigger stacking with the clean-room reference

WHY (user approved #4, Dec 10): nversion-settle-1 (169022c) built `crates/mtg-settle-ref`, a reference for CR 704 and
the 117.5 loop (SBAs, then triggers put on the stack in APNAP order, 603.3b) written from the rules alone (report:
docs/agents/reports/nversion-settle-1.md; its 21 readings: crates/mtg-settle-ref/README.md). This item compares it with
crates/mtg-engine's sba.rs/triggers.rs settle loop. Unlike nversion-settle-1, this item reads both. Same method as
nversion-layers-2 (2b953bf) and nversion-combat-2: an exporter, a `mtg-tools settle-diff` command, explained /
unexplained / skipped counts by reason.

## Work
Follow the report's "What nversion-settle-2 needs":
1. An engine exporter to the reference's Input JSON (players, permanents with P/T before counters and counters,
   damage and deathtouch damage, attachments and enchant restrictions, protections, the "entered since last check"
   flags, pending triggers and the stack, abilities translated into the reference's StaticEffect/TriggerEvent
   vocabulary; cards outside it skipped and counted by reason).
2. Decision replay: record the engine's answers (legend rule, trigger order, ...) and feed them as `Scripted`.
3. Compare each check's performed set (rule + object), the order triggers went on the stack, final zones and the game
   outcome, under an id mapping (both sides mint new ids, CR 400.7).
4. Corpus: TestGame boards at each settle (an env var like MTG_LAYERS_SNAPSHOT), random games (`--random-decks`),
   multiplayer and variant games (2HG, Commander, Archenemy, Planechase) where the engine supports them.
5. Triage every disagreement against the CR text and every ruling of the cards involved: our bug (fix with a regression
   test on real cards citing the rule; re-sweep with `--names`), reference bug (fix with a test), a reading (cite the
   register entry or register it provisional with both readings; the README's debatable 704.5y/310.11 reading gets
   this treatment explicitly), or a harness limit.
6. CR coverage: nversion-settle-1 changed `mtg-tools cr-coverage` to exclude every crates/*-ref crate (before, the
   replace/combat/settle references' citations were counted as engine coverage). Run `cr-coverage --write
   docs/CR_COVERAGE.md`, report the corrected numbers, and list any rule now uncovered (it needs an engine test or an
   exemption; write the engine tests for those within scope of this item, or list them for a follow-up).
Report: states compared and skipped (by reason), disagreements by class, bugs fixed, entries registered, corrected CR
coverage, and whether to run `settle-diff` nightly.

Effort high; every classification as our bug or a reading reviewed at max. Check EVERY ruling of the cards involved
before calling anything provisional; standing user policies apply. Parallel sessions: several. Merge the branch before
landing. `cargo test --workspace` passes; yield row; notify the coordinator.

STATUS (review, Dec 11): done. `mtg-tools settle-diff` (export `crates/mtg-engine/src/settle_export.rs`, harness
`crates/mtg-tools/src/settle_diff/`) compares the engine's settle loop with `crates/mtg-settle-ref` step by step (each
check, state triggers, each placement) and, inside the reference's vocabulary, as a whole loop: 46,878 loops of the
test suite (`MTG_SETTLE_SNAPSHOT`), 1,278 of 300 two-player games, 4,514 of 500 Free-for-All, Two-Headed Giant,
Commander, Archenemy and Planechase games, 37 stress boards (a cargo test); every loop agrees, 179 explained by name
(one registered reading, five harness limits), steps and whole loops skipped by reason. Two reference bugs (700.4
"dies" of a noncreature; 303.4d's Aura creature in two checks). Readings: 704.5y while attacked registered provisional
(`protector-replaced-while-the-battle-is-attacked`); `aura-equipment-legal-as-each-subtype` gained the reference's
alternative. The review found two engine bugs among the gaps the report listed and fixed them: abilities that trigger
on another ability triggering now trigger when that ability is removed for want of a target and go on the stack in
603.3b's second part, before the next check (Historian's Boon, Strict Proctor, Aboleth Spawn, Firebender Ascension);
objects one effect attaches together get timestamps in the order their controllers choose (613.7m; which Role 704.5z
keeps). It also made `known.rs`'s explanations exact, cleared the test corpus's one error (Lich's Mirror's 104.4b
loop) and timed the hooks off (no measurable cost). CR coverage unchanged (0 uncovered). Nightly: (b, c) and (d);
(a) weekly. Report: docs/agents/reports/nversion-settle-2.md (Review).

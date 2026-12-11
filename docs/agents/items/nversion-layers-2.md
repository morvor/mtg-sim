# nversion-layers-2: differential testing of our layer system against the clean-room reference

WHY (user approved #4, Dec 10): nversion-layers-1 (df9320a) built `crates/mtg-layers-ref`, a reference implementation
of CR 613 written from the rules alone (report: docs/agents/reports/nversion-layers-1.md; its 22 readings:
crates/mtg-layers-ref/README.md). This item compares it with crates/mtg-engine on many real board states. Unlike
nversion-layers-1, this item reads both implementations.

## Work
1. A harness (in `crates/mtg-tools` or a test-only crate) that extracts a game state from our engine into the
   reference's JSON input, as the report's "What nversion-layers-2 needs" lists: every visible object with its base
   controller, copiable base, counters with timestamps and choices; the engine's static abilities translated into the
   reference's ability format (conditions it can't evaluate passed as constants; untranslatable states skipped and
   counted); resolved effects as fixed object lists; copy effects with locked values and the 707.9f `decided` flag.
2. Compare names, types, subtypes, colors, ability multisets (normalize intrinsic mana abilities), P/T and controller.
   Use the reference's per-layer trace to localize each disagreement.
3. States to compare: (a) every test in crates/mtg-engine/tests that ends with a layer-relevant board (statics, copy,
   text change, type change) — snapshot at the end; (b) random games from `--random-decks` and the every-card sweep's
   decks restricted to layer-heavy cards (lords, anthems, Humility/Opalescence-style, copy, type-changing, text
   changing, counters), snapshotted at each priority pass; (c) hand-built stress boards from the reference's own tests.
4. Triage every disagreement against the CR text and every ruling of the cards involved: our bug (fix with a
   regression test on real cards citing the rule), reference bug (fix it in the reference, keeping its tests), or a
   reading where the two differ (compare with the register: if our engine's reading is already registered, cite it;
   if not, register it provisional with both readings as alternatives; the reference's README readings marked
   debatable — #2, #5, #11 — get this treatment explicitly).
5. Also check the two possible discrepancies nversion-layers-1 found and log them in docs/RULING_DISCREPANCIES.md if
   they hold: Volrath's Shapeshifter's 2004 ruling ("undefined characteristics ... uses the characteristic from its
   own card") against 612.6, and Lignify's 2007 ruling naming Verduran Enchantress (probably meant Dauntless
   Dourbark).
Report: states compared (and skipped, by reason), disagreements by class, bugs fixed, entries registered, and whether
the harness is worth running nightly in CI.

Effort high; every classification as our bug or a reading reviewed at max. Check EVERY ruling of the cards involved
before calling anything provisional; standing user policies apply. Parallel sessions: several. Merge the branch before
landing. `cargo test --workspace` passes; yield row; notify the coordinator.

STATUS (review, Dec 11): done. `mtg-tools layers-diff` (export `crates/mtg-engine/src/layers_export.rs`, harness
`crates/mtg-tools/src/layers_diff/`) compares the engine with `crates/mtg-layers-ref` on the final boards of the test suite
(17,417 states), random layer-heavy games at every priority pass (111,237 states in 1000 games) and 45 stress boards; after
the fixes the two agree on every compared state but for registered readings and two named harness limits. One engine bug
(a dependency loop applied out of timestamp order while waiting for an outside effect, `Game::pick_next_effect`; register
`dependency-loop-waits-as-a-whole`, provisional), five reference bugs; README readings 2 and 5a registered provisional
(`started-effect-continues-after-its-condition-stops`, `dependent-effect-waits-without-jumping-ahead`), 11 agrees with the
decided `subtypes-removed-with-a-card-type-stay-removed-once-it-returns`. Lignify's 2007 ruling logged (misleading);
Volrath's Shapeshifter's 2004 ruling not logged (the user's decision of Nov 5, `full-text-undefined-mana-cost`, settles it;
the reference's reading recorded there as an alternative). The review tightened the harness's explanations (they could hide
real disagreements), made panics fail a run, and compared anthem-only and self-removing-static boards (two more translation
gaps fixed). Nightly: (b) and (c), about 3 minutes; (a) weekly. Report: docs/agents/reports/nversion-layers-2.md (Review).

# nversion-replacement-2: compare our replacement and prevention pipeline with the clean-room reference

WHY (user approved #4, Dec 10): nversion-replacement-1 (6377a15) built `crates/mtg-replace-ref`, a reference for
CR 614–616 written from the rules alone (report: docs/agents/reports/nversion-replacement-1.md; its 13 readings,
7 marked debatable: crates/mtg-replace-ref/README.md). This item compares it with crates/mtg-engine's replacement
pipeline (replacement.rs, prevention.rs and their callers). Unlike nversion-replacement-1, this item reads both.

## Work
Follow the report's "What nversion-replacement-2 needs" (a)–(e):
1. An extraction point in our engine: each event offered to `replace()` with the snapshot the reference needs
   (players, the objects involved with current and as-entering characteristics and copiable values, active player and
   step, draws this step). Test-only or behind a feature flag; no behavior change.
2. A translation of our active replacement, prevention and "can't" effects into the reference's Effect and
   Restriction — per card, starting with the reference's own test corpus (~40 cards); count and skip what can't be
   translated.
3. Replay our choices into the reference as `Policy::Scripted` by value, with an id map (the reference keeps an id
   across zone changes; ours makes a new one, CR 400.7).
4. Compare event groups, destinations, amounts, enter status, decisions offered (options and chooser) and end state.
5. Scenarios: our engine's tests that exercise replacement/prevention (snapshot each event offered to `replace()`),
   the reference's own test inputs run through our engine where they can be built with TestGame, and
   `mtg-sim --random-decks` events where two or more effects applied.
6. Triage every disagreement against the CR text and every ruling of the cards involved: our bug (fix with a
   regression test on real cards citing the rule; re-sweep the cards with `--names`), reference bug (fix it in the
   reference with its tests), or a reading where the two differ (cite the register entry if ours is registered; if not,
   register it provisional with both readings as alternatives). The reference's debatable readings (1, 3, 4, 5, 7,
   12, 13, shield counters) get that treatment explicitly; note that the register already has entries on land plays
   replaced by their own "instead" and on "enters tapped" ordering.
Report: events compared and skipped (by reason), disagreements by class, bugs fixed, entries registered, and whether
to run the harness nightly.

Effort high; every classification as our bug or a reading reviewed at max. Check EVERY ruling of the cards involved
before calling anything provisional; standing user policies apply. Parallel sessions: several. Merge the branch before
landing. `cargo test --workspace` passes; yield row; notify the coordinator.

STATUS (review, Dec 11): done. Opt-in pipeline log (`replace_log.rs`, `MTG_REPLACE_LOG`), harness crate
`mtg-replace-compare` (README; `scripts/replace_compare.sh`; `cargo test -p mtg-replace-compare` checks every scenario).
The review's re-run: scenarios 82 compared (78 agree), engine tests (`cargo test --workspace` with the log on, 35,445
passing) 2,007 (1,995), corpus decks 4,233 (4,039), random decks 0 (34 groups with two or more effects, all outside the
corpus); every disagreement is at a registered reading, in that reading's shape. Our bugs fixed (3): "can't have counters"
effects ordered among replacements and letting Hardened Scales/Doubling Season modify counters that can't be put (CR
614.17c); two such effects offered to order; life floors offered when they wouldn't apply, which could make a player
lose (Worship with Bloodletter of Aclazotz). Reference bugs fixed (4): noncombat wither counters doubled, devour
sacrifices not simultaneous, shield counters against state-based destruction, blocked entering counters modified; a
fifth found by the review and documented, not fixed (reading 3's linearization: Grumgully's counter on Kalitas's
Zombie; needs the restructure). Register: provisional, awaiting the user: `dig-chosen-then-rest-separate-moves`,
`life-floor-counts-life-gained-in-the-same-damage-event`, `first-draw-in-draw-step-is-a-card-drawn`,
`damage-life-loss-per-source`; `replacing-instructions-run-as-the-effect-applies` decided by the rules (614.6) in the
review. Nightly: no; the script weekly and after pipeline changes. Report: docs/agents/reports/nversion-replacement-2.md
(Review). Tier file untouched (1,010 pending round-trip to verified rises from merged tests, for the coordinator).

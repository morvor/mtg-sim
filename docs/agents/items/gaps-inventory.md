# gaps-inventory: every confirmed engine gap in docs/agents/engine-gaps.md, then the verified cards' gaps fixed

WHY: docs/agents/reports/finish-line-review-1.md, criterion C9 ("no confirmed rules gap open for a
supported card") and its plan step 4. engine-gaps.md has lost track: confirmed gaps written since
Nov 10 live only in items' "Remaining" sections, yield rows, docs/MUTATION.md ("Latent, not
fixed") and docs/rulings-uncovered.tsv. Implementation item (effort high; review at max). Quote
every CR rule and ruling you rely on verbatim; check EVERY ruling of the cards involved, of every
date, before calling anything provisional.

## 1. Inventory (first commit, before any fix)

Read finish-line-review-1.md's C9 section (items 1–7 and the "Possible" paragraph), then every
"Remaining", "Left", "Not done", "Latent, not fixed", "Still not planned" and "Residual" passage in
docs/agents/items/*.md and docs/MUTATION.md written since Nov 10 (`git log --since=2026-11-10`),
docs/agents/yield.tsv rows since then, and docs/rulings-uncovered.tsv. For each confirmed gap (the
engine does something the CR, Oracle text or a ruling settles differently) add or update an entry
in engine-gaps.md: what goes wrong, a repro, the rule or ruling quoted, the cards affected with
their tiers (`mtg-tools verified --card`), and status. Mark fixed what is fixed (G32's
copy-ordering bullet: `tests/cr/r405_copies_order.rs`, `tests/cards/copies_ordered.rs`; the
payment planner after small-fixes-7/8; the next turn's upkeep after small-fixes-7). A difference
that is a reading rather than a settled rule goes to register-sweep-2 (list it in the report, don't
register it here). Dead code a mutation report names goes in a "cleanup" list.

## 2. Fix, verified cards first

In this order, each with a regression test citing `cr!`/`ruling!`:
- Uphill Battle's "played by your opponents" reads the entering controller, not who played it
  (Gather Specimens, Xantcha).
- The Mimeoplasm's entering copy ordered as 616.1e instead of 616.1c.
- Hardened Scales adding one per player for tribute.
- Thorn Elemental's "as though it weren't blocked" not offered after the attacked planeswalker left.
- Word of Command's gap (C1 note; its open ruling).
- Green Sun's Zenith: no record of who shuffles.
Not Invoke the Firemind: `x-announced-before-modes` is a documented deviation (user, call 37).

Then, as time allows, the compiled/round-trip ones (Tempt with Bunnies' per-player "for each",
token copies of several objects, Sacred Boon's delayed triggers, triggers.rs L1/L3/L4, C1's
`FirstTimeEachTurn` form, C5's referenced-records case, the cleanup list). Stop after the verified
six plus whatever fits one session; list what's left in engine-gaps.md for a gaps-fixes-N item.

Re-run the every-card sweep for the affected cards (`--names`, CLAUDE.md's incremental refresh) and
commit the tier changes; report any card whose tier drops.

`cargo test --workspace` passes; yield row; follow worker.md's one-item-per-session rule and notify
the coordinator.

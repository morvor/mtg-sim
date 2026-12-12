# cr-update-2026-11 — adopting the Comprehensive Rules effective 2026-11-06

Item: `docs/agents/items/cr-update-2026-11.md`. The CR text was downloaded as `scripts/new-set.sh` does
(`python3 -I scripts/new_set.py download-cr data target/new-set/download`, from
`media.wizards.com/2026/downloads/MagicCompRules%2020261106.txt`; not blocked) and replaces
`data/comprehensive-rules.txt` (manifest `data/rules-manifest.json`); CLAUDE.md's effective date and engine map
section numbers follow.

## 1. The rule map

`scripts/cr_renumber.py` (committed, re-runnable for the next CR):

- `map OLD NEW --out TSV [--overrides FILE]` parses both CRs (rules, Example paragraphs, continuation
  paragraphs; whitespace collapsed) and matches old to new: same number and text; then the same text with rule
  references masked (the nearest relative position first); then a close text match (difflib ≥ 0.6 at the same
  depth). Hand overrides replace a match and carry their reason into the note.
- `changes MAP OLD NEW --notes NOTES --out CHANGES` writes the classification sheet, one row per rule number
  added, removed or changed (and per unchanged rule whose reference now names other content); `renumbered` and
  `references` rows are classified automatically, every other row needs a hand note (it exits non-zero
  otherwise).
- `apply MAP [--since REV] [--dry-run] [PATH...]` rewrites moved numbers in `cr!`/`cr_example!` literals
  (multi-line ones too), comments after "CR"/"rule(s)", the cr-exemptions TSVs' first column, every number in
  `docs/interpretations`, and the living docs (AGENT_PROTOCOL, DECISIONS, EVERY_CARD, PROPERTIES, DEFERRED). It
  isn't idempotent (713 → 714 → 715), so after merging the branch it is re-run with `--since <pre-merge commit>`,
  which rewrites only the lines the merge brought in. Its docstring lists what it doesn't touch (file names, bare
  numbers in comments, string literals, reports, RULING_DISCREPANCIES.md, generated files).

Files in `docs/cr-maps/`: `20260925_20261106.tsv` (the map), `.overrides.tsv` (7 hand matches), `.notes.tsv`
(hand classification), `.changes.tsv` (the sheet).

Map (3,333 rows): same 2,966; refs (only referenced numbers changed) 39; reworded 26; moved 261;
moved-reworded 21; added 20. No old rule is left without a home.

What moved:
- **Meld cards got their own section, 713 "Meld Cards"**, and are no longer double-faced cards (712.1, 713.1:
  "They are not considered double-faced cards (although they were under previous rules)"). The old meld rules of
  712 (712.4c, 712.8b, 712.19, 712.21b, ...) moved to 713.x.
- Transform- and convert-only rules of 712 moved into 701.27 (transform: 701.27c–j) and 701.28 (convert:
  701.28c–h); 712 was renumbered around them (old 712.8 → 712.6, 712.9 → 712.7, 712.14a → 712.11a, ...).
- Old sections 713–733 moved up one (substitute cards 714 … handling illegal actions 734).
- Old 614.13b (no object chosen twice) merged into 614.13a; old 614.13c is 614.13b.

Classification of the 482 rule numbers in the sheet: renumbered 363, references 41, wording 58,
behavior 20 (counts by number: one old rule split or merged appears under each number it touches).

Applied: about 680 files renumbered mechanically (tests, engine comments, the reference crates, the register, the
exemptions, the living docs), then by hand the split rules (meld tests → 713.x, convert tests → 701.28x, the
cr_example!s whose examples moved), stale bare-number comments, `docs/RULING_DISCREPANCIES.md`'s current-rule
references (its quotes of archived CRs untouched), string literals, the replacement reference's 614.13 comments.
Test file names keep their old section numbers (`tests/cr/r712_meld_cards.rs` holds 713 tests, `r714_saga_cards.rs`
715, … `r733_*` 734): renaming them is cosmetic and would collide with the parallel sessions' work.

The new CR has one stale reference of its own: 702.146a (disturb) still says "See rule 712.8c", which meant the
cast-transformed rule (now 712.6b) and now names another one. Old 201.4e's "(See rule 713.)" pointed to substitute
cards; it now points to Meld Cards, which is what it meant.

## 2. Behavior changes

FIXES_PLACEHOLDER

## 3. Register entries touched

REGISTER_PLACEHOLDER

## 4. Coverage

| | Before (CR 2026-09-25) | After (CR 2026-11-06) |
|---|---:|---:|
| Numbered rules | 3,166 | 3,183 |
| Cited | 3,041 | COV_CITED |
| Covered via subrules | 73 | COV_SUB |
| Exempt | 52 | COV_EXEMPT |
| Uncovered | 0 | COV_UNC |
| Examples covered | 277 of 277 | COV_EX |

New exemptions: 713.3 and 713.4 (meld hidden-zone rules, as 712.4/712.5 for double-faced cards), 508.4e (see §2).

## 5. Review

REVIEW_PLACEHOLDER

## 6. Left

LEFT_PLACEHOLDER

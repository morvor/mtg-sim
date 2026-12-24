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

Every added, removed or changed rule is classified in `docs/cr-maps/20260925_20261106.changes.tsv` with a note.
Wording-only (58), for example: the 603.7d–g reference fixes (109.4b, 109.5, 113.7, 113.8, 405.4, 603.3a), 122.1g
(the split SBA already in 704.5v/w), 202.3b/c, 614.13b (old 614.13c), the 712 → 701.27/701.28/713 moves, 707.8,
714.2a/c, 714.4; 201.4f, 208.3 and 701.28h restate rules the CR already had elsewhere (old 720.5/722.5, 721.2c,
712.13a). The behavior changes (20 numbers), each with a test citing the new rule:

| Rule | Change | Engine |
|---|---|---|
| 712.1, 713.1 | Meld cards aren't double-faced cards | **Fixed.** `Layout::is_double_faced` excludes meld; `is_double_faced_or_meld` where both count (can't be turned face down: a meld *card*, not a token copy of one, 713.7/707.8a; the arena placement check; the copy fixture). The Oracle "double-faced card" filter excludes meld cards (Tetzin, Gnome Champion doesn't trigger for The Mightstone and Weakstone). A merged permanent with a meld-card component can't be turned face down (register `meld-component-of-a-merged-permanent-is-on-the-battlefield`, new, provisional). |
| 614.13a | An entering permanent's zone-change choices can't take objects *leaving* any zone at the same time (was: entering the battlefield only); old 614.13b merged | **Fixed.** `Game::move_objects` records `ZoneState::leaving_together`; `zones::changing_zones_with_entering` (with devour's picks, `entry_sacrifices`) is excluded from choices of objects that will change zones (`Sel::Choose`, random picks, devour, The Mimeoplasm); "as enters" effects that move nothing (counters, choices) may still choose them (`zones::as_enters_moves_objects`, Phylactery Lich's ruling). Two cases left as follow-ups (§6). |
| 700.17 | New: facing a dilemma | **Implemented.** The player who chooses a spell's or ability's modes faces a dilemma (`kw/dilemma.rs`, from `stack.rs choose_modes_and_targets`), per-turn counts, "whenever you face a dilemma" and "if you've faced a dilemma this turn" patterns; Seven of Nine compiles. Register `who-faces-a-dilemma` (new, provisional). |
| 701.72, a–c | New keyword action: assimilate | **Implemented.** `KeywordAction::Assimilate` (`kwa/assimilate.rs`): gain control, a +1/+1 counter, a Borg artifact creature in addition to its other types (205.1b), linked to the source; a permanent card elsewhere enters that way. Borg Queen, Perfection Manifest compiles. |
| 702.196, a–b | New keyword: beam me up | **Implemented.** `kw/beam_me_up.rs`: cast an instant or sorcery from the graveyard for its cost plus returning a creature you control (not one that "can't be beamed up"), exiled however it leaves the stack. Open Communications and Marooned compile. |
| 712.11b, 701.27j, 701.28h | A double-faced card with an instant or sorcery face that would be put onto the battlefield with that face up stays where it is (from the stack: graveyard); a copy of such a card ceases to exist | Cards: already so. **Fixed** for a copy of a spell entering transformed or converted (it had entered with its sorcery face up). |
| 903.5e | New: deck-construction abilities that apply only to the commander (rulebreaker) | **Implemented** for "A deck with this commander can have [types] cards of any color identity[ and any basic land cards]" (Seluma, The Everforger), either partner's included, in Commander and Commander Draft. Other wordings: follow-up. |
| 205.3g/j/m, 207.2c | New subtypes and ability words | Already so (read from the CR); **fixed** the curly apostrophe of Jem’Hadar, Na’kuhl and Vau-N’Akat. |
| 608.2g | New sentence: several spells cast during a resolution in the order of the player's choice | Already so (register `cast-order-as-chosen`). |
| 707.2 | Defense is a copiable value | Already so; asserted. |
| 508.4e | New: several effects putting a creature onto the battlefield attacking each keep their specification | Exempt: the engine gives an entering creature one attack specification, set by the single effect that moves it; no effect or card makes an entering creature attack otherwise. Revisit when one does. |

Found along the way, not CR changes: 712.11a's second sentence now applies to meld cards (a meld card put onto the
battlefield "transformed" by an effect stays where it is; a resolving meld spell under "enters transformed" enters
front face up, 713.1c); 903.4d no longer counts a meld card's back face for color identity, which agrees with the
meld ruling and Scryfall's data; a token copy of a meld card is a plain token (707.8a). The engine already did each.

The new CR's cards (Seven of Nine, Borg Queen, Open Communications, Marooned, Seluma, The Everforger) are legal in
no format and stay out of the pool (docs/DEFERRED.md); the rules are implemented and tested with them.

## 3. Register entries touched

- `entering-cards-may-be-revealed` (replacement-prevention.md, decided, unchanged decision): 614.13a quote updated;
  Decision, Code and Tests now describe the leaving objects and the moves-nothing exception.
- `cast-order-as-chosen` (stack-casting-costs.md, decided): the 608.2g quote gains the new sentence, which states
  the policy; the Question notes it.
- `copy-effect-doesnt-see-an-original-out-of-range` (players-multiplayer.md) and the copy.md entries: the 707.2 quote
  ("loyalty, and/or defense"; "when copying a spell, choices made…"). Readings untouched.
- `delayed-abilities-arent-abilities-of-permanents` (triggers-durations.md, provisional): 113.7 quote ends "603.7d–g".
- `attach-as-it-transforms-to-a-legal-player` (zones-objects.md): 701.27i quote ("double-faced permanent").
- `hidden-information` (decisions-policies.md): 713.3 added beside 712.4.
- `mdfc-back-face-up-enters-transformed` (zones-objects.md): the 712.2 and 712.10 quotes marked as cut ("...").
- `flash-permission-conditions-judged-as-casting-begins`: a quote of an archived CR's 601.3 had been renumbered by
  the script; restored ("rule 721").
- New, provisional: `meld-component-of-a-merged-permanent-is-on-the-battlefield` (zones-objects.md: a merged
  permanent with a meld-card component can't be turned face down, whichever component is on top);
  `who-faces-a-dilemma` (stack-casting-costs.md: the player who chooses the modes, the controller choosing at random
  included, the opponent under 700.2e, nobody for a copy; it replaces this item's first `random-modes-arent-a-dilemma`,
  which the review overturned with the "you choose a mode at random" rulings of Umaro, Outlaws' Merriment and
  Summon: Magus Sisters); `as-enters-choices-that-move-nothing-may-take-leaving-objects` (replacement-prevention.md:
  the leaving and devoured objects are kept out only of "as enters" choices of objects that will change zones;
  Phylactery Lich can put its counter on an artifact leaving the battlefield).
- Every rule number in the register renumbered by the map (no double renumbering; checked by the review); every
  quote re-checked against the new CR: no new mismatch. The current CR's date updated where entries name it.
- No decided entry reopened: the changed rules confirm or don't touch their readings.
- `docs/RULING_DISCREPANCIES.md`: current-rule references renumbered (712.11a, 701.27h, 734.1, ...), the current
  CR's date; no ruling is newly outdated by this CR (the meld rulings already treat meld cards apart from
  double-faced cards; the copied-battle rulings agree with 707.2).

## 4. Coverage

| | Before (CR 2026-09-25) | After (CR 2026-11-06) |
|---|---:|---:|
| Numbered rules | 3,166 | 3,183 |
| Cited | 3,041 | 3,055 |
| Covered via subrules | 73 | 73 |
| Exempt | 52 | 55 |
| Uncovered | 0 | 0 |
| Examples covered | 277 of 277 | 278 of 278 |

New exemptions: 713.3 and 713.4 (meld hidden-zone rules, as 712.4/712.5 for double-faced cards), 508.4e (see §2;
`docs/cr-exemptions/r506-511.tsv`, new). Rulings coverage unchanged in kind: 7 open texts, as before.

## 5. Review

Reviewers at effort max, read-only, four in all:

- **Classification** (every wording and references row by text, the renumbered rows by script and by hand around
  614/701/712/713/903, every behavior note's engine claim): 701.28h, 201.4f and 208.3 reclassified wording, 713.1
  behavior; two same-text rules whose references changed content were missing from the sheet (the script now lists
  them); the 712.1 note overclaimed (a merged permanent with a meld component could be turned face down); the
  712.11b copy clause wasn't implemented; 508.4e's "nothing to test" confirmed.
- **Engine changes**: a token copy of a meld card couldn't be turned face down; random modes weren't a dilemma
  (against the rulings); 614.13a's exclusion was too broad (choices that move nothing) and missed devour's picks;
  903.5e ignored a second commander's ability and Commander Draft's color check; tests citing rules they didn't
  exercise (700.2b, 701.28h), weak assertions (assimilate's duration, the artifact-only deck case, a red-white
  "black" Angel). All fixed with tests that fail without the fix.
- **Register and citations**: 701.27i's quote, a historical quote the script renumbered, PROPERTIES.md table cells and
  rulings exemptions the script doesn't reach, string literals, a double-applied 614.13 comment in the replacement
  reference, the current CR's date in several entries; 44 random citations spot-checked, no double renumbering.
- **The fixes**: no engine bug; the leaving-objects scope had been written into a decided entry as a new reading
  (now its own provisional entry); a copy ceasing to exist is 704.5e, not 704.5d.

Merging the branch (62 commits, 14 test files reformatted there and renumbered here: kept ours, reformatted) and
`cr_renumber.py apply --since` the pre-merge commit renumbered the 8 files whose incoming lines cited old numbers;
5 more comment references by hand. Build warning-free; `cargo test --workspace` 36,305 passed, 0 failed (before the
final review fixes; after them the cr and mtg-data binaries pass, and land.sh reruns everything).

## 6. Left

Follow-ups in `docs/agents/engine-gaps.md`, "CR 2026-11-06 follow-ups (cr-update-2026-11)":
- the clean-room replacement reference (`crates/mtg-replace-ref`) still models the old 614.13a (a clean-room update);
(engine-fixes-dec23, Dec 23, fixed the ones marked *)
- * 614.13a for "as enters" costs paid through `pay_cost`, and for a batch whose only battlefield entry is a
  replacement redirect;
- * round-trip rendering of assimilate, the 903.5e static and the faced-a-dilemma condition (cards legal nowhere);
- other rulebreaker wordings (playtest cards legal nowhere);
- untested dilemma paths (a removed trigger's retraction, copies) and `modal_history` on a removed trigger;
- * a merged permanent with a double-faced token component (pre-existing);
- * `as_enters_moves_objects` duplicating `effect_reach`'s list.

Not done: renaming the test files whose section moved (`r712_meld_cards.rs` → 713, `r713_*`…`r733_*` → +1),
cosmetic and conflict-prone with parallel sessions. Tiers weren't regenerated (no card changed tier by this item:
the new cards are legal nowhere).

Provisional register entries for the user: `who-faces-a-dilemma`, `meld-component-of-a-merged-permanent-is-on-the-battlefield`,
`as-enters-choices-that-move-nothing-may-take-leaving-objects`.

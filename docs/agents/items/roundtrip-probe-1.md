# roundtrip-probe-1: find the round-trip mismatches that are behavioral before the wording ones

**Approved Dec 24** (project item 34). Written in November: measure its numbers again first, and check rule numbers against data/ (reversing
illegal actions is CR 734 now).

WHY: docs/agents/finish-line-plan.md, risk 1 and item A5. 3,464 fully supported cards mismatch
the round trip (Nov 5); about 3,100 of them are single-card differences nobody has read. Of the
69 parser bugs the round trip has found, about 20 were referents bound to the wrong antecedent
("it", "that player", "that card", "another") and about 15 were dropped qualifiers or clauses
("other", "unless ...", "reveal", "you own", "your graveyard"). Those are detectable from the
AST and the text without a human: this item builds that probe so the `roundtrip-pairs-N` items
triage the likely-behavioral mismatches first.

Run it at effort max for the probe's design; the sweep itself is routine.

## The probe (`mtg-tools roundtrip --probe`, or a new subcommand)

Start with the cheap version: the round trip already has both texts (the card's normalized
Oracle text and the rendered one), so classify each mismatch by what the word-level difference
touches: a referent word ("it", "that player", "that card", "another", "other"), a dropped
qualifier or clause ("unless", "instead", "may", "can't", "reveal", "you own", a zone word, a
duration), a number, X or "that many", or only wording. Measure its recall on the 69 known bugs
first (below); build the AST-level probe only for the classes the text-level one misses.

For the AST level, for every mismatching card compare the compiled AST (`roundtrip --ast`
prints it for one `--card`; add a listing form) with the normalized Oracle text and flag:
1. **Referents**: a pronoun or "that <noun>" in the text whose AST `Sel`/`PlayerRef` resolves to
   something other than the text's nearest matching antecedent (object vs player, source vs
   target vs triggering object, "you" vs "that player").
2. **Dropped words with rules weight**: "other", "another", "each", "up to", "exactly", "you
   own", "you control", "your", a zone word, "unless", "instead", "reveal", "may", "can't",
   "this way", "that aren't", a duration ("until end of turn", "this turn", "next"), "target"
   counts, number words, and keyword names that appear in the text but not in the rendered text.
3. **Quantities**: a number, X or "that many" in the text with no corresponding `Value` in the
   AST of that ability.
4. **Scope**: a condition or "for each" in the text attached to a different instruction than in
   the AST (compare the clause order).

Print one line per hit: card, ability index, kind, the text span, the AST element. Rank cards by
the number and kind of hits (referents and dropped "unless/instead/other" first). Write the
ranked list to `docs/agents/items/roundtrip-probe-1.hits.tsv` and commit it; the next
`roundtrip-pairs-N` items take cards from its top.

## Checks on the probe itself

- Run it on the cards the earlier roundtrip items fixed (the bug table in docs/ROUNDTRIP.md names
  them and describes each misreading; the clones are shallow, with history from Nov 5 only, so
  reproduce the old mismatch from the table's description or the item notes rather than by
  checking out the commit before the fix): the probe must flag most of them. Report the recall
  on that set; it is part of the plan's stopping signal for the round trip (finish-line-plan
  §1.1).
- Run it on 100 random passing cards: hits there are false positives; report the rate and tune.

DONE when the probe runs from `mtg-tools`, its recall on the known bugs and false-positive rate
on passing cards are reported in docs/ROUNDTRIP.md (a new section), and the ranked hits file is
committed. Fix any parser bug you confirm on the way (with an in-game test and a bug-table row),
but the item is the tool, not the triage.

## Result (Dec 24)

`mtg-tools roundtrip --probe` (`crates/mtg-tools/src/roundtrip_probe/`); how it works and every
measured number: docs/ROUNDTRIP.md, "The probe". Measured again first: 3,283 of 32,076 fully
supported cards mismatched (3,281 after this item, 3,279 after the merge).

- The text level found most of the known bugs, so the checks of the compiled ability are only
  those the text can't show: pronouns (`it`, `them`), "that [noun]", "another", and the zone.
  Quantities and scope (the item's AST checks 3 and 4) are done on the texts (kinds Quantity
  and Scope); clause order is caught only when the same words are in another place.
- `roundtrip-probe-1.hits.tsv`: 1,682 cards (1,636 mismatching, 46 passing), 259 of them named in an
  earlier roundtrip item's notes (column `read in`). One card has up to 4 lines, its heaviest hits.
- Parser bugs fixed on the way (tests in `tests/cards/roundtrip_probe_1.rs`):
  - "another target" in a trigger about another object was other than the source: Colfenor, the
    Last Yew (against its ruling), Jackdaw Savior, Puca's Covenant, Illicit Masquerade, Blade of
    Shared Souls. Register: `another-target-than-the-triggering-object` (provisional).
  - "them" and "those creatures" after several targets were only the last: Don & Leo, Problem
    Solvers (the exiled artifact never came back), Arm the Cathars. ("Those creatures" leaves out
    a target artifact or land named before them; no card has one.)
- No other compiled ability changed (the whole pool's compiled abilities compared before and after).

## Plan for the roundtrip-pairs items

Take cards from the hits file in rank order, skipping those with a `read in` item unless the hit
isn't in that item's notes. Regenerate the file when starting an item (the ranks move as the
parser and renderer change), and update the ranges below.

1. `roundtrip-pairs-7`: ranks 1-250 (about 210 unread mismatching cards; the first 100 were
   read here, most by their differences only).
2. `roundtrip-pairs-8`: ranks 251-500 (about 205 unread).
3. `roundtrip-pairs-9` and `-10`: ranks 501-1000 (about 420 unread).
4. Then stop and look at the yield: of the known bugs 49 of 67 would be in the first 1,000. If
   the items for ranks 501-1000 confirm fewer than 2 bugs each, the remaining flagged cards
   (about 550 unread) and the 1,643 unflagged mismatches are renderer work, not bug hunting, and
   a random 100 of them is enough to say so.

For each card: read the hit, then the compiled ability (`roundtrip --card NAME --ast`), and test in play
only where the ability looks wrong. When a bug is confirmed, search the whole pool's compiled abilities
for the same shape (`referent-sweep --dump-ast`): two of the seven cards fixed here (Don & Leo, Illicit
Masquerade) were found that way, not by their rank. Add the bug to `known_bugs.tsv` so that the recall stays measured.

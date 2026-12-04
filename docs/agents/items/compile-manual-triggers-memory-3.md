# compile-manual-triggers-memory-3: the last four hand-written cards

Implementation item (effort high; review at max). Goal: `crates/mtg-engine/src/cards/` holds only `mod.rs`: every
`ManualAbility` compiled as grammar (patterns, an AST node, a named custom behavior or hook), per CLAUDE.md ("Compile
first, one-offs included") and docs/agents/compile-manual-plan.md. The four cards and what each needs are in
docs/agents/items/compile-manual-triggers-memory-2.md, "Left for compile-manual-triggers-memory-3": Tawnos's Coffin,
Takklemaggot, Ertai's Meddling, Illusionary Mask. Their records are already in the linked-object store
(`linked_notes`).

For each card: compile its ability, keep `tests/cards/m_<card>.rs` as its behaviour test (extend it where the compiled
form changes behaviour), add grammar tests on custom cards for each new construct (as `g5_memory_grammar.rs`), delete
the card file and its registration, and check `mtg-tools manual-check`, `unsupported --card`, the round trip and
`verified --card`. Quote every CR rule and ruling you rely on verbatim; check EVERY ruling of each card, of every date,
before calling anything provisional (Illusionary Mask's and Ertai's Meddling's older rulings especially: pre-Dominaria
"a player" rulings are outdated in that part; a ruling contradicting Oracle text with no dated change gives way to the
Oracle text). New readings go in the register (provisional), then `mtg-tools interpretations --write`.

If a card can't be compiled in this item, say exactly which construct is missing and leave it with a follow-up note;
don't keep a hand-written ability without a named construct.

Re-run the every-card sweep for the four cards and any card whose compilation changes (`--names`); commit tier changes.
Update compile-manual-plan.md and `mtg-tools manual-list --write`.

Parallel sessions: mutation samples of resolve.rs and actions.rs, triggers-fixes (triggers.rs, eval.rs's trigger LKI),
register-sweep-4, gaps-fixes-5. Merge the branch before landing.

`cargo test --workspace` passes; yield row; follow worker.md's one-item-per-session rule and notify the coordinator.

## Done (Dec 4)

All four cards compiled; `src/cards/` holds only `mod.rs`.

| Card | Pattern | Constructs |
|---|---|---|
| Tawnos's Coffin | `oracle/patterns/exile_with_auras_noted_counters.rs` | "Note the number and kind of counters that were on that creature" (`kw/noted_counters.rs`: records under the ability's link, `LinkKey::Ability`; counters as the creature last existed, CR 608.2h); `Destination::noted_counters` (enters with them, CR 122.6); "If you do, return the other exiled cards ... attached to that permanent" (the other cards the exile moved, `Filter` `was_in_var`, attached on entry, CR 303.4f). Also takes "At the beginning of the next end step, ..." and "the other cards exiled this way ... attached to that creature". |
| Takklemaggot | `oracle/patterns/return_aura_chosen_host_or_non_aura.rs` | a choice by "that creature's controller" (no target; `Filter::CanBeAttachedBy(~)`); `If` with the two returns, the non-Aura one with `Destination::with_mods` (CR 611.2e); "that player" in the gained ability: `granted_captures::CAPTURED_PLAYER`, bound to the new `PlayerRel::Player` / `PlayerRef::Player` as the effect is created. |
| Ertai's Meddling | `oracle/patterns/delayed_spell_copy.rs` | the exile by the spell's controller (`Effect::AsPlayer`) remembering spell, player, spliced cards (`Sel::SplicedOnto`), card; a rest-of-game delayed trigger with an intervening if (`ForRestOfGame(Where{..})`); `kw/put_onto_stack_as_copy.rs` (CR 707.10). Behaviour change: the delay counter is now removed by the delayed ability's controller (the Meddling's controller, CR 603.7d, 608.2), not by "that player". |
| Illusionary Mask | `oracle/patterns/face_down_cast.rs` | `kw/face_down_cast.rs`: the payable-with-the-mana-spent filter, the face-down cast, the turn-face-up-instead replacement (the old hooks, now a general construct). |

Renders: `oracle/render/aura_returns.rs`, `oracle/render/delayed_spell_copy.rs`, cases in
`effects.rs` ("tapped" either side of "under its owner's control"), `custom_effects.rs`,
`custom_filters.rs`, `one_off_terms.rs`. Round trip: 28780 pass (+4), mismatches unchanged
(3296). Grammar tests: `tests/cards/g6_memory_grammar.rs`. No register entries: every reading
is the CR's or a ruling's (checked every ruling of the four cards; all were already cited).

## Review (Dec 4)

Fixed by the review:

- Engine bug (Tawnos's Coffin's behaviour changes; re-sweep it): `kw/noted_counters.rs`'s
  `noted_for` matched a note whenever the noted object's latest incarnation (`Game::current`,
  the whole chain of zone changes) was the returning card. Notes are kept per source and link,
  so a Coffin that exiled the same card twice (returned in between, a new object each time,
  CR 400.7) returned it with both notes' counters. A note now matches only the object itself
  or the object it became with its latest zone change. Regression test in `m_tawnos_coffin.rs`
  (fails on the old match); the Coffin-leaves test now checks the counters too (the note is
  read through the delayed trigger's link after its source left).
- Tests: the hand-written round-trip unit test in `card_tiers.rs` (guarded into a no-op by the
  item: no hand-written card left) builds a hand-written card itself again, so
  `round_trip_passes`'s hand-written branch stays tested; the grammar tests that only compiled
  (`g6`: the delayed spell copy, the face-down cast) play their constructs out on custom cards,
  and the Aura return plays both branches; new pins: Takklemaggot's "this card could enchant"
  is about the card in the graveyard (CR 603.6e; a Takklemaggot made white on the battlefield
  can't go on a creature with protection from black), Ertai's Meddling's delay counter is
  removed by the Meddling's controller (CR 603.7d, 608.2c: the compiled form's behaviour change,
  right) while that player puts the card onto the stack and controls it, and Tawnos's Coffin
  returns each Aura under its own owner's control.
- Citations: 702.16b (protection from targeting) where 702.16c (can't be enchanted) is
  exercised (two Takklemaggot tests), 603.7b where 603.7c is (Ertai's Meddling), 303.4i where
  611.2e is (Takklemaggot's non-Aura return); 115.10a, 303.4i, 603.7b added where exercised.

Checked, not changed:

- Takklemaggot's `Filter::CanBeAttachedBy(~)` is evaluated for the card in the graveyard:
  as the ability resolves its source is that card (stack.rs, CR 603.6e), as the hand-written
  version had it.
- Flickerform isn't taken by the new pattern (still compiled by the earlier one, still a round
  trip mismatch as before); only the four cards have the patterns' wordings. Round trip 28780
  pass, 3296 mismatches.
- Illusionary Mask: `kw/face_down_cast.rs` is the hand-written logic unchanged (the choice now
  a `Sel::Choose` over the same cards).
- No register entries: each reading is the CR's (603.6e, 603.7d, 608.2c, 608.2h, 400.7, 303.4i)
  or a ruling's. One wording left as is: Ertai's Meddling's 2004-10-04 ruling says a copy of a
  spell "ceases to exist when exiled. It will not gain counters"; the compiled exile puts the
  counters on the copy in exile, which ceases to exist at the next state-based action check
  (CR 704.5e, 707.10a; a state-based effect in the CR of 2004-10-01 too, 420.5j and 503.10a).
  Nothing can see it (counters "put" on an object are counted only on the battlefield,
  CR 122.6; no player gets priority before), so the ruling stays cited for what it observes.
- The second paragraph's pattern (the delayed copy) compiles on its own, with referents only
  the first paragraph's pattern stores ("that player", "that card", "the original spell"); no
  other card has the wording.

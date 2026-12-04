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

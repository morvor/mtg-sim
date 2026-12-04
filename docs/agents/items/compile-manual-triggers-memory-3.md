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

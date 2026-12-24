# judge-audit-3: a third blind audit, over the card tests the second one didn't draw

DONE Dec 24: docs/agents/reports/judge-audit-3.md. 1 confirmed wrong test in 200 (Bomb Squad), fixed, so C3's target isn't met. Left: the
report's "What's left" and docs/agents/engine-gaps.md, "Left by judge-audit-3".

WHY: approved by the user on Dec 24 (row 51 of decisions-brief-2.md; project item 34). Criterion C3 of docs/agents/finish-line-plan.md asks for a
blind audit with no confirmed wrong test, and audit 2 confirmed one. It drew one test from each of the 153 files
`tests/cards/m_<card>.rs`; those files hold 585 tests (Dec 24), so about 430 were never looked at. The cards are compiled now, but their tests
are still what says they behave.

Method: exactly docs/agents/items/judge-audit-2.md, "Steps (as audit 1)": describer, blind judge (data/ only; check the transcripts),
adjudicator, two refuters for each "test wrong". One session, effort max, subagents for the roles.

Sample: 200 tests, seed 20261224, none of them in docs/agents/reports/judge-audit-1.json or judge-audit-2.json: 130 from the `m_*.rs` files; 70 from
tests written since Dec 2: 30 rulings, 15 cr, 15 `vg*` card tests, 10 tests pinning a register entry decided by a worker, not the user.

Report: docs/agents/reports/judge-audit-3.md and .json, as audit 2's. Fix confirmed errors in the same session if small, else write the fix
item; ambiguous cases become provisional entries. Update C3's row in docs/agents/finish-line-plan.md.

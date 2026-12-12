# nversion-stack-2: reference bugs in `crates/mtg-stack-ref`

Disagreements between the engine and the clean-room reference that the comparison
(`mtg-tools stack-diff`) classified as bugs of the reference. Each is described only in terms
of the Comprehensive Rules (`data/comprehensive-rules.txt`), rulings and Oracle text
(`data/`), and the reference's own API and observed behaviour, for the clean-room agent that
fixes the reference.

## 1. A modal triggered ability with no mode chosen stays on the stack (CR 700.2b)

**Rules.** 700.2b: "The controller of a modal triggered ability chooses the mode(s) as part
of putting that ability on the stack. If one of the modes would be illegal (due to an
inability to choose legal targets, for example), that mode can’t be chosen. If no mode is
chosen, the ability is removed from the stack. (See rule 603.3c.)" 603.3c: "If a triggered
ability is modal, its controller announces the mode choice when putting the ability on the
stack. If one of the modes would be illegal (due to an inability to choose legal targets,
for example), that mode can’t be chosen. If no mode is chosen, the ability is removed from
the stack. (See rule 700.2.)"

**Card.** Sawblade Slinger (Oracle text: "When this creature enters, choose up to one —
• Destroy target artifact an opponent controls. • This creature fights target Zombie an
opponent controls."; any "choose up to one" triggered ability shows it).

**Scenario.** Sawblade Slinger enters under player 0's control; player 1 controls no
artifact and no Zombie. Its triggered ability ("choose up to one") is put on
the stack: no mode can be chosen, so none is.

**Expected (700.2b, 603.3c).** No mode is chosen, so the ability is removed from the stack.
(The same holds when a mode could be chosen but the controller chooses none: "up to one"
allows zero, and then no mode is chosen.)

**Observed.** With the ability's `SpellDef` (`modes: 2`, `mode_min: 0`,
`mode_max: 1`, one target slot per mode), `Game::has_any_legal_choice` on the item returns
`true` (the combination of zero modes has no target instances, so it counts as a legal
choice), and `Game::trigger(source, 0, def, Announcement::default())` (no modes, no targets)
returns `Ok`: the ability is on the stack with no mode, and resolving it reports
`Event::Resolved`. README reading 17 says "for a modal one, only when no mode could be
chosen"; 700.2b removes the ability whenever no mode *is* chosen, which for a mode minimum
of zero includes choosing none.

**Suggested test.** A modal triggered ability with `mode_min: 0` whose modes all need
targets that don't exist: `trigger` with no modes is removed from the stack
(`Event::RemovedFromStack`, an `Err`), and so is one announced with zero modes while a mode
could have been chosen. A modal *spell* with `mode_min: 0` cast with zero modes is
unaffected (700.2b is about triggered abilities; 700.2a has no such sentence).

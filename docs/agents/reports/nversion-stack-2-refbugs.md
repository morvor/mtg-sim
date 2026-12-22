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

**Ruling.** Ravager Wurm (Oracle text: "Riot ... When this creature enters, choose up to one —
• This creature fights target creature you don't control. • Destroy target land with an
activated ability that isn't a mana ability."), ruling of 2019-01-25: "You may choose neither
mode for Ravager Wurm's triggered ability. In this case, the ability is removed from the
stack with no effect."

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

## 2. A legal choice of targets ignores the division's "at least one each" (CR 601.2d)

**Rules.** 601.2d: "If the spell requires the player to divide or distribute an effect
(such as damage or counters) among one or more targets, the player announces the division.
Each of these targets must receive at least one of whatever is being divided." 601.2c: "...
If the spell has a variable number of targets, the player announces how many targets they
will choose before they announce those targets. In some cases, the number of targets will be
defined by the spell's text. ..."

**Card.** Meteor Swarm (Oracle text: "Meteor Swarm deals 8 damage divided as you choose among
X target creatures and/or planeswalkers."). Ruling (2021-07-23): "You divide the damage as you
cast Meteor Swarm. Each target must be assigned at least 1 damage. Because there is a maximum
of eight targets, X can't be greater than 8."

**Scenario.** Player 0 casts Meteor Swarm with X = 9; player 1 controls nine creatures.

**Expected.** Nine targets can't each be assigned at least 1 of 8 damage: there is no legal
choice of targets (X can't be 9, per the ruling), and the spell can't be cast with that X.

**Observed.** A spell defined with one slot `TargetSlot::range(creature-or-planeswalker
filter, 9, Some(9)).divided(Amount::Fixed(8))`: `Game::has_legal_choice` (and
`has_any_legal_choice`, `can_cast`, `first_legal_choice`) on the item return a choice of the
nine creatures (`first_legal_choice` returns them with an empty division), although `cast`
with those nine targets and any division is refused ("division ... must give each target at
least 1 and total 8 (601.2d)"). The search for a legal choice doesn't apply 601.2d's "at least
one" to a slot that divides a fixed amount: a slot dividing N can't have more than N targets.

**Suggested test.** Meteor Swarm's shape with X = 9 and nine creatures: no legal choice
(`has_legal_choice` false, `can_cast` false); with X = 8 and nine creatures: a legal choice.

## 3. "Cards in graveyards can't be the targets of spells or abilities" is ignored (Dennick)

**Rules.** 115.2: "Only permanents are legal targets for spells and abilities, unless a
spell or ability (a) specifies that it can target an object in another zone or a player, or
(b) targets an object that can’t exist on the battlefield, such as a spell or ability. ..."
113.6: "Abilities of an instant or sorcery spell usually function only while that object is
on the stack. Abilities of all other objects usually function only while that object is on
the battlefield. ..." (113.6 is about where an object's own abilities function; it doesn't
say that an ability of a permanent on the battlefield can't affect cards in other zones.)

**Card.** Dennick, Pious Apprentice (front face; Oracle text: "Lifelink / Cards in
graveyards can't be the targets of spells or abilities. / Disturb {2}{W}{U} ..."). Ruling
(2021-09-24): "The second ability of Dennick, Pious Apprentice affects only spells and
abilities that actually target cards in graveyards. Spells and abilities that affect cards
in graveyards without targeting them may still affect them, move them to other zones, and
so on."

**Scenario.** Dennick, Pious Apprentice is on the battlefield under player 1's control; a
Grizzly Bears card is in player 1's graveyard. Player 0 casts Raise Dead ("Return target
creature card from your graveyard to your hand.") with a creature card in their own
graveyard, or a spell that targets "target creature card in a graveyard".

**Expected.** No card in a graveyard can be targeted while Dennick is on the battlefield:
the spell has no legal target (and can't be cast).

**Observed.** Giving each card in a graveyard the ban (`Characteristics::bans` with
`TargetBan { qualities: [Quality::Everything], spells: true, abilities: true }`), as the
model's vocabulary allows, has no effect: `Game::can_be_targeted_by` returns `true` for any
object not on the battlefield (README reading 10: "objects in other zones and spells have
none in this model"), so `candidates` lists the graveyard cards and `has_legal_choice` is
true. Reading 10 is right for an object's own hexproof, shroud and protection (they are
abilities of permanents and function only on the battlefield, 113.6, 702.11b, 702.16b,
702.18a), but an ability of a permanent on the battlefield that makes cards in graveyards
untargetable applies to them by its own words.

**Suggested test.** A card in a graveyard with such a ban (from an ability of a permanent on
the battlefield) isn't a candidate for "target creature card in a graveyard", and a spell
whose only possible targets are such cards has no legal choice. (Whether the model keeps
these bans as characteristics of the cards or as a separate list of effects is the
reference's choice.)

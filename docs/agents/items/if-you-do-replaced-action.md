# if-you-do-replaced-action: "If you do" / "who does" after a move a replacement sent elsewhere

**Done by work item user-decisions-dec23-a (Dec 23):** the user chose option (A), "if you do" follows CR 118.12 for
moves, token creations and counters (register `if-you-do-holds-though-the-action-was-replaced`).

Fix item (effort high; review at max). Found by judge audit 2 (`reports/judge-audit-2.md`, case
`cr-09`): a confirmed test error, refuted by neither of two refuters. It needs an engine change
and a user decision on a register entry, so judge audit 2 left the test and the engine as they
are. Quote every CR rule and ruling you rely on verbatim; check every ruling of the cards you
touch before calling anything provisional.

## The problem

`tests/cr/r608_002f_planned_actions.rs`,
`a_card_put_into_exile_instead_of_onto_the_battlefield_wasnt_returned`:

- A custom {0} sorcery: "Each player returns a creature card from their graveyard to the
  battlefield. Each player who does gains 2 life." (`each_player(Seq[Move{you choose a creature
  card you own in your graveyard} -> battlefield, If{PrevHappened, GainLife 2}])`).
- P0 controls Containment Priest ("If a nontoken creature would enter and it wasn't cast, exile
  it instead."). Grizzly Bears is in P0's graveyard, Hill Giant in P1's.
- Both cards are exiled instead (agreed by everyone). The test asserts neither player gains
  life (20; 20), citing 614.6, 608.2c and 608.2f.
- The rules give **22; 22**: each player chose a card and started returning it, so each "does".

## The rules

- 118.12 "Some spells, activated abilities, and triggered abilities read, “[Do something]. If
  [a player] [does, doesn’t, or can’t], [effect].” Or “[A player] may [do something]. If [that
  player] [does, doesn’t, or can’t], [effect].” The action [do something] is a cost, paid when
  the spell or ability resolves. The “If [a player] [does, doesn’t, or can’t]” clause checks
  whether the player chose to pay an optional cost or started to pay a mandatory cost,
  regardless of what events actually occurred." Read the full rule and its examples
  (`grep -n -A3 "^118.12" data/comprehensive-rules.txt`): its second example is Dermoplasm
  (“When this creature is turned face up, you may put a creature card with morph from your
  hand onto the battlefield face up. If you do, return this creature to its owner’s hand.”)
  with an opponent's Gather Specimens, a put-onto-the-battlefield that a replacement effect
  modifies: "Due to Gather Specimens, it enters the battlefield under your opponent’s control
  instead of yours. However, since you chose to pay the cost, Dermoplasm is still returned to
  its owner’s hand." Its only failing example is an action that can't be started (Standstill:
  "When Standstill’s ability resolves, you’re unable to pay the “sacrifice Standstill” cost. No
  player will draw cards.").
- 118.11 "The actions performed when paying a cost may be modified by effects. Even if they
  are, meaning the actions that are performed don't match the actions that are called for, the
  cost has still been paid." Its example is a draw replaced by nothing (Obstinate Familiar with
  Psychic Vortex's cumulative upkeep).
- 614.6 "If an event is replaced, it never happens. ..." is true of the move, and is what the
  test relies on; 118.12's "regardless of what events actually occurred" sets it aside for the
  "does" check.
- 603.12 (reflexive triggered abilities, "When you do") is event-based: "... except that
  they’re checked immediately after being created and trigger based on whether the trigger
  event or events occurred earlier during the resolution of the spell or ability that created
  them." It stays as it is.

The engine already follows 118.12 elsewhere: `tests/cr/r118_examples.rs`,
`a_cost_paid_on_resolution_counts_as_paid_even_if_its_action_was_replaced`, encodes the
Dermoplasm example, and `Effect::May` treats an untap replaced by a stun counter as paid
(Stall for Time's ruling).

## The rulings, both ways

Every ruling found where "if you do" fails is about an action that **couldn't start**:

- Vanish into Memory (2017-03-14): "If the creature exiled with Vanish into Memory never returns
  to the battlefield (because it was a token creature, for example), you don't discard any
  cards." (A token can't return, 111.8; and the discard counts "that creature's toughness",
  which a card that isn't on the battlefield doesn't have, so the outcome doesn't isolate the
  "if you do" check. Its sibling ruling, same date: "If the creature exiled with Vanish into
  Memory isn't a creature card (for example, a crewed Vehicle), that card will still be
  returned to the battlefield, but not as a creature. Since the card returned to the
  battlefield has no toughness, you discard no cards.")
- Booby Trap (2004-10-04): "The “if you do” part is only done if you successfully sacrifice
  this card. In other words, it has to be on the battlefield when the trigger resolves or it
  does not deal damage."
- Ib Halfheart, Goblin Tactician (2006-09-25): "If you don’t actually sacrifice the Goblin
  (because it was removed from the battlefield before the ability resolved, for example), no
  damage is dealt."
- Primal Surge (2012-05-01): "If you exile a permanent card that you can’t put onto the
  battlefield (such as an Aura with nothing legal to enchant) or one you don’t want to put onto
  the battlefield, Primal Surge finishes resolving." and "Repeating the process includes the
  instruction to repeat the process. That is, you’ll keep exiling cards and putting them onto
  the battlefield until you fail to put a permanent card onto the battlefield."
- Standstill (2004-10-04): "Any additional triggers on the stack will do nothing when they
  resolve because you will be unable to sacrifice it additional times."
- Liliana, Heretical Healer (2015-06-22): "However, since Liliana can be exiled and returned to
  the battlefield only once, only the first ability to resolve will create a Zombie token. The
  other abilities will resolve but won’t do anything."

Every ruling about a **replaced** action says it still counts:

- Psychic Vortex (2008-04-01): "Psychic Vortex’s cumulative upkeep ability has you draw cards as
  a cost. If you choose to do so, and some or all of those draws are replaced by replacement
  effects, you are still considered to have paid the cumulative upkeep cost."
- Stall for Time (2022-09-09): "If untapping a permanent is part of a cost (such as that of Halo
  Fountain's first ability), you may pay that cost by "untapping" a tapped permanent with a
  stun counter on it. The stun counter will be removed and the creature will remain tapped.
  However, the cost will still be paid."
- The Celestus (2021-09-24): "If you choose to draw a card with The Celestus but some effect
  replaces that card draw with something else, you will still have to discard a card."
- Sylvan Library (2022-12-08): "If you choose to draw two cards, then replace one or more of
  those draws with some other effect, the rest of Sylvan Library’s ability still happens."
- Abandon Reason (2022-12-08; madness): "A card with madness that's discarded counts as having
  been discarded even though it's put into exile rather than a graveyard. If it was discarded
  to pay a cost, that cost is still paid."
- Invigorate (2020-08-07): "If an effect says that an opponent can't gain life, you can't have
  that player gain life to pay Invigorate's alternative cost. If an effect instead replaces life
  gain, such as that of Sulfuric Vortex, you may choose to pay the cost even though the cost's
  action is replaced with nothing."
- Gather Specimens (2008-10-01): "Although Gather Specimens changes whose control the creature
  enters under, the rest of the effect works as normal."
- "Who does" is read by the choice: Step Between Worlds (2024-04-12): "A player whose hand
  and/or graveyard contain no cards can still choose to shuffle their hand and graveyard into
  their library. If they do, they’ll still draw seven cards."; Tempt with Immortality
  (2013-10-17): "After each opponent has decided, the effect happens simultaneously for each one
  who accepted the offer. Then, the effect happens again for you a number of times equal to the
  number of opponents who accepted."; Herigast, Erupting Nullkite (2024-06-07): "You may choose
  to exile your hand even if you have no cards in hand. If you do, you'll still draw three
  cards."; Only Blood Ends Your Nightmares (2010-06-15): "Each opponent who can sacrifice a
  creature must do so, and thus won’t discard any cards. Each opponent who can’t sacrifice a
  creature (either because they don’t control any, or because they control Tajuru Preserver)
  will wind up discarding two cards. Your opponents have no choice in the matter."

Event-worded clauses are a different template and don't transfer:

- Cut a Deal (2022-06-10), "for each opponent who drew a card this way": "Although the draws are
  not optional, if an opponent doesn't draw a card, perhaps because a replacement effect
  replaced the draw with another effect, that player is not counted when determining how many
  cards you draw." ("this way" asks what happened; "if you do"/"who does" is the 118.12 check.)
- Ajani, Nacatl Avenger (2024-06-07), a reflexive "When you do": "If a replacement effect causes
  you to create different tokens instead (for example, the effect of Divine Visitation), the
  creation of those tokens won't cause the reflexive ability to trigger." (603.12 is
  event-based.)
- Fa'adiyah Seer (2007-02-01), about the referent of a replaced draw: "If the draw is replaced
  by another effect, none of the rest of Fa'adiyah Seer's ability applies, even if the draw is
  replaced by another draw (such as with Enduring Renewal)."
- Tomakul Scrapsmith (2022-10-14), even an event-worded clause counts a replaced destination:
  "If a replacement effect causes the milled cards to be exiled instead of going to the
  graveyard, this effect can still apply to the cards "milled this way" in exile."

Containment Priest's four rulings (2021-03-19) are only about which creatures it exiles;
Grizzly Bears and Hill Giant have none.

## The engine change

`crates/mtg-engine/src/resolve.rs` (`Effect::Move`, the block commented "A card put somewhere
else instead (Containment Priest, CR 614.6) didn't enter: "it" and "if you do" refer only to
what's on the battlefield") and `crates/mtg-engine/src/simultaneous.rs` (`Plan::Move`, the same
comment) set `ctx.prev_happened = !res.is_empty()` after dropping what didn't reach the
battlefield. Split the two questions:

1. **"Did" (`prev_happened`, the 118.12 check) = the move was started**: some chosen object
   could begin to move, even if a replacement effect then put it elsewhere (or changed its
   controller, or replaced it with nothing).
2. **"It" (`Var(IT)`, `prev_affected`, `link_to_creator`) = what arrived**: keep these limited to
   what's on the battlefield, as register `returned-card-values-by-wording` edge case (b)
   decides ("a card that never arrives (Containment Priest exiles it instead ...): Var(IT) is
   then empty"; Reanimate loses 0).
3. **Keep "couldn't start" false**: no card to choose; a token that left the battlefield
   (111.8); an Aura with nothing it could enchant (303.4g); an object that left its zone before
   the move (400.7); a "can't" effect such as Grafdigger's Cage. That is the Standstill line.
4. **Keep reflexive "When you do" event-based** (603.12, Ajani's ruling). It is compiled as
   `If{PrevHappened, Reflexive}`, so it needs its own signal (e.g. a flag for "the move's event
   happened"), or the `Reflexive` wrapper must test the event rather than `prev_happened`.
5. `Effect::May` reportedly lets the inner `Move` overwrite the player's yes (adjudicator's
   reading of the code; check it): after the fix, an optional move the player chose follows the
   choice, as 118.12's Dermoplasm example does.

Then flip the test to 22; 22 and cite 118.12 and 118.11 (and 614.6 for the exile), with the
rulings above that the test exercises.

**Knock-on cards** (optional or "for each who does" returns to the battlefield, with a
Containment Priest-like replacement): Dermoplasm, Metathran Aerostat, Bone Dancer, Ultra
Magnus, Primal Surge (stops only on a card you "can't" or "don't want to" put), Tempt with
Immortality ("for each opponent who does"). Check `tests/rulings` and `tests/cr` for tests
pinning today's behavior (`grep -rln "Containment Priest" crates/mtg-engine/tests`): only the
cr-09 test is known to assert it.

**MUTATION.md L5** (`docs/MUTATION.md`, "L5 (latent, but cheap; CR 614.6): a planned move onto
the battlefield that a replacement sent elsewhere (Containment Priest) still counted as done
("if they do", "it")") recorded today's behavior as a fix citing only 614.6. Its "it" half
stays right; its "if they do" half is what this item reverts. Amend the entry (and the
mutation that kills it, if any) to say so.

## The register conflict (needs the user's decision)

`docs/interpretations/triggers-durations.md`, entry `reflexive-trigger-per-specified-token`
(decided by the user, Nov 12, "as recommended"), says in its Decision: "If any were created,
"When you do" happened (and "If you do" holds: Turntimber Ranger's "you may create a 2/2 green
Wolf creature token. If you do, put a +1/+1 counter on this creature" puts none when Divine
Visitation creates an Angel instead)". That parenthetical extends Ajani's reflexive "When you
do" ruling to an "If you do"; it rests on no rule or ruling (Turntimber Ranger has none on
this), and it contradicts 118.11/118.12 the same way the cr-09 test does: the player chose to
create the Wolf, and a replacement changed the token.

Ask the user, presenting both readings:

- **(A) Follow 118.12** (recommended by the audit): Turntimber Ranger gets its counter when
  Divine Visitation creates an Angel instead; the entry's "If you do" parenthetical is removed
  and the entry keeps only the "When you do" counting, which Ajani's ruling supports. Test
  `tests/rulings/r_p138_misc.rs::token_creation_counts_the_specified_tokens_for_when_and_if_you_do`
  changes for its "If you do" half.
- **(B) Keep the Nov 12 decision for tokens**: then "If you do" after a replaced token creation
  is a knowing deviation from 118.12, which the entry must say (rules quoted), and the cr-09 fix
  must decide whether moves follow 118.12 while token creations don't. The audit found no basis
  for treating them differently.

Until the user decides, implement the move fix (points 1–5 above) and leave the token
creation's "If you do" as the entry says, noting the open question in the entry.

`cargo test --workspace` passes; follow worker.md's one-item-per-session rule.

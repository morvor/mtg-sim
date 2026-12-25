# cards7-review: new cards that compile but do the wrong thing, and the 62 that don't pass the round trip

The review of `data-refresh` (Dec 24) read the compiled form of all 467 new cards counted as fully supported against their texts. Ten do the
wrong thing, from grammar older than the refresh; so does Kenessos, Priest of Thassa, which is verified. **Run this item first**: these cards
count as supported today. The findings come from compiled forms and code: nothing was played, and no edit below was compiled.

READ FIRST: `docs/agents/card-support-plan-7.md`, each card's rulings (`python3 scripts/rulings_batches.py card "Name"`).
`cards7-review.cards.tsv` lists the cards: the wrong ones first, then the rest of the 62 new cards of tier `compiled`.

## Part 1: the cards found wrong

Fix each, or make the parser refuse the text (an unsupported card is better than a wrong one). A test for each card, which fails first.

1. **Sarcophagus, Ship of the Dead; Romulan Bird-of-Prey**. "Whenever a creature dies, if ~ isn't a creature, put a charge counter on it": the
   counters go on the creature that died, or on the spell. In `oracle/triggers.rs` ("with no object of the trigger event's own, "it" is the
   condition's subject") the condition `matches!(it, Sel::None)` could become `matches!(it, Sel::None) || !eff.contains("that ")`: "it" is the
   last object named, and "that creature" or "that spell" still means the trigger's. 38 texts of the pool have this shape, and in all of them
   "it" is the source: their round trip is the regression check. Test: Grizzly Bears die, one counter on the ship; with 10 counters (it is a
   creature) none. `cr!("603.4")` and Sarcophagus's ruling on its second ability.
2. **Tresserhorn's Lord, Returned**. "sacrifice him unless you sacrifice three creatures, pay 3 life, and have target opponent draw three cards":
   the opponent draws whether or not you pay. In `parse_clause` (`oracle/effects.rs`), a second half that starts with "have " after a first half
   with " unless you " is part of what you may do instead: `continue`. That refuses the text; compiling it is better.
3. **Rules of Acquisition**, first mode. "Gain control of target nonland permanent an opponent controls. That opponent draws three cards.": the
   opponent is looked up after control has changed (`ControllerOf(Target)`, `oracle/effects.rs`), so you draw. Keep the player before the
   change of control. Look for other cards with "that opponent" or "that player" after a change of control.
   **Done by xmage-tests-1** (`oracle/patterns/that_player_before_control_changed.rs`); no other card of the pool has the shape.
4. **Goramou the Coral-Taken**. "you may exile one of them from your graveyard. If you do, put that card onto the battlefield ... at the beginning
   of the next end step" moves every discarded land: `oracle/patterns/referents_batches.rs` puts the batch back as "it", against its comment.
5. **U.S.S. Prometheus, Prototype**. It becomes a creature at 8 counters instead of 4: `group_striations` (`oracle/patterns/r721_station.rs`) takes the
   highest symbol's striation for the one with the power/toughness box, and this is the only card where it isn't. `raw_text()` still has the reminder text
   ("It's an artifact creature at 4+."): take the number it names, else the highest. The comments there, in `card.rs` and in `kw/station.rs` say
   "highest". Tests: `tests/cr/r721_station_cards.rs`, 3 counters not a creature, 4 counters a 6/6 flier; `cr!("722.2b")`.
6. **U.S.S. Farragut, Bold Explorer** (passes the round trip). "At the beginning of the next end step, put it on the bottom of your library. When you
   do, draw a card.": the card is drawn at once. `oracle/patterns/delayed_grammar.rs` refuses a next sentence with "if you do"; refuse "when you do"
   there too, or let the delayed ability include it.
7. **Massimo, the Magician** (passes the round trip). "If a card is exiled this way, that creature gains ...": the ability goes to the exiled card, and
   "the exiled card" in the granted ability finds nothing. In `oracle/patterns/conditions_this_way.rs`, "that creature" after "if a card is exiled
   this way" is the trigger's object; capture the card as Hofri Ghostforge does (`oracle/patterns/grants_5.rs`, `the_exiled_card_in_granted`).
8. **The Wrath of Khan**, chapter I (passes the round trip). "At the beginning of the next combat this turn, gain control of that creature until end of turn.
   Untap it. It gains haste until end of turn.": the untapping and haste happen at once, not with the change of control. No ruling or release note
   settles it, and the words can be read either way; it is the usual threaten text, so the likely reading is that all three belong to the delayed ability. Research it, then
   a register entry (provisional). `f_delayed_continues` (`oracle/patterns/delayed_grammar.rs`) would go on after a delayed `GainControl`.
9. **The Sword of Kahless** (passes the round trip) and **Kenessos, Priest of Thassa** (verified). "a Klingon or Warrior creature card" asks for a creature only
   of the last subtype, so a noncreature Klingon card (Firdoch Core) qualifies. `oracle/patterns/dig_grammar.rs` splits it that way: give the type word to the
   earlier subtypes too. Search the pool for the same split elsewhere.
10. Low: **B'Elanna Torres, Scrapper** and **Trade Route Envoy** read "If you don't draw a card this way" as "no artifact card was revealed" (a replaced draw
    differs): **done by xmage-tests-1** (`tests/cr/r121_cards_drawn_this_way.rs`). **Storied Veteran**'s finality counter may also apply when another
    card's permission casts it from the graveyard (not proven).

## Part 2: the other new cards of tier `compiled`

Start with `mtg-tools roundtrip --probe` (docs/ROUNDTRIP.md, "The probe"): it ranks the mismatches by how likely they are to be misreadings, and its
committed list (`roundtrip-probe-1.hits.tsv`) was made before these cards were in the data. For each: why doesn't it pass the round trip? Render it, read the compiled form against the text and the rulings, fix the renderer or the compiler, and
give the card a test when it does something no test shows. The review read them once and found nothing wrong with those not named above.

## What the round trip can't see

Four of the wrong cards pass it, because the rendered text reads the same. Write these down where the renderer's limits are documented (docs/ROUNDTRIP.md's
source), and check whether the renderer can tell them apart:

- a sentence performed at once instead of inside a delayed ability;
- which object "that creature" or "it" is;
- a type word that covers only the last of several kinds;
- when a player is looked up;
- where a station card's power/toughness box sits.

COMMON RULES: those of the other `cards7-*` items. DONE when each card of Part 1 is right or refused, each with a test, and each of Part 2 has a line in the
report: passes now, or why not.

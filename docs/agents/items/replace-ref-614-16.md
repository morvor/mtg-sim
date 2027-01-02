# replace-ref-614-16: the end of CR 614.16 in the replacement reference

**Done (Dec 31), all but the last section ("Also for the clean-room agent (from deep-review-dec30, Dec 31)"), which was written meanwhile.** The reference has the end of 614.16, readings 25 and 26 as the user decided them, "that many", "once for" and life paid (`crates/mtg-replace-ref/README.md`, readings 5, 25, 26, 28, 32 and 33);
`mtg-replace-compare` states who puts counters and creates tokens, translates Enduring Angel, The Mindskinner, Hostility and effects on milling, has 30 more scenarios and no longer skips "if an effect would put" on
what a cost, damage or a turn-based action puts (its README, "Since replace-ref-614-16"). Found on the way, all in the engine: tokens created as a cost were doubled by "if an effect would create"
(`tests/cr/r614_016_tokens_created_as_a_cost.rs`; no card legal in some format has a spell or an activated ability with such a cost, and Varchild's War-Riders' upkeep cost is part of an effect), counters that
pay a cost a resolving ability asks for (Aboroth, Thelon's Chant, "Ward—Blight 2") weren't (the review), players told to mill at the same time milled one after another (608.2f; `tests/cr/r608_002f_players_mill_at_the_same_time.rs`), The Water Crystal had an opponent told to mill no cards mill four (`tests/rulings/r_p219_mill_replacements.rs`,
`milling_no_cards_isnt_milling_one_or_more`), and which of several sources' damage Rock Hydra's counters prevent went by the
order the engine was given it in (`tests/cards/c4_replacements.rs`; the review). The final review (Jan 1, 2027) found: counters that go with a copy effect stayed on a permanent
that a later copy effect then had enter as something else, as many as other effects had made of them (707.9e; Dominion Saboteur with Displaced Dinosaurs and Essence of the Wild, with or without Doubling
Season; `tests/cr/r707_009e_counters_of_an_undone_copy.rs`, with the counters of the later copy effect itself, which weren't put, and those of an ability only the earlier one gave, which were), and a special
action's cost was taken for an effect's (116.2). Three new entries of the register are provisional:
`a-cost-a-resolving-ability-asks-for-is-part-of-its-effect`, `counters-that-prevent-each-1-damage-chosen-like-a-shield` and
`changed-counters-of-a-copy-effect-are-lost-with-it`; `counters-a-replacement-effect-changed-are-put-by-an-effect` takes in tokens. The comparison was tried on an engine with a fault in each of these
behaviours: it reports those in what the engine works out, not in what it's told of the event (whether an effect puts the counters or creates the tokens: the engine's tests have that), and now also an
effect applied to the rest of some damage against its player's choice (`compare::against_the_choice`). Left: what the comparison still
skips (its README: transforming, shared life totals, a token of another kind added, a multiple or a part of the damage, tokens created with counters), and what docs/agents/engine-gaps.md has ("Left by
replace-ref-614-16").

WHY: the review of xmage-tests-1 (Dec 24) found that neither the engine nor `crates/mtg-replace-ref` had the end of 614.16 (XMage's `DoublingSeasonTest`, `PutCountersCostTest` and `SagaLoreCountersTest`
play it). The engine has it now (`tests/cr/r614_016_audit_by_replacement.rs`); `mtg-replace-compare` skips the groups where it matters, with the reason counted ("CR 614.16; not yet in the reference").

The reference is changed by a clean-room agent only (the rule is in its README and in docs/agents/items/nversion-replacement-ref-tests-1.md): give it the "Work" section, which is in rules terms.

## Work (`crates/mtg-replace-ref`, code, README reading 5 and tests)

CR 614.16: "Some replacement effects apply “if an effect would create one or more tokens” or “if an effect would put one or more counters on a permanent.” These replacement effects apply if the effect of a
resolving spell or ability creates a token or puts a counter on a permanent, and they also apply if another replacement or prevention effect does so, even if the original event being modified wasn’t itself an
effect." The reference's "if an effect would put" (`effect_only`) goes by what the event was at first (`by_effect`). Counters put as a cost, as the result of damage or by a turn-based action, whose number
another replacement effect changes, are put by that effect from then on, so such a replacement effect becomes applicable to the changed event (616.1f), though it wasn't to the original one.

A rules manager's answer: Nathan Long (NetRep), July 10, 2018, https://apps.magicjudges.org/forum/topic/44425/, on a +2 loyalty ability with Pir, Imaginative Rascal ("If one or more counters would be put on a
permanent your team controls, that many plus one of each of those kinds of counters are put on that permanent instead.") and Doubling Season: "Normally, Doubling Season cannot apply to a cost, since a cost is not
an effect. But if another replacement effect (like Pir's ability) applies, Doubling Season can now apply to that event and can double the counters. In the stated case, the planeswalker would end up gaining six
loyalty counters (the ability would add 2, Pir adds one, then Doubling Season gets to apply and it ends up gaining six counters)."

Tests, with Doubling Season: that +2 (6 counters, and no choice between the two effects is offered); the same with Vorinclex, Monstrous Raider too (its choice at first is between Pir and Vorinclex only); 3
wither damage to your creature with Vizier of Remedies ("that many -1/-1 counters minus one": 4); and, unchanged, each of them without the other effect (2 and 3: not doubled).

Counters several players put at once (reading 6; the damage of two opponents' creatures with infect to one creature, or Two-Headed Giant): the rule goes for the counters whose number the other effect changed.
An effect that asks who puts the counters (Vorinclex, Monstrous Raider; Innkeeper's Talent, "If you would put one or more counters on a permanent or player, put twice that many ...") changes only that
player's, so only those are put by an effect then; the other players' are still the result of damage.

## Then (not clean-room)

(rulesguru-rg08, Dec 25, changed the reference itself for this, against the clean-room rule, and took the changes out again before landing: commits ab844900 and abc9bb97 have them in the branch's history. The
clean-room agent mustn't look at those. `translate.rs` then needs to say of each player's part whether an effect puts it. The register has the reading:
`counters-a-replacement-effect-changed-are-put-by-an-effect`; scenarios for it are in `crates/mtg-replace-compare/src/scenarios.rs`, skipped until then.)

Delete the skip in `crates/mtg-replace-compare/src/compare.rs` (`needs_an_effect`), have its test in `tests/harness.rs` (`a_cost_another_effect_changed_isnt_compared_with_doubling_season`) expect agreement, and
run `scripts/replace_compare.sh`.

## Also for the clean-room agent (from deep-review-dec25, Dec 25)
Readings 25 and 26 of the reference (life gained on top of a replaced life total: 5; prevention once per opponent) differ from what the user decided for `life-total-reduced-by-an-event-replaced-once` (it ends at 3) and
`prevention-of-a-sources-damage-happens-for-each` (once for each source and each opponent, each an event of its own): the coordinator or the worker states both in rules terms from the register before giving them to the clean-room agent.

## Also for the clean-room agent (from deep-review-dec30, Dec 31)
One opportunity for damage dealt at the same time (CR 614.5; reading 32 of the reference has the rest). A replacement effect that applies once to all the damage dealt to something at one time (Phytohydra: "If damage
would be dealt to this creature, put that many +1/+1 counters on it instead.") and that its player applies first has had its one opportunity to affect the damage dealt at that time. If another effect then has other
damage of that time dealt to the same thing instead of something else (Pariah on the Phytohydra: "All damage that would be dealt to you is dealt to enchanted creature instead."), the first one isn't applied to what
comes. John Carter on Wizards' site, Nov 5, 2005 (https://archive.ormos.uk/en/articles/saturdayschool/2005/11-05-turning-of-the-leaves), on Pariah's Shield and Phytohydra in that order: the player's damage goes to
the Hydra "(which the Hydra's replacement won't apply to)". A prevention effect used first is applied again to what comes (616.1f; 615.12a excepts only damage that can't be prevented), and so is a shield with
something left (615.7). The opportunity is each player's, for the damage of which they make the choices (reading 32, "Recipients"): Crumbling Sanctuary's
effect ("If damage would be dealt to a player, that player exiles that many cards from the top of their library instead."), applied by one player to theirs,
can still be applied by another, also to what a redirection then has dealt to them.

Tests: 3 damage to the player and 2 to the Phytohydra at the same time. Pariah's effect first: 5 counters and no damage; Phytohydra's first: 2 counters and 3 damage. Undergrowth Champion with two +1/+1 counters ("If
damage would be dealt to this creature while it has a +1/+1 counter on it, prevent that damage and remove a +1/+1 counter from this creature.") in its place: nothing is dealt in either order. Two Palisade Giants
("All damage that would be dealt to you and other permanents you control is dealt to this creature instead."), 3 damage to the player and 4 to one of them: all 7 are dealt to one Giant, the other than the one whose
effect was put first. Crumbling Sanctuary, and Treacherous Link ("All damage that would be dealt to enchanted creature is dealt to its controller
instead.") on the second player's creature: 2 damage to the first player and 3 to that creature: they exile 2 and 3 cards, whoever is active. Without the
Link, 3 damage to the first player and 1 to the second, and the first player's Harm's Way ("The next 2 damage that a source of your choice would deal to
you and/or permanents you control this turn is dealt to any target instead.") on the source's damage, with the second player as its target, put before the
Sanctuary's effect: the second player exiles 3 cards if the first is active; if the second is, 1 card, and is then dealt 2 damage.

Then (not clean-room): `Record::too_late` in `crates/mtg-engine/src/replace_log.rs`, `used_before_more_came` and `applies_to_what_comes` in
`crates/mtg-replace-compare/src/compare.rs` and what its README says of them can go, and `a_replacement_effect_used_before_a_redirection_is_that_reading` and
`a_redirection_used_before_another_brings_more_is_that_reading` in `tests/harness.rs` expect agreement.

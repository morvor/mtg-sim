# user-decisions-dec23: the user's answers to decisions brief 2

The user answers `docs/agents/reports/decisions-brief-2.md` in groups of five, in chat, from Dec 23, 2026.
This file records each answer as it comes in. The user lifted the hold on new work on Dec 23 ("spin up agents to continue to work through the normal items").

When it runs: for each row, implement the change (switches), mark the register entry decided "by the user"
with their words and the date, update its tests, and make the brief's "Corrections to make in the register".
Regenerate with `mtg-tools interpretations --write`.

## Answers

| Row | Entry | Answer | The user's words, date |
|---:|---|---|---|
| 93 | `damage-life-loss-per-source` | switch: one loss of life per player for all damage dealt at once, the total | "Accept all five", Dec 23 |
| 46 | `reflexive-trigger-per-specified-token` (its "If you do" remark of Nov 12) | switch: follow CR 118.12, "if you do" holds though the action was replaced; "When you do" stays as decided. Unblocks `if-you-do-replaced-action` | "Accept all five", Dec 23 |
| 104 | `land-play-replaced-into-another-zone` | switch: the land was played in both cases (exile and graveyard); "if you played a land this turn" must agree | "Accept all five", Dec 23 |
| 98 | `who-faces-a-dilemma` | keep parts 1-3; switch part 4: a triggered ability removed after its modes were chosen still counts | "Accept all five", Dec 23 |
| 95 | `together-targets-replaced-by-the-first-group` | switch: keep the first targets chosen that can fit and ask the player to complete the group | "Accept all five", Dec 23 |
| 29 | `minimum-total-cost-counts-symbols-before-the-ways-are-applied` | switch: a symbol announced as 2 life isn't mana for Trinisphere's minimum (Gitaxian Probe: {3} and 2 life); a {2/G} paid with {G} counts as one | "I accept all except 45 - a player may only shuffle their own library", Dec 23 |
| 42 | `legend-rule-groups-shared-names-transitively` | switch: by name; for each shared name one permanent is kept, and one not kept for every name it shares goes | "I accept all except 45 - a player may only shuffle their own library", Dec 23 |
| 45 | `shuffle-instead-shuffled-by-the-owner` | **switch** (changed from "keep" the same day): the replacement effect's "you", the controller of the permanent it is on (109.5), reveals the card and shuffles it into its owner's library, as other "shuffle ... into its owner's library" instructions work; not a shuffle of "their library" by the owner | "I may have been wrong about 45 then - let's change it to follow the same pattern as other shuffle effects. We can just extrapolate the logic from how other shuffle effects work and from who \"you\" refers to in other replacement effects that are similar.", Dec 23 |
| 83 | `range-player-damage-events` | switch: only the damaged player must be in range, as for permanents | "I accept all except 45 - a player may only shuffle their own library", Dec 23 |
| 82 | `range-damage-received-events` | keep (presented as confirmed by row 83) | "I accept all except 45 - a player may only shuffle their own library", Dec 23 |
| 12 | `entering-event-includes-its-controller-for-range` | switch: only the entering permanent must be in range (a battle through its protector) | "I accept all except 45 - a player may only shuffle their own library", Dec 23 |
| 16 | `entry-order-chosen-before-control-changes` | switch: the player they now enter under (the Gather Specimens player) picks the order | "on #16 I'm fairly confident that you choose", Dec 23 |
| 22 | `entering-counter-addition-goes-to-the-controllers-part` | **deferred**: decide with `entering-counter-modifiers-after-enters-with` ("Revisit later") | "let's wait until the revisit and handle these together", Dec 23 |
| 5 | `could-attack-if-its-cost-to-attack-could-be-paid` | switch to (A): a creature that could attack only if a cost were paid "couldn't attack" and is spared; one that could have attacked some player, planeswalker or battle without paying is still destroyed | "Change all three", Dec 23 |
| 6 | `could-block-judged-as-the-exchange-happens` | tapped blockers: keep; switch for menace: judge the blockers an attacker would end up with as a block, so menace and similar limits count (General Jarkeld, Sorrow's Path) | "Change all three", Dec 23 |
| 2 | `static-effect-continuing-after-its-source-leaves-keeps-its-objects` | switch: until end of turn the effect applies to every noncreature artifact at each moment, newcomers included | "Change all three", Dec 23 |
| 39 | `this-turn-delayed-triggers-end-with-until-end-of-turn-effects` | switch: a "when ... this turn" delayed triggered ability still triggers in the cleanup step (after 514.2); "this turn" continuous effects still end at 514.2 | "We should keep all of these except 74, which should be black and red. I'm unsure on 40, but your reading makes sense to me", Dec 23 (answering the five suggestions) |
| 31 | `only-as-colorless-before-other-spend-permissions` | switch to (B): Celestial Dawn's "only" is a restriction and beats other spend permissions | "We should keep all of these except 74, which should be black and red. I'm unsure on 40, but your reading makes sense to me", Dec 23 (answering the five suggestions) |
| 40 | `modified-event-caused-only-by-a-resolving-spell-or-ability` | keep | "We should keep all of these except 74, which should be black and red. I'm unsure on 40, but your reading makes sense to me", Dec 23 (answering the five suggestions) |
| 74 | `copy-exception-adding-a-color-copies-color-defining-abilities` | **keep** (the suggestion was to switch): a color indicator and devoid are still copied; Ratadrabik's Rograkh is black and red | "We should keep all of these except 74, which should be black and red. I'm unsure on 40, but your reading makes sense to me", Dec 23 (answering the five suggestions) |
| 41 | `top-card-conditions-read-an-unrevealed-card` | switch: the condition doesn't see the top card until it's revealed, as decided for Conspicuous Snoop (Nov 20) | "We should keep all of these except 74, which should be black and red. I'm unsure on 40, but your reading makes sense to me", Dec 23 (answering the five suggestions) |

## The list of Dec 23 (docs/agents/items/user-list-dec23.md), answered in fives

Evidence: docs/agents/reports/online-research-dec23-2/ (the skeptic files first).

| Item | Entry | Result | The user's words |
|---|---|---|---|
| 1 | `hybrid-half-for-a-reduction` | switch: the halves of hybrid symbols are chosen before reductions apply (with row 29's Trinisphere) | "Change all five", Dec 23 |
| 2 | `choices-for-each-player-made-in-turn` | switch: one chooser for several players makes every choice first (never one object twice), then all of it happens at once; the half about players searching at once stays | "Change all five", Dec 23 |
| 3 | `reversal-kept-library-actions-trigger` (with `reversal-undoes-mana-abilities`, `illegal-action-reversal-restores-libraries`) | switch: a mana ability that moved cards to or from a library isn't reversed: cost, mana and triggers stand; a spell's own payments stay as decided | "Change all five", Dec 23 |
| 4 | `enter-sacrifice-instead-partial` | switch: Lotus Vale with one untapped land: only Lotus Vale goes | "Change all five", Dec 23 |
| 5 | `infect-and-toxic-poison-counters-are-separate-events` | switch: one event for each recipient and each player giving the counters | "Change all five", Dec 23 |
| 6 | `exile-by-your-replacement-effect-isnt-your-ability-exiling` | switch: an ability whose replacement effect does the exiling exiles it (Hero of Bretagard, Ranar with your own Rest in Peace or Kalitas); "causes" cards stay as row 40 | "I'm not sure about #6 - does a replacement effect count as an ability?"; after the answer: "I agree with all recommendations here", Dec 23 |
| 7 | `keyword-cost-reduction-on-an-alternative-cost-after-increases`, `alternative-keyword-cost-reduction-reduces-additional-costs` | keep for now: the user wants to read the 2009 bulletin first | "#7 I think should stay - could you point me to the rules manager post so I can read it?", Dec 23 |
| 8 | `phased-out-source-still-acts` | switch: last known information of the phased-out source | "I agree with 8,9,10", Dec 23 |
| 9 | `returned-card-values-by-wording` (Reanimate) | switch: the life is lost though the creature never arrives | "I agree with 8,9,10", Dec 23 |
| 10 | `returned-card-values-by-wording` (Deicide) | switch: the name of the card in exile | "I agree with 8,9,10", Dec 23 |
| 11 | `cast-grant-have-after-cast` | switch: ends when Shadow the Hedgehog leaves, and reaches spells already on the stack; blitz stays whole | "I agree with all recommendations here", Dec 23 |
| 12 | Priority Boarding (premise of `linked-this-way-includes-copies`) | switch: a reflexive trigger, which works after the enchantment has left | "I agree with all recommendations here", Dec 23 |
| 13 | `conditional-pt-setting-not-cda` | switch: Angry Mob and Gaea's Liege have one characteristic-defining ability, in every zone, layer 7a | "I agree with all recommendations here", Dec 23 |
| 14 | `full-text-undefined-mana-cost` | switch: Volrath's Shapeshifter has the card's missing mana cost, mana value 0 and its colors only | "I agree with all recommendations here", Dec 23 |
| 15 | `reflexive-per-counters-put` | switch: fewer than N counters is no trigger; once for every N, rounded down, stays | "I agree with all recommendations here", Dec 23 |
| 16 | `alteration-host-of-two-types` | switch: Wild Growth on an animated Treetop Village can move with Enchantment Alteration to another creature or another land, the caster's choice | "16-20 all look good", Dec 23 |
| 17 | `counter-choice-excludes-what-cant-have-them` (bolster only) | switch: a creature that can't have counters can be the creature chosen for bolster (Optimus Prime: it still gains trample); Eye of Doom is item 29 | "16-20 all look good", Dec 23 |
| 18 | A God returned "as a Zombie" (Rise from the Grave, Heliod) | switch: it's a Zombie whenever it's a creature; permanents already in play stay as decided Nov 19 | "16-20 all look good", Dec 23 |
| 19 | `jeweled-amulet-several-types` | switch: the type is noted as the cost is paid | "16-20 all look good", Dec 23 |
| 20 | `if-you-do-any-number-removed`; `impossible-choice-options-not-offered` | switch both: saying yes and choosing zero counts as doing it; "discard two cards" can't be chosen with one card in hand | "16-20 all look good", Dec 23 |
| 21 | Rootweaver Druid, Círdan the Shipwright (row 50) | switch Rootweaver: the cards of all players enter at once; Círdan stays at once; both cards' own rulings (2020-11-10, 2023-06-16) give way to 101.4 and 608.2e: log them in RULING_DISCREPANCIES.md | "25 should be changed but noted as a contradiction between the CR and the ruling, but all of the others are correct", Dec 23 |
| 22 | `choices-for-each-player-made-in-turn` (Tempt with Immortality) | switch: your extra creatures are chosen, then return together; researched further the same day, which supports it (about 90%): docs/agents/reports/tempting-offers-dec23.md | "25 should be changed but noted as a contradiction between the CR and the ruling, but all of the others are correct", Dec 23; "We should also flag 22 to look deeper into, because that's the one I'm least sure avout"; after the research: "Ok let's have 22 be together" |
| 23 | `commander-tax-in-life-separate-payments` | switch: Liesa's tax is one payment of the total | "25 should be changed but noted as a contradiction between the CR and the ruling, but all of the others are correct", Dec 23 |
| 24 | Season of the Witch with a limit on attackers | switch: creatures that couldn't have joined the attack that was made are spared; if nobody attacked, all that could have attacked are destroyed | "25 should be changed but noted as a contradiction between the CR and the ruling, but all of the others are correct", Dec 23 |
| 25 | Bludgeon Brawl and other artifact subtypes (to register) | switch (against the recommendation): Equipment replaces the other artifact subtypes (205.1a), so a Treasure is no Treasure; its ruling of 2011-06-01 contradicts the CR: log it in RULING_DISCREPANCIES.md | "25 should be changed but noted as a contradiction between the CR and the ruling, but all of the others are correct", Dec 23 |
| 26 | `entry-types-added-after-what-the-effect-says-it-is`, `entering-counters-after-what-the-effect-says-it-is` (rows 1 and 63) | keep, and mark both as unresolvable by the current rules | "26 keep but mark as unresolvable by current rules", Dec 23 |
| 27 | `damage-counters-put-by-different-players...` | switch: one event with a part for each player; Vizier of Remedies and Winding Constrictor apply once | "I agree with 27-30", Dec 23 |
| 28 | Norn's Decree with shared team turns | switch: the player whose attack caused the trigger draws | "I agree with 27-30", Dec 23 |
| 29 | `counter-choice-excludes-what-cant-have-them` (Eye of Doom, Mikey & Mona) | switch: a permanent that can't have counters can be chosen | "I agree with 27-30", Dec 23 |
| 30 | `end-of-combat-on-your-next-turn-without-combat` | switch: Brazen Cannonade's permission ends as the postcombat main phase begins | "I agree with 27-30", Dec 23 |
| 31 | `entering-counter-addition-goes-to-the-controllers-part` (row 22 of the briefs) | switch: with tribute counters alone the extra counter is the opponent's (as the engine does already; the question put to the user said otherwise and was corrected the same day); when both players put counters on the entering creature, its controller chooses whose part gets the extra one | "I think change 31, look deeper at 37, and I agree with you on 38-40", Dec 23 |
| 37 | `until-end-of-turn-whenever-abilities-last-the-turn` | researched further (docs/agents/reports/until-end-of-turn-triggers-dec23.md): keep, about 75%; put to the user again | "I think change 31, look deeper at 37, and I agree with you on 38-40", Dec 23 |
| 38 | `one-or-more-events-with-a-party-out-of-range` | keep, and mark as unresolvable by the current rules | "I think change 31, look deeper at 37, and I agree with you on 38-40", Dec 23 |
| 39 | `put-a-card-this-way-asks-where-it-went` | keep (its gaps in engine-gaps.md are to be fixed) | "I think change 31, look deeper at 37, and I agree with you on 38-40", Dec 23 |
| 40 | `planned-mana-goes-to-the-player-paying` | keep | "I think change 31, look deeper at 37, and I agree with you on 38-40", Dec 23 |
| 37 | `until-end-of-turn-whenever-abilities-last-the-turn` | keep (second answer, after the research) | "Agree with all six", Dec 24 |
| 41 | `cipher-copies-only-a-card-still-in-exile` | switch: the trigger copies the encoded card from its last known information, in exile (Cranial Insertion 855, James Bennett, Apr 15, 2013: "You do!"; Kitachewsky, NetRep, Apr 16, 2013) | "Agree with all six", Dec 24 |
| 42 | `entering-cards-arent-discarded-with-the-hand` | keep | "Agree with all six", Dec 24 |
| 43 | `other-damage-already-dealt-excludes-simultaneous-damage` | keep | "Agree with all six", Dec 24 |
| 44 | `graveyard-match-must-be-found` | keep, "and/or" included | "Agree with all six", Dec 24 |
| 45 | `camouflage-pile-too-big-keeps-as-many-as-can-block` | keep | "Agree with all six", Dec 24 |
| 46 | `required-attacker-takes-a-limited-place` | keep | "Keep all five", Dec 24 |
| 47 | `battle-attackers-blockable-by-the-protectors-team` | keep | "Keep all five", Dec 24 |
| 48 | `leaving-event-owner-not-judged-for-range` | keep | "Keep all five", Dec 24 |
| 49 | `one-source-one-recipient-at-once-is-one-damage-event` | keep | "Keep all five", Dec 24 |
| 50 | `other-than-damaged-and-equipped-creature` | keep | "Keep all five", Dec 24 |
| 51 | `vampiric-embrace-counter-on-the-enchanted-creature` | keep | "I agree with all except 55, which needs more research if possible", Dec 24 |
| 52 | `sentence-after-a-declined-may-still-applies` | keep | "I agree with all except 55, which needs more research if possible", Dec 24 |
| 53 | `other-target-than-the-last-of-its-kind` | keep | "I agree with all except 55, which needs more research if possible", Dec 24 |
| 54 | `active-player-who-controls-the-target` | keep | "I agree with all except 55, which needs more research if possible", Dec 24 |
| 55 | `stopped-control-gain-isnt-retried` | researched further (docs/agents/reports/guardian-beast-dec24.md): keep, about 93%; put to the user again | "I agree with all except 55, which needs more research if possible", Dec 24 |
| 55 | `stopped-control-gain-isnt-retried` | keep (second answer, after the research) | "Agree with all of these", Dec 24 |
| 56 | `token-copy-of-a-card-the-cost-exiled` | keep | "Agree with all of these", Dec 24 |
| 56b | `exiled-cards-copied-only-while-in-exile` | switch (decided by the coordinator before): Baron Helmut Zemo copies a card its cost exiled from its last known information, though it has left exile (400.7j, 608.2h) | "Agree with all of these", Dec 24 |
| 57 | `prevention-followup-loops` | keep | "Agree with all of these", Dec 24 |
| 58 | `card-type-target-judged-by-its-type` | keep | "Agree with all of these", Dec 24 |
| 59 | `noted-mana-excludes-cost-increases` | keep (goes with item 19) | "Agree with all of these", Dec 24 |
| 60 | `phyrexian-symbol-announced-as-life-isnt-reduced` | keep | "Agree with all of these", Dec 24 |
| 61 | `rest-put-in-the-library-at-the-same-time` | keep | "Agree with all except 64, which should not use exertion automatically", Dec 24 |
| 62 | `permanent-cant-be-attacked-at-declaration` | keep | "Agree with all except 64, which should not use exertion automatically", Dec 24 |
| 63 | `could-produce-with-an-x-in-the-cost` | keep | "Agree with all except 64, which should not use exertion automatically", Dec 24 |
| 64 | `source-exiled-or-exerted-for-mana-last` | switch in part: the automatic payment never exerts a permanent (the player activates such an ability themselves); exiling its own permanent (Ether) as a last resort stays | "Agree with all except 64, which should not use exertion automatically", Dec 24 |
| 65 | `unaffordable-choices-arent-offered` | keep | "Agree with all except 64, which should not use exertion automatically", Dec 24 |
| 68 | `drawing-once-for-each-age-counter-is-drawing-multiple-cards` | keep | "I agree with 68, the rest all need more research", Dec 24 |
| 66, 67, 69, 70 | `the four others of that group` | researched further (docs/agents/reports/items-66-70-dec24.md); put to the user again: 69 now recommended to change | "I agree with 68, the rest all need more research", Dec 24 |
| 66 | `flagbearer-among-the-announced-number` | switch: a spell or ability whose number of targets the player announces ("up to two", "any number of") and that could target a Flagbearer must target one, so none can't be announced (against the recommendation; Gottlieb, bulletin of Sept 30, 2009: "each spell you cast that could target a Flagbearer would have to do so") | "Change 66 and I agree with the rest", Dec 24 |
| 67 | `copy-keeps-the-defending-player` | keep, and mark as unresolvable by the current rules | "Change 66 and I agree with the rest", Dec 24 |
| 69 | `unpreventable-damage-once-per-source` | switch: one counter for all the damage dealt at once (Tabak, Oct 1, 2015: "combat damage is a single event"; 615.12a); "If a source would deal damage" effects (Nine Lives) stay one for each source | "Change 66 and I agree with the rest", Dec 24 |
| 70 | `cant-effects-exist-as-the-replaced-event-is-proposed` | keep | "Change 66 and I agree with the rest", Dec 24 |
| 71 | `replaced-entry-is-the-entry-as-modified` | keep | "agree with all six and I confirm my answer on 7", Dec 24 |
| 72 | `entering-counters-dont-count-as-it-enters` | keep | "agree with all six and I confirm my answer on 7", Dec 24 |
| 73 | `taken-spell-stays-with-its-taker` | keep | "agree with all six and I confirm my answer on 7", Dec 24 |
| 74 | `replaced-entry-does-nothing-as-it-enters` | keep | "agree with all six and I confirm my answer on 7", Dec 24 |
| 75 | `what-moves-with-an-entering-permanent-isnt-used-for-its-entering` | keep | "agree with all six and I confirm my answer on 7", Dec 24 |
| 76 | `single-source-lethal-damage-from-this-turns-damage` | keep | "agree with all six and I confirm my answer on 7", Dec 24 |
| 7 | `keyword-cost-reduction-on-an-alternative-cost-after-increases`, `alternative-keyword-cost-reduction-reduces-additional-costs` | keep, final (confirms the row above) | "agree with all six and I confirm my answer on 7", Dec 24 |
| 77 | `chosen-card-that-cant-enter-as-what-it-would-be` | keep | "Agree with all of the above, and at the end of the project, we should have an agent go back to do deep research on all descisions we made to confirm them. We should also leverage rulesguru as much as possible.", Dec 24 |
| A | `together-targets-replaced-by-the-first-group` | the review's addition confirmed (at most as many targets as can go together are offered; an answer of more is fitted) | the same |
| B | `castability-is-optimistic` | the two added limits confirmed (a reduction for a target only while one is possible; a choice of additional costs only if one can be paid) | the same |
| 33 | card-data refresh | yes: items/data-refresh.md, once the running workers have landed | the same |
| 34 | judge-audit-3, roundtrip-probe-1, property-tests-3 | yes, start | the same |
| 35 | RulesGuru | yes, and beyond the 20 questions: "as much as possible" (items/rulesguru.md) | the same |
| 36 | CLAUDE.md | yes, done Dec 24 | the same |
| new | research every decision again at the end of the project | items/final-decision-review.md | the same |
| 104 (18, 96) | `returned-permanent-is-the-type-whenever-it-can-be` and `type-given-on-returning-goes-with-the-creature-type` | switch: a permanent returned "as a Zombie" that isn't a creature as it enters never gets the type (Heliod without devotion, an uncrewed Smuggler's Copter); one that was a creature then follows its card types (Terror of Towashi's ruling); Grizzly Bears under Swift Reconfiguration, crewed: not a Zombie | "Agree with all five", Dec 24 |
| 102 (6) | `exiled-by-the-ability-whose-replacement-effect-exiles` | switch: a replacement effect's own ability doesn't exile (your own Rest in Peace, a creature that dies in combat: Hero of Bretagard doesn't trigger); the spell or ability whose event was replaced does (your Murder) | "Agree with all five", Dec 24 |
| 98 | `a-cost-isnt-a-spell-or-ability-exiling-a-permanent` | keep: a permanent exiled to pay a cost isn't exiled by a spell or ability | "Agree with all five", Dec 24 |
| 103 (40) | `modified-event-caused-only-by-a-resolving-spell-or-ability` | switch, in part: paying a spell's or ability's cost "causes" what it does (Darksteel Colossus sacrificed to Ashnod's Altar: Psychogenic Probe triggers); state-based actions and a replacement effect's own ability still cause nothing | "Agree with all five", Dec 24 |
| 78 | `for-each-tokens-counters-life-one-event`, loops with a draw (Tempt with Bunnies) | keep: all the draws, then all the tokens together; marked as not settled by Wizards | "Agree with all five", Dec 24 |
| 79 | `since-your-last-turn-ended-without-a-last-turn` | keep, marked as unresolvable by the current rules | "6, let's keep and mark as unresolveable", Dec 24 |
| 92 | `changing-a-target-to-a-named-one-is-choosing-it` | keep | "7 - agreed", Dec 24 |
| 93 | `optional-action-on-each-when-some-cant` | keep (against the recommendation: the letter of 118.3 and 118.12), noted as unresolved by Wizards | "8 - this should stay as is, otherwise the card would not work. However, this should definited be noted as unresolved", Dec 24 |
| 101 | `automatic-mana-payment` | switch: damage before sacrificing a creature, unless it would kill the player; Treasures before damage; and the player is asked whenever the cost isn't trivial | "9 - agreed, but it should still ask the user whenever its a non-trivial cost", Dec 24 |
| 37 | conjure, "perpetually" and boons on paper cards | deferred | "10 - defer this for now", Dec 24 |
| 110 | `controls-the-most-with-none` | switch: with no creatures nobody "controls the most creatures", so nobody investigates (No Witnesses); marked as unresolvable | "I agree with alland I agree which ones to mark as unresolveable", Dec 25 |
| 107 | `fixed-change-to-several-players-counters-in-one-chosen-part` | keep: the creature's controller (or the player given the counters) chooses the part | "I agree with alland I agree which ones to mark as unresolveable", Dec 25 |
| 113 | `life-total-reduced-by-an-event-replaced-once`, the total after a gain in the same event | keep: Enduring Angel's player ends at 3 | "I agree with alland I agree which ones to mark as unresolveable", Dec 25 |
| 114 | `prevention-of-a-sources-damage-happens-for-each`, one event or several | keep: a mill (Hostility: a creation) for each source and opponent, each an event; marked as unresolvable | "I agree with alland I agree which ones to mark as unresolveable", Dec 25 |
| 115 | `mana-paid-last-asked-where-unspent-mana-counts` | keep: asked only where it matters | "I agree with alland I agree which ones to mark as unresolveable", Dec 25 |
| 121 | `permission-judges-defined-power-on-the-stack` | switch: a power or toughness that counts cards in the zone the card leaves is judged there, as casting begins: Leonardo, Sewer Samurai can't cast a Tarmogoyf that is 2/3 in the graveyard; noted as unresolved by Wizards | "1. go with the judge quiz here", Dec 25 |
| 119 | `enters-with-if-it-copied-lost-to-a-later-copy-effect` | keep for Dominion Saboteur (the counters are lost), and The Mimeoplasm's are lost the same way (switch) | "i agree on 2 and 3", Dec 25 |
| 72 | `entering-counters-dont-count-as-it-enters` | keep, shown Tabak's posts of 2025 against it; marked as unresolvable | "i agree on 2 and 3", Dec 25 |

## Settled from outside sources, Dec 24 (not decided by the user, who asked that such questions be settled without them and can overrule any)

Items 80, 81, 83-91, 95, 97, 99, 100, Lich's all or nothing, and 78 but for loops with a draw: all as the engine has them. Sources and changes to the entries: docs/agents/items/deep-review-dec24.md. New: 702.16n (Spectra Ward) exempts only Auras
already attached, a bug to fix.
Dec 25: 105, 106, 109 (when Ice Cauldron's mana is named: as it is paid), 112, 113 and 114 (their first halves), 116: docs/agents/items/deep-review-dec25.md.

## Notes

- **RulesGuru may start.** Its terms allow non-commercial use with attribution, and not "for the development of machine learning models
  without first obtaining explicit permission". Asked whether the engine is meant for either, the user: "Neither", Dec 24.

- **Row 45.** First answered "keep" ("a player may only shuffle their own library"); told that CR 721.3d and the
  rulings of Green Sun's Zenith and Elixir of Immortality have a player shuffle another player's library, the user
  changed it.
- **Research online (user, Dec 23):** "we really should be researching online as part of the resolution. I've been able
  to find concrete answers online for some of these." Every remaining question is researched online before it is
  put to the user, and the sources are given with it.

## Online research (Dec 23)

Read directly unless marked (search): those pages were seen only through web search summaries, because the site refuses
automated reads or the environment doesn't allow it. Forum answers are secondary sources.

- **29 (confirms the switch).** Paying life isn't paying mana for Trinisphere: Gitaxian Probe costs {3} and 2 life. Nathan Long,
  Magic Rules NetRep, Jan 21, 2019 (https://apps.magicjudges.org/forum/topic/48018); Judges' Rules Tips, Aug 31, 2012
  (https://blogs.magicjudges.org/rulestips/2012/08/how-trinisphere-works-with-phyrexian-mana/); Cranial Insertion, May 16, 2011
  (https://www.cranial-insertion.com/article/332); Name the Rule, May 2, 2025
  (https://blogs.magicjudges.org/nametherule/?p=671).
- **93 (confirms the switch).** Simultaneous combat damage is one life-loss event, so Exquisite Blood and Mindcrank trigger once;
  lifelink stays one gain for each source (search):
  https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/540011-exquisite-blood-archangel-of-thune
  and .../493313-mindcrank.
- **104 (weak support).** Forum answer: "you took the action of playing a land and that's what City of Traitors cares about" (search):
  https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/281016-lotus-vale. No official answer.
- **5 (against the brief's lean).** Several answers agree that a creature whose Propaganda cost isn't paid "couldn't attack", so Season
  of the Witch spares it, unless it could have attacked another player or a planeswalker without paying (search):
  https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/803901-season-of-the-witch-and-taxing-effects,
  https://tappedout.net/mtg-questions/ghostly-prison-nullifies-season-of-the-witch-ability/,
  https://tappedout.net/mtg-questions/how-does-season-of-the-witch-work-with-propaganda-and-crawlspace/,
  https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/oBi0FnO1xqw.
- **6.** No answer about menace. A thread on Tromokratis and Sorrow's Path says only that a declared block can't become illegal (search):
  https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/557526-tromokratis-and-sorrows-path.
- **2.** No judge answer. Another hobby engine locks the set, citing 611.2c, which covers resolved spells and abilities, not static ones:
  https://github.com/fil-donadoni/tolaria/pull/3763 (search).
- **45.** Only a 2006 forum thread, where most posters assume the owner shuffles and one argues for the controller (search):
  https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/254932-the-wording-of-darksteel-colossus-is-wrong.
- **42, 46, 16.** Nothing on point found.

Rows 31, 39, 40, 41, 74 (researched by an agent; not yet put to the user):

- **39 (against the brief's lean: switch, high).** Official: Star Trek Release Notes, Oct 30, 2026, Dr. Leonard "Bones" McCoy: "if the
  chosen creature dies after the end step of the turn begins (including during the cleanup step of that turn), the delayed triggered
  ability ... will trigger" (https://magic.wizards.com/en/news/feature/star-trek-release-notes). Daniel Kitachewsky, L3, Rules NetRep,
  Mar 18, 2013: such an ability isn't a continuous effect, so 514.2 doesn't end it (https://apps.magicjudges.org/forum/topic/3362/).
  Covers delayed triggered abilities only.
- **40 (keep; costs split).** (Nathan Long's 2017 answer, topic 35701, first cited here, was overtaken by CR 614.16: don't cite it. The half about Hero of Bretagard
  and Ranar stays provisional and is asked again as item 6 of user-list-dec23.md.) Kitachewsky, 2013
  (https://apps.magicjudges.org/forum/topic/2591/?page=2); Long, 2014 (https://apps.magicjudges.org/forum/topic/11458/): applying a
  replacement effect doesn't make it the cause. For counting costs: Firesong and Sunspeaker's 2018 ruling, "cost or effect".
- **31 (switch, medium).** "Daxos celestial dawn" thread: Dawn's "only" is a restriction and beats the permission (search):
  https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/528733-daxos-celestial-dawn
- **74 (against the brief's lean: switch, medium-low).** Until Feb 2021 the rule covered any copy effect that "modifies the final value";
  Wizards' note of Feb 2, 2021 exempts types only, "without changing their underlying meaning"
  (https://magic.wizards.com/en/news/announcements/comprehensive-rules-changes-2021-02-02).
- **41 (slight lean switch, low).** Nothing on point; Conspicuous Snoop's official ruling (2020-06-23) is on the same wording.

Rows 63, 64, 75, 85, 99 (researched by an agent; not yet put to the user):

- **85 (keep, now high).** Exact question answered: "Both Balthier and Fran can block. Since Balthier and Fran are on a team, they
  block as a team. ... or a battle that either one of them is defending." Cranial Insertion, May 1, 2023, Nathan Long (L2, NetRep)
  (https://www.cranial-insertion.com/article/3996). Same in Name the Rule, Nov 11, 2026 (https://blogs.magicjudges.org/nametherule/uub-hob/).
  805.10d and 310.9c read the same then as now.
- **64 (against the brief's lean: don't switch to plain timestamp order; keep, low).** Outside the Asylum: Wizards has never ruled on a loop
  with an outside dependency; its author's procedure ignores only the loop's own dependencies, so the outside one still counts, which
  gives Blood Moon, Omen, Life and Limb (the engine's older behavior) (search): https://outsidetheasylum.blog/dependency/ (question 13).
  The judge forum confirms the plain loop (Life and Limb and Blood Moon with a Saproling: timestamp order) but doesn't cover an outside
  dependency: Nathan Long, Wizards.com Boards NetRep, July 30, 2014 (https://apps.magicjudges.org/forum/topic/11405/).
- **63 (slight lean switch, low).** Name the Rule, Sept 5, 2025: the order between such an effect and other permanents' effects "is still
  unclear" (https://blogs.magicjudges.org/nametherule/eoe-uub/); Wizards' bulletin of Aug 21, 2025 says of 611.2e "no risk of
  abilities sneaking in" (https://magic.wizards.com/en/news/announcements/edge-of-eternities-update-bulletin). Goes with row 1.
- **75 (keep, low) and 99 (switch, low).** Nothing on point.

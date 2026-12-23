# Dice, coins, Attractions and the draft

Judgment calls about rolling dice and flipping coins (CR 705, 706), rolling to visit
Attractions (CR 701.52, 718) and abilities that function during a draft (CR 905.2).
Format and kinds: `docs/agents/items/interpretation-register.md`; index:
`docs/INTERPRETATIONS.md`.

## dice-highest-result-ties: An opponent tied for the highest result "had the highest result"
- Kind: interpretation
- Status: decided
- Rules: 706.2 "After the roll, the number indicated on the top face of the die before any modifiers is the natural result. ... After considering all applicable modifiers, the final number is the result of the die roll." / Chaos Dragon ruling: "You roll a d20 as well as your opponents. If you had a higher result than all of your opponents, Chaos Dragon won't have any restrictions on who it may attack."
- Question: "Each player rolls a d20. If one or more opponents had the highest result, ~ can't attack those players ..." (Chaos Dragon): when several players tie for the greatest result, which of them "had the highest result" — and does a tie with you count?
- Decision: Decided by the worker of item cards5-game-rules-dice (Oct 29), accepted by its review; checked by decision-audit-1 (Nov 20). Every player whose result no other player's result exceeds had the highest result. An opponent tied with you (or with another opponent) had it, so the creature can't attack that opponent or planeswalkers they control this combat.
- Alternatives: Only a unique greatest result is "the highest result": a tie would leave no restriction, contradicting the ruling, which frees the creature only if your result was higher than all of your opponents'.
- Why: The ruling: only a result higher than every opponent's lifts the restriction. Wheel of Misfortune's ruling (2020-11-10) treats several players tied at the highest number the same way.
- Affects: Chaos Dragon.
- Code: `crates/mtg-engine/src/dice.rs` (`HAD_HIGHEST`); `crates/mtg-engine/src/oracle/patterns/dice_coins_5.rs` (`opponents_had_highest`).
- Tests: `tests/cards/c5_dice.rs` (`chaos_dragon_tie_with_you_still_counts_as_that_opponent_having_the_highest_result`).

## next-roll-extra-die-same-roll: Several "the next time ... would roll" extra-die effects all apply to that one roll
- Kind: interpretation
- Status: decided
- Rules: 614.1a "Effects that use the word “instead” are replacement effects. ..." / 616.1 "If two or more replacement and/or prevention effects are attempting to modify the way an event affects an object or player, the affected object’s controller (or its owner if it has no controller) or the affected player chooses one to apply ..." / 706.6 "If a player is instructed to ignore a roll, that roll is considered to have never happened. ..." / Bamboozling Beeble ruling: "You choose which roll to ignore after seeing all the results."
- Question: Two Bamboozling Beeble effects wait for the same player's next roll ("The next time target player would roll one or more dice this turn, instead they roll that many dice plus one and you choose one of those rolls to ignore"). Does the next roll use up both, and in what order are the rolls ignored? And with a static "instead roll that many dice plus one and ignore the lowest roll" (an extra die the roller ignores)?
- Decision: Decided by the user, Nov 4. Each such effect applies once to the player's next roll instruction (or planar die roll) this turn, so all pending ones are used up by it: the player rolls one more die for each. The static extra-die effects' lowest rolls are ignored first; then each Beeble effect's controller, in the order the effects were created, chooses one of the remaining rolls to ignore, seeing all the results.
- Alternatives: Applying the effects one at a time in an order the rolling player chooses (CR 616.1) would let them choose which player ignores first; the dice rolled are the same, only who sees which rolls first differs. Ignoring the Beeble rolls first would let the static's "lowest roll" see fewer dice.
- Why: Each effect replaces the same event ("the next time ... would roll"); the order matters only for who picks among which dice, and the rolling player rarely benefits from the choice. No ruling covers stacked effects of this kind (checked Dec 23); the nearest, on the same "The next time ..." template, is Mystic Reflection's (2021-02-05): "If more than one Mystic Reflection applies to the same permanent entering the battlefield, the controller of that permanent chooses the order of those copy effects." It supports using all of them up on one event, and, for the order, the alternative above (the affected player chooses); no difference in outcome was found.
- Affects: Bamboozling Beeble (with itself, Pixie Guide-style extra dice).
- Code: `crates/mtg-engine/src/dice.rs` (`NEXT_ROLL_EXTRA`, `take_next_roll_extras`, `roll_dice`, `roll_planar_natural`).
- Tests: `tests/cards/c5_dice.rs` (`two_bamboozling_beebles_both_apply_to_the_next_roll`).

## canal-dredger-default-recipient: Without a choice, a booster pack's last card goes to the next Canal Dredger drafter in the passing direction
- Kind: policy
- Status: decided
- Rules: 905.2a "During a draft, there is no active player or system of priority. If multiple players wish to take an action at the same time during the draft and can’t agree on an order, those actions are taken in a random order." / Canal Dredger ruling: "If multiple players have drafted a card named Canal Dredger, each player chooses which of those players to pass the last card to."
- Question: Each player chooses which Canal Dredger drafter gets the last card of a booster pack they pass. What happens when the player makes no choice (`Draft::choose_last_card_recipient`)?
- Decision: Decided by the worker of item cards5-game-rules-dice (Oct 29), accepted by its review; checked by decision-audit-1 (Nov 20). The card goes to the first player who drafted a card named Canal Dredger, counting from the passing player in the round's passing direction; a player who drafted one passes it to themselves (the card's ruling).
- Alternatives: A random drafter, or the passing player's usual neighbor if they drafted one: both are allowed choices; the nearest drafter in the direction the packs go is the closest to an ordinary pass.
- Why: A deterministic default is needed for drafts run without the choice.
- Affects: Canal Dredger.
- Code: `crates/mtg-engine/src/draft.rs` (`Draft::last_card_recipient`).
- Tests: `tests/cards/c5_game_start_draft.rs` (`canal_dredger_default_recipient_is_the_next_drafter_in_the_passing_direction`).

## die-result-exchange-after-modifiers: Vedalken Squirrel-Whacker's exchange happens after the roll's modifiers, and the exchanged number is the roll's result
- Kind: interpretation
- Status: decided
- Rules: Vedalken Squirrel-Whacker: "If you would roll one or more six-sided dice, instead roll them and you may exchange one result with this creature's base power or base toughness." / 706.2 "After the roll, the number indicated on the top face of the die before any modifiers is the natural result. ... After considering all applicable modifiers, the final number is the result of the die roll." / 613.4b "Layer 7b: Effects that set power and/or toughness to a specific number or value are applied. Effects that refer to the base power and/or toughness of a creature apply in this layer." / rulings: "After rolling one or more six-sided dice and seeing the results, you decide whether you want to make the exchange." and "Anything that references the \"result\" of a die roll is looking for the result after these modifications."
- Question: When is the exchange made relative to optional modifiers (rerolls, +1), what does the die's result become for the roll's triggers and for "the result", and how long does the new base power or toughness last?
- Decision: Decided by the user, Nov 4. Once the modifiers have applied (the results are final), before the results are used and before the roll triggers anything: the die's result becomes the creature's old base value (its natural result is unchanged, so "a natural 6" triggers still see the top face), and the creature's base power or toughness is set to the old result by a layer-7b effect with a new timestamp that lasts as long as the permanent stays on the battlefield (later setting effects such as Square Up's apply over it; modifying effects and counters still apply to it). Each Squirrel-Whacker its controller controls offers one exchange, one after another.
- Alternatives: Exchanging before modifiers would let a modifier change the exchanged number, against "seeing the results"; treating the exchange as changing the result only for the replacement's own purposes would leave roll triggers seeing the original number, but the exchanged number is what the roll's result is.
- Why: The rulings put the decision after the results are seen, and a result "after these modifications" is the final one (the exchange is part of the replacement of the roll itself, so it could also have been put before the 706.2 modifiers, but the Unfinity Release Notes, https://magic.wizards.com/en/news/feature/unfinity-release-notes-2022-10-07, say: "Anything that references the “result” of a die roll is looking for the result after these modifications."); the base value is a 7b characteristic (CR 208.4b).
- Affects: Vedalken Squirrel-Whacker.
- Code: `crates/mtg-engine/src/dice_exchange.rs` (`DiceStatic::ExchangeWithBasePT`); `crates/mtg-engine/src/dice.rs` (`roll_dice`).
- Tests: `tests/cards/m_vedalken_squirrel_whacker.rs` (`modifiers_apply_first_and_results_can_be_impossible_numbers`, `the_new_base_power_is_a_base_value_modifications_still_apply`).

## linked-this-way-includes-copies: A card revealed by a copy of Priority Boarding's first ability is revealed "this way"
- Kind: interpretation
- Status: decided
- Rules: 607.1 "... the second refers only to actions that were taken or objects or players that were affected by the first, and not by any other ability." / 607.3 "If, within a pair of linked abilities, one ability refers to a single object as “the exiled card,” ... and the other ability has exiled multiple cards (usually because it was copied), the ability refers to each of the exiled cards. ..." / 707.10b "A copy of an ability has the same source as the original ability. ..." / Strionic Resonator's ruling (2018-03-16): "If a triggered ability is linked to a second ability, copies of that triggered ability are also linked to that second ability. If the second ability refers to "the exiled card," it refers to all cards exiled by the triggered ability and the copy. For example, if Fiend Hunter's enters-the-battlefield ability is copied and two creatures are exiled, they both return when Fiend Hunter leaves the battlefield." / the same in general form ("If an ability is linked to a second ability, copies of that ability are also linked to that second ability. ..."; "copies of that first ability" on Lithoform Engine, Adric and Gogo): Tawnos, Urza's Apprentice (2018-07-13), Lithoform Engine (2020-09-25), The Peregrine Dynamo and Verrak, Warped Sengir (2022-09-09), Abstruse Archaic (2023-07-28), Virtue of Knowledge (2023-09-01), Adric, Mathematical Genius (2023-10-13), Ertha Jo, Frontier Mentor (2024-04-12), Gogo, Master of Mimicry (2025-06-06), Peter Parker's Camera (2025-09-19), Kirol, Attentive First-Year (2025-11-17)
- Question: "Whenever you reveal a card with mana value less than the result this way, ..." (Priority Boarding) is linked to "Whenever you roll a die, you may reveal the top card of your library." Does a reveal made by a copy of the first ability (Strionic Resonator) count as "this way", and what is "the result" then?
- Decision: Decided by the ruling (Strionic Resonator, 2018-03-16: "copies of that triggered ability are also linked to that second ability"), for the reveal; "the result" follows from what a copy is. Yes. The linked trigger (`kw/revealed_this_way.rs`) triggers on a card its controller reveals while an ability with the same source and the same link resolves — the first ability or a copy of it — as long as the permanent has the linked triggered ability as the card is revealed. "The result" is the roll the revealing ability (or the copied original) triggered on.
- Alternatives: Only the original ability's reveal counts: 607.1's "the first" read as excluding copies.
- Why: 607.3 treats what a copy of a linked ability does as done by that ability ("usually because it was copied"), and a copy has the same source (707.10b); a copy copies the original's trigger event too, so it has the same result. The Strionic Resonator ruling and its general form on 11 more cards (found by the audit decision-audit-1, Nov 20; quoted by small-fixes-3) say the copy is linked; Priority Boarding's first ability is a triggered ability.
- Affects: Priority Boarding.
- Code: `crates/mtg-engine/src/kw/revealed_this_way.rs`; `crates/mtg-engine/src/oracle/patterns/attractions_5.rs` (`reveal_then_whenever_you_reveal`).
- Tests: `tests/cards/c5_attractions.rs` (`priority_boarding_triggers_for_a_reveal_by_a_copy_of_its_first_ability`).

# deep-review-dec30: items 129 to 149, Q and three questions without an entry

Research and checks: docs/agents/reports/deep-review-dec30/ (follow skep-*, then inv-*). Rules and abbreviations: deep-review-dec24.md, -dec25.md, -dec25-2.md. "Settled from outside sources" is never "decided by the user". Every entry named gets the evidence in its Why, with links and dates;
MTGO's correction and other evidence an entry already has stays. Do the part "For the user" only once an answer stands there.

## Settled, and an engine change
- **144, Conjurer's Ban and Null Chamber**: a copy with the chosen name can't be cast. The ban's ruling of 2006-02-01 is outdated by the functional change of the Amonkhet Update Bulletin (2017-04-28). Exempt it with the change named and dated, an entry in docs/RULING_DISCREPANCIES.md, tests on both cards (skep-A, A5).

## Settled or likely, as the engine has them (say which in the entry; the likely ones stay provisional)
- 129, first part (settled: 6 counters). 131 (94% for two activations, 87% with Muldrotha). 133 (Zombie Boa settled; linked choices 88%, emblems 90%). 135 (settled). 137 (one search settled; controller as destroyed 97%). 138 (order settled, choosing as you go 90%). 139 (settled). 140 (95%). 141 (settled). 142 (choice settled, stays 90%).
  143 (90%). 145 (90%). 146 (wording settled; Vigor 92%; redirected damage 92%; the mixture of the two kinds open, 75% for ours). 147 (85%). 148 (80%, 90%). 149 (96%). Q (settled; tests for a total cost of {0} and an alternative cost without mana, skep-A, A6).
- 130, a chosen name: each of the names (80%), one draw for a resolved chapter III (85%). Second test: Petrified Hamlet with Strionic Resonator (skep-A, A2).

## See what the engine does first; if it differs from the reading recommended, change it, and register it either way (provisional unless settled)
- **150 Breath of Fury** when the sacrifice can't be done (skep-C, C6): "if you do" doesn't hold (settled); the Aura stays where it is (70%).
- **151 "Only once each turn"**, the ability lost and had again in the same turn (skep-C, C7): (a) a printed ability that comes back: not again (settled); (b) copied or granted anew, or a new object: again (settled); (c) the same static ability of the same source grants it again: Koh not again (settled), others not again (78%); (d) Volrath's
  Shapeshifter with the same card on top again: open, not again 55%.
- **152 Life paid twice in one cost under Ashiok** (skep-D, P6, P7): several Phyrexian symbols of one mana cost are one payment (80%); a symbol and an additional cost of life are two, in the order the player chooses (70%; Dunks, 2026-01-22). Compare `liesa`'s entry in stack-casting-costs.md (decided by the user: one payment).
- **153 Shai-Hulud with nothing destroyed** (skep-B, B5): no search, but a shuffle (55%).
- K'rrik's life is paid after the total is fixed: Hex Parasite with X = 2 and Training Grounds can cost 2 life alone; Dismember under Trinisphere {1} and 4 life (skep-D).
- Twilight Diviner with the creature gone (skep-B, B4): with Calamity's answer.

## For the user (asked Dec 31)
- **132 `a-color-no-permanent-has-isnt-the-most-common`**: Ruham Djinn with Thran Lens. The evidence leans 60% to 3/3; the engine has 5/5, following the user's answer on No Witnesses (`controls-the-most-with-none`). Recommended: keep, unresolvable, so that the two agree.
- **136 `creature-that-saddled-it-is-chosen-on-the-battlefield`**: Calamity. Recommended: change, about 60% (the skeptic's 70% didn't have Magic Online's correction of May 8, 2024, which speaks against it).
- **129, second part**: two players' counters at once with Innkeeper's Talent and Doubling Season. Recommended: change, only that player's (85%).
- **130, chosen players and creatures**: each of them, as with names. Recommended: change (80%).
- **134 `spliced-card-stays-revealed-until-the-spell-leaves-the-stack`**: only as the spell is cast (75%); only what players are shown. Not asked yet.

Done, Dec 31 (part 1: the first two sections, and evidence only for 129's second part, 130's players and creatures, 132, 134 and 136). 144 changed; 135, 139 and 141 decided from outside sources, 129, 133, 137, 138, 142 and 146 half by half in their entries, the rest still provisional.
146 needed an engine change: a replacement effect used before a redirection (Phytohydra's before Pariah's) isn't used again on what it brings (614.5; one opportunity for each player who chooses, so Crumbling Sanctuary's can still be used by the other). Its review found another: a redirection of several recipients' damage (Palisade Giant's) put after another one
was applied to it in two lots, so that a third could get one part of one source's damage. The clean-room reference doesn't have 614.5's part yet (replace-ref-614-16.md). 129's second part: the engine already has the reading recommended (only that player's), since Dec 25; nothing to change if the user agrees.

Done, Jan 2, 2027 (part 2: 150-153, K'rrik, Twilight Diviner; reviewed). New entries: `mandatory-action-with-a-first-half-that-cant-be-done` (150), `once-each-turn-the-same-ability-again` (settled from outside sources), `once-each-turn-the-same-static-ability-grants-again` and `ability-with-changed-text-is-the-same-ability` (151), `phyrexian-symbols-of-a-cost-one-life-payment` and `life-payments-of-a-cost-in-the-order-chosen` (152). Other items had answered 153 and 151 (d) meanwhile, the same way: their entries `for-each-player-who-lost-something-one-search` and `full-text-of-another-card-gives-new-abilities` have this item's evidence too. Engine changed for 150, 151 (Lazav copying Dionus twice, changed texts) and 152 (which payment of life is made first is asked). Twilight Diviner does what Calamity does (noted in 136's entry).
The review: everything kept for an ability goes by the ability of `ability_origin.rs` (uses, chosen modes, power-up, state triggers, what a static ability lets a player do once each turn), and abilities had from another card's text, by an exchange of text boxes or as a copy go by their own links, their restrictions and cost changes included (`linked_statics.rs`). The order of life payments is also asked where another effect makes it matter (Enduring Angel, Bloodletter of Aclazotz), and life announced for one symbol counts with the rest in what can be cast or targeted. A symbol left to the automatic payment beside one announced as life is paid as `automatic-mana-payment` (decided by the user) says: the cheapest way first, and the player is asked where each costs more than permanents tapped (`mana_abilities/life_for_symbols.rs`). Wizards' answers on these questions are in the entries and in `docs/wizards-answers/index.tsv`. Left: `engine-gaps.md`, "Left by the review of deep-review-dec30, part 2"; costs with more than six payments of life (in the entry on their order).

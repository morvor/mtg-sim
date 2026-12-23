# Register entries already decided, checked against outside sources (decided_1.md, 33 entries)

Researched Dec 23, 2026. Every quote below was read on the page named (rules and rulings in the repo's data), unless marked (search). What the engine does was read from its code and tests; nothing was built or run.

| Verdict | Count | Entries |
|---|---|---|
| SETTLED-KEEP | 22 | 1, 4, 6, 8, 9, 10, 11, 12, 14, 15, 16, 17, 20, 22, 24, 27, 28-33 |
| LEAN-KEEP | 6 | 7, 13, 19, 23, 25, 26 |
| LEAN-SWITCH | 5 | 2, 3, 5, 18 (part), 21 (part) |
| SETTLED-SWITCH, OPEN | 0 | |

Against something the user decided: **3** (strong), **5** (medium), **4** (weak, one corner), **11** (very weak, one corner).

Sources used often:
- **CI** = Cranial Insertion, weekly judge column, https://www.cranial-insertion.com/article/NUMBER. All 1,510 article pages I could fetch were searched as text.
- **NG** = rec.games.trading-cards.magic.rules, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/THREAD. David DeLaney was the official Usenet network representative for Wizards of the Coast there; Zoe Stephenson signed as its NetRep from 2006.
- **Forum** = https://apps.magicjudges.org/forum/topic/NUMBER/. Daniel Kitachewsky and Nathan Long answered there as Rules NetReps.
- **Sable** = Charlotte Sable, L3 judge, https://magicjudge.tumblr.com (search pages).
- **King** = Isaac King, https://outsidetheasylum.blog/declaring-attackers. Unofficial, undated.
- **CR archive** = https://github.com/pit142857/mtg-cr, Comprehensive Rules texts 1999 to Apr 2026.

Not used: themagictome.com says it gives no permission for any AI product to use its pages. I had fetched one page (Guardian Beast) before I saw that; nothing here comes from it.

---

## The five that lean towards a change

### 2. commander-identity-protection-player (Commander's Plate)
- **Question:** I attach my Commander's Plate ("Equipped creature ... has protection from each color that's not in your commander's color identity") to an opponent's creature. Is "your commander" mine or theirs?
- **Engine:** the creature's controller's commander. Decided "by the ruling" on Armory Automaton, not by the user.
- **Evidence for the Plate's controller (a switch):**
  - CR 702.16i: "Protection from each [set]" is shorthand for separate protection abilities. CR 702.1b: "An effect that grants an object a keyword ability may define a variable in that ability based on characteristics of that object or other information about the game state." So the set is worked out in the Plate's own static ability, where "your" is the Plate's controller (109.5).
  - Commander's Plate ruling, 2020-11-10: "If you have no commander, Commander's Plate **grants no protection abilities**." That is the Plate deciding what it grants.
  - Cliffside Rescuer ruling, 2019-08-23, same unquoted form ("gains protection from each of your opponents"): "If an opponent somehow gains control of that permanent later in the turn, it still has protection from your opponents, including its new controller." So "your" stays with whoever granted it.
  - Pledge of Loyalty has the same template ("protection from each color among permanents you control"). DeLaney, Sept 24, 2000, NG o8WnO2fHmWM: "This ability continually tracks all the permanents you control, and grants the appropriate protection-from abilities to enchanted creature."
  - **The engine already uses the Aura's controller for Pledge of Loyalty**, so it reads the same wording two ways.
  - Forge (`hostCard.getController()`) and XMage (`source.getControllerId()`) both use the Plate's controller.
- **Evidence for the engine:** Armory Automaton, 2016-11-08: "if the Equipment says that the equipped creature has an ability, the word "you" in that ability refers to you, the controller of the creature." The 2008 rulings like it belong to a cycle whose granted abilities that say "you" are in quotation marks (Diviner's Wand); the Plate grants a keyword.
- **Searched, nothing on the exact case:** CI, forum, Sable, web.
- **Verdict: LEAN-SWITCH, medium.** The set of colors is defined by the Plate's effect, not by the text of the ability it grants. Does not contradict the user.

### 3. conditional-pt-setting-not-cda (Angry Mob, Gaea's Liege) - CONTRADICTS-USER, strong
- **Question:** Angry Mob: "During your turn, [its] power and toughness are each equal to 2 plus the number of Swamps your opponents control. During turns other than yours, [they] are each 2." Is that one characteristic-defining ability (layer 7a, every zone), or two conditional effects (layer 7b, battlefield only)?
- **Engine and user (Nov 4):** two conditional effects, because 604.3a(5) excludes abilities that set the values "only if certain conditions are met".
- **Evidence for a switch:**
  - Two NetReps answered on Angry Mob by name, May 8, 2007, NG 9JtuiK2OtnQ. Stephenson quoted that same exclusion in the thread, then gave Angry Mob its value in every zone: "If it's neither in play nor on the stack: if it's its owner's turn, */* where * is 2 + number of swamps controlled by that player's opponents, otherwise 2/2." DeLaney, separately, put Angry Mob in his group "Has a CDA, which thus doesn't care whether the creature card is in play or not".
  - The CR itself used to call this kind of ability characteristic-defining. From May 2007 to Jan 2018 a Two-Headed Giant rule said which player a "characteristic-defining ability that refers to the "defending player"" means (CR archive; the Feb 2007 version used the older term "characteristic-setting"). Gaea's Liege is the only card whose power and toughness refer to the defending player, and Stephenson's summary of Mar 2, 2007 (NG cgvZQ0UvOPw) says "Rules for Gaea's Liege in two-headed giant games were added." The exclusion was in the CR the whole time. The rule went in Apr 2018, when "defending player" got a general rule.
  - CR 113.2c: each paragraph is one ability. The two sentences are one paragraph, so it is one ability that always sets the values.
  - Forge marks both cards as characteristic-defining. XMage runs Gaea's Liege in all zones but Angry Mob only on the battlefield.
- **Evidence for the decision:** the literal words of 604.3a(5), read sentence by sentence. The MTG Wiki says such an ability can't be conditional (search). No Gatherer ruling exists either way.
- **Does it still hold?** The exclusion reads the same today as in 2007, and both cards still have the paired wording.
- **Verdict: LEAN-SWITCH, strong.** The people who answered for the rules said the opposite, about this card, with the exclusion in front of them.
- **What would change:** both cards apply in layer 7a and have their numbers in every zone (hand, library, graveyard), using the owner's turn there.

### 5. full-text-undefined-mana-cost (Volrath's Shapeshifter) - CONTRADICTS-USER, medium
- **Question:** Volrath's Shapeshifter ({1}{U}{U}) has the full text of the top creature card of your graveyard. That card is Dryad Arbor, which has no mana cost. What are the Shapeshifter's mana cost and color?
- **Engine and user (Nov 5):** it keeps {1}{U}{U} and is blue and green, because of the Gatherer ruling dated 2004-10-04: "If the top card in the graveyard has any other undefined characteristics, then those characteristics are not acquired and the shapeshifter uses the characteristic from its own card."
- **New: where that ruling comes from.** It dates from 1998 and was about */* power and toughness:
  - Paul Barclay, network representative for the mtg-l list, Feb 27, 1998 (D'Angelo's summary, NG pPTDtxbrJtQ): "If the top card in the graveyard has any undefined characteristics, then those characteristics are not copied. **For example, Primal Clay does not have a power/toughness.**"
  - Beth Moursund, Magic Rules Manager, Mar 31, 1998 (NG 2JMGrMoj8EM), in the errata that put the clause on the card ("Any undefined characteristics are not copied."), with this example: "the Shapeshifter will become a 0/1 Minion of the Wastes, since the copied card has undefined power and toughness while it is not in play."
  - July 20, 1998 (NG JzzIUtm1UKY): asterisks get their own ruling (DeLaney, July 17), and Barclay's becomes "any **other** undefined characteristics ... uses the characteristic from its own card", which is today's Gatherer text almost word for word. So Gatherer kept the leftover half of a ruling about power and toughness; nothing says what else "other" was meant to cover.
  - No tournament-legal creature card lacked a mana cost until Dryad Arbor (Future Sight, May 4, 2007), so the ruling can't have been written with one in mind.
  - Aug 28, 2003 (NG Rnwe0C10uws): "Volrath's Shapeshifter has been changed from a copy effect to a characteristic-setting effect." The clause left the card's text.
- **Today's text:** 612.6 replaces the text that represents the mana cost. 202.1b treats no mana cost as a normal state ("Some objects have no mana cost"), and Dryad Arbor's own ruling (2021-03-19) says "it has no mana cost". The card's reminder text: "This creature has that card's name, mana cost, color, ..."
- **Evidence for the decision:** the ruling is still on Gatherer, and its words can be stretched to a missing mana cost.
- **Searched, nothing on the exact case:** CI (21 mentions of the card), forum, Sable, NG, web.
- **Verdict: LEAN-SWITCH, medium** (the earlier research had a slight lean this way; the origin of the ruling is new). With Dryad Arbor on top: no mana cost, mana value 0, green only. This is option (C) in the entry and what the project's own layer reference does.

### 18. requirements-of-creatures-unable-to-attack (War's Toll, Viashino Bey, Ekundu Cyclops) - keep the decision, widen it
- **Question:** War's Toll: "If a creature an opponent controls attacks, all creatures that opponent controls attack if able." Does a creature that can't attack hold the others back?
- **Engine (a worker's decision, Nov 19):** no, if it can't attack at all (tapped, summoning sick). But a creature kept home by an unpaid tax or by a limit on attackers still counts, because the engine counts such a requirement as obeyed when nobody attacks.
- **The decision itself is right.** Callum Milne, CI 2723, July 16, 2018: "This basically means that War's Toll ignores any creature that can't attack for any reason."
- **What the evidence goes against is how narrow it is:**
  - *War's Toll with Ghostly Prison.* Milne, CI 2723: "only things your opponent decides to pay the Prison tax for will be able to attack and nothing's forcing them to pay for creatures they don't want to attack." King, question 7 (three creatures, War's Toll, Propaganda): "You can attack with any number of Glory Seekers, paying the necessary amount of mana to Propaganda." By my reading of the code, the engine allows only all or none.
  - *War's Toll with Silent Arbiter.* CI 348 (the column's quiz), Sept 5, 2011: "You meet the same number of requirements whether you attack with one guy or none, so either is okay." By my reading, the engine makes every attack illegal.
  - *Dueling Grounds, Viashino Bey, and a creature that must attack.* CI 58, Feb 20, 2006 (older rules, same result): "our only option is to attack with the Bey". By my reading, the engine refuses exactly that attack and accepts staying home.
  - Sable, May 17, 2017: "The requirement only exists if Viashino Bey is chosen as an attacker."
  - The project's own combat reference (`crates/mtg-combat-ref`, reading 24, tests `wars_toll` and `conditional_requirement_that_cant_be_met`) agrees with the judges and not with the engine.
- **Against:** King: "I have been unable to find a single official ruling that even touches on how these are supposed to work".
- **Verdict: LEAN-SWITCH for that part, strong for the tax, medium for the attacker limit.** Such a requirement should count as disobeyed only if its condition holds, the creature stays home, and it could have joined the attack without breaking a restriction or paying an unpaid cost. Worked by hand, that rule (the reference's) gives every published answer above. So does King's own method. By my working, the two differ on some rarer boards: with Silent Arbiter, Ekundu Cyclops and a Bear, King's method wouldn't let the Bear take the one attack, and the reference would. Not a user decision.

### 21. could-attack-is-an-attack-option-as-attackers-are-declared (Season of the Witch) - timing right, limits doubtful
- **Question:** Season of the Witch destroys untapped creatures that didn't attack, "except for creatures that couldn't attack". Which could?
- **Engine (a worker's decision, Dec 3):** judged as attackers are declared, each creature on its own. So under Silent Arbiter ("No more than one creature can attack each combat") every creature "could" attack, and a lone Mogg Flunkies ("can't attack or block alone") "could" too.
- **Timing: settled.** The card's own rulings, and DeLaney, Aug 23-24, 2004, NG q0nYyhMhsvk: "Anything that was unable to be chosen as an attacker -at the time attackers were declared-."
- **Judging each creature alone: doubtful.**
  - Same thread, DeLaney: "If Silent Arbiter is in play, all creatures active player controls except the one that -does- attack couldn't attack, so are unaffected later on." If none attacked, all of them could have. And: "Something that says "~ can't attack alone" is unable to attack with Silent Arbiter in play".
  - Sable, Mar 2, 2023: "there's no definition in the rules of what "could(n't) attack" means"; there are valid arguments for both, and Sable would spare the creatures if one attacked.
  - For the engine: Jeff Dunn, Draftsim, Oct 31, 2025, https://draftsim.com/strange-mtg-rules-interactions/: "all but one of my creatures will get destroyed". No rules standing.
- **Verdict: LEAN-SWITCH for that part, medium.** The only official representative I found answering this exact pair spared the creatures. The lone Mogg Flunkies looks like a plain bug: the card's ruling says "A creature won't be destroyed if it was unable to attack that turn". Not a user decision (the user's Dec 23 decision on attack costs is separate and unaffected).

---

## Leaning towards what the engine does

### 7. room-door-unlock-timestamp (Rooms; user, Nov 5)
- **Question:** a Room enters, then Null Profusion, then I unlock Steaming Sauna. Does the Sauna's effect date from the unlocking? Engine and user: yes, following two rulings against the letter of 613.7a.
- **New evidence for it:** Duskmourn release notes (https://magic.wizards.com/en/news/feature/duskmourn-house-of-horror-release-notes) say of Winter, Misanthropic Guide, a permanent with a conditional static ability, that an opponent "would have no maximum hand size no matter when you started having delirium". The same document uses the unlock time for Rooms and the permanent's own time for Winter, so the Room rulings look deliberate. CI 4416 (Carsten Haese, June 30, 2025) also keeps the old timestamp for an ordinary conditional ability.
- **Searched, nothing against:** CI 4292 (a Room Q&A, now read), forum, Sable, Stack Exchange, Name the Rule; I found no rules bulletin for the set.
- **Verdict: LEAN-KEEP, medium to high.** What is left against it is 613.7a read literally, which still has no Room exception.

### 13. that-excess-damage-this-turn (Overclocked Electromancer; user, Nov 4)
- **Question:** is X the excess damage of this hit, or all the excess damage that creature was dealt this turn? Engine and user: the whole turn.
- **Evidence:** the Modern Horizons 3 release notes have only the general excess damage ruling; nothing in CI, forum or web. Forge (`ExcessDamageReceivedThisTurn`) and XMage (adds up the turn) agree with the engine.
- **Verdict: LEAN-KEEP, medium.** "That excess damage" refers back to "was dealt excess damage this turn".

### 19. each-attack-tax-is-its-own-cost (Sphere of Safety with Ghostly Prison; user, Nov 20)
- **Question:** may Rosheen Meanderer's mana ("only on costs that contain {X}") pay Ghostly Prison's {2} when Sphere of Safety's {X} is owed too? Engine and user: no.
- **Evidence:** no direct source in CI, forum or Sable. For it: 508.1j "they pay all costs in any order", against 601.2h for spells, "The player pays the total cost"; and the Norn's Annex rulings. Against it: for one spell the whole total counts as one cost with {X} (Rosheen's ruling; CI 485).
- **Verdict: LEAN-KEEP, medium to high.** The attack rules speak of several costs where the casting rules speak of one.

### 23. copy-values-fixed-when-determined (Clone copying Ixidron; user, Oct 28)
- **Question:** the copied "as this enters" ability turns the original Ixidron face down. Is the Clone still an Ixidron? Engine and user: yes.
- **Evidence:** Kitachewsky and James Do Hung Lee, "Enter the Arena", Dec 31, 2013, https://blogs.magicjudges.org/articles/2013/12/31/enter-the-arena/: "you make choices based on the game state before the zone change", then carry the actions out. CI 213 (Brian Paskoff, Jan 26, 2009) lets a Minion Reflector copy devour the very creature it copies.
- **Verdict: LEAN-KEEP, high.** Nothing found against it; no source names this exact pair.

### 25. copied-chapter-ability-keeps-saga (Strionic Resonator on a final chapter; user, Nov 12)
- **Question:** the original chapter ability is countered and only the copy is left on the stack. Does the Saga stay? Engine and user: yes.
- **Evidence:** no answer in CI, forum, Sable or web. 704.5s says "has triggered but not yet left the stack", and a copy never triggered. But 707.10 says outright that copies of spells aren't cast and copies of activated abilities aren't activated, and says nothing like it for triggered ones. Forge and XMage keep the Saga for any chapter ability it is the source of.
- **Verdict: LEAN-KEEP, medium.** The purpose of the rule and the copy's source favor it; its wording can be read either way.

### 26. copy-for-each-one-copy-event (Twinning Staff with Feather or Zevlor; user, Nov 19)
- **Question:** "for each of those creatures, copy that spell": does Twinning Staff add one copy in all, or one per creature? Engine and user: one in all.
- **Evidence:** Sable, Apr 30, 2020, on the related Zada: "Twinning staff will give you just one extra copy of the spell." CI 3664 (Nathan Long, Nov 8, 2021), storm: one extra. Forge and XMage treat Feather and Zevlor as one copy event. One deck blog gives 6 in one place and 4 in another.
- **Verdict: LEAN-KEEP, medium to high.** Every answer with standing adds one copy per instruction; none names Feather or Zevlor.

---

## Settled for the engine

**1. changeling-cda-only.** Does a changeling ability gained later make a creature every type? Engine: no. Kitachewsky, Rules NetRep, Dec 3, 2013, Forum 7295: "If Mutavault was giving itself Changeling, it wouldn't gain any creature types, since adding an ability happens in layer 6 while changing creature types happens in layer 4". **SETTLED-KEEP.**

**4. control-gain-prohibition-before-controller** (Guardian Beast; user, Nov 4). An artifact stolen while the Beast was tapped stays stolen when it untaps. The card's printed text on Gatherer (https://gatherer.wizards.com/AN/en-us/0/guardian-beast) says so: "If an artifact is enchanted or stolen while Guardian Beast is tapped, it remains so when Guardian Beast becomes untapped." **SETTLED-KEEP.**
- **CONTRADICTS-USER, weak, one corner:** the decision doesn't say what happens to an effect the Beast stopped. In the engine it takes hold once the Beast is tapped or gone. CI 2927 (Carsten Haese, Feb 11, 2019), Master Thief against an untapped Beast: "the impossible action is simply ignored ... you won't gain control of Sol Ring retroactively after Guardian Beast's effect goes away." See bug A.

**6. name-setting-in-layer-3** (Witness Protection; user, Nov 4). CR 612.8 and 613.1c. CI 4389 (Carsten Haese, Apr 28, 2025): "In layer 3, WP changes the creature's name. In layer 4, WP changes its type." **SETTLED-KEEP.**

**8. star-without-defining-ability-is-zero** (Tarmogoyf without its ability is 0/1; user, Nov 10). Sable, May 2, 2018: "Tarmogoyf will be 0/1 ... the asterisks in its P/T box aren't referencing anything, so we use 0". **SETTLED-KEEP.**

**9. subtypes-removed-with-a-card-type-stay-removed-once-it-returns** (Swift Reconfiguration on a creature, then crewed; user, Nov 20). The exact question on Tapped Out, Apr 13, 2022 (https://tappedout.net/mtg-questions/does-swift-reconfiguration-remove-creature-subtypes/): "there is nothing in the text that will make it regain any other creature types." Same method from Nathan Long, NetRep, Aug 13, 2014, Forum 11667: "Thassa will not have the god creature type". **SETTLED-KEEP.**

**10. combat-tax-of-zero-is-a-cost** (War Tax for X=0 excuses a creature that must attack; user, Oct 21). CI 2902 (Nathan Long, Jan 14, 2019): "for any number (including zero), you're putting a tax on your attackers that you don't have to pay". King, question 13, and CI 58 say the same. **SETTLED-KEEP.**

**11. attack-requirements-once-a-cost-is-paid** (user, Nov 5). Once you pay War Tax for a creature that must attack Alice, it must attack Alice; paying one player's Propaganda binds nothing else. King: "it's legal for you to pay for Bob's and not pay for Alice's, and end up attacking Bob. But if instead a War Tax has been activated, then this isn't legal". The Furygale Flocking ruling backs the rest. **SETTLED-KEEP.**
- **CONTRADICTS-USER, very weak, one corner:** King's method would make a creature that pays Baird's tax to attack Alice's planeswalker attack Alice if it must. The official ruling ("any other player, planeswalker, or battle") backs the user.

**12. trample-reassignment-counts-only-assigned-damage** (user, Oct 28). How the engine asks again after an illegal damage assignment; no rules question for outsiders. **SETTLED-KEEP.**

**14. put-onto-battlefield-blocking-retriggers-becomes-blocked-by** (user, Nov 5). CR 509.3d. A ruling not in the entry says it outright, Flash Foliage, 2006-05-01: "Putting a blocking creature onto the battlefield will trigger "When this creature becomes blocked by a creature" abilities." The entry's history dates the split between "becomes blocked" and "becomes blocked by a creature" to 2009, but this ruling, dated 2006, already makes it (its wording may have been updated since). **SETTLED-KEEP.**

**15. qualified-landwalk-is-that-landwalk** (snow islandwalk is islandwalk; user, Nov 4). Official, "Rules Team Rulings, 9/22/95", Tom Wylie, NG 0XTFzj_H0hc: cards that look for a landwalk "apply to all versions of that landwalk"; Quagmire "will stop all forms of swampwalk from working, including snow-covered swampwalk." It reversed Wylie's June 1995 answer. **SETTLED-KEEP.**

**16. entered-blocker-never-blocked** (user, Nov 5). Ride Down has the same phrase ("were blocked by that creature this combat"). Rulings of 2014-09-20 and 2016-07-13: if the creature "entered the battlefield blocking ... the attacking creatures it was blocking won't gain trample". Worth adding to the entry. **SETTLED-KEEP.**

**17. marked-deathtouch-damage-isnt-lethal-for-trample** (user, Nov 18). The exact question, Nathan Long, Magic Rules NetRep, Jan 4, 2018, Forum 40374: "the attacking 3/3 will have to assign 1 more damage to the 0/10 creature, since the 0/10 has 1 damage marked on it, and that damage has nothing special associated with it." CI 4368 (Justin Hovdenes, Mar 10, 2025) agrees. **SETTLED-KEEP.**

**20. rule-modifying-requirement-follows-its-description** (Magnetic Web; a review's decision). CR 611.2c and the Predatory Rampage and Awe for the Guilds rulings. The newsgroup has only 1997-98 answers on older wording. **SETTLED-KEEP.**

**22. copy-exception-ability-stacks.** Progenitor Mimic's and Vesuvan Doppelganger's own rulings decide it; nothing against. **SETTLED-KEEP.**

**24. copy-target-legality-original-or-copy** (user, Nov 5). Each half is a card's own ruling. Forum 46017 (Mario Haßler, Sept 27, 2018) asks about the engine's reading and got no answer; nothing against. **SETTLED-KEEP.**

**27. copy-of-a-card-that-left-is-made-where-it-was** (God-Eternal Kefnet; user, Nov 20). Kefnet's own rulings of 2019-05-03; CI, forum and Sable have nothing against. **SETTLED-KEEP.**

**28-33. default-priority-pass, default-mulligan-keep, default-yes-no, default-first-listed-choice, default-cost-helpers, default-optional-costs-declined.** What the engine does when an agent gives no valid answer. No rules question. **SETTLED-KEEP**, all six.

---

## Suspected engine bugs (read from the code, not run)

- **A. Guardian Beast, a stopped theft wakes up later.** `control_change.rs` (`gain_control`, `apply`) creates the control effect even when the gain is prohibited; `layers.rs` (`apply_mod_to`) only holds it back while the prohibition applies. When the Beast is tapped or leaves, the thief gets the artifact. "If they do" also counts it as done. Against CI 2927.
- **B. Guardian Beast, one-sided exchange.** `control_change.rs` `exchange` never checks the prohibition, so the other player gets nothing while the Beast's controller still receives their half. CR 701.12a: "if the entire exchange can't be completed, no part of the exchange occurs."
- **C. "Attacks if another attacks" with a tax or an attacker limit** (entry 18). `AttackRequirement::AttacksIfAnyAttacks` counts as obeyed when nobody attacks, so with War's Toll plus Ghostly Prison or Silent Arbiter, legal attacks are judged illegal and the engine declares its own attack instead, here none. `combat.rs`, `obeyed` and `attack_requirements`.
- **D. Season of the Witch destroys a lone "can't attack alone" creature** (entry 21). `declare_attackers_step` fills `could_attack` from `attack_options`, which ignores "can't attack alone" and "unless N others attack".
- **E. Commander's Plate and Pledge of Loyalty read "your" differently** (entry 2): `stack.rs` `protected_from` uses the creature's controller, `oracle/keywords.rs` and `layers.rs` the Aura's.

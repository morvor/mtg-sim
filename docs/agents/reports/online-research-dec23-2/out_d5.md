# Register entries already decided, checked against outside sources (decided_5.md, 29 entries)

Researched Dec 23, 2026. All 29 are from docs/interpretations/stack-casting-costs.md; numbers follow their order in decided_5.md. Every quote was read on the page named, or in the repo's rulings data or on Gatherer for
rulings, unless marked (search). What the engine does was read from its code and tests; nothing was built or run.

| Verdict | Count | Entries |
|---|---|---|
| SETTLED-KEEP | 21 | 2, 4, 6, 7, 8, 9, 10, 12, 13, 14, 16, 17, 18, 20, 21, 22, 23, 25, 26, 28, 29 |
| LEAN-KEEP | 3 | 5, 19, 27 |
| LEAN-SWITCH | 2 | 3, 11 (encore only) |
| SETTLED-SWITCH | 3 | 1, 15 (order only), 24 |
| OPEN | 0 | |

Against something the user decided: **24** (strong), **1** (strong), **3** (medium; no printed card plays differently), **11** (medium to weak; official sources disagree), **19** (one card's own ruling, which the user knew).

Sources used often:
- **CI** = Cranial Insertion, weekly judge column, https://www.cranial-insertion.com/article/NUMBER. Authors: Callum Milne and Nathan Long (also Rules NetReps on the judge forum), Eli Shiffrin (later Wizards' rules manager), James Bennett and
  Charlotte Sable (L3), Carsten Haese (former L2), Justin Hovdenes and Tom Fowler (L2).
- **NG** = the rules newsgroup, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/THREAD. David DeLaney was its official NetRep until 2006, then Zoe Stephenson.
- **Sable** = Charlotte Sable's "Ask a Magic Judge", https://magicjudge.tumblr.com. **NtR** = the judge blog Name the Rule, Simon Matthee, https://blogs.magicjudges.org/nametherule/.

Not readable: mtgsalvation.com, mtg.fandom.com and the two GitHub issues named below; Stack Exchange turned up nothing useful.

**The repo's rulings data has a gap.** data/rulings.jsonl.gz has no ruling for any new card of Marvel Super Heroes (with its Commander decks), Reality Fracture, Mystery Booster Commander Edition or Star Trek: 0 of 1,111 cards. The Hobbit's are there (113 of 186 cards).
Rulings do exist: Gatherer has 13 for Baron Helmut Zemo, 6 for Cloak and Dagger, Entwined, and some for Captain America, First Avenger, Punishing Punch and Uldaros Theorix; Star Trek's are in its release notes. (Not checked for Mystery Booster.) So "no ruling addresses
this" can't be trusted for these sets; three entries here were affected (15, 19, 21). For about 60 older cards behind these entries, Gatherer today and the data agree.

---

## Needs a change

### 24. `hybrid-half-for-a-reduction` — SETTLED-SWITCH, CONTRADICTS-USER (strong)
- **Question.** A cost reduction meets a cost with hybrid symbols. Does the player choose the half of each symbol before the reduction applies? Example: Stormcatch Mentor ("Instant and sorcery spells you cast cost {1} less to cast") and
  Riverwheel Sweep {2/U}{2/R}{2/W}, with only Islands and Mountains.
- **Engine.** No: the reduction uses the first symbol it can, and the player is asked about the rest afterwards. The user accepted this on Nov 5 because the half reduced "is never the worse choice for what has to be paid", to be done
  properly "when such a case comes up".
- **That reason is wrong.** By the rules the player announces {U}{R}{2}, and the total is {1}{U}{R}: 3 mana. The engine turns {2/U} into {1}, which leaves {1}{2/R}{2/W}: 4 mana. Both cards are Standard-legal and in the verified tier.
- **Evidence.**
  - CI 2150 (Milne, Dec 5, 2016), Reaper King under Urza's Incubator: "if you have no black mana but all the other colors, you might decide to pay {2}{R}{W}{U}{G}, and the Incubator would then reduce that to {R}{W}{U}{G}." The engine can't cast it
    from those four lands. Same answer: CI 173 (Fowler, 2008), CI 474 (Bennett, 2012).
  - CI 4386 (Hovdenes, Apr 21, 2025): Dragonclaw Strike {2/G}{2/U}{2/R} with {2} less can be cast for any of {G}{U}{R}, {G}{U}, {G}{R}, {U}{R}, {2}{G}, {2}{U}, {2}{R}, {4}. The engine allows only the ones that don't need {G} as green.
  - Colored halves work the same way: CI 210 (2009), "You can decide to play the Runner for {1}{G} if you want, and that cost can't be reduced by Edgewalker's effect"; CI 190 (Shiffrin, 2008), CI 1196 (Haese, 2014), CI 3029 (Sable, 2019).
  - Official: the Reaper King and Spectral Procession rulings ("only if you've chosen a method of paying for it that includes generic mana"), Ragemonger, Edgewalker and Morophon; CR 601.2b, 118.13a.
- **Reason.** Every source has the player choose first, and the engine's choice can cost a mana more or make the spell uncastable.
- **Reach.** Seven verified, Standard-legal cards have three different {2/color} symbols (Dragonclaw Strike, Defibrillating Current, Kin-Tree Severance, Riverwheel Sweep, Rakshasa's Bargain, Temur Tawnyback, Gurmag Nightwatch), and any generic cost
  reducer triggers it. The colored version: Leyline of the Guildpact {G/W}{G/U}{B/G}{R/G} with Defiler of Vigor's {G} less can't be paid with W, B and R.

### 1. `cast-grant-have-after-cast` — SETTLED-SWITCH, CONTRADICTS-USER (strong)
- **Question.** "[Spells] you cast have [ability]": does a spell keep the ability after the source leaves, and does a spell already on the stack gain it when the source arrives? Example: Shadow the Hedgehog ("Each spell you cast has split second if mana from an
  artifact was spent to cast it") dies to a trigger while such a spell is on the stack.
- **Engine.** The spell keeps it, and spells already on the stack don't get it. The user kept this on Nov 5 as a simplification to revisit "when Shadow the Hedgehog becomes supported"; the entry says no supported card shows the difference and no
  ruling addresses it.
- **Both premises are out of date.** Shadow has been supported since Oct 28 (commit 031510ccf; test `shadow_gives_split_second_to_spells_cast_with_artifact_mana`; tier round-trip, so not in default games). And there are official answers:
  - Lorwyn Eclipsed Update Bulletin, Eric Levine, Jan 9, 2026, https://magic.wizards.com/en/news/announcements/lorwyn-eclipsed-update-bulletin (the page the entry couldn't read), on Zinnia's old "Creature spells you cast have offspring {2}": "Even though you
    paid the offspring cost, you don't get a 1/1 when that creature enters because the creature spell lost offspring when Zinnia left the battlefield."
  - Lake Silencio ("All spells have split second") ruling, 2023-10-13: "If a triggered ability causes the planar controller to planeswalk away from Lake Silencio, its ability no longer gives spells split second and players can respond to spells and abilities as normal."
  - CR 604.2, 611.3a-b. NtR, Feb 8, 2026, .../nametherule/multi-ability-keywords/: "As soon as the object leaves that zone, the effects generated by its static abilities cease to be and do not apply anymore to whatever they previously applied to."
- **What stays right.** An ability that works on the battlefield, such as Henzie's blitz, is kept (611.3d). NtR thinks that rule should have saved Zinnia's offspring too, against the bulletin; split second works only on the stack, so this doesn't matter for Shadow.
- **Henzie edge case** (Henzie sacrificed while the blitzed spell is being cast; the engine drops blitz). No ruling. Herigast's ruling ("losing control of Herigast won't affect it") and NtR ("any blitzed spell or permanent should continue to have blitz") lean to keeping it.
- **Reason.** The rule, the official bulletin and an official ruling all end the grant with its source. The effect is rare: it shows on one supported card.

### 15. `division-after-cost-amount` — SETTLED-SWITCH (order only; the results are the same). Not a user decision
- **Question.** Captain America, First Avenger divides damage equal to the mana value of the Equipment unattached as a cost. When is the damage divided?
- **Engine.** Right after the costs are paid; a worker's decision, listed as a deviation.
- **Evidence.** CR 601.5, added in June 2026 for this card and not cited by the entry: while dividing, the player "may consider any other choices to be made during that process, including the choice of any objects that may be used to pay costs". Marvel Super
  Heroes Update Bulletin, Jess Dunks (rules manager), June 30, 2026, https://magic.wizards.com/en/news/announcements/marvel-super-heroes-update-bulletin: "that division needs to be decided before you pay costs, you have to choose which Equipment you'll unattach before you divide the effect."
  Gatherer, June 19, 2026: "You choose the targets and how the damage will be divided as you activate Captain America's first ability. Each chosen target must receive at least 1 damage." NtR (.../uub-msh/) argues 601.5's literal words don't achieve this.
- **Reason.** Officially the Equipment is chosen, then the damage divided, then the cost paid. Nobody can act in between, so the outcomes match. At least the entry should cite 601.5 and these sources.

## Leaning to a change

### 3. `if-you-do-any-number-removed` — LEAN-SWITCH, CONTRADICTS-USER (medium; no printed card plays differently)
- **Question.** Tetravus: "you may remove any number of +1/+1 counters from this creature. If you do, create that many ... tokens." If the player chooses to remove zero, did they do it? **Engine and user (Nov 4).** No.
- **For yes.**
  - CR 107.1c: with "any number", a player "may choose any positive number or zero". CR 118.12, last sentence: "If you do" checks "whether the player chose to pay an optional cost ... regardless of what events actually occurred".
  - Official rulings where an optional action touched nothing and still counted: Herigast (2024-06-07), "You may choose to exile your hand even if you have no cards in hand. If you do, you'll still draw three cards."; also Moonveil Regent (2021), Step Between Worlds
    (2024), Perplex (2005). The engine already follows these, so it is inconsistent with itself here.
  - Official rulings on "any number ... When you do", in the mandatory wording: Yotia Declares War (2022-09-09), "If you choose to tap zero artifacts ... the reflexive triggered ability still triggers"; Teferi Akosa of Zhalfir (2023-04-14); Invasion of Tarkir's own text, "(X can be 0.)".
- **For no.** Only, and loosely, Miasma Demon's ruling (2024-09-20): the second ability "triggers when you discard cards this way".
- **Reason.** Every close analogy says choosing zero counts as doing it, though no source covers "you may ... any number ... If you do" in those words.
- **Effect.** None on printed cards. Fifteen have "any number ... If/When you do". Three use the mandatory wording, where the engine already follows the rulings. Of the twelve optional ones, only Trench Gorger differs at zero, and there the act is the search, which the engine
  (by its code) counts as done. Only a custom-card test (tests/cr/r608_002c_if_you_do_after_counters.rs) would change.

### 11. `x-in-a-cost-equal-to-a-cards-mana-cost-is-0` — LEAN-SWITCH for encore only, CONTRADICTS-USER (medium to weak)
- **Question.** Araumi of the Dead Tide gives a creature card with {X} in its mana cost encore, with a cost "equal to its mana cost". May the player choose X and pay it, or is X 0? **Engine and user (Nov 5).** X is 0, also for scavenge, unearth and embalm; Araumi's ruling is set aside.
- **For any X.** Araumi's ruling is still on Gatherer today: "you can choose any value for X, but the value you choose won't apply to the tokens". New, and against the entry's guess that it was a slip:
  - CI 1030 (Bennett, Sept 9, 2013) said Varolz's scavenge costs exactly {G}{G} for Vastwood Hydra; CI 1037 (Haese, Sept 16, 2013) corrected it: "Yes, you can pay more than {G}{G} if you really want to". Haese, in the comments: "according to rule 107.3a, the controller
    of the ability chooses a value for X".
  - "Eli" (evidently Shiffrin, who later compiled the release notes with Araumi's ruling), Sept 18, 2013, on Varolz's "X is 0" ruling: "Gatherer rulings are based on FAQ/Release Note items, which are written for more casual players"; X above 0 is never profitable, "which is what is relevant for that FAQ".
- **For 0.** CR 107.3g; 107.3h with its bulletin (January 2015, so after those articles); 702.1a's example; 107.3j read literally (not cited by the entry). Official scavenge rulings, both still on Gatherer: Varolz (2013) and Young Deathclaws (2024), "X is 0". Wire Surgeons' encore
  rulings (2022) repeat Araumi's but leave this one out.
- **Reason.** The official rulings disagree with each other: the encore card's own says any value, the scavenge cards' own say 0, and unearth and embalm have none. Following each card's own ruling would change encore only. Keeping one rule for all is defensible, and the CR's text leans that way.
- **Effect.** Nothing but overpaying, except whether the cost "contains {X}": then Unbound Flourishing or Magus Lucea Kane would copy the encore ability. The Affects line misses Wire Surgeons (encore) and Naktamun (embalm).

## Leaning to keep

### 19. `dependent-target-checked-against-an-illegal-target` — LEAN-KEEP, now with stronger support; CONTRADICTS-USER only through Fiery Annihilation's own ruling (known to the user)
- **Question.** Searing Blaze targets a player and a creature that player controls, and the player gains hexproof in response. Is the creature still a legal target? **Engine and user (Nov 7).** Yes; Fiery Annihilation's contrary ruling is set aside.
- **New official ruling on this structure, and the newest there is:** Cloak and Dagger, Entwined ("choose target opponent and up to one target creature they control"), June 19, 2026, https://gatherer.wizards.com/MSH/en-us/211/cloak-and-dagger-entwined and in the Marvel Super Heroes Release
  Notes: "If the creature is still a legal target but the opponent isn't, the opponent won't reveal their hand and you may exile the chosen creature."
- Also: Scott Marshall (Hall of Fame judge, forum moderator), Feb 22, 2018, https://apps.magicjudges.org/forum/topic/41641/, asked whether the token still dies in the Searing Blaze case: "Yes." CI 3669 (Hovdenes, Nov 15, 2021), Witness the Future: "one target (the opponent) became illegal.
  It still legally targets 3 cards in the opponents graveyard." Trial of Agony ruling (2024-09-20): one of "two target creatures controlled by the same opponent" is illegal, and the other is still dealt the damage. The entry cites none of these.
- **Against.** Fiery Annihilation (2024-11-08): "the target Equipment (if any) won't be exiled." It is the only ruling found on this side, on the only card whose second target is described by being attached to the first. Two hobby engines have issues asking to follow it
  (altf4/rustmage #580, tfausak/parun #5981; search).
- **Reason.** Settled when the other target is a player: five rulings to none, three of them later than the 2015 rule change (Yosei, Down for Repairs, Cloak and Dagger). For Fiery Annihilation itself, the only official word is still against the engine.

### 27. `keyword-cost-reduction-on-an-alternative-cost-after-increases` — LEAN-KEEP
- **Question.** Catalyst Stone ("Flashback costs you pay cost {2} less") and Thalia on a flashback cost of {1}{U}: {U}, or {1}{U}? **Engine and user (Nov 11).** {U}: the reduction comes off after the increase.
- **For.** Official text on hundreds of cards, most recently the Reality Fracture notes: "start with the mana cost or alternative cost (such as a flashback cost) you're paying, add any cost increases, then apply any cost reductions." CR 118.9d, 601.2f.
- **Against, weakly.** Memory Crystal's rulings on buyback (2004-10-04): "Only affects generic mana portions of Buyback costs", "Does not apply to other parts of the cost". Buyback is an additional cost, though, which the project treats separately.
- **Reason.** The official order fits the user's reading, but nobody was found answering this combination.

### 5. `player-chosen-before-targets` — LEAN-KEEP. Not a user decision
- **Question.** Lodestone Bauble: "up to four target basic land cards from a player's graveyard ... That player draws a card". When is the player chosen? **Engine.** On activation, just before the targets.
- **For.** The card's ruling (2008-10-01): "If you choose zero targets, you still choose a player." Bargaining Table's ruling on the similar "an opponent": "You choose an opponent on announcement. This is not targeted".
- **Against, for zero targets only.** DeLaney (NetRep), NG Uj4n533DtL0, Feb 19, 2000: "The player you chose when the ability resolved, in that case"; with one or more targets, "you'd choose the player on announcement by choosing the target cards".
- **Reason.** The answers agree whenever there is a target. With none, the later ruling doesn't say when, and the effect is tiny.

---

## Settled for the engine

### 2. `choose-type-and-behold-payable-type` — SETTLED-KEEP
- Celestial Reunion: may you choose a creature type you can't behold two creatures of? **Engine and user (Nov 4).** No. CR 118.3 says a cost you can't pay fully can't be paid. The card's six rulings, the release notes and NtR's quiz (.../rules-quiz-ecl/) say nothing against it.
- **Reason.** The other reading only adds an illegal attempt that is taken back.

### 4. `may-gain-control-if-you-do-follows-the-choice` — SETTLED-KEEP
- Dominus of Fealty on your own permanent: does "If you do, untap it" still happen? **Engine.** Yes. The card's ruling (2008-08-01) says so. The extension to Assault Suit fits CI 2813 (Milne, Oct 15, 2018): "Assault Suit's ability doesn't care who currently controls the equipped creature".
- **Reason.** An official ruling on the card, and CR 118.12's last sentence (the choice counts, not the event), which the entry doesn't quote.

### 6. `one-spell-spend-permission` — SETTLED-KEEP
- North Star: what does "mana of any type to pay that spell's mana cost" cover? **Engine.** The symbols of the mana cost, without making them generic; not alternative costs. Rulings on the same phrase (2018-06-08, 16 cards): "That cost doesn't become generic." Sable, June 28, 2016
  (post/146601296388): it now covers {C} too. CR 118.9, 609.4b.
- A 1994 ruling that the cost becomes "colorless" (NG GEOxm4qHxQU, a 1995 summary) is obsolete. Nothing was found on alternative costs.

### 7. `cast-order-as-chosen` — SETTLED-KEEP (policy)
- Only how the interface asks. The order is the player's: CR 608.2g and the bulletin of Oct 19, 2026 (Eric Levine): "that player may cast those spells in the order of their choice".

### 8. `per-object-actions-in-given-order` — SETTLED-KEEP
- Chaotic Transformation exiles two of an opponent's permanents: who orders the reveals? **Engine and user (Nov 19).** The opponent, as the card's ruling (2022-09-09) says, knowingly against 608.2f. Connive (701.50c) and explore (701.44d) now work the same way.
- NtR (.../tdm-uub/) supports the user's reading of both sides: the explore rule "overwrites the more general rule 608.2f"; "now, the controller of those creatures gets to make that decision".

### 9. `x-defined-by-target` — SETTLED-KEEP
- Reflecting Mirror: is X fixed by the target spell? **Engine and user (Nov 4-5).** Yes, twice its mana value. DeLaney (NetRep), NG WOR5JFLXpAE, June 23, 2002: X "is determined by the converted mana cost of the spell whose target you're trying to change". CR 107.3c.

### 10. `x-defined-for-a-player` — SETTLED-KEEP
- Spoils of War: whose graveyard sets X? **Engine and user (Nov 4).** One opponent's, chosen by the caster. Stephenson (NetRep), NG WHAWUbegygs, May 2, 2006: "the opponent's graveyard of your choice". Bargaining Table's ruling has the same order: opponent first, then X.

### 12. `any-player-may-after-a-payment` — SETTLED-KEEP
- Zur's Weirding: after one player pays 2 life, may the others still pay? **Engine and user (Nov 4).** Yes. Dash Hopes and Temporal Extortion rulings (2007): "the remaining players still get the option." CI 2400 (Milne, 2017) and CI 4079 (Haese, 2023): "it doesn't stop asking just because a player says yes".
- One detail differs: CI has all the payments made together at the end, while the engine follows the official rulings (the effect happens at the first payment).

### 13. `unless-any-player-pays-offers-everyone` — SETTLED-KEEP
- Rhystic cards ("unless any player pays {1}"): are later players still asked? **Engine and user (Nov 19).** Yes. DeLaney's Prophecy FAQ, NG NBJ9lchyAcs, June 1, 2000, on exactly this template: "A player may pay even if a previous player has paid."
- Development giving several cards in one pass rests on analogy alone (Vexing Devil's ruling for it, Sin Prodder's against); nothing was found on it.

### 14. `trigger-x-before-targets` — SETTLED-KEEP
- Relentless Dead: is X chosen as the trigger is put on the stack? **Engine and user (Nov 4).** Yes, and it is paid on resolution. Sable, May 19, 2016 (post/144604143482): "While you have to target Fleshbag with the second triggered ability at this time, you don't actually pay any mana yet".
- Where the target doesn't depend on X, rulings choose X on resolution (Flameblast Dragon). The entry's limit to targets that do is right.

### 16. `random-reselection-same-target` — SETTLED-KEEP
- Grip of Chaos picks the same target at random: does it become a target again? **Engine and user (Nov 5).** No. Sable, Dec 20, 2015 (post/135565450766): "If Grip of Chaos chooses the same target for the spell, then the creature never stopped being the target of the spell ... Heroic triggers once."

### 17. `mana-ability-cost-trigger-uses-the-stack` — SETTLED-KEEP
- Sacrificing a Treasure for mana triggers Crime Novelist: is that a mana ability? **Engine.** No, it uses the stack. CI 4185 (Haese, Feb 12, 2024) answers exactly this: "it's a statement about what type of event triggers the ability in general ... Crime Novelist's ability triggers from sacrificing an artifact, so it's not a mana ability."
- Also CI 1827 (Long, 2016) on Waste Not; Sable, Aug 22, 2016 (post/149300575363) on Cathodion.

### 18. `anchor-target-chosen-first` — SETTLED-KEEP
- Only the order in which linked targets are asked for; the CR gives none and the legal pairs are the same. CI 178 (2008) on Puca's Mischief fits.

### 20. `one-target-per-card-type` — SETTLED-KEEP
- Uldaros Theorix: may an artifact creature card stand for either type? **Engine.** Yes, one card per type. All Suns' Dawn rulings (2004-12-01): "You can target two blue-and-white multicolored cards by choosing one as the blue card and one as the white card." Also Atraxa's ruling; CI 64 (2006).
- Uldaros's only Gatherer ruling is about X. But see suspected bug 3.

### 21. `capped-casts-one-at-a-time` — SETTLED-KEEP (policy)
- Only how the choice is asked. CR 608.2g, 707.12a. The entry says the cards have no rulings; Baron Helmut Zemo has 13 on Gatherer (June 2026), none against it.

### 22. `total-mana-value-choice-fitted` — SETTLED-KEEP (policy)
- Only the fallback for an answer that breaks the limit. Primeval Spawn's rulings have nothing against it.

### 23. `target-player-reference-rechecked` — SETTLED-KEEP
- Mutiny: a third player takes the first target. Is the second, still the original player's, legal? **Engine and user (Nov 5).** No.
- Official rulings on the same relationship, which the entry doesn't cite: Simic Guildmage (2006-05-01), "if the two target creatures aren't controlled by the same player when the ability resolves, the ability does nothing"; Bioshift (2013-01-24).

### 25. `target-restriction-source-attachment-as-announced` — SETTLED-KEEP
- Plasma Caster is moved to another creature in response: does its ability still resolve? **Engine and user (Nov 10).** Yes. The card's ruling (2024-03-08) says it resolves "as normal" even if "no longer attached to the same creature". CR 113.7a. Nothing found elsewhere.

### 26. `phyrexian-symbol-colored-reduction` — SETTLED-KEEP
- Does "{B} less" remove a {B/P}? **Engine and user (Nov 11).** Yes. Sable, Mar 10, 2015 (post/113217988224), on Ragemonger and Edgewalker: "If you choose to pay the appropriate color of mana rather than another color or life, that cost will be reduced".
- As in 24, the choice belongs to the player: one who wants to pay the 2 life can't. That is rarely wanted (suspected bug 4).

### 28. `per-player-required-targets` — SETTLED-KEEP (strong)
- "For each player, choose target permanent that player controls", and one player has no legal target. **Engine and user (Nov 12).** The ability is removed from the stack, or the spell can't be cast. CI 2723 (Milne, 2018), Vaevictis: "that ability is removed from the stack without doing anything."
  CI 1101 (Shiffrin, 2013), Sylvan Primordial: "Nothing is destroyed, and you get no Forests." Sable, Sept 1, 2013 (post/59970298347): "You can't cast Blatant Thievery unless each opponent has a permanent you can target."
- One loose aside goes the other way: CI 4404 (Hovdenes, June 2, 2025) speaks of having no legal permanent "when Guff Rewrites History was cast".

### 29. `foretell-reduced-cost-of-the-half-cast` — SETTLED-KEEP
- Dream Devourer and a split card or Adventure: is the foretell cost that of the half cast? **Engine and user (Nov 19).** Yes. The entry says "no source decides it", but CR 702.1b does: the value "is constantly reevaluated", and its example is this case for flashback
  (Past in Flames and Fire//Ice: "if you choose to cast Fire, the resulting spell has “Flashback {1}{R}.”"). CI 3509 (2021) cites that rule for Dream Devourer.
- Underworld Breach's ruling (2020-01-24) covers Adventures too: "pay the appropriate cost (for the Adventure, the creature, or the half of the split card you chose)".

---

## Suspected engine bugs (from reading the code; nothing was run)

1. **Cost reductions take the first hybrid symbol** (entry 24): `cost_rules.rs`, `reduce_generic_and_hybrid` and `reduce_one_colored`. A blue-red player with Stormcatch Mentor pays 4 for Riverwheel Sweep instead of 3. Reaper King with Urza's Incubator can't be cast from W, U, R and G.
   Defibrillating Current with Goblin Electromancer costs five Mountains instead of four.
2. **Shadow the Hedgehog** (entry 1): split second stays on a spell after Shadow leaves, and a spell already on the stack doesn't gain it when Shadow arrives.
3. **Uldaros Theorix** (entry 20): what each target stands for isn't recorded. On resolution the cards are matched to types again, and if they no longer fit, all the targets are dropped (`stack.rs`, `recheck_targets`). All Suns' Dawn's ruling fixes each target's role when it is chosen, so
   only the wrong one becomes illegal. Example: two creature cards, one targeted as an artifact because of Biotransference, which is then destroyed. Rare.
4. **An announced 2-life payment can be ignored** (entry 26): if a colored reduction can remove the only Phyrexian symbol, it does so even when the player announced life for it. Minor.

## Register text to correct, whatever is decided
- 1: Shadow is supported; the bulletin is readable; Lake Silencio's ruling addresses it. 15: cite 601.5, the bulletin and the 2026 rulings. 19: cite Cloak and Dagger, Entwined and Trial of Agony. 21: Zemo has rulings.
- 23: cite Simic Guildmage and Bioshift. 24: the "never the worse choice" reason. 29: cite 702.1b and Underworld Breach. 11: add Wire Surgeons and Naktamun to Affects; the guess about the origin of Araumi's ruling looks wrong.

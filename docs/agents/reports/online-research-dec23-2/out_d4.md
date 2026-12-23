# Decided entries, part 4: checked against outside sources (Dec 23, 2026)

17 entries. "Read directly" = the page was fetched and the quote is copied from it. Nothing below rests on a search result alone.
Engine behaviour is from the register, the tests and the code; nothing was built or run.
"JF nnnnn" = https://apps.magicjudges.org/forum/topic/nnnnn/ . CR history is from the archive of old CR texts, github.com/pit142857/mtg-cr (cloned and read directly).

| # | Entry | Verdict |
|---:|---|---|
| 1 | `replacing-instructions-run-as-the-effect-applies` (brief 2, row 108) | asked example SETTLED-KEEP; the method SETTLED-SWITCH (wrong when one creature dies alone) |
| 2 | `destruction-replacements-before-zone-change-replacements` (row 114) | SETTLED-KEEP |
| 3 | `ruling-contradicting-oracle-gives-way` | SETTLED-KEEP |
| 4 | `subgame-random-player-chooses-first` | LEAN-KEEP, CONTRADICTS-USER weakly |
| 5 | `pre-battle-rulings-give-way-to-the-cr` | SETTLED-KEEP |
| 6 | `pre-dominaria-player-target-rulings-give-way` | SETTLED-KEEP |
| 7 | `automatic-mana-payment` | SETTLED-KEEP (policy) |
| 8 | `repeatable-mana-abilities-planned-per-activation` | SETTLED-KEEP (policy) |
| 9 | `mana-abilities-planned-with-the-objects-their-costs-take` | SETTLED-KEEP (policy) |
| 10 | `castability-is-optimistic` | SETTLED-KEEP (policy) |
| 11 | `rider-order` | LEAN-KEEP |
| 12 | `illegal-action-reversal-restores-libraries` | user's decision KEEP; one detail SETTLED-SWITCH (the mana stays) |
| 13 | `reversal-kept-library-actions-trigger` | SETTLED-SWITCH for mana abilities, CONTRADICTS-USER (strong); the rest unanswered |
| 14 | `reversal-undoes-mana-abilities` | policy KEEP; its library exception SETTLED-SWITCH |
| 15 | `more-loyalty-activations-add-up` | SETTLED-KEEP (engine bug beside it) |
| 16 | `jeweled-amulet-several-types` | SETTLED-SWITCH, small, CONTRADICTS-USER on when the type is fixed |
| 17 | `cost-paid-reflexive-trigger` | SETTLED-KEEP |

---

## 12, 13, 14. Reversing an illegal cast: what happens to a mana ability that touched a library

**Question.** You control Lich ("If you would gain life, draw that many cards instead") and Pristine Talisman ("{T}: Add {C}. You gain 1 life."). While casting a
spell you tap the Talisman and so draw a card, then can't finish the cast. The card stays drawn. Does the Talisman untap, and is its mana gone? And with Ashnod's
Altar: Darksteel Colossus is sacrificed for mana and shuffled into the library. Is the {C}{C} gone, and does "whenever you sacrifice a permanent" trigger?

**Engine.** Keeps only the library action. The mana ability is undone: the source untaps, the mana is gone, life and damage are restored, and the sacrifice counts as undone,
so "whenever you sacrifice" doesn't trigger. (Tests `a_draw_a_replacement_effect_makes_of_life_gained_for_mana_stays`: "the Talisman untaps, no mana";
`a_kept_move_triggers_as_a_zone_change_but_not_as_the_sacrifice_it_was_paid_as`.)
**The user.** 12: Oct 21, follow 734.1 exactly (the detail about the mana was the worker's). 13: Nov 4, one of 25 entries accepted together. 14: not the user's.

**Evidence: all of it says the whole mana ability stands, with its mana.**
- Official, and newer than the August 2026 change to 605.1a: Magic Rules Blog, Nov 19, 2026, Eliana Rabinowitz (Wizards), read directly
  (https://magic.wizards.com/en/news/feature/magic-rules-blog-mana-abilities): "Because Selvala's ability includes drawing a card, the mana ability cannot be reversed", and the next try at the spell
  uses "the floating mana from Selvala's ability". (Its note on replacement effects is quoted below.)
- Official ruling, Selvala, Explorer Returned, May 29, 2014, still on Gatherer, read directly (https://gatherer.wizards.com/CNS/en-us/51/selvala-explorer-returned): "Selvala's
  ability can't be reversed. You'll still have whatever mana that ability produced, and each player will have drawn a card."
- Official ruling for a cost that touches the library, Deranged Assistant, Jan 24, 2025 (repo data; also in the Innistrad Remastered release notes, read directly): "You'll still have any
  mana the ability produced, and the milled card will still be in your graveyard." The project logs this ruling as outdated because the ability is no longer a mana ability.
  That is right for the card, but the reversal rule it explains hasn't changed.
- Nathan Long, Rules NetRep, June 5, 2014, JF 10471, read directly: "we do not reverse Selvala's ability ... (and any green mana that Selvala's did produce will remain in your mana pool)."
  Again Sept 6, 2018, JF 45414: "you would undo mana abilities that were activated during announcement (provided those mana abilities didn't do things like move a card from your
  library to your hand, like the mana ability from Chromatic Sphere)."
- History of 734.1's last sentence: the CR of July 23, 2001 (422.1) read "The player may also reverse any legal mana abilities played while making the illegal play, although players may not
  reverse those that moved cards to or from a library". So "actions" there means the mana abilities themselves. Today's text still speaks of "another mana ability that wasn't reversed".
- The engine's own example, by a judge: The Name of the Rule, Nov 11, 2026, Simon Matthee (judge blog, not official), read directly (https://blogs.magicjudges.org/nametherule/uub-hob/):
  "simply substitute Pristine Talisman and add Lich, and we're back to a mana ability that causes a card to be drawn during its resolution"; he says such scenarios "have been conclusively answered".
- Agreeing with the rest of 12: Scott Marshall (forum moderator, a former NetRep), Jan 21, 2019, JF 48043: triggers of undone actions "will no longer have fired". Nathan Long, June 19, 2014, JF 10723: a card cast from a library goes back
  "as the second from the top if it matters", the engine's rule.

**Arguing for the engine.** No official text covers a replacement effect word for word; those cards' own text touched the library. But the Wizards article says "you can still get up to some shenanigans with the right
replacement effects", naming Nefarious Lich, and Deranged Assistant shows it holds for a cost as well as an effect. Also against the engine: since the source untaps and the draw stays, each failed attempt is a free draw,
mill or shuffle that can be repeated.

**Verdicts.**
- 12: SETTLED-KEEP for what the user decided (follow 734.1; keep the library action; library order; reveals stay known). SETTLED-SWITCH for "the mana is gone": a mana ability that moved, shuffled or revealed library cards,
  in its cost, its effect or a triggered mana ability it caused, isn't reversed at all. Cost stays paid, source stays tapped or sacrificed, mana stays in the pool, life and damage stay. Mana abilities whose mana paid for it stay too.
- 13: SETTLED-SWITCH for those mana abilities: nothing about them is undone, so everything triggers, "whenever you sacrifice" included. **CONTRADICTS-USER: yes, strong** (official text plus the CR's
  "as a result of an undone action"). For a payment of the spell itself (a Colossus sacrificed for Fling's own cost, life paid as exile with Ashiok) nothing was found. The CR pulls both ways ("any payments already
  made are canceled"; "Players may not reverse actions that ..."), so leave the user's answer there.
- 14: SETTLED-KEEP as the policy for ordinary mana abilities (Long's "you would undo" is the same default). SETTLED-SWITCH for its sentence that such a mana ability "is reversed all the same and its mana is gone".

---

## 1. `replacing-instructions-run-as-the-effect-applies` (row 108)

**Question.** Day of Judgment destroys your Kalitas, your Soul Warden, your Grumgully and an opponent's creature together. Does Soul Warden see the Zombie enter? Does the Zombie get Grumgully's counter?
**Engine.** No, and yes. It carries out "exile that card and create a Zombie" while it applies the effect, before the other deaths. Decided "by the rules", not by the user.

**Evidence for the two answers.**
- Official ruling on the first, not cited in the entry: Daxos, Blessed by the Sun (Jan 24, 2020, repo data): "in the unusual case that Daxos dies at the same time that another creature enters the battlefield or vice
  versa, you won't gain 1 life for that creature."
- Nathan Long, Rules NetRep, Jan 4, 2018, JF 40342, read directly, on Kalitas replacing the death of an opponent's Thalia, Heretic Cathar ("Creatures ... your opponents control enter tapped"): "(since Thalia still
  has not left the battlefield yet), we apply Thalia's ability to the token entering. The end result is that Thalia ends up exiled and the token that was created enters the battlefield tapped."

**Evidence against the method.**
- Callum Milne, Rules NetRep, Jan 6, 2017, JF 31843, read directly: "to "apply" a replacement effect is not to perform the actions it describes, but instead to modify the set of instructions you're about to carry out."
- "Enter the Arena", Dec 31, 2013, Daniel Kitachewsky (Rules NetRep) and James Do Hung Lee, read directly (https://blogs.magicjudges.org/articles/2013/12/31/enter-the-arena/): "at this point we only choose what's
  going to happen". Official and the same: Abandoned Campground and others (Sept 20, 2024) use life totals "before choices are made" for a shock land entering with them.

**Where the method gives a wrong result (from the code).**
- Thalia dying alone, Long's exact case. The engine keeps the effects of permanents its instructions moved only when two or more events happen together (`open_batch_statics(len > 1)`). With one death it exiles Thalia first, so
  the Zombie enters untapped. It should enter tapped. The same for Urabrask the Hidden, Imposing Sovereign and Kinjalli's Sunwing.
- The entry's "accepted corner" ("no card is known where that changes the outcome") has one: Dralnu, Lich Lord with Worship. Damage is dealt to Dralnu and to you together, and you sacrifice your last creature for Dralnu. The engine then finds
  no creature and Worship doesn't save you. Dralnu's ruling has the sacrifice happen "at the same time" as the damage, so Worship should still apply.

**Verdict.** SETTLED-KEEP for the question asked (official ruling and NetRep answer). SETTLED-SWITCH for the method: work out all replacements first, then perform. This is the same change as row 14's
recommendation, and should be done with it. Doesn't contradict the user.

---

## 16. `jeweled-amulet-several-types`

**Question.** Jeweled Amulet: "{1}, {T}: ... Note the type of mana spent to pay this activation cost." With Suppression Field it costs {3}, and you pay white, blue and red. Which type is noted?
**Engine and the user (Nov 4, one of 25 accepted together).** As the ability resolves, its controller chooses one of the types spent.

**Evidence.** The exact question, answered: Nathan Long, Magic Rules NetRep, Aug 26, 2016, JF 28576, read directly: "The mana you spent on the activation cost is different than the mana you spent to use on the additional cost
that was added because of the Field's effect ... When you activate the ability, you'll have to note which mana you use to pay the 1 part of the cost, and the Amulet won't care about the mana that was used to pay the additional cost."
It holds under today's CR: 602.1a ("The activation cost is everything before the colon"), 118.8 (an additional cost is paid "at the same time they pay ... the ability's activation cost") and 602.1e, which stretches "activation
cost" to the total only for effects that change how it may be paid.

**Verdict.** SETTLED-SWITCH, small. You still get any one type you spent, but it is fixed as you pay, not as the ability resolves. **CONTRADICTS-USER: yes on the timing and the reason (strong source, tiny effect); no on who picks.**
It also reaches Ice Cauldron, which notes "type and amount": only the mana spent on {X} should count, and the engine notes the extra {2} as well.

---

## 4. `subgame-random-player-chooses-first`

**Question.** Shahrazad's subgame starts. Does the coin flip decide who goes first, or who gets to choose?
**Engine and the user (Nov 12).** The randomly selected player chooses.

**For the user.**
- Shahrazad's ruling (Oct 4, 2004), still on Gatherer, read directly (https://gatherer.wizards.com/AN/en-us/0/shahrazad): "You randomly chose which player chooses to go first or draw first."
- The CR uses the same shorthand for ordinary games, where 103.1 has a chooser: 904.12c "As in a normal Free-for-All game, the starting player is randomly determined"; 904.6 "Rather than a randomly determined player".
- Forge does the same (its code, read directly): a random player gets `chooseStartingPlayer`.

**Against.**
- 730.2 read plainly: "Randomly determine which player goes first. The subgame proceeds like a normal game, following all other rules in rule 103." "Other" suggests this replaces 103.1's choice. 809.4 uses the same words for emperors, where nobody chooses.
- That sentence is probably newer than the ruling. It entered the CR with 8th Edition (rule 506.4, July 2003), and "all other rules" came in July 2007. The ruling is dated 2004 but belongs to a batch of older notes imported that day: a neighbouring
  one is bethmo's of Dec 11, 1998 (Usenet, read directly). I couldn't date this ruling itself. In 1995 the note said "The player going first in the parent game goes first in the sub-game."

Searched with no judge answer: judge forum, Usenet, Cranial Insertion, judge blogs, Ask a Magic Judge, Stack Exchange, web.
**Verdict.** LEAN-KEEP: the only official answer on the question is the ruling, and the CR's wording is loose elsewhere. **CONTRADICTS-USER: weakly** (the plain CR sentence, probably the newer text). The user decided it before any investigation.

---

## 11. `rider-order`

**Question.** One event leaves several follow-ups (two creatures regenerate with "When it regenerates this way, ..."; several "then sacrifices a land"). In what order?
**Engine.** The order the effects were applied; triggered ones are then ordered by their controllers. Not the user's.
**Evidence.** Nothing on the order. Milne, June 24, 2015, JF 19101, confirms the timing: "the additional effect occurs immediately after, making it a new event." The nearest rule is 610.3d for "until" effects: several created after
simultaneous events "are also simultaneous". Searched: judge forum (17 searches), rulings data, CR.
**Verdict.** LEAN-KEEP. No source, and no card found where the order changes the result: triggers are ordered by their controllers anyway, and zone moves and damage are already taken in turn order (destructions aren't: bug 6).

---

## Settled entries

**2. `destruction-replacements-before-zone-change-replacements` (row 114). SETTLED-KEEP.** Can the creature's controller choose Kalitas's "would die" before a regeneration shield? Engine: no, regeneration comes first.
Exact answer, Nathan Long, Magic Rules NetRep, Dec 16, 2016, JF 32179, read directly: "No, that is not possible ... Regeneration will always "win" in this case, since it replaces destruction".
Callum Milne, Mar 24, 2015, JF 16936, on Hyena Umbra and Anger of the Gods: "We apply Totem Armor's replacement first, and it replaces the destruction event entirely." Worth quoting in the entry.

**3. `ruling-contradicting-oracle-gives-way`. SETTLED-KEEP (the user's, Nov 5).** Example: Homicide Investigator's ruling says "triggers for each of them", its text "only once each turn". Wizards' own statement, quoted from the Oracle page by Aaron
Forsythe, July 15, 2006, read directly (https://magic.wizards.com/en/news/feature/power-level-errata-b-gone-2006-07-14): "The card entry listed in these sets take precedence over any previous rulings and errata."
A caution: Nathan Long, NetRep, Apr 19, 2019, JF 49709: rulings are "an official clarification of how cards work"; "if a ruling appears to be factually inaccurate, inform us and we'll fix it", and telling people "to simply not trust Gatherer rulings
is not correct". That fits the entry's conditions (irreconcilable, logged, reported). Gatherer's rulings are unchanged on the 13 of the 15 cards I could compare (Sorin and Seraph: page not matched).

**5. `pre-battle-rulings-give-way-to-the-cr`. SETTLED-KEEP (the user's, Nov 19).** Official, read directly: March of the Machine release notes, Apr 7, 2023: "Any rule or effect that needs to determine the defending player in relation to a battle
refers to that battle's protector rather than its controller." The update bulletin of Apr 19, 2023 says the protector is "always considered the defending player". Hellkite Whelp's ruling is wrong for battles.

**6. `pre-dominaria-player-target-rulings-give-way`. SETTLED-KEEP (the user's, Nov 20).** Official: Aaron Forsythe, Mar 21, 2018, read directly (https://magic.wizards.com/en/news/announcements/dominaria-frame-template-and-rules-changes-2018-03-21):
"Things that read "target player" will be changed to "target player or planeswalker."" With entry 3's Oracle sentence, nothing speaks for the old rulings.

**7. `automatic-mana-payment`. SETTLED-KEEP.** Engine policy: the CR leaves the choice to the player, who can tap first. No rules question.

**8. `repeatable-mana-abilities-planned-per-activation`. SETTLED-KEEP.** Engine policy, and Skirk Prospector's ruling gives the same advice (sacrifice it last).

**9. `mana-abilities-planned-with-the-objects-their-costs-take`. SETTLED-KEEP.** Engine policy; the rulings it quotes (Heritage Druid, Urza) settle the one rules point, summoning-sick creatures.

**10. `castability-is-optimistic`. SETTLED-KEEP.** Engine policy. One correction to its reason: a listed but impossible cast isn't always "harmless", because a mana ability that touched a library can't be taken back (12 to 14 above).

**15. `more-loyalty-activations-add-up`. SETTLED-KEEP.** Comet rolls a 6: two more activations on top of what you have, and another 6 adds two more. Magic 2015 release notes, quoted by Nathan Long, July 8, 2014, JF 10963: each further Chain Veil use gives "an
additional time". With Oath of Teferi's "twice", Ask a Magic Judge (judge blog), Apr 7, 2018: "a total of three activations" (https://magicjudge.tumblr.com/post/172667030966/), the engine's sum. Frank Karsten counts Comet the same way (1 + 1/6 × 2A;
https://ultimateguard.com/en/blog/unfinity-math-goblin-and-comet-stellar-pup-magic-the-gathering/). But see bug 4.

**17. `cost-paid-reflexive-trigger`. SETTLED-KEEP.** Plumb the Forbidden's "When you do, copy this spell" triggers once, as the spell becomes cast. Its two rulings (2021) fit, Forge compiles it as a cast trigger too, and triggering at the moment of payment would look the same.
Searched: judge forum, judge blogs, Stack Exchange, web; nothing against it.

---

## Engine bugs suspected (from reading the code, not run)

1. **A mana ability that touched a library is undone when the cast is reversed** (12 to 14): `reversal.rs`. It should stand whole, mana and triggers included.
   Tests that pin the wrong result: the two named above, and in `r733_001_reversal_reachability.rs` those with Darksteel Colossus (no mana left), Shivan Reef and Mana Confluence (both untapped); the others there need a look.
2. **One creature dying alone and replaced by Kalitas**: an opponent's Thalia, Heretic Cathar should still make the Zombie enter tapped (NetRep, JF 40342). `open_batch_statics(len > 1)` in `actions.rs` (three places) and `sba.rs`.
   Dralnu with Worship is a second case of the same method.
3. **Surveil with a card that shuffles itself in** (found on the way, no register entry): surveil 2, put Nexus of Fate in the graveyard, keep the other card on top. `scry_rules.rs` puts the card back first, then Nexus's replacement shuffles the whole library, so the kept card is lost.
   It should end on top: Nathan Long, Oct 15, 2018, JF 46286, "The other card stays on top of the library", who cites Rules Manager Eli Shiffrin; also CR 701.24g. Digs that put a card back on top may share this.
4. **Comet's extra activations work for any loyalty ability he has.** His ruling (Oct 7, 2022): "the effect of rolling a 6 applies only to his normal ability." `extra_loyalty_activations` doesn't look at the ability. `docs/rulings-uncovered.tsv` says no supported card
   gives him another one, but Elspeth's Talent, Liliana's Talent and Ichormoon Gauntlet do, and all three are in the verified tier. Forge restricts it (`OnlySourceAbs$ True`).
5. **Ice Cauldron under Suppression Field** notes the mana paid for the increase as well (`noted_mana.rs` uses all mana spent); see 16.
6. **Minor: turn order of choices.** When permanents of several players are destroyed together, choices among their replacement effects are asked in battlefield order (`destroy_all_by`, `sba.rs`), not in APNAP order as 616.1 says. Zone moves and damage do sort.

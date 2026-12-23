# Archive pass 2: the decided entries against Wizards' old articles (Dec 23, 2026)

Entries checked: decided_1.md to decided_7.md and revisit.md, 224 in all. **181 searched, 43 skipped** (pure engine policies, listed at the end).

**Result.** No decided entry is overturned beyond the changes the earlier reports already proposed. Two of the user's answers the register had no source for now have an official one (`block-count-triggers` and Words of War). Five changes already proposed against the user get stronger. The rest is small.

**What was searched**
- The local copy of Wizards' old articles (16,404 readable pages; same pages at https://archive.ormos.uk/en/articles/PATH). Below, "Archive PATH".
- 61 files of old set FAQs and rulings from https://mjmj.info/data/obsolete/faq/ ("mjmj FILE"). Where the text is Japanese I quote it; the translations are mine.
- https://magicjudge.tumblr.com: all 7 pages of the search `tabakrules` (Matt Tabak, rules manager), and 42 searches by card name. Its own answers are by Charlotte Sable, an L3 judge: respected, not official.

Every quote was matched word for word against the saved page. CR = the repo's rules text of Nov 6, 2026. "Engine" is what the register says it does; nothing was run. Percentages say how sure I am. I read the entries and all the earlier reports first, so that nothing they already cite is repeated here as new.

## 1. Changes, in one table

| Entry | Before | Now | |
|---|---|---|---|
| revisit 4, `block-count-triggers-at-the-nth-block` (user, "really not sure") | LEAN-KEEP, strong | **SETTLED-KEEP**, 95% | SUPPORTS-USER |
| 3.18, `words-target-on-activation` (user) | SETTLED-KEEP by analogy; entry says "No rule or ruling" | SETTLED-KEEP, **official answer on the card** | SUPPORTS-USER |
| 7.6, `first-turn-skips-one-draw-step` (user) | LEAN-KEEP, medium | LEAN-KEEP, strong, 85% | SUPPORTS-USER |
| 7.13, `cyclopean-tomb-land-choice` (user) | SETTLED-KEEP as a policy, no source found | SETTLED-KEEP, exact judge answer | SUPPORTS-USER |
| 3.19, `runesword-damage-this-turn` (user) | main point from 1997 summaries | main point official; the rest still LEAN-KEEP | SUPPORTS-USER |
| 3.27, `infect-and-toxic-...` (user) | switch, 80% | switch, 75% | a little for the user |
| 4.12 to 4.14, reversing a mana ability that touched the library (4.13 is the user's) | switch, 95% | switch, 97% | CONTRADICTS-USER |
| 1.5, `full-text-undefined-mana-cost` (user) | switch, 80% | switch, 88% | CONTRADICTS-USER |
| 3.20, `enter-sacrifice-instead-partial` (user) | switch for a lone land, 92% | 95% | CONTRADICTS-USER |
| 5.24, `hybrid-half-for-a-reduction` (user) | switch, certain | certain, now in a rules manager's own words | CONTRADICTS-USER |
| 2.27, `counter-choice-...`, bolster only (user) | switch, 80% | switch, 85% | CONTRADICTS-USER (extension only) |
| 1.2, `commander-identity-protection-player` (not the user's) | switch, 85% | switch, 90% | |
| 1.18, `requirements-of-creatures-unable-to-attack` (not the user's) | keep, widen it: 97% tax, 90% limit | same, official answer on Viashino Bey | |
| 1.4, Guardian Beast, suspected bug B (one-sided exchange) | read from the code | confirmed by an answer on the card | |

## 2. For the user

### revisit 4. `block-count-triggers-at-the-nth-block`: SETTLED-KEEP (95%), SUPPORTS-USER
- **Question.** Sorrow's Path swaps Serra Inquisitors' black blocker for another black creature. Does "becomes blocked by one or more black creatures" trigger again? Engine and user (Nov 19): yes.
- **New, exactly this case.** Beth Moursund, Magic Rules Manager, quoted in "Things Bethmo Has Said", Oct 19, 1998, mjmj US_RULE.TXT, General 7:
  "Yes, "is blocked by <foo>" or "becomes blocked by <foo>" will re-trigger if the blockers are changed and the new blocker still satisfies <foo>. "Is blocked" or "becomes blocked" with no "by" qualification won't retrigger."
  The note after it: "applies to switching blockers with Sorrow's Path, General Jarkeld, and the like."
- **Holds today.** CR 509.3c and 509.3d make the same split, and 509.3e says effects that add or remove blockers "can also cause such abilities to trigger".
- **Tried to refute.**
  - Amphibious Kavu ("only triggers once per combat"): its FAQ (Planeshift, Jan 2001, mjmj faq_ps.txt) shows this is about several blockers at once.
  - Read alone, Moursund's words would also re-trigger when one of two black blockers is swapped. There the newer Lairwatch Giant ruling (2007) decides: no second trigger while the number stays at N or more. The engine does that.
- The quotation is second-hand: an unsigned companion post to the October 1998 rulings.

### 3.18 `words-target-on-activation`: official answer, SUPPORTS-USER
- **Question.** Words of War: when is the target chosen, and what if it's gone when you would draw? Engine and user (Nov 4): on activation; the draw is still replaced.
- **New, on the card and not on Gatherer.** Onslaught FAQ (Barclay, DeLaney, Jordan, Laugel, Gottlieb), Sept 25, 2002, Archive faq/2002/09-25-onslaught-frequently-asked-questions-2, also mjmj faq_ons.txt:
  "You choose the target when you play the ability. You check again to see if the target's legal when the ability resolves. Once you've done that, you don't check whether the target's legal again. Words of War will deal 2 damage to that creature or player the next time you would draw a card."
- **Holds today** (CR 115.1c, 608.2b). Nothing found against it.

### 7.6 `first-turn-skips-one-draw-step`: LEAN-KEEP, strong (85%), SUPPORTS-USER
- **Question.** You go first and get an extra beginning phase on turn one. Do you draw in it? Engine and user (Nov 19): yes.
- **New.** Three people who were or later became rules manager, writing about the rule that says "the draw step", call it the *first* one:
  - Mark Gottlieb, Jan 28, 2010, Archive feature/2010/01-28-january-2010-update-bulletin: "skipping the first draw step of the game".
  - Matt Tabak, May 19, 2014, Archive makingmagic/2014/05-19-mechanics-of: "the starting player doesn't skip his or her first draw step in multiplayer games".
  - Eli Shiffrin and two others, Dec 16, 2009, Archive feature/2009/12-16-2hg-guide-for-judges: "The team that plays first skips its first draw step together, as usual."
- **Limit.** None had an extra draw step in mind, so it stays a lean.

### 7.13 `cyclopean-tomb-land-choice`: exact answer, SUPPORTS-USER
- **Question.** The Tomb is gone. May you name a land whose mire counters something else already removed, and use up an upkeep? Engine and user (Nov 5): no, choose among lands that still have them.
- **New.** Charlotte Sable, Sept 11, 2014, https://magicjudge.tumblr.com/post/97174951979, asked this with Chisei as the remover: "You're not following the instruction unless you're actually removing one or more mire counters from a land." The follow-up (post/97180077274) cites 608.2d: "It's not possible to remove counters from a land with no counters on it, so you can't choose to do that."
- **Holds today** (608.2d has the same words). A judge's answer, not Wizards'.

### 3.19 `runesword-damage-this-turn`: main point official, SUPPORTS-USER
- Paul Barclay (TCG Rules Manager), "Latest Oracle Update", Mar 14, 2002, Archive rules-update/2002/03-14-latest-oracle-update: "Previously, the "can't be regenerated" ability was a triggered ability, which could never work. It has been updated to be a continuous effect."
- That is the user's reason and result. It says nothing on damage dealt before the ability resolved, so that part stays LEAN-KEEP.

### 3.27 `infect-and-toxic-poison-counters-are-separate-events`: still a switch (75%, was 80%)
Two small points for the user that the earlier reports don't have:
- ONE Release Notes, Jess Dunks, Jan 27, 2023, Archive feature/2023/01-27-phyrexia-all-will-be-one-release-notes: "Unlike infect, which caused a creature to deal damage to players in the form of poison counters, toxic causes an additional effect".
- Tabak, Oct 1, 2015, https://magicjudge.tumblr.com/post/130228783309, on lifelink: "even though all the life is being gained at once you're gaining that life in several distinct segments", because it's "a result of its own damage".
- Not enough: the same notes and the All Will Be One ruling count several toxic creatures' counters as "a single event".

## 3. Against the user (all five were already proposed)

### 4.12 to 4.14, a mana ability that touched a library: switch (97%), CONTRADICTS-USER (4.13, Nov 4)
- **Question.** A cast fails after a mana ability moved a card from or into your library. Engine: the library part stays, but the ability is undone and its mana is lost. Proposed: the whole ability stands.
- **New: why the rule exists.** Mark Gottlieb (later rules manager), Ask Wizards, May 17, 2002, Archive feature/2002/05-01-ask-wizards-may-2002, on Charmed Pendant (its cost mills a card) and Wayward Angel:
  "Leaving the Hound in your graveyard or shuffling it into your library means you could keep trying to play the Angel until it worked. That's why Rule 422.1 of the Magic Comp Rules says that you can't undo a mana ability that moves a card from your library."
- "Leaving the Hound in your graveyard" and trying again is what the engine does now.
- **Holds today.** 422.1 is now 734.1, with shuffling and revealing added since.
- **Still open.** He speaks of a card that mills by itself, not of a replacement effect that turns a payment into a library action. That is the last 3%.

### 1.5 `full-text-undefined-mana-cost`: switch (88%), CONTRADICTS-USER (Nov 5)
- **Question.** Dryad Arbor (no mana cost, green) is on top of your graveyard. Is Volrath's Shapeshifter still {1}{U}{U} and also blue? Engine and user: yes. Proposed: no mana cost, green only.
- **New.** Gottlieb, January 2009 Update Bulletin, Jan 29, 2009, Archive feature/2009/01-29-january-2009-update-bulletin-4: "Volrath's Shapeshifter changes all its text, and expands the definition of "text" to include color and mana cost, among other things."
- Tabak, Sept 22, 2011, Archive feature/2011/09-22-september-2011-update-bulletin: "Color indicator was added to the list of things copied in the Volrath's Shapeshifter rule."
- **Holds today:** that rule is CR 612.6. **Best case for the user:** the 2004 ruling on "undefined characteristics" is still on Gatherer. Nobody answers for a missing mana cost by name.

### 3.20 `enter-sacrifice-instead-partial`: switch for a lone land (95%), CONTRADICTS-USER (Nov 4)
- **Question.** You play Lotus Vale with one untapped land. Do you lose that land too? Engine and user: yes.
- The main argument left for the engine was that CR 118.12 ("is a cost") names spells and abilities, not a replacement effect like this one. **New, on this card:** Gottlieb, Shadowmoor Update Bulletin, Apr 16, 2008, Archive feature/2008/04-16-shadowmoor-update-bulletin: cards like Kjeldoran Outpost and Lotus Vale "got no-shenanigans wordings that prevented them from coming into play (and thus being tapped for mana) unless you fulfilled their sacrifice costs". A cost can't be paid in part (118.3).
- John Carter, Saturday School, Apr 23, 2005, Archive saturdayschool/2005/04-23-drakes-and-dragons-and-drafts, on Cosmic Larva ("unless you sacrifice two lands"): "With something like Mind Rot, you do as much as you can. With the Larva, you either chose one or the other, and if "one" is impossible, then you have to choose "the other"."
- **Best case for the user:** Tabak, Mar 8, 2016 (the `tabakrules` search, page 3): "For other enters-the-battlefield replacements, you just do as much as you can." His examples are entering attacking and entering with a counter, not a price.
- Still no source with exactly one land.

### 5.24 `hybrid-half-for-a-reduction`: switch (certain), CONTRADICTS-USER (Nov 5)
- **New, from the rules manager who changed the rule.** Gottlieb, same Shadowmoor bulletin, on what is now 601.2b: "since you determine how you'll pay first, then you determine whether the cost is reduced (and how), then you pay."
- **Worth telling the user:** for reductions of colored mana, their reading was once the rule. Gottlieb said so in Saturday School, Sept 24, 2005 (Archive saturdayschool/2005/09-24-ravnicas-prerelease-weekend): "that reduction can be applied to half-half mana symbols that include the appropriate color". The 2008 change replaced it.

### 2.27 `counter-choice-excludes-what-cant-have-them`, bolster only: switch (85%), CONTRADICTS-USER (extension)
- **Question.** Your one creature with the least toughness can't have counters. Does bolster still choose it? Engine: no.
- **New.** Tabak, "Mechanics of Fate Reforged", Dec 29, 2014, Archive feature/2014/12-29-mechanics-of-fate-reforged: "To bolster, first find the creature you control with the least toughness. If there's a tie, choose one of those creatures. Then, put a number of +1/+1 counters on it equal to the bolster number."
- Two steps, and the first asks only about toughness. No source names a creature that can't have counters.

## 4. Not the user's decisions

- **1.2 `commander-identity-protection-player` (Commander's Plate on a creature someone else controls): switch, 90%.** Bride's Gown and Groom's Finery, official rulings, 2021-11-19 (in the repo's data, not cited in any earlier report): the "you" "is the controller of the Equipment, not the controller of the creature it's attached to". It is the same shape (an Equipment that grants a keyword, "you" outside quotation marks) and the same event (the creature changes hands, the Equipment doesn't).
- **1.18 `requirements-of-creatures-unable-to-attack`: supports the decision and the proposed widening.** Urza's Legacy FAQ, Dan Gray for Wizards, Feb 2, 1999, mjmj ul_faq.txt: "The Bey makes only creatures that are able to attack do so. Anything that cannot attack for any reason is unaffected."
  Kaoru Yonemura (Wizards' rules answerer for Japan), Dec 31, 2005, mjmj jpvfaq.html: 「ブロック制限でブロックに参加できないクリーチャーに関するブロック強制は考慮する必要はありません。（攻撃についても同じです）」 (my translation: "requirements to block for creatures that a restriction keeps from blocking needn't be considered; the same goes for attacking").
- **1.4 Guardian Beast, suspected bug B: confirmed.** Carter, Dec 17, 2005, Archive saturdayschool/2005/12-17-closing-shop-on-2005: "Partial exchanges aren't allowed. Since Guardian Beast makes your opponents unable to gain control of your noncreature artifacts, it makes Avarice Totem ineffective." From the code (out_d1.md), the engine lets the Beast's controller keep their half.

## 5. New official support, verdict unchanged (all for the engine)

- **2.32 Noxious Vapors (row 112).** Planeshift FAQ, Barclay and DeLaney, Jan 24, 2001, mjmj faq_ps.txt: "Choosing a multicolored card can satisfy the choice for each color in its mana cost." Before, only a NetRep. The entry's "no rulings" can go.
- **2.28, main reading (impossible options).** Gottlieb as rules manager, Sept 14, 2007, Archive askwizards/2007/09-04-ask-wizards-september-2007: "Untapping an untapped permanent is impossible (it's an action you can't perform), so you can't choose that option. You must choose the other option". For an option made of many actions he left it open on Sept 24, 2008 ("Hmmm.", on Turnabout) and reworded the cards.
- **2.19 (the controller picks the opponent).** Rune Horvik, Saturday School #59, Jan 3, 2004, on Animal Magnetism: "You would get to choose which opponent chooses your card, yes."
- **2.40 (growing loops are draws) and 2.39.** Barclay, "Archived Rulings", Archive rules-update/2002/01-01-archived-rulings, Transcendence with False Cure: a loop of ever larger life changes "that nobody controls", "The game is a draw". One player with both may "create an infinite loop and draw the game". Sable gives the same answer in 2016 (post/148348029993).
- **revisit 5 (Grindstone).** Horvik, Saturday School #6, Nov 30, 2002: with only Serra Avatars left in the library "the game will be a draw".
- **3.30 ("for each" is one event).** Tabak, Oct 21, 2014, Archive askwizards/2014/10-21-tuesday-october-21-2014: "The abilities of Vorel and Gilder Bairn add all the counters as a single action. With Hardened Scales, you'd count the number of +1/+1 counters being added to the permanent, then add one."
- **5.13 (Rhystic cards ask everyone).** Prophecy FAQ, May 2000, mjmj faq_pp.txt: "The active player gets a chance first, then each other player in turn order. Once each player has paid or has decided not to, the spell or ability continues to resolve."
- **1.24 (copies "could target").** Torment FAQ on Radiate, mjmj faq_to.txt: the copies go where "the original spell could target"; "If it's targeting a player who isn't your opponent, that copy will be countered."
- **1.16 (put onto the battlefield blocking).** Ask Wizards, Feb 2008, Archive askwizards/2008/02-01-ask-wizards-february-2008, on Flash Foliage: "It's blocking, but it never blocked."
- **3.4 ("the attacking player" with team turns).** The 2009 Two-Headed Giant guide above: for a one-shot effect the controller "must choose one of the two".
- **3.31 (order of exile effects on a spell).** Moursund, 1998, mjmj US_RULE.TXT, on Yawgmoth's Will and buyback: "you can choose the order of the two".
- **3.33 (Volcano Hellion).** The Japanese Planar Chaos FAQ gives the card's words as 「このダメージは軽減できない。」, "*this* damage can't be prevented".
- **4.1 (row 108, the asked example).** Moursund, 1998, on "Destroy all": "If a new foo is somehow created during this replacement, it won't be destroyed."
- **revisit 8 (permanents entering together).** Ravnica FAQ, 2005, mjmj faq_rav.txt: "process those effects one at a time, then put the permanents into play all at once". It doesn't say who picks the order.
- **revisit 10 (Memory Crystal).** Moursund, 1998: it reduces "the generic portion of a buyback cost all the way to 0".
- **7.7 (outside the game).** Tabak, Aug 19, 2016 (first page of the `tabakrules` search): Burning Wish in a draft gets "cards from your sideboard (aka your card pool aka stuff you didn't play ...)".
- **7.26 ("exactly N").** Tabak, Jan 28, 2013, Archive feature/2013/01-28-gatecrash-update-bulletin, added a "non-functional "up to"" to cards where you may find fewer. So "exactly" has to mean something else. An inference, not a statement.

## 6. Looked like evidence against the user, but isn't

- **5.12 (after one player pays, the others are still asked).** The Japanese Planar Chaos FAQ on Shivan Wumpus says 「他のプレイヤーは選択できなくなる」 ("the other players can no longer choose"). Gatherer's version of the same note (2007-02-01) says the remaining players "still get the option", so the FAQ's line was corrected.
- **5.16 (Grip of Chaos reselects the same target).** The Scourge FAQ says reselecting "does trigger abilities that trigger on something becoming the target of a spell or ability". It doesn't speak of the same target being picked again; Sable's 2015 answer does, for the user.
- **7.3 and 2.35 ("the next time ..." effects are used up together).** The Prophecy FAQ on Shield Dancer has two of them cover "the next two times". Those are redirections: once the first applies, the second no longer has anything to apply to. An extra die or an adapt still leaves the second one something to apply to.
- **1.3 (Gaea's Liege).** The 2009 Two-Headed Giant guide calls such an ability characteristic-defining, but it only repeats the old CR rule the first report already has. Verdict unchanged (switch, 90%).

## 7. Register text to correct, whatever is decided

- 3.18: "No rule or ruling says ..." (the Onslaught FAQ does).
- revisit 4: "No ruling addresses these cases" (Lairwatch Giant's ruling and Moursund do).
- 2.32: "Noxious Vapors has no rulings" (true of Gatherer; the Planeshift FAQ answers it).
- 7.13 and 7.6: add the sources above.

## 8. Searched, nothing that changes the verdict (146 entries)

- decided_1: 1, 6-9, 12-15, 17, 19-23, 25-27, and 10, 11 (only known sources repeated)
- decided_2: 15, 18, 20-26, 34, 35, 37, 38
- decided_3: 3, 5-17, 21-26, 28, 29, 34
- decided_4: 2, 4, 11, 15-17
- decided_5: 1, 3-6, 8-12, 14, 16-20, 23, 25-29
- decided_6: 1-25
- decided_7: 1-5, 8-12, 14-25, 27-29
- revisit: 1, 2, 6, 7, 9, 11-17

Skipped as pure engine policies (43): decided_1 28-33; decided_2 1-14, 16, 17, 29-31, 33, 36; decided_3 1, 2, 32; decided_4 3, 5-10; decided_5 2, 7, 15, 21, 22; revisit 3.

## 9. Limits

- The Japanese site has many more files. I left out the Japanese versions of FAQs I read in English, the lists of misprints on Japanese cards, and most FAQs from 2011 on, which the archive has in English.
- The blog's robots.txt answered "rate limit exceeded", so I kept to one page every 7 seconds and to the searches named above.
- Tools and saved pages: arch2_tools, .../r2/arch2_mjmj, .../r2/arch2_tumblr.

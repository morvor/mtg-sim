# Skeptic A: check of inv-A.md

Written 2026-12-30. "CR" is `data/comprehensive-rules.txt` (effective 2026-11-06); card texts and rulings are from `data/`. "The archive" is
https://archive.ormos.uk, which holds copies of Wizards' own articles. I opened every source an answer rests on myself, unless this file says otherwise.

**Not blind.** SKEPTIC.md asks for my own answer before reading the investigator's. I opened inv-A.md in the same step as the briefs, so I had
seen all the answers first. The lines "My answer" are worked out again from the primary texts, but they are not independent.

## Verdicts

| Question | Investigator | Skeptic |
|---|---|---|
| A1, +2 ability with Pir and Doubling Season | SETTLED: 6 | **confirmed, SETTLED: 6** |
| A1, wither/infect counters of two players | LIKELY 85%: only that player's | **confirmed, LIKELY 85%** |
| A2, which names count | LIKELY 80%: both | **confirmed, LIKELY 80%** |
| A2, how many draws | LIKELY 85%: one for each resolved chapter III | **confirmed, LIKELY 85%** |
| A3, the Lich activated twice | SETTLED: both trigger | same answer, **downgraded to LIKELY 94%** |
| A3, cast with Muldrotha's permission | SETTLED: it triggers | same answer, **downgraded to LIKELY 87%** |
| A4, Ruham Djinn with Thran Lens | OPEN: 3/3 60% | **confirmed, OPEN: 3/3 60%**, with new evidence on both sides |
| A5, Conjurer's Ban and Null Chamber | SETTLED: can't be cast | **confirmed, SETTLED** |
| A6, Q, Stacking the Deck | SETTLED: nothing is free | **confirmed, SETTLED**, one addition |

The percentages are my judgement of how the rules staff would answer; nothing measures them. Every quotation I checked in inv-A.md is verbatim, with the right author; one date is wrong at its source (correction 2 at the end).

---

## A1, part 1. Pir, Doubling Season and a +2 ability: SETTLED, 6

**My answer:** 6. Pir's replacement effect puts the three counters, so "an effect" puts them and Doubling Season applies.

**Checked.** CR 614.16 (its history shows no edit since it was created with Ixalan, 2017); the Ixalan article of 2017-09-28; Nathan Long, signed "Magic Rules NetRep",
2018-07-10, on this exact case (https://apps.magicjudges.org/forum/topic/44425/): "the planeswalker would end up gaining six loyalty counters". He answers
officially, on the case, and under the rule as it stands today.

**Attacked.** Two texts seem to disagree. Doubling Season's ruling of 2024-11-08 (a loyalty cost's counters aren't doubled) is the case without Pir. Nathan Long's older
answer that a replacement effect "doesn't make combat damage into an effect" (2016-03-24, topic 25757) is from before 614.16. I found nothing later.

**Added.** Two more official answers show the rule at work: Callum Milne, 2017-10-03 and 2017-10-04 (topics 38648 and 38629), "this ruling has changed. Kalitas + Procession
now always makes two zombies".

## A1, part 2. Counters of two players, one player's changed: LIKELY 85%, only that player's

**My answer:** only the counters that the replacement effect itself puts are doubled.

**Checked.** Only Doubling Season and Selesnya Loft Gardens say "If an effect would put" (I searched every card text), and both speak of permanents only, so poison counters never
come into it. CR 120.3d, 120.4c, 614.1, 614.16, 805.10d and the test's arithmetic are right.

**Missed.** One more ruling for the other side: All Will Be One, 2023-02-04, simultaneous counters from combat damage "are placed as a single event" (there one player puts them all).
Nobody seems to have asked this question: nothing in the judge forum's search, or in the staff's Bluesky posts (searched in the investigator's saved feeds; every post quoted in this file I read at Bluesky itself).

### For the person who decides

**Situation.** In Two-Headed Giant you control Doubling Season and attack with Impervious Greatwurm, and the two opponents block it together with Sickle Ripper (wither, 2 damage) and
Boggart Ram-Gang (wither, 3 damage). The Ripper's controller also has Innkeeper's Talent at level 3, which doubles the counters *that player* puts, so an effect is now putting counters
and Doubling Season applies. Does it double only the Ripper's counters, or the Ram-Gang's as well?

| Reading | -1/-1 counters | For | Against |
|---|---|---|---|
| **only that player's** | **11** | Doubling Season: "it puts twice that many of **those counters**", and the effect puts only the Ripper's. CR 614.1: an effect may "completely **or partially** replace that event". Callum Milne, 2017-10-03 (https://apps.magicjudges.org/forum/topic/38613/): Winding Constrictor makes everything double *because* it "is a complete replacement, replacing all of the 'one or more counters (being) placed'"; the Talent says "If **you** would put", so it isn't. CR 120.3d: each source's controller puts its counters. | Counters from simultaneous damage are treated as one event (next row). |
| all | 14 | Vizier of Remedies, 2017-04-18: with several wither creatures it "causes only one counter fewer to be put". All Will Be One, 2023-02-04 (https://archive.ormos.uk/en/articles/feature/2023/01-27-phyrexia-all-will-be-one-release-notes): "those counters are placed as a single event". CR 614.16 speaks of "the original event being modified" as a whole. | Both cards are worded without a player, or watch one player only. |
| none | 7 | Selesnya Loft Gardens, 2012-06-01: "Any -1/-1 counters that are placed on a creature because of wither or infect are also not doubled." | Older than 614.16, whose last clause covers a replacement effect that puts the counters. |

Arithmetic: the Ripper's 2 become 4 (Talent) and then 8 (Doubling Season), plus the Ram-Gang's 3, is 11; (4 + 3) x 2 is 14; 4 + 3 is 7.

**Recommendation:** only that player's counters, **85%** (all 13%, none 2%).

---

## A2. Medomai's Prophecy with two names: LIKELY, both names (80%), one draw (85%)

**My answer:** both names count, and one resolved chapter III draws once, for whichever is cast first.

**Checked.** Card texts and rulings; CR 607.2d, 607.3, 603.7b; the Duplicant article (2013); topics 5217 and 8503; the Stack Exchange answers, now read at the API itself.
The Theros Beyond Death notes and bulletins say nothing about two names.

**Missed.**

- **Judges asked exactly this and got no answer.** "Stalking Leonin + Panharmonicon", 2017-09-20 (https://apps.magicjudges.org/forum/topic/38393/): "Do you reveal all players chosen ...? Do you
  reveal one of the players chosen ...?" The topic was closed without a reply. So the gap is real, not a lack of searching.
- CR **701.17d** gives milled cards the same "multiple answers" that 607.3 gives exiled ones. The principle isn't confined to exile, which helps "both".
- Two more rulings like Ugin's: Hofri Ghostforge (2021-04-16), with several tokens the card returns "if any of them leaves the battlefield"; Timothar, Baron of Bats (2021-11-19), likewise.
- On Stack Exchange, a comment by "CALEB F" (2020-01-14) has the same "hunch", "it only triggers once but will trigger on either one", and adds "I don't think the rules are 100% clear".

**A better second test.** Stalking Leonin is a poor one, because its cost ("Reveal the player you chose") is itself unclear with two choices. Use **Petrified Hamlet**: Strionic
Resonator copies its enters trigger; the copy resolves first and names Wasteland, then the original names Strip Mine. Both names: neither land's destroy ability can be activated.
Only the latest: Wasteland's still can.

### For the person who decides

**Situation.** Strionic Resonator copies chapter II of Medomai's Prophecy, so its controller chooses two names, first Shock and then Opt. Chapter III then says: "When you cast a spell with the
chosen name for the first time this turn, draw two cards." Does that mean both names or only the latest, and if both, does each of the two spells draw?

Cards drawn from the Prophecy when Shock and then Opt are cast: **both names, one draw: 2 (at Shock)**; both names, a draw for each: 4; only the latest: 2 (at Opt, none at Shock).

*Both names (80%) or only the latest (16%):*

- **For both.** CR 607.2d: the second ability "refers only to a choice made as a result of the first ability", and each name is one; the rule lists "the **last** chosen [value]" as a different wording. Cards that
  want only the newest choice say so: Mystic Barrier, "the last chosen direction"; Psychic Paper, "the last chosen name". Closest ruling, one delayed ability naming one thing of which there are two: Ugin, the Ineffable,
  2019-05-03 (https://archive.ormos.uk/en/articles/feature/2019/04-19-war-of-the-spark-release-notes), "the first time that **either of the tokens** leaves the battlefield".
  Yarok, 2019-07-12 (https://archive.ormos.uk/en/articles/feature/2019/06-25-core-set-2020-release-notes): "additional instances of that triggered ability are also linked to that second ability."
- **For the latest.** The text is singular. The rules spell out several answers only for exiled and milled cards; GendoIkari, 2020-01-14 (https://boardgames.stackexchange.com/questions/49964):
  "there does not seem to be a similar rule to deal with 'the chosen value' when multiple values have been chosen." Day of the Moon, which means every name, says so: "a name chosen for this enchantment".

*Given both, one draw (85%) or one for each name (15%):*

- **For one.** It is one ability, "When", and CR 603.7b lets it "trigger only once—the next time its trigger event occurs". The first spell with either name is "the first time". Ugin's ruling treats its two tokens so.
- **For each.** 603.7b exempts abilities with "a stated duration, such as 'this turn'", and those words stand in the ability; each name could have its own first time.

**Recommendation:** both names count (**80%**; something else than these two 4%), and one resolved chapter III draws once (**85%**). The same for "the chosen player" and "the chosen creature".

---

## A3. Havengul Lich: same answer, downgraded from SETTLED to LIKELY (94% and 87%)

**My answer:** every delayed ability the Lich has created triggers when the card is cast, whichever permission is used.

**Checked.** Card text and rulings; Cranial Insertion 366; CR 113.2c, 400.7h, 602.5c; Kess, The Ruinous Powers, Muldrotha.

**Why not SETTLED.** No official source speaks of two permissions. What remains is a good reading, and a reasonable judge could still dispute it:

1. The only direct answer is a columnist's. Eli Shiffrin became rules manager later, and wrote it in 2012, **four years before** CR 400.7h existed (added as 400.7g in April 2016).
2. The argument "the text has no 'this way'" is weaker than it looks. **Missed: Necromancy and nine more cards** don't say "this way" either, yet their ruling of 2022-12-08 ties the delayed ability to its own
   permission: "The sacrifice occurs only if you cast it using its own ability." When a player proposed adding "if you cast it this way", Matt Tabak answered (2026-01-24): "Clearer? Maybe, but it's **not necessary**."

**Why the answer still holds.** Those cards work differently. There a *static* ability creates the delayed ability only if its permission is used (CR 603.7g: "creates a delayed triggered
ability if that player does so"; compare 607.2h). The Lich's is created as its *activated* ability resolves (603.7a, 603.7e), so it already exists, whatever permission is used later. Tabak's own reason fits this: "If it's never set up, it can't trigger."
The Lich's has been set up. I found no other card that gives a permission for later and then says "When you cast it" without "this way", apart from Necromancy's group, so no ruling on a sister card decides it.

**Added, for the answer.** Callum Milne, 2015-12-11 (https://apps.magicjudges.org/forum/topic/23265/), on what the Lich's delayed ability looks at: "there's only one card it can possibly be referring to here: the one in the graveyard."

### For the person who decides

**Situation.** Havengul Lich (4/4) is activated twice on a Basking Rootwalla in its controller's graveyard, and the Rootwalla is cast once. Or the Lich is activated once, and the Rootwalla is cast with Muldrotha's permission instead.
Does the Lich gain the Rootwalla's "+2/+2, only once each turn" for every activation, or only for the one whose permission was used?

| Reading | Twice | Muldrotha | For |
|---|---|---|---|
| **every activation** | **8/8** | **6/6** | The Lich: "When you cast it this turn". Wizards' FAQ, 2012-01-19 (https://archive.ormos.uk/en/articles/feature/2012/01-19-frequently-asked-questions): it "creates a delayed triggered ability that triggers when you cast the creature card." Eli Shiffrin, 2012-02-20 (https://www.cranial-insertion.com/article/366), on two activations: "It doesn't matter that you end up casting it for one activation's permission and not the other - both delayed triggers fire after casting it at all". CR 603.7a, 603.7e. |
| only the permission used | 6/6 | 4/4 | CR 400.7h: other parts of an effect can find the new object "as a result of being cast **this way**". Necromancy's group, 2022-12-08 (https://archive.ormos.uk/en/articles/feature/2023/01-06-dominaria-remastered-release-notes), quoted above. Matt Tabak, 2026-01-24 (https://bsky.app/profile/wotcmatt.bsky.social/post/3md4xtxibfc2l): "The delayed trigger needs to be set up by the cast permission." Muldrotha, 2020-11-10: "you must announce which permission you're using". |

**Recommendation:** every activation, **94%** for two activations (a direct answer exists) and **87%** for Muldrotha's permission (none does).

---

## A4. Thran Lens and Ruham Djinn: OPEN, 3/3 60%

**My answer:** 3/3. Five counts of zero are equal, and no color is ahead of white. I wouldn't be surprised to be overruled.

**Checked.** Call to Arms, Custodi Squire and Soul of Ravnica; DeLaney's post at its source (2000-09-24; it says itself "this isn't the Prerelease FAQ"); nine cards have the phrase, and only Call to Arms has rulings.

**Missed.**

- **For 3/3: Tectonic Hellion**, 2019-08-23: "If everyone controls the same number of lands, everyone sacrifices two lands." Officially, equal counts mean that everybody has "the most".
- **For 3/3: Wild Dogs**, 2022-12-08 (https://archive.ormos.uk/en/articles/feature/2023/01-06-dominaria-remastered-release-notes), says what a tie is: "If no one player has more life than all other players at that time (i.e., if two or more players are tied for the most life)".
- **For 5/5: Custodi Squire's note isn't a one-off.** Wizards printed it again on 2023-07-24.
- **The question comes up far more often on another card.** No Witnesses, "Each player who controls the most creatures investigates", cast with no creatures on the battlefield: does everybody investigate, or nobody? It has no ruling
  on this either. The two decisions should fit together. (Of the nine cards with "most common color", only the five Djinns can show the difference; the others compare with an object's own color, and it has none.)

The additions pull both ways, so I leave the number where it was.

### For the person who decides

**Situation.** Thran Lens makes every permanent colorless, so no permanent on the battlefield has a color. Ruham Djinn (5/5) gets -2/-2 "as long as white is the most common color among all permanents or is tied for most
common". With all five colors at zero, is white tied for most common, or is there no most common color?

**For 3/3 (tied at zero):**

- Call to Arms, the same words, 2009-10-01: the chosen color is no longer ahead once "the number of nontoken permanents of the chosen color that player controls is **less than or equal to** the number of permanents of one of the
  other colors". (It doesn't mention zero, and on Call to Arms both readings come out alike there.)
- Tectonic Hellion, 2019-08-23 (https://archive.ormos.uk/en/articles/feature/2019/08-09-commander-2019-edition-release-notes): "If everyone controls the same number of lands, everyone sacrifices two lands."
- David DeLaney on these very Djinns, 2000-09-24, unofficial (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/o8WnO2fHmWM): "the ability checks whether there's another bar longer than Foo's bar, or whether Foo has the
  longest bar (or is tied for longest)".

**For 5/5 (nothing is most common):**

- Custodi Squire, "the most votes or tied for most votes", 2017-06-13 and again 2023-07-24 (https://archive.ormos.uk/en/articles/feature/2023/07-24-commander-masters-release-notes): "**If a choice has no votes, it can't have the most votes. If all
  choices have zero votes, the voting ability has no effect.**" The only official words about zero, though about votes.
- "Color among all permanents": no permanent has one. CR 105.2c: "A colorless object has no color." In plain English, a color that nothing has isn't common.

**Recommendation:** 3/3, **60%**; 5/5, 40%. I give the ruling on the same words slightly more weight than the one on the same number.

**What could settle it.** (1) Wizards' Invasion FAQ, a text file on media.ormos.uk that a person can open in a browser (link in inv-A.md); robots are barred there. (2) A question to Matt Tabak or Jess Dunks on Bluesky, who answer such things;
asking about No Witnesses on an empty board would help with the more common case too. I posted nothing.

---

## A5. Conjurer's Ban and Null Chamber: SETTLED, the copy can't be cast

**My answer:** it can't be cast. Both cards now ban *spells* with the name, and a copy that is cast is a spell (CR 112.1b, 601.3, 707.12).

**Attacked.** The ruling of 2006-02-01 still stands under the card and says the opposite ("A copy of a card ... isn't a card, so it can be played"). But it explains the old words "the named card", and the change is dated, official and called
functional: Amonkhet Update Bulletin, Eli Shiffrin, 2017-04-28 (https://archive.ormos.uk/en/articles/feature/2017/04-28-amonkhet-update-bulletinoracle-changes): "we decided that it was for the best to go one step further to **close this loophole**
by using 'spells with the chosen name.'" It doesn't list all fifteen cards, but nothing hangs on that, because today's text alone decides the case.

**Added.** Ward of Bones, which the bulletin does name, also still carries a ruling in the old words (2008-08-01, "can't play creature cards"). Wizards didn't clean up the rulings of these cards, so a leftover ruling is no sign of intent.

**Not checked at their source:** the older card texts at mtgprice.com and the Stack Exchange answer 64477, which I read only in the investigator's copies. Nothing rests on them.

## A6. Q, Stacking the Deck: SETTLED, nothing is cast for free

**My answer:** the copy's costs are paid as usual; the text has no "without paying its mana cost".

**Checked.** Wizards' Star Trek notes ("last modified November 4, 2026") have two notes for Q; the two on casting without paying are gone, and are word for word those of Infinite Diversity. That they got there by mistake is an inference, as the
investigator says. Nathan Long, 2026-11-05 (https://bsky.app/profile/natedogg.bsky.social/post/3mzliwipfzc25), direct: "the Glimpse still doesn't have a mana cost that you can pay, so you can't cast it." Demilich's ruling has the same template.

**Added.** "With no mana the copy can't be cast" is too broad. It can be if its total cost is {0} (a copied Ornithopter) or an alternative cost without mana is available, which is allowed here just because the spell isn't cast "without paying"; and
mana abilities may be activated while casting. A copy of a permanent spell becomes a token.

---

## Corrections to inv-A.md

1. A3: SETTLED becomes LIKELY (94% and 87%); add Necromancy's group and Tabak's posts under "Against", and the answer to them (CR 603.7g there, 603.7a and 603.7e for the Lich).
2. A3: the Lich's ruling is dated 2011-01-22 in the data, before its set existed. The text comes from Wizards' FAQ of **2012-01-19**.
3. A2: "I found no ruling or release note at all" is right, but add the unanswered judges' topic 38393 and CR 701.17d; replace the Stalking Leonin test with Petrified Hamlet.
4. A4: add Tectonic Hellion, Wild Dogs and the 2023 reprint of the Custodi Squire note, and No Witnesses on an empty board as the commoner case.
5. A6: narrow "With no mana: the copy can't be cast".

## Refused or left alone

- **media.ormos.uk** and **web.archive.org**: not opened, as instructed.
- **Stack Exchange API**: worked for the answers and a few searches, then answered "error code: 1015" (rate limit). I stopped; my searches for "most common color", Conjurer's Ban and Havengul Lich there were not done.
- **narkive.com** (a Usenet mirror with a thread "thran lens"): its robots.txt returned 503 twice, so I left the site alone.
- **tappedout.net**: search results show a question there on Thran Lens with these cards and one on Gor Muldrak. The site is on the leave-alone list; not opened. A person could read them, but they are not official.
- Google Groups' search is disallowed by its robots.txt; I read only the one thread. Another rules program's GitHub issue on Medomai's Prophecy appeared in a search and was not opened.
- While looking for the two sections of worker-session.md I saw the first lines of some others, and the repository's CLAUDE.md is always in my context. Neither says anything about these questions. The repository was not changed.

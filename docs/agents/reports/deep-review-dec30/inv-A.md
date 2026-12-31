# Investigator A: answers to QA.md

Written 2026-12-30. Rule numbers are those of `data/comprehensive-rules.txt` (effective 2026-11-06); Oracle texts and
rulings are from `data/`. Everything quoted here was read at its source (Stack Exchange through its API). "The archive" is
https://archive.ormos.uk, which holds copies of Wizards' own articles.

Who the quoted people are:

- **Matt Tabak** (bsky wotcmatt), **Jess Dunks** (bsky wotcjess), **Eric Levine** (bsky raginglevine.com): Wizards' staff.
- **Nathan Long**: answered as "Magic Rules NetRep" on the judge forum; now answers daily on Bluesky (natedogg), not as staff.
- **Callum Milne**: moderator who gave the official answers in the judge forum's Rules Q&A in 2015-2017.
- **Eli Shiffrin**: Cranial Insertion author in 2012, later Magic's rules manager; wrote the April 2017 bulletin used in A5.
- **David DeLaney**: Usenet rules expert, later co-compiler of Wizards' own FAQs (Odyssey to Mirrodin), named in the CR's credits.

| Question | Verdict | Answer |
|---|---|---|
| A1, first part | SETTLED | 6 counters |
| A1, second part | LIKELY, 85% | only the counters of the player whose counters were changed |
| A2, which names | LIKELY, 80% | both names count |
| A2, how many draws | LIKELY, 85% (given both count) | one draw in all for each resolved chapter III |
| A3 | SETTLED | every delayed ability triggers, whichever permission is used |
| A4 | OPEN | 3/3 60%, 5/5 40% |
| A5 | SETTLED | the copy can't be cast; the 2006 ruling is outdated by a dated functional change (2017-04-28) |
| A6 | SETTLED | nothing is cast for free; the copy's costs are paid as usual |

---

## A1 (id 129). Doubling Season with Pir; and counters put by two players

### Part 1: a +2 loyalty ability with Pir and Doubling Season

**Texts.** Doubling Season: "If an effect would put one or more counters on a permanent you control, it puts twice that many
of those counters on that permanent instead." Pir: "If one or more counters would be put on a permanent your team controls,
that many plus one of each of those kinds of counters are put on that permanent instead."

**Readings.** (a) 6: Pir makes 2 into 3, then Doubling Season doubles all 3. (b) 4: Doubling Season doubles only the counter Pir
added. (c) 3: Doubling Season never applies, since the event began as a cost.

**For (a).**

- CR 614.16: "... These replacement effects apply if the effect of a resolving spell or ability creates a token or puts a counter
  on a permanent, and they also apply if another replacement or prevention effect does so, even if the original event being
  modified wasn't itself an effect." Created with Ixalan (2017), not edited since (history at api.academyruins.com).
- CR 616.2: "A replacement or prevention effect can become applicable to an event as the result of another replacement or
  prevention effect that modifies the event."
- Wizards, Ixalan rules changes, 2017-09-28
  (https://archive.ormos.uk/en/articles/feature/2017/09-28-ixalan-comprehensive-rules-changes): the rule covers "some weird cases
  where Doubling Season may or may not double the counters and tokens."
- **Deciding.** Nathan Long, signed Magic Rules NetRep, 2018-07-10, on this very question
  (https://apps.magicjudges.org/forum/topic/44425/): "In the stated case, the planeswalker would end up gaining six loyalty
  counters (the ability would add 2, Pir adds one, then Doubling Season gets to apply and it ends up gaining six counters)."
- Callum Milne, 2017-10-03 (https://apps.magicjudges.org/forum/topic/38613/), same case with Winding Constrictor: it "is a complete
  replacement ... As such, Doubling Season would double everything, not just the one additional counter."

**Against.** Doubling Season's ruling of 2024-11-08 says a loyalty cost's counters aren't doubled "because those counters are put on
as a cost, not as an effect". That is the case without Pir; it doesn't contradict 614.16. Because Doubling Season can't apply
before Pir has, there is no order in which it doubles first (that would give 2 x 2 + 1 = 5).

**Verdict: SETTLED, 6.** Still right under today's CR (614.16 unchanged).

**Test.** Pir, Doubling Season, a planeswalker with 3 loyalty and a +2 ability: afterwards 9 loyalty (6 added). The other readings
give 7 and 6. Controls: Doubling Season alone, 5 loyalty; Pir alone, 6.

### Part 2: two players' wither or infect counters, only one player's changed

**Limits.** "If an effect would put ... counters" stands only on Doubling Season and Selesnya Loft Gardens, and both speak of
permanents. Poison counters on a player are therefore never doubled by them; the question arises only for -1/-1 counters.

**Texts.** Vorinclex and Innkeeper's Talent (level 3): "If **you** would put one or more counters on a permanent or player, put twice
that many of each of those kinds of counters ... instead." CR 120.3d, 702.80a, 702.90c: the source's **controller** puts the counters.
CR 120.4c: damage's results are "modified by replacement effects that interact with those results (such as life loss or
counters)". Damage results alone aren't an effect: Selesnya Loft Gardens, 2012-06-01, "Any -1/-1 counters that are placed on a
creature because of wither or infect are also not doubled."

**Readings.** (a) Only that player's counters become counters put by a (replacement) effect, so only they are doubled. (b) The
whole event has been modified by a replacement effect, so all of its counters are doubled. (c) None.

**For (a).**

- The wording: "If **an effect** would put ... **it** puts twice that many of **those** counters". What the replacement effect puts is that
  player's counters. The other player's are still put by the rules of damage.
- CR 614.1: a replacement effect may "completely or partially replace that event". The official answer on Winding Constrictor (topic
  38613, above) turns on exactly this: Doubling Season doubles everything there *because* Constrictor's is "a complete
  replacement, replacing all of the 'one or more counters (being) placed'". An effect that speaks of "you" replaces only what
  you would put.
- Vorinclex, 2021-02-05: "Unlike many similar effects, Vorinclex cares deeply about who is putting the counters on the permanent or
  player".

**For (b).** Effects in the passive voice treat simultaneous damage as one event: Vizier of Remedies, 2017-04-18, "If multiple creatures with
wither and/or infect deal damage to a creature at once, Vizier of Remedies causes only one counter fewer to be put on that
creature." 614.16 speaks of "the original event being modified" as a whole.

**Against (c).** 614.16's last clause. Nathan Long's older statement that replacement effects don't make combat damage an effect
(2016-03-24, https://apps.magicjudges.org/forum/topic/25757/) is from before 614.16 existed.

**Not found.** No source asks this question: not the judge forum, the staff's Bluesky feeds, or the release notes. The Secrets of
Strixhaven bulletin (2026-04) touched Doubling Season only for Sagas, by making their entering with lore counters an intrinsic
ability; it left 614.16 alone.

**Verdict: LIKELY, 85% for (a);** (b) about 13%, (c) about 2%.

**Test.** Two players' creatures can block one attacker only when they share a team (805.10d; in a free-for-all 802.4a forbids it), so play
Two-Headed Giant. P0 has Doubling Season and attacks with Impervious Greatwurm (16/16). Teammates P2 and P3 block it with Sickle Ripper
(2 power, wither) and Boggart Ram-Gang (3 power, wither). P2 has Innkeeper's Talent at level 3. -1/-1 counters:
**(a) 11** = 2x2x2 + 3; (b) 14 = (2x2 + 3) x 2; (c) 7. Contrasts, each in place of the Talent:

- nothing: 5 (Doubling Season doesn't apply to damage alone);
- P0 has Winding Constrictor (passive voice, so the whole event is replaced: 5 + 1 = 6): 12;
- P0 has Vorinclex (both opponents' counters are replaced, halved and rounded down: 1 and 1): 4.

---

## A2 (id 130). Medomai's Prophecy with two names; "the chosen player", "the chosen creature"

**Texts.** "II - Choose a card name. III - When you cast a spell with the chosen name for the first time this turn, draw two cards."
Rulings (2020-01-24): with no name chosen, chapter III "creates a delayed triggered ability that can't possibly trigger"; "If lore
counters are removed from a Saga, the appropriate chapter abilities will trigger again when the Saga receives lore counters."

**Readings.** Which name: (a) both; (b) only the latest; (c) something else, e.g. undefined. How many draws, if both count:
(1) one in all for each delayed ability; (2) one for each name.

**For (a), both names.**

- CR 607.2d: "If an object has an ability printed on it that causes a player to 'choose a [value]' and an ability printed on it that
  refers to 'the chosen [value],' 'the last chosen [value],' or similar, those abilities are linked. The second ability refers only to
  a choice made as a result of the first ability." Each of the two names is such a choice, and the rule itself lists "the last chosen"
  as a *different* wording.
- Cards on which only the newest choice counts say so: Psychic Paper ("its name and creature type are **the last chosen name** and
  creature type"), Mystic Barrier, Teyo, Geometric Tactician, Triarch Stalker, Sanctuary Blade, Chromatic Armor, Koh and others.
  Wizards on Duplicant, July 2013
  (https://archive.ormos.uk/en/articles/feature/2013/07-12-magic-2014-update-bulletin-3): several answers were impossible there, and
  "this was solved by having Duplicant get the power, toughness, and creature types of the **last** creature card it exiled."
- Several resolutions stay linked: Panharmonicon (2021-03-19), Katara (2025-10-02) and others: "additional instances of that triggered
  ability are also linked to that second ability"; Strionic Resonator (2018-03-16) says the same of copies.
- **Closest official parallel**, one delayed ability that names a single thing of which there are two: Ugin, the Ineffable, "When **that token** leaves
  the battlefield, put the exiled card into your hand". Ruling 2019-05-03, with two tokens: "You'll put that card into your hand **the first time
  that either of the tokens** leaves the battlefield."
- The parallel for exiled cards: CR 607.3, "the ability refers to each of the exiled cards ... it gets multiple answers"; and for *names*
  the Cloud, Midgar Mercenary ruling (2025-06-06): Strata Scythe counts each land "with the same name as **either** of the exiled cards."
  NetRep answers in the same sense: https://apps.magicjudges.org/forum/topic/5217/ (Spellweaver Helix, 2013) and /8503/ (Parallel
  Thoughts, 2014: "You'll get a card from each pile.").
- This exact question, community answer only (https://boardgames.stackexchange.com/questions/49964, 2020-01-14, user ikegami):
  "'the chosen name' means 'a name chosen for the linked ability'" ... "the ability can resolve at most once per turn".

**Against (a).** CR 607.3 is limited to exiled cards, and no rule says the same of choices (another answer on that page points this out).
"The chosen name" is singular, and people tend to expect a new choice to replace the old one. Day of the Moon, which means every name, says
so ("a name chosen for this enchantment").

**One draw or two.** For one: the trigger event is casting "a spell with the chosen name for the first time this turn"; with two names, the first
spell with either name is the first time. It is one ability, it says "When" and not "Whenever", and CR 603.7b lets a delayed ability trigger only
once unless it has a stated duration. Ugin's ruling above treats a single delayed ability with two objects in just this way. For two: 603.7b's
exception ("such as 'this turn'") could be read into "for the first time this turn", with each name having its own first time.

**Verdict: LIKELY.** Both names count: 80% (only the latest 16%; something else 4%). Given both, one draw in all: 85%.
No official source answers either point directly; I found no ruling or release note at all about two *choices* by one object.

**Real cards on which this can happen** (plain "the chosen ...", chosen by an ability that can resolve more than once):

| Card | Chosen | How it repeats | Consequence if both count |
|---|---|---|---|
| Stalking Leonin | player (secretly) | enters trigger: Panharmonicon, Yarok, Strionic Resonator | its ability can exile an attacker of either player |
| Zenos yae Galvus | creature | enters trigger, likewise | either creature leaving transforms it |
| Shinryu (Zenos's back face) | player | "As this creature transforms": again at each transformation | wins when either player loses |
| Petrified Hamlet | land card name | enters trigger (Ancient Greenwarden, a copy) | both lands' other abilities are stopped, both tap for {C} |
| A Killer Among Us | creature type (secretly) | enters trigger, or a copy | a token of either type gets the bonus |
| Imprison This Insolent Wretch | player (scheme) | set-in-motion trigger, copied | both players' permanents stay tapped |

**Test.** Copy chapter II's trigger with Strionic Resonator; name Shock, then Opt; let chapter III resolve; cast Shock, then Opt.
Cards drawn from the Prophecy: **both names and one draw: 2, at Shock**; both names, one draw each: 4; only the latest name: 0 at
Shock, 2 at Opt. A variant: Shock is cast in the upkeep, before chapter III resolves, and Opt afterwards: 0 with one draw in all (Opt isn't the first
time), 2 with one draw for each name. Second test: Stalking Leonin with Panharmonicon, choosing P1 and then P2: an attacker controlled by P1 is exiled
(both) or not (latest).

---

## A3 (id 131). Havengul Lich activated twice, or the card cast by another permission

**Text** (checked): "{1}: You may cast target creature card in a graveyard this turn. When you cast it this turn, this creature gains all
activated abilities of that card until end of turn." In 2012 it read "When you cast **that card** this turn".

**Readings.** (a) Every delayed ability triggers, whichever permission is used. (b) Only the one whose permission was used.

**For (a).**

- The text has no "this way". Ruling 2011-01-22: the ability "creates a delayed triggered ability that triggers when you cast the creature
  card."
- Direct answer: Eli Shiffrin, Cranial Insertion, 2012-02-20 (https://www.cranial-insertion.com/article/366), two activations on Steel
  Hellkite: "It doesn't matter that you end up casting it for one activation's permission and not the other - both delayed triggers
  fire after casting it at all, and the Lich gains two abilities with identical wording. They are still separate abilities, though, and
  each can be activated once."
- CR 113.2c ("If an object has multiple instances of the same ability, each instance functions independently") and 602.5c.
- Cards that mean only their own permission say "this way": The Ruinous Powers ("When you cast a spell this way"), and Kess's ruling of
  2019-06-14 (another permission: "Kess's effect doesn't apply").

**Against (a).** CR 400.7h lets other parts of an effect find the new object "as a result of being cast **this way**"; read strictly, the
Lich's effect could then not follow a card cast by Muldrotha's permission. But the trigger is the casting of the *card*, and its
effect asks for "that card" as it was in the graveyard (ruling 2019-10-04), so it needn't find the new object. Muldrotha's ruling (you
announce which permission you use) limits only effects tied to their own permission.

**Verdict: SETTLED for (a)** by the Oracle text with its ruling. My confidence: about 98% for two activations, about 94% for Muldrotha's permission.

**Test.** Lich (4/4) activated twice on Basking Rootwalla ("{1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.") in the
graveyard; cast it. Two instances, each usable once: the Lich can become **8/8** (reading b: 6/6). Second test: activate once, then
cast the Rootwalla with Muldrotha's permission: the Lich gains the ability and can be **6/6** (reading b: stays 4/4).

---

## A4 (id 132). Thran Lens and Ruham Djinn: no permanent has a color

**Texts.** Thran Lens: "All permanents are colorless." Ruham Djinn, 5/5: "This creature gets -2/-2 as long as white is the most common color among all
permanents or is tied for most common." The same words stand on four more Djinns; the Djinns have no rulings. CR 105.1: five
colors. CR 105.2c: "A colorless object has no color."

**Readings.** (a) 3/3: every color counts zero, so white is tied for most common. (b) 5/5: a color that no permanent has isn't
"most common", not even tied.

**For (a), 3/3.**

- Call to Arms has the same phrase ("the most common color among nontoken permanents ... tied for most common"), and its official ruling
  (2009-10-01) explains it as a comparison of five counts: "The game continually counts the number of nontoken permanents of each color
  the chosen player controls. Multicolored ones are counted for each of their colors; colorless ones are ignored. The moment the number
  ... of the chosen color ... is less than **or equal to** the number of permanents of one of the other colors", the condition is met. By
  that arithmetic, equal counts are a tie, and 0 = 0. (The ruling doesn't mention zero; on Call to Arms itself both readings give the same
  result there.)
- David DeLaney, 2000-09-24, on exactly these cards
  (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/o8WnO2fHmWM): "Think of this as a bar graph with five bars on it ... the
  ability checks whether there's another bar longer than Foo's bar, or whether Foo has the longest bar (or is tied for longest)". With five
  empty bars none is longer. Not official and silent on zero; DeLaney had checked the text against Wizards' prerelease FAQ.

**For (b), 5/5.**

- Custodi Squire, official ruling of 2017-06-13, on "each card with the most votes or tied for most votes": "**If a choice has no votes, it
  can't have the most votes. If all choices have zero votes, the voting ability has no effect.**" The only official statement I found about
  "the most ... or tied for most" when everything is at zero. It is about votes, not colors.
- Rulings treat "a color among permanents" as one that some permanent has: Soul of Ravnica (2014-07-18), "count the number of colors among
  permanents you control ... You'll draw between zero and five cards". With none present, there is no most common one among them.
- Ordinary English.

**Verdict: OPEN. 3/3 60%, 5/5 40%.** The two official analogies point opposite ways. I give more weight to the ruling on the same words than to
the one on the same number.

**What could settle it, by a person's hand.** Wizards' official Invasion FAQ survives as a text file linked from
https://archive.ormos.uk/sets/invasion ("official Invasion FAQ text file"). The file's own host (media.ormos.uk) disallows all robots, so I
didn't open it. Somebody could open that link in a browser and read its passage on "most common color". The archive's article page of
the same FAQ has no body. The link:
https://media.ormos.uk/22/bb/22bbbd03fb077a89c6760295e723b9735629e5be5cc83f4544c141b45a4fd36f.txt

**Test.** Thran Lens, Ruham Djinn and lands on the battlefield: **3/3** (tied at zero) or 5/5. Controls: without the Lens, the Djinn alone is
the only white permanent, 3/3; without the Lens and with two blue permanents, 5/5.

---

## A5. Conjurer's Ban and Null Chamber against a copy of a card with the chosen name

**Texts today.** Conjurer's Ban: "Choose a card name. Until your next turn, **spells** with the chosen name can't be cast and **lands** with the
chosen name can't be played." Null Chamber: "**Spells** with the chosen names can't be cast and **lands** with the chosen names can't be played."

**The ruling in question** (2006-02-01): "Conjurer's Ban only affects cards. A copy of a card (for example, one created by Eye of the Storm isn't
a card, so it can be played." It explains the old wording: "Name a card. Until your next turn, **the named card** can't be played."
(old text still shown at https://www.mtgprice.com/sets/Guildpact/Conjurer's_Ban; Null Chamber at
https://www.mtgprice.com/sets/Mirage/Null_Chamber: "The named cards can't be played.").

**The dated change (deciding).** Wizards, Amonkhet Update Bulletin - Oracle Changes, by Eli Shiffrin, **2017-04-28**, section "Can't Cast Spells or
Play Lands (**Functional**)" (https://archive.ormos.uk/en/articles/feature/2017/04-28-amonkhet-update-bulletinoracle-changes):

> "Meddling Mage stops players from casting the named card. But did you know that it doesn't stop copies of the named card, like those Isochron
> Scepter creates, from being cast? ... we decided that it was for the best to go one step further to **close this loophole** by using 'spells
> with the chosen name.' This lines up **all references** to things that players 'can't cast' to now refer to 'spells,' and not 'cards.' ... This
> series of changes affects fifteen cards ... Some cards now prevent Isochron Scepter copies from being cast".

The bulletin names Meddling Mage and Ward of Bones as examples and doesn't list all fifteen, but both our cards now have exactly the new
wording for spells and for lands.

**The rules agree.** CR 601.2a (the copy goes to the stack with "all the characteristics of ... the copy of a card"), 112.1b (a copy of a card that
is cast "is a spell as well"), 601.3 (a player can begin to cast only if "no rule or effect prohibits" it), 707.12.

**Prepared copies.** By CR 723.3 a prepare spell can be cast only as a copy, and 723.5 with the Secrets of Strixhaven ruling
(2026-03-20: "you may choose the alternative prepare spell's name") lets a player name it; naming it would do nothing if copies escaped the ban.
Community answer in the same sense for Meddling Mage: https://boardgames.stackexchange.com/questions/64477 (2026-05-07, accepted).
Matt Tabak (2026-04-01, https://bsky.app/profile/wotcmatt.bsky.social/post/3miff4tjegk2n) says the prepared copy "is a copy and in no way a
card": under the *old* wording it would have escaped.

**Against.** Only that the 2006 ruling is still in the rulings data (as of 2026-12-24). Nothing I found after 2017 repeats it.

**Verdict: SETTLED.** A copy with the chosen name can't be cast, and the ruling of 2006-02-01 **is outdated by a dated functional change of
2017-04-28**. Copies put directly onto the stack (storm, Fork) aren't cast, so they aren't affected.

**Test.** Isochron Scepter with Shock imprinted; Conjurer's Ban naming Shock; activate the Scepter: the copy can't be cast and ceases to exist
(704.5e), nobody is dealt damage (old wording: 2 damage). The same with Null Chamber. And a prepared creature whose prepare spell is named: the copy
stays in exile and can't be cast, while the creature card itself can still be cast.

---

## A6. Q, Stacking the Deck

**Text.** "When Q enters, shuffle your library, then exile cards from the top of your library until you exile a nonland card. That nonland card gains
'Exile a card from your hand: Create a copy of this card. **You may cast the copy.** Activate only during your turn and only if this card is
exiled.'" Nothing in it says "without paying its mana cost".

**Where the odd rulings come from.** Q's two rulings on casting without paying (dated 2026-10-07: "If the card has {X} in its mana cost, you must
choose 0 ..." and "If you cast a spell 'without paying its mana cost,' ...") are word for word those of **Infinite Diversity** in the same release
notes, whose text does say "You may cast the copies without paying their mana costs". Wizards' own page of the Star Trek release notes
(https://magic.wizards.com/en/news/feature/star-trek-release-notes, "last modified November 4, 2026") **no longer has them for Q**: only "You cast the
copy while the activated ability of the exiled card is resolving ..." and "If you don't want to cast the copy, you can choose not to ..." remain.
Gatherer and Scryfall still showed all four on 2026-12-30. That they were copied there by mistake and then removed is my inference; no
announcement says so.

**Direct answer.** Nathan Long, Bluesky, 2026-11-05, Q exiling Glimpse of Tomorrow
(https://bsky.app/profile/natedogg.bsky.social/post/3mzliwipfzc25): "No, you won't be able to. ... the Glimpse still doesn't have a mana cost that you can
pay, so you can't cast it." With an alternative cost such as As Foretold's one could (next post). If casting were free, the Glimpse
could be cast (118.6a).

**Same template, official rulings that you pay.** Demilich (2021-07-23): "You must pay all normal costs for casting the copy." Nashi, Moon's Legacy
(2023-05-12): "Because you're paying the spell's costs, if the spell has {X} in its mana cost, you may choose its value as normal." Garth One-Eye
(2021-06-18): "You must pay the costs for the chosen card". CR 707.12, 601.2f-h.

**Verdict: SETTLED.** No free casting; the two rulings don't fit the card.

**What the card does.** With enough mana: the controller pays the copy's cost as the ability resolves and casts it; {X} is chosen and paid as usual. With
no mana: the copy can't be cast and ceases to exist at the next check of state-based actions (704.5e); the card exiled from hand is spent all the
same. The exiled card keeps its ability.

**Test.** Q's exiled card is Shock. With {R} available: exile a card from hand, pay {R}, 2 damage. With no mana: the card from hand is exiled,
no copy is cast, no damage. With Blaze ({X}{R}) and four mana: X = 3 is allowed (the misplaced ruling would force X = 0).

---

## Refused, blocked or left alone

- **media.ormos.uk**: its robots.txt disallows every robot, so the official Invasion FAQ text file (A4) was not opened.
- **web.archive.org**: the connection was refused by this machine's network; not tried again or worked around.
- **Stack Exchange API**: after several queries it answered "too many requests from this IP"; I stopped. Its searches for Conjurer's Ban and Thran
  Lens therefore have no result.
- Sites on the leave-alone list and other rules programs' issue pages that appeared among search results were not opened.
- I printed docs/agents/worker-session.md whole, although the brief names only two of its sections, and lines 145-166 of worker.md; nothing there
  bore on these questions. I saw the file names QB/QC/QD.md but opened none. The repository was not changed.

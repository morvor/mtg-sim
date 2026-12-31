# Skeptic's check of B1–B6 (skeptic SB)

## Part 1. My own answers, written before opening inv-B.md

Read for them: the Oracle texts and every ruling of the six cards, of the cards with the same template, the CR (Nov 6, 2026) rules
named, their history (api.academyruins.com), the Outlaws, Reality Fracture and Star Trek bulletins, the Outlaws release notes, the
first Magic Rules Blog. Nothing of what this project chose was read. (While finding the section "Outside sources" in
worker-session.md I saw a fragment of its line 15, "Never change a reading the user decided…"; it states no reading.)

- **B1.** Each activation makes its own delayed trigger with its own "that color": the Boa destroys creatures of either named color
  (a creature of both colors is hit by both triggers). Near settled for the Boa. In general an effect, delayed trigger or emblem that
  has been made keeps the value it was made with; only texts saying "the last chosen …" look at the current choice. LIKELY ~90%.
- **B2.** OPEN, leaning (60%) to "only while the spell is being cast": the splice reveal isn't itself a cost (702.47a, 601.2b), so the
  cost sentence of 701.20a doesn't literally reach it, and the card isn't needed once the spell has its text.
- **B3.** No: choosing B alone would make A's card an illegal target, which 115.7d forbids ("must not cause any unchanged targets to
  become illegal"); the copy is itself a spell and Twincast says "choose new targets". Player and card change together (115.7e) or not at
  all. A target that was already illegal may stay. LIKELY ~88%: 707.10c doesn't repeat that clause.
- **B4.** OPEN, leaning (55–60%) yes: 608.2i asks only for information about an earlier action, and making a copy takes no action on the
  saddler. Against: 109.2 (a "creature" is a permanent on the battlefield) and 608.2d; older rulings on Metzali and Sakashima's Protege
  limit such a choice to creatures still there, both from before the look-back rule (Sept 2021).
- **B5.** One search for up to N cards in all, entering together, one shuffle (701.23h; Clarion Ultimatum's and Sylvan Primordial's
  rulings; the Reality Fracture bulletin). N counts players, you included, who controlled a permanent as it was destroyed; indestructible
  or regenerated permanents don't count, ones exiled instead of dying do. SETTLED, but for the case of nothing destroyed (may still
  search, must shuffle: LIKELY).
- **B6.** The caster chooses the order (608.2g's last sentence, new on Nov 6, 2026): SETTLED. Each card is chosen as the player goes, not all
  before the first: LIKELY ~87% (Etali, Chandra Ablaze).

## Part 2. The investigator's answers checked at their sources

(Written question by question, B4 first because it is the closest call. "Verbatim" = compared by me with the source page or the data
file. R = Wizards ruling in data/rulings.jsonl.gz.)

### B4 (id 136). Calamity, saddler gone: **confirmed, LIKELY 70% yes; two of its arguments corrected, neighbours added**

**Checked.** 608.2i, its history (609.8 with Midnight Hunt, Sept 2021; rewritten with Bloomburrow, Aug 2024), 109.2, 608.2d and 608.2h:
verbatim. R Luxurious Locomotive 2024-04-12, Knight-Errant of Eos 2023-04-14, Adrestia 2024-07-05, Lethal Scheme 2022-04-29, Cadric
2022-09-09, Molten Echoes 2020-04-17, Golden Argosy 2022-09-09, Metzali 2018-01-19: verbatim. Cranial Insertion, "Horsing Around", 6 May
2024: verbatim, by Carsten Haese ("a former Level 2 judge … retired from active judging"); the German and French editions give the same
answer; the "may be out of date" note is put on every old article automatically; the column stopped on 14 July 2025 (article 4422), so
the answer was never looked at again. Wizards' own sitemap lists no Bloomburrow bulletin, and I found no official explanation of the rewrite.

**Corrected.**
1. *Sakashima's Protege* is quoted by half, and the missing half changes its weight. In full (2020-11-10): "If Sakashima's Protege somehow
   enters the battlefield at the same time as another creature, it can't become a copy of that creature. You may choose only a creature
   that's already on the battlefield and entered the battlefield this turn." It is the sentence that some 40 clones carry (Clone,
   2025-10-02, the same) and is about creatures entering *together*. Its words do say "on the battlefield", but nobody was asked about a
   creature that has left, and it is ten months older than the look-back rule. So "an official ruling on a near-identical wording points
   the other way" is too strong.
2. The judge column didn't merely precede "the present form" of the rule. In May 2024 the older 609.8 was in force, and it was *wider*: "If
   such an effect refers to an object or group of objects, those objects don't need to be currently in the zone they were in at the time of
   the action". The column went against that text too, or (more likely, as it isn't mentioned) overlooked it.

**Missed by the investigator.**
- **Twilight Diviner** (Lorwyn Eclipsed, 2026-01-23) is the nearest later card: "Whenever one or more other creatures you control enter, if
  they entered or were cast from a graveyard, create a token that's a copy of one of them." Again an untargeted choice among creatures
  picked out by a past event, used only to be copied. Its four rulings and the release notes don't say what happens if the creature has
  left. Whatever is decided for Calamity should be checked against it ("one of them" points at known objects, so 608.2h speaks for yes there
  more strongly than for Calamity).
- For NO: **Orvar, the All-Form**, R 2021-02-05: "Ignore any target of the spell that has left the battlefield by that point. … no token will
  be created." But that rests on 115.9b ("its last known information is not used"), a rule for "[spell] that targets" only.
- For YES: **Backdraft** (Oracle: "Choose a player who cast one or more sorcery spells this turn. Backdraft deals damage to that player equal to
  half the damage dealt by one of those sorcery spells this turn"): it can only work if a choice may fall on objects that are gone.
- The old and new text both speak of *an effect that needs information*, not of counting, and the 2024 clause "not taking any actions on
  those objects" only makes sense for effects that pick out particular objects. That clause came one set after the saddle cards; of these only
  Calamity does nothing to the saddler (The Gitrog sacrifices it, Rambling Possum returns it, Fortune exiles it). My inference, no source.
- Printed texts in eight languages (Gatherer, live today): all "choose a nonlegendary creature that saddled it this turn"; none adds "on the
  battlefield" or "you control". Gatherer has no newer ruling. Silent: release notes, mechanics article, handoff documents, every bulletin in
  Wizards' sitemap, 3324 staff posts, judge forum, judge blogs, two wikis.

**Verdict: LIKELY 70% (yes, it can be chosen and is copied as it last existed).** After correction 1 the "no" side has the general rule 109.2, one
unofficial answer that doesn't name the look-back rule, and one official ruling with the same sentence shape, Metzali's ("Choose a creature at random that
attacked this turn. Destroy that creature."), which is older than that rule and about a card that then acts on the creature. It stays short of settled because
no official text applies 608.2i to a *choice*. (I listed every untargeted "choose … that … this turn" and
all 79 rulings on choosing something that is or isn't on the battlefield any more: only Calamity, Metzali and Backdraft have such a choice, and only
Metzali's ruling speaks of one that is gone.)

**For the person who decides**
*Situation.* You tap Grizzly Bears to saddle Calamity, Galloping Inferno and attack. In response to Calamity's ability your opponent kills the
Bears with Lightning Bolt. Do you still get the two attacking Bears tokens, or nothing?
- *For yes.* CR 608.2i: "If such an effect requires information from the game about an object …, and that effect is not taking any actions on
  those objects, they don't need to be currently in the zone they were in at the time of that previous game state or action". Wizards on a card
  of the same set, Luxurious Locomotive, 2024-04-12: it "counts each creature that crewed it this turn, including creatures that are no longer
  on the battlefield as the ability resolves." Copying a creature that is gone is normal (Cadric, Soul Kindler, 2022-09-09: "use its copiable
  characteristics as it last existed on the battlefield").
- *For no.* Cranial Insertion, 6 May 2024 (https://www.cranial-insertion.com/article/4225), on this very card: "No creature matching that
  description is present on the battlefield at that time, so you can't choose such a creature, and the rest of the ability doesn't do
  anything." CR 109.2: "a creature" without a zone "means a permanent of that card type or subtype on the battlefield". The rulings for
  "yes" count creatures or check a condition; none lets a player *choose* one that is gone. The one official ruling on such a choice, Metzali, Tower of
  Triumph, 2018-01-19, speaks of survivors: "You'll choose a creature at random that attacked this turn and has survived combat damage."
- *Recommendation:* yes, 70%. It is the literal reading of the rule that was written for looking back; the only published "no" doesn't
  mention that rule. Worth one question to the rules team.
*Test:* as the investigator's (yes: P1 takes 4 + 2 + 2 = 8; no: 4), plus Twilight Diviner with a reanimated Grizzly Bears killed in response.

### B3 (id 135). New targets for a copy: **confirmed, SETTLED** (my own 88% goes up)

**Checked.** 115.7d, 115.7e, 707.10c: verbatim. History in the old rulebooks (dated headers read): the copy rule first in Planar Chaos (1 Feb 2007,
503.10b), the general rule first in Worldwake (1 Feb 2010, 113.6c), the clause "and must not cause any unchanged targets to become illegal"
first in Mirrodin Besieged (4 Feb 2011, 114.6c; the copy at hand is byte for byte the one served by academyruins today). Matt Tabak, February
2011 Update Bulletin, 27 Jan 2011: verbatim, and about exactly this shape (Searing Blaze: change only the player and the creature "become[s] an
illegal target. This rule now prevents that weirdness"). R Daring Thief 2014-04-26, Shifting Loyalties 2014-11-24, Twincast 2021-03-19, Mirari
2004-10-04, Cmdr. Troi 2026-10-07: verbatim. Callum Milne, 24 June 2018, topic 44058: verbatim, names Twincast.

**Attacked.** 707.10c is the more special rule and lacks the clause. That doesn't help: both rules apply together, a copy of a spell "is itself a
spell" (707.10), Twincast uses the words "choose new targets" that 115.7d is about, 115.7e judges the *final set*, and the two 2014 rulings say
"or perhaps copy it and choose new targets for the copy". Of the 258 ruling texts on changing or choosing targets I read the roughly 80 that speak of
legal or illegal targets: none contrary.

**Missed, all in favour.** R Spellskite 2020-08-07 ("If changing one target of a spell or ability to Spellskite would make other targets of that
spell or ability illegal, that target can't be changed to Spellskite") and Mizzium Meddler 2015-06-22: the same principle even where the rule
(115.7a–b) doesn't spell it out. For the second half (an illegal target may stay while another is changed) there is a direct case: Cranial
Insertion, 6 Jan 2025 (Justin Hovdenes, https://www.cranial-insertion.com/article/4340), Twincast on Kolaghan's Command: "it just keeps the
illegal target. He can still change the target for fourth mode." (Unofficial.)

**Sub-case** (A's card is already gone, only the player is changed): allowed, 93%: agreed; the clause speaks of targets that "become" illegal.
Test situation: correct as given. (The number of targets can't be changed, so "B and no card" isn't open to the copy's controller either.)


### B2 (id 134). How long a spliced card stays revealed: **confirmed, a little lower: LIKELY 75% only while the spell is cast**

**Checked.** 702.47a–e, 701.20a, 601.2b, 702.49b, 702.57b, 702.94b: verbatim. Rule history at academyruins and in the old rulebooks: verbatim (the
sentence on costs isn't in the Champions and Betrayers rules, and is in Ninth Edition's of 1 Aug 2005; the edits of 2019 and 2024 name triggers and
hidden-zone activations, not splice). Eli Shiffrin 25 Apr 2019; John Carter 18 Sept 2004, 2 July 2005 and 21 Jan 2006; David DeLaney 26 July 2007;
Cranial Insertion no. 19 (30 May 2005); the six R on reveal costs: verbatim, right authors and dates. Shiffrin's sentence is about God-Eternal Kefnet, as said.
Carter's "you only needed the card long enough to reveal it for splice" is an aside about casting the card again, as said.

**Attacked.** Is the reveal part of "the cost to cast"? Not by the words: 702.47a makes only "[cost]" an additional cost; 601.2b lists the splice reveal
in a sentence of its own. But the rules lump them loosely ("Paying a card's splice cost follows the rules for paying additional costs in rules 601.2b …"),
and so do people: DeLaney, and Cranial Insertion of 6 July 2015 (James Bennett, https://www.cranial-insertion.com/article/1655): "you're casting one spell
and paying a cost to reveal a card from your hand". A judge who keeps the card face up wouldn't be unreasonable, hence 75, not 80.

**Missed by the investigator, all for "only while cast".**
- John Carter, Rules Manager, 25 Sept 2004 (https://archive.ormos.uk/en/articles/saturdayschool/2004/09-25-git-yer-gather-on), on what splice *is*: "Splice is
  a static ability. You use it by revealing a card from your hand, but it's not activated." and "All splices are revealed at the same time (much like
  revealing for amplify)": amplify's reveal is no cost and lasts a moment.
- Wizards explained splice again in five sets of release notes since 2018 (Ultimate Masters, Modern Horizons, The Lord of the Rings, Mystery Booster 2,
  Innistrad Remastered of 9 Jan 2025): they say the cards are revealed "at the same time" and (four of them) "remain in your hand", none that they stay
  revealed. In the same years the notes for real reveal costs do say so (Caustic Exhale 2025-04-04, Champion of the Clachan 2025-11-17).
- What is shown isn't what may be asked: "Details of current game actions and past game actions that still affect the game state" are free information
  (Tournament Rules 4.1, https://blogs.magicjudges.org/rules/mtr4-1/), so an opponent can always learn what was spliced. Nothing in a game depends on B2.
Also read, silent: all 25 Cranial Insertion articles that mention splice, the judge forum's 3 topics, both judge-blog posts, 7 staff posts on splice, the 26 update bulletins in Wizards' sitemap.

**For the person who decides**
*Situation.* You cast Reach Through Mists and splice Glacial Ray onto it. The spell waits on the stack. Does Glacial Ray lie face up in your hand until the
spell is gone, or do you take it back as soon as the spell is cast?
- *Only while cast.* CR 701.20a: "show that card to all players for a brief time"; only for "the cost to cast a spell" does it say "until the time it leaves the
  stack", and splice's cost is "[cost]", not the reveal. Eli Shiffrin, in Wizards' article on the rules changes of 25 Apr 2019, on a reveal that is no cost: "With no rule saying otherwise,
  it sure sounds like you get to just hide it again" (https://archive.ormos.uk/en/articles/feature/2019/04-25-war-of-the-spark-comprehensive-rules-changes).
- *Until it leaves the stack.* One can say loosely that casting with splice "includes revealing a card"; and the reason Shiffrin gave for keeping such cards
  revealed fits splice too: "Rather than make players go to Oracle to find out what the card did, we're saying so".
- *Recommendation:* only while the spell is cast, 75%. If wrong, only the opponent's view of the hand is wrong, never a result.
*Test:* as the investigator's.

### B1 (id 133). Zombie Boa and choices made again: **confirmed: Boa SETTLED; linked choice LIKELY 88%; emblem LIKELY 90%**

**Checked.** Oracle text of the Boa; 603.7, 603.7a–b, 607.1d, 607.2d, 607.5a, 608.2h, 611.2d, 114.3: verbatim. David DeLaney, 9 June 2001, thread "Zombie Boa":
verbatim, and about activating it twice. R Kelsien 2020-04-17, Duskmantle Guildmage 2013-01-24, Benefactor's Draught 2016-11-08, Mondo Gecko 2026-01-27 (data and
Wizards' release notes), Medomai's Prophecy 2020-01-24, Saheeli 2022-10-14: verbatim, right dates. Kaldheim rules changes (607.1d): as said. Texts of the cards in
the table: as given.

**Attacked (the Boa).** Could the second color replace the first? Nothing in the text says "the last chosen color", "that color" stands in the same ability as the
choice, and Duskmantle Guildmage's ruling ("each of those abilities will trigger") is the same construction. No judge would have a rule to cite against it. Precisely:
a creature is destroyed if it had one of the named colors *as it blocked* (509.3f); a later change of color neither saves nor dooms it (compare R Gorgon Recluse,
2021-03-19).

**Completed.** I searched all Oracle texts independently for a linked choice that the card itself can make again. Every such card says "the last chosen …" or "last
noted …" (also Sigarda's Splendor, Jeweled Amulet and Ice Cauldron, not in the investigator's table), except **Medomai's Prophecy**, the only one that uses a repeatable
linked choice in a delayed trigger. (Petrified Hamlet, Stalking Leonin and Zenos yae Galvus // Shinryu choose a second time only with another card's help.) So the
open part concerns one card, Oko's emblem, and choices repeated by copying or doubling an ability. Read as well, nothing
contrary: rulings on choices made again (38 texts) or on a choosing ability that happens several times (42); 25 staff posts (Matt Tabak, 19 Nov 2024 and 7 Nov 2025, on
Meddling Mage and Koh, only repeat that linked abilities use their own choice and that Koh follows "the last chosen card"); 7 judge-forum threads on chosen values
(Hall of Gemstone, Callous Oppressor, Vesuvan Doppelganger, Story Circle, undefined choices …).

**For the person who decides: a linked choice made again**
*Situation.* Medomai's Prophecy has let you name Shock, and its third chapter has resolved ("When you cast a spell with the chosen name for the first time this turn, draw
two cards"). In the same turn you take lore counters off and put one back, so chapter II resolves again and you name Divination. Which spell draws the two cards?
- *Shock (keeps the name it was made with).* R Medomai's Prophecy, 2020-01-24: with no name chosen, chapter III "creates a delayed triggered ability that can't possibly
  trigger": the name is fixed when the trigger is made. CR 608.2h: "the answer is determined only once, when the effect is applied". R Mondo Gecko, 2026-01-27: "It will
  still have hexproof from any other colors chosen that turn." Where the newest choice counts, Wizards writes "the last chosen".
- *Divination (follows the new name).* CR 607.2d: the second ability "refers only to a choice made as a result of the first ability", and the new name is one. No source
  speaks of a choice made again.
- *Recommendation:* Shock, 88%.

**For the person who decides: two emblems**
*Situation.* Oko, Shadowmoor Scion's −6 gave you an emblem for Elves. Later you use −6 again and choose Bears. Do Elves keep their +3/+3?
- *Each emblem keeps its own type.* CR 114.3: an emblem has "the abilities defined by the effect that created it". R Saheeli, Filigree Master, 2022-10-14: "each emblem you get
  is applied independently".
- *Both follow the newest type (or both types).* The emblem's ability is a static one, linked by 607.1d to Oko's −6 ability, and both choices were made by that ability.
- *Recommendation:* its own type, 90%.
*Tests:* the investigator's four are right (checked: Watchwolf needs two regeneration shields; Hex Parasite and Clockspinning make the Prophecy case playable).

### B5 (id 137). Shai-Hulud: **confirmed: one search SETTLED; controller as destroyed 97%; nothing destroyed OPEN (55% no search)**

**Checked.** Oracle text (the question's text is right; no rulings; Gatherer has no page for it yet: 404); 701.23a–j, 608.2h–i: verbatim. Eli Shiffrin, 3 July 2019, on
Winds of Abandon: verbatim. Jess Dunks, 21 Sept 2026, on Sylvan Primordial: verbatim. R Clarion Ultimatum 2008-10-01, Dichotomancy 2007-02-01, Sylvan Primordial
2013-01-24 and 2013-07-01, Aven Mindcensor 2021-03-19, Opposition Agent 2020-11-10, Ob Nixilis 2014-07-18, Archivist of Oghma 2022-06-10, Wan Shi Tong 2025-10-02,
Archive Trap 2009-10-01, Mindlock Orb, Leonin Arbiter, Stranglehold, Ashiok, Relic Putrescence, Oversimplify, Bane of Progress, Reap Intellect, Doubling Chant, Surveyor's
Scope, Oreskos Explorer, Kyoshi Island Plaza: verbatim, right dates. Callum Milne, 24 Jan 2015 ("Thrice"): verbatim, and overtaken by 701.23h.

**Attacked (one search).** I looked at all 13 cards worded "for each …, search". One official ruling points the other way and was missed: **Tempt with Discovery** ("For each opponent
who searches a library this way, search your library for a land card and put it onto the battlefield"), R 2013-10-17: "the effect happens again for you a number of times
equal to the number of opponents who accepted." It doesn't shake the answer: it is the stock note of the whole cycle (word for word on Tempt with Glory), six years older
than 701.23h, and that card puts each land onto the battlefield in turn, where Shai-Hulud says "Put those cards". Matt Tabak, asked on 20 Feb 2025 whether the "for each" in the Tempt spells
happens all at once: "For the most part, anything that can be simultaneous is. 608.2f has more information." (https://bsky.app/profile/wotcmatt.bsky.social/post/3limcwq7syc2f)
701.23h is written for exactly this shape. SETTLED stands.

**Missed, in favour.** That the player may find fewer cards: Matt Tabak, 6 Mar 2026: "The "up to" added to cards like Gifts Ungiven was helpful, but it didn't change how the card
worked. It was added to remind people about rule 701.23b." (https://bsky.app/profile/wotcmatt.bsky.social/post/3mgg7bhdguc22) That "destroyed this way" counts permanents that
ended up elsewhere (a commander in the command zone): judge forum, Callum Milne, 27 June 2019 (https://apps.magicjudges.org/forum/topic/50974/); R Indomitable Creativity
2017-02-09, the same.

**Nothing destroyed.** Two more items, both for "no search": the *text* of Travel Through Caradhras (2023): "For each Redhorn Pass vote, search your library … If you search your
library this way, shuffle.", so its writers reckoned with no search at zero votes; and R Indomitable Creativity 2017-02-09: "If a player controls no permanents destroyed this way,
that player reveals no cards from their library". My first leaning was the other way (Doubling Chant); with these I agree with the investigator's 55/45.

**For the person who decides: nothing was destroyed**
*Situation.* Shai-Hulud enters and there is no artifact or enchantment to destroy (or only indestructible ones). You shuffle in any case. Do you search first, so that
your opponent may now cast Archive Trap for {0} ("If an opponent searched their library this turn")?
- *No search.* "For each player who controlled a permanent destroyed this way": no such player, no instruction. R Reap Intellect, 2013-04-15 ("For each card exiled this way,
  search …"): "If you don't exile any cards from the player's hand, you don't search that player's library."
- *A search that finds nothing.* R Doubling Chant, 2011-09-22, the closest sentence structure ("For each creature you control, you may search your library for … Put those cards
  onto the battlefield, then shuffle."): "If you control no creatures when Doubling Chant resolves, you may still search your library and you must shuffle your library."
  Cards worded "up to X" say the same for X = 0 (Kyoshi Island Plaza, 2025-10-02: "You will still search and shuffle your library").
- *Recommendation:* no search, but shuffle; 55%, close to a coin flip. Two official rulings contradict each other here; worth asking the rules team together with B4.
*Test:* the investigator's four-player situation is right in every number. For the open case: P0 casts it with only Darksteel Ingot on the battlefield, P1 has Ob Nixilis,
Unshackled: no search: P0 loses nothing; search: P0 sacrifices a creature and loses 10.

### B6 (id 138). The Ur-Sphinx: **confirmed: order SETTLED (stronger than the investigator had it); each card chosen as you go LIKELY 90%**

**Checked.** Oracle text; 608.2d–g, 701.17c, 101.4: verbatim; the history of 608.2g. R Etali 2021-03-19, Fevered Suspicion 2021-07-23, Plargg and Nassari 2023-05-12, Thousand-Year
Storm 2018-10-05, Izzet Chemister 2018-03-16, Chandra Ablaze 2009-10-01, Arcane Bombardment 2022-04-29, Diluvian Primordial 2013-01-24, Kefka 2025-06-06, Jace 2012-10-01,
Jetsam 2024-02-02; Ensign Chekov's text; The Ur-Sphinx's two R (2026-08-21; the live Gatherer page has no newer one): verbatim, right dates.

**Corrected, and the main find: Wizards did explain the new sentence.** Eric Levine, *Mystery Booster Commander Edition Update Bulletin*, 19 Oct 2026, entry 608.2g: "We added an
additional sentence to the end of this rule to clarify the long-held axiom that, when an effect lets a player cast more than one spell during the resolution of a spell or
ability, that player may cast those spells in the order of their choice." (https://magic.wizards.com/en/news/announcements/mystery-booster-commander-edition-update-bulletin)
So it is no new rule but one that always held, and it came with that release, not with the rules of 6 Nov 2026 (the investigator and my Part 1 dated it so because academyruins
keeps no copy of the rules in between). The investigator looked only in the Star Trek bulletin.

**Attacked.** The strongest contrary ruling, not named by the investigator: R **Soulfire Eruption**, 2020-11-10 ("For each of them, …"): the targets "will be handled one at a time in turn
order". That is 608.2f at work on damage. For casting, 608.2g now says otherwise in so many words, and Etali's ruling did before. No judge can hold to turn order. SETTLED.
Unofficial, the same: the Japanese MTG Wiki on this very card (https://mtgwiki.com, page of 25 Dec 2026), "各プレイヤーの切削されたカードから呪文を唱える順番は好きな順で決めてよい。"
("You may cast spells from the players' milled cards in whatever order you like.")

**When is each card chosen?** For "as you go" I add 608.2f: what can't be simultaneous is "processed considering each affected player or object individually", so the choice for one
player belongs to that player's step; and R Kefka, 2025-06-06: "You choose which spells to cast (if any) as Kefka's last ability resolves." The investigator's 93% is slightly high:
the one ruling that says it outright (Chandra Ablaze) is from 2009 and about "any number of" cards, not "for each player … a card". I put 90%. Nothing contrary in the 26 ruling texts
on choosing among several spells, 9 staff posts on 608.2, the judge forum (15 searches) or the other printed languages (Gatherer shows the English text for them).

**For the person who decides: chosen in advance or as you go?**
*Situation.* The Ur-Sphinx and another Sphinx attack; you mill Twincast and Grizzly Bears, your opponent mills Lightning Bolt and Divination. You want to cast the Bolt first. Must you say
before that which of your own two cards you will cast, or do you decide after casting the Bolt?
- *As you go.* CR 608.2d: a player announces such choices "while applying the effect". R Chandra Ablaze, 2009-10-01: "You don't choose which ones to cast until you're actually
  doing so as the ability resolves." When Wizards wants the choice first, the card says so (Ensign Pavel Chekov, 2026: "For each opponent, choose a land card that player owns
  exiled this way").
- *All first.* No source; one could only argue that "for each player" makes the choices together, as one instruction.
- *Recommendation:* as you go, 90%. A difference shows only if casting the first spell reveals something new.
*Test:* the investigator's situation is right.

## Refused, left alone, seen by accident

- **Refused:** public.api.bsky.app `searchPosts` (403; left alone, the staff accounts' feeds were read instead). **Not found (404):** Gatherer's page of Shai-Hulud, a guessed
  address of a Bloomburrow bulletin, a guessed page name on mtg.wiki and on mtgwiki.com (last known information, Zombie Boa).
- **Not contacted**, as told: api.stackexchange.com, web.archive.org, media.ormos.uk, essentialmagic.com, crystalkeep.com, RulesGuru, and every site on the "left alone" list. So Stack
  Exchange and the old Crystal Keep rulings are unchecked for B1–B6. Search hits on aetherhub, mtgassist, mtg.fandom, mtgnexus and in other rules programs' issue lists
  were not opened. robots.txt was read for every site used; at most one request every 3 seconds per site.
- **Seen by accident:** one sentence of docs/agents/worker-session.md outside the two allowed sections ("Never change a reading the user decided…"); it states no reading. Nothing else
  of the repository was opened but the three data files and the sections the brief allows, and nothing in it was changed.
- **Useful for later questions:** https://magic.wizards.com/en/sitemap.xml lists 26 update bulletins and the release-notes pages; one of them (Mystery Booster
  Commander Edition, 19 Oct 2026) belongs to a rules version that academyruins doesn't have.

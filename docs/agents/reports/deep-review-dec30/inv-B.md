# Investigator B: six open rules questions (B1–B6), answered from the sources

Blind work, 30 Dec 2026. Rules: CR effective Nov 6, 2026 (data/comprehensive-rules.txt); Oracle texts and rulings: data/. Old CRs and rule histories: academyruins; Wizards' old articles: archive.ormos.uk. Every link below was opened and read. Dates are year-month-day; "ruling" means a Wizards ruling in the data unless said otherwise.

| Question | Answer | Verdict | Deciding source |
|---|---|---|---|
| B1 Zombie Boa twice | both colors; effects keep the choice they were made with | Boa SETTLED; linked choice made again LIKELY 88%; emblem LIKELY 90% | CR 603.7a, 608.2h; Mondo Gecko's note (2026-01-27) |
| B2 Splice: how long revealed | only as the spell is cast | LIKELY 80% | CR 701.20a with 702.47a; E. Shiffrin, 25 Apr 2019 |
| B3 Copy of Gaea's Blessing | not only the player; an already illegal target may stay | SETTLED | CR 115.7d; M. Tabak, Feb 2011 bulletin (Searing Blaze) |
| B4 Calamity, saddler gone | it can be chosen and copied as it last existed | LIKELY 70% | CR 608.2i |
| B5 Shai-Hulud | one search for up to N cards; controllers as destroyed; only what was really destroyed | SETTLED (controller 97%; nothing destroyed: OPEN 55/45) | CR 701.23h; Core Set 2020 rules changes |
| B6 The Ur-Sphinx | caster's own order; each card chosen as you go | order SETTLED; choice LIKELY 93% | CR 608.2g (last sentence); Chandra Ablaze (2009-10-01) |

## B1 (id 133). Zombie Boa activated twice; does an effect made with a choice follow a newer choice?

Text checked (Apocalypse, 2001; 3/3; no rulings): "{1}{B}: Choose a color. Whenever this creature becomes blocked by a creature of that color this turn, destroy that creature. Activate only as a sorcery."

**Verdict, the Boa: SETTLED. It destroys blockers of BOTH colors: each activation makes its own delayed triggered ability with its own color.**
**Verdict, in general: the effect keeps the choice it was made with.** SETTLED where one ability both chooses and makes the effect (Mondo Gecko's note); LIKELY 88% where another, linked ability makes the choice (607.2d); LIKELY 90% for an emblem. Exceptions: a *static* ability always reads the current choice, and text that says "the last chosen" follows the newest one.

### The Boa
- CR 603.7: "An effect may create a delayed triggered ability …"; 603.7a: created "during the resolution of spells or abilities"; 603.7b: with a duration such as "this turn" it triggers each time. Two resolutions, two abilities; "that color" is the color chosen in that resolution (608.2h: "the answer is determined only once, when the effect is applied").
- About this very card: David DeLaney (the rules newsgroup's best-known answerer; no official post known to me), 9 June 2001: "If you use the ability a second time, you get a second delayed triggered ability. Etc." https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/3DYUAUsbeqs (the other ten threads there on the Boa don't touch it).
- Official rulings, same construction: Kelsien, the Plague, 2020-04-17: "Each time Kelsien's last ability resolves, it creates a separate delayed triggered ability."; Duskmantle Guildmage, 2013-01-24: "Whenever a card is put into an opponent's graveyard that turn, each of those abilities will trigger."; Benefactor's Draught, 2016-11-08.
- Against: nothing found (Apocalypse FAQ, https://archive.ormos.uk/sets/apocalypse/faq , doesn't list the Boa).

### Lasting effects
- **Mondo Gecko** ("Until end of turn, Mondo Gecko becomes the color of your choice and gains hexproof from that color."), ruling 2026-01-27, same text in Wizards' release notes: "Mondo Gecko's first ability causes it to become only the chosen color. … (It will still have hexproof from any other colors chosen that turn.)" https://magic.wizards.com/en/news/feature/teenage-mutant-ninja-turtles-release-notes . The earlier effect keeps the earlier color. (Its color is only the newest because the later effect overwrites it in layer 5, 613.7.)
- CR 611.2d: a variable in a resolving ability's continuous effect "is determined only once, on resolution".

### The choice is a linked one and is made again
Cards found where that can happen:
| Card | Choice made again by | What uses it |
|---|---|---|
| **Medomai's Prophecy** (II "Choose a card name." III "When you cast a spell with the chosen name for the first time this turn, draw two cards.") | lore counters removed and put back | delayed trigger |
| Chromatic Armor, Shapeshifter, Triarch Stalker, Beckoning Will-o'-Wisp, Mystic Barrier, Sanctuary Blade, Psychic Paper, Dinosaur Headdress, Koh the Face Stealer | their own repeatable ability | *static* ability: "the last chosen …" |
| Teyo, Geometric Tactician −2 ("each player may attack only the nearest opponent in the last chosen direction") | a second activation (The Chain Veil) | lasting effect that says "last chosen" |
| Oko, Shadowmoor Scion −6 ("Choose a creature type. You get an emblem with "Creatures you control of the chosen type get +3/+3 …"") | a second activation, or another Oko | emblem |
| Petrified Hamlet and other "When this enters, choose …" | a doubled trigger | static "the chosen name": two names at once; the CR is silent (607.3 speaks only of exiled cards) |

(Story Circle, Circle of Solace, Prismatic Circle, Progenitor's Icon, Dauntless Bodyguard, Callous Oppressor, Apex Observatory make lasting effects from an "as it enters" choice; that choice is made once per object, so it can't change: a permanent that returns is a new object, 400.7.)
- For "keeps the old choice" (88%): Medomai's Prophecy, 2020-01-24: "If the third chapter ability somehow resolves with no name chosen for the second chapter ability, it creates a delayed triggered ability that can't possibly trigger, even if you cast a spell with no name": the name is taken when the delayed ability is made. 608.2h, 611.2d. Wizards writes "the last chosen" where the newest choice is meant.
- For "follows the new choice" (12%): 607.2d only says the second ability "refers only to a choice made as a result of the first ability", which a new choice also is; and no source speaks of a choice made again.
- Emblem (90%): Saheeli, Filigree Master, 2022-10-14: "each emblem you get is applied independently"; 607.1d links an emblem's ability to the ability that made it (new with Kaldheim: https://archive.ormos.uk/en/articles/feature/2021/02-02-comprehensive-rules-changes , on Tibalt; nothing there about a second emblem). Two Oko emblems, two types. No ruling on Oko says so.

### Test situations
1. P0 activates the Boa naming white, then green; attacks; P1 blocks with Savannah Lions (white), Grizzly Bears (green), Goblin Piker (red). Both colors: Lions and Bears destroyed, Piker not. Newest only: just the Bears. First only: just the Lions. A lone Watchwolf (green-white) makes both abilities trigger: one regeneration shield doesn't save it.
2. Mondo Gecko: choose red, then green: it is only green; neither Lightning Bolt nor a green spell of an opponent may target it.
3. Medomai's Prophecy: name Shock (II), resolve III; in the same turn remove two lore counters and add one, so II triggers again; name Divination. Casting Shock draws two (keeps the old name); under the other reading Shock draws none and Divination draws two extra.
4. Oko −6 for Elf, a second Oko −6 for Bear: Elves +3/+3 and Bears +3/+3 (other readings: only Bears, +6/+6; or both types +6/+6).

## B2 (id 134). How long does a spliced card stay revealed?

**Verdict: LIKELY 80%: only as the spell is cast; afterwards the card is an ordinary hidden card in hand (that everyone has seen).** (20%: it stays revealed until the spell leaves the stack.) No rule, ruling or release note says it in so many words. No result of a game depends on it, only what the opponents are shown.

### Rules (Nov 6, 2026)
- **702.47a**: "You may reveal this card from your hand as you cast a [quality] spell. If you do, that spell gains the text of this card's rules text and you pay [cost] as an additional cost to cast that spell." The cost is "[cost]"; the reveal is what makes the cost due, not a part of it. 601.2b places the reveal among the announcements ("they reveal those cards in their hand"), before costs are paid (601.2h).
- **701.20a**: "To reveal a card, show that card to all players for a brief time. If an effect causes a card to be revealed, it remains revealed for as long as necessary to complete the parts of the effect that card is relevant to. If the cost to cast a spell or activate an ability includes revealing a card, or if a card is revealed because an ability is activated from a hidden zone …, the card remains revealed from the time the spell or ability is announced until the time it leaves the stack."
- The other hand mechanics state a longer duration themselves: ninjutsu (702.49b), forecast (702.57b), miracle (702.94b). Splice (702.47a–e) states none.

### Reading 1: only as the spell is cast
- The words above: not a cost, not an activated ability, so the default "for a brief time" / "as long as necessary …" applies; the text has been gained once the spell is announced, and the card may then be discarded, cast or spliced again (example under 702.47a).
- **Wizards on the default**: Eli Shiffrin (who kept the rules then), *War of the Spark Comprehensive Rules Changes*, 25 Apr 2019, on this very rule (then 701.15a), about a card shown for God-Eternal Kefnet, which isn't a cost either: "what happens to that card? With no rule saying otherwise, it sure sounds like you get to just hide it again". So, in his reading, a reveal that isn't a cost ends at once unless a rule says more; the sentence then added is only for reveals that make an ability trigger, and splice makes none. https://archive.ormos.uk/en/articles/feature/2019/04-25-war-of-the-spark-comprehensive-rules-changes
- **John Carter** (Level 4 judge, Rules Manager in 2004), Wizards' column *Saturday School*, 21 Jan 2006, on splicing Desperate Ritual onto Lava Spike and then playing that Ritual while the Spike is on the stack: "you only needed the card long enough to reveal it for splice". https://archive.ormos.uk/en/articles/saturdayschool/2006/01-21-the-days-are-just-pact . The same column, 18 Sept 2004: "When you splice a spell like Glacial Ray, you reveal it, pay the splice cost, then it returns to your hand, correct? A: Mostly, yes." https://archive.ormos.uk/en/articles/saturdayschool/2004/09-18-kamigawa-kontinued-2 . But for ninjutsu, 2 July 2005: "Once the ninjutsu ability leaves the stack, the Ink-Eyes that was revealed is no longer revealed". (Neither splice answer was asked about duration.)
- Rulings say so whenever a card stays revealed, on true reveal *costs*: Titan's Presence 2015-08-25 ("stays revealed until Titan's Presence leaves the stack"), Martyr of Ashes 2006-07-15, Illuminated Folio 2008-05-01, Charge of the Forever-Beast 2020-04-17, Calamity of the Titans 2023-07-28, Caustic Exhale 2025-04-04 ("If a cost to cast a spell includes revealing a card …"). None of the 32 splice cards has such a ruling, nor do the Champions FAQ (a mirror: https://ligaarena.blogspot.com/2020/04/faq-champions-of-kamigawa.html), the Saviors FAQ, or the Ultimate Masters (2018) and Modern Horizons (2019) release notes, which explain splice at length. (The Betrayers FAQ isn't in the archive; all 253 archive pages holding both "splice" and "reveal" were searched, with nothing more on duration.)
- History: in the Champions rules (1 Oct 2004) the only sentence was "If a one-shot effect reveals a card, the card is returned to its former state after all players have seen it." Betrayers (Feb 2005) gave ninjutsu its own duration and splice, one set older, none; the general sentence on costs came with the Ninth Edition rules (1 Aug 2005) and splice was again left as it was. (https://api.academyruins.com/cr/trace/701.20a , /702.47a)

### Reading 2: until the spell leaves the stack
- One may say "the cost to cast [the] spell includes revealing a card", loosely: splice is optional and tied to an additional cost, and 702.47a sends its payment to the rules for additional costs. David DeLaney, rules newsgroup, 26 July 2007 (in passing) counts splice among "costs that reveal something from an unrevealed zone". https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/8Hg3pLFsnA8
- Purpose: the opponent can check the added text while the spell waits; that was Shiffrin's reason for the 2019 sentence ("Rather than make players go to Oracle to find out what the card did …"). *Cranial Insertion* no. 19 (2005): the spliced card "is still in your hand, even though many players lay it down so the opponent can see just what it's going to do" (told as a habit, not as a rule). https://www.cranial-insertion.com/article/19
- Against it: in 702.47a the cost is only "[cost]"; the 2019 and 2024 edits that lengthened reveals named triggers and hidden-zone activations, not splice; every official text on splice is silent.

### Test situation
P0 casts Reach Through Mists splicing Glacial Ray (P0's hand: Glacial Ray, Island). P1 has priority with the spell on the stack. Look at P1's view of P0's hand:
- Reading 1: two cards, neither shown face up any more (P1 knows of the Ray only by having seen it). Reading 2: Glacial Ray face up until the spell resolves or is countered, then hidden.
- Same under both: during casting P1 sees the Ray; the Ray may be cast in response or discarded and the spell still deals 2 damage; as soon as it leaves the hand it isn't revealed (Martyr of Ashes: "it stops being revealed"); a card already revealed can be revealed again (701.20c).

## B3 (id 135). New targets for a copy: Twincast on Gaea's Blessing

**Verdict: SETTLED.** No, the copy's controller may not change only the player to B and leave A's card, because that change makes the unchanged card target illegal. A target that was *already* illegal may stay.

### Rules and history
- **CR 115.7d** (Nov 6, 2026): "If an effect allows a player to "choose new targets" for a spell or ability, the player may leave any number of the targets unchanged, even if those targets would be illegal. If the player chooses to change some or all of the targets, the new targets must be legal and must not cause any unchanged targets to become illegal."
- **CR 115.7e**: "When changing targets or choosing new targets for a spell or ability, only the final set of targets is evaluated to determine whether the change is legal." (Arc Trail / Redirect example: swapping two targets is fine.)
- **CR 707.10c**: "Some effects copy a spell or ability and state that its controller may choose new targets for the copy. The player may leave any number of the targets unchanged, even if those targets would be illegal. If the player chooses to change some or all of the targets, the new targets must be legal. …" It doesn't repeat the last clause of 115.7d, but nothing in it says the opposite, and Twincast's own words are "You may choose new targets for the copy", the phrase 115.7d governs.
- History (old CRs at api.academyruins.com/file/cr/<SET>): 707.10c's sentences first appear in the Planar Chaos CR (Feb 1, 2007, then 503.10b, spells only; "spell or ability" by Lorwyn) and have only been renumbered since. The "choose new targets" rule first appears in the Worldwake CR (Feb 1, 2010, 113.6c), without the last clause. The clause "and must not cause any unchanged targets to become illegal" first appears in the Mirrodin Besieged CR (Feb 4, 2011, 114.6c). So the older copy rule was never edited to match; the later, general rule carries the addition.
- **Wizards on why**: Matt Tabak (then rules manager), *February 2011 Update Bulletin*, 27 Jan 2011, entry "114.6c": "This rule was enhanced. Not only can you not change a target to an illegal target, but you also can't change a target such that another target becomes illegal. For example, consider Searing Blaze. … But what about changing the targeted player? Nothing in the targeting phrase stops you, but it causes the creature to then become an illegal target. This rule now prevents that weirdness." https://archive.ormos.uk/en/articles/feature/2011/01-27-february-2011-update-bulletin-3 — Searing Blaze ("target player … and target creature that player … controls") has exactly the shape of Gaea's Blessing ("Target player … target cards from their graveyard").

### Is it the same for copies? (official rulings that say so)
- Daring Thief (2014-04-26) and Shifting Loyalties (2014-11-24): "If another spell or ability allows you to change the targets of Shifting Loyalties (**or perhaps copy it and choose new targets for the copy**), you can change the targets only such that the final set of targets is still legal. For example, … you couldn't change just the second target to a noncreature permanent controlled by that player. …"
- Callum Milne (judge forum moderator), 24 Jun 2018, https://apps.magicjudges.org/forum/topic/44058/ : "…it's more commonly used as a rider when copying existing spells on the stack, as Twincast does. Here, you have total freedom to change things–or not–as you will, as long as any changes you make are legal and don't cause any unchanged targets to become illegal."

### An already illegal target
- 115.7d and 707.10c both: "may leave any number of the targets unchanged, even if those targets would be illegal".
- Twincast (2021-03-19), and word for word on other copiers up to Cmdr. Troi, Outgoing Empath (2026-10-07): "If, for one of the targets, you can't choose a new legal target, then it remains unchanged (even if the current target is illegal)." Mirari (2004-10-04): "If you don't change them, the spell is placed on the stack whether or not the targets are legal."

### Readings
1. *Only the new targets must be legal, so A→B alone is fine* (literal 707.10c). For: 707.10c is silent about the unchanged ones. Against: 115.7d, the 2011 bulletin, the two rulings that name copies. Rejected.
2. *The change may not make an unchanged target illegal.* For: all of the above. Nothing against it.

Sub-case (literal text, no source of its own, ~93%): A's card has already left the graveyard when Twincast resolves. Then changing only the player to B is allowed: the unchanged target was illegal before, so the change doesn't cause it "to become illegal".

### Test situation
Player A's graveyard: Grizzly Bears, Shock. Player B's graveyard: Runeclaw Bear. Gaea's Blessing on the stack targets A and Grizzly Bears; Twincast resolves, its controller chooses for the copy:
- keep both → legal; change both to B + Runeclaw Bear → legal; change only the card to Shock (A's) → legal;
- change only the player to B (Grizzly Bears kept) → not legal; change only the card to Runeclaw Bear (A kept) → not legal;
- the original Grizzly Bears card was exiled in response: keep both → legal (the target is illegal on resolution); player to B, the exiled card kept → legal by the literal text.
Reading 1 would let the first change in the second line through (copy with targets B + A's card; B would then shuffle and nothing of A's would move).

## B4 (id 136). Calamity, Galloping Inferno: the only creature that saddled it has left the battlefield

Text checked (OTJ, 2024-04-19, 4/6): "Whenever Calamity attacks while saddled, choose a nonlegendary creature that saddled it this turn and create a tapped and attacking token that's a copy of it. Sacrifice that token at the beginning of the next end step. Repeat this process once."

**Verdict: LIKELY 70%: yes, it can be chosen, and the token copies it as it last existed on the battlefield.** (30%: no, only a creature still on the battlefield can be chosen.) No Wizards source answers it for this card, and the one published answer (a judge column, 2024) says NO; it doesn't mention the rule that decides, whose present form is three months younger. This one deserves a question to the rules team.

### Reading YES (chosen and copied from last known information)
- **CR 608.2i**: "Some effects look back in time and require information about previous game states and actions rather than considering the current game state. If such an effect requires information from the game about an object or group of objects, and that effect is not taking any actions on those objects, they don't need to be currently in the zone they were in at the time of that previous game state or action, nor do they need to currently meet the criteria described in the action, as long as they did so at the specified time. This is an exception to 608.2h." "That saddled it this turn" looks back; making a token does nothing to the creature. History (https://api.academyruins.com/cr/trace/608.2i): made Sept 2021 (Midnight Hunt) as 609.8, wider ("If such an effect refers to an object …"); rewritten Aug 2024 (Bloomburrow, two updates after Thunder Junction's) with "not taking any actions on those objects". That clause separates Calamity from The Gitrog ("sacrifice a creature that saddled it") and Fortune ("exile … up to one creature that saddled it"). The Midnight Hunt rules notes (15 Sept 2021, archive.ormos.uk) don't mention it, and I found no Bloomburrow bulletin (404).
- Same set, same day, same kind of phrase: **Luxurious Locomotive** ("a Treasure token for each creature that crewed it this turn"), 2024-04-12: "counts each creature that crewed it this turn, including creatures that are no longer on the battlefield as the ability resolves." Also Knight-Errant of Eos, 2023-04-14 ("creatures that convoked"): "It doesn't matter if the creatures … are still on the battlefield or not"; Adrestia, 2024-07-05: "even if that creature has left the battlefield or stopped being an Assassin since"; Lethal Scheme, 2022-04-29 ("Each creature that convoked this spell connives"): "that creature has left the battlefield, the creature still connives."
- Copying a creature that is gone is ordinary: 608.2h; Cadric, Soul Kindler, 2022-09-09: "If it's no longer on the battlefield, use its copiable characteristics as it last existed on the battlefield to determine the characteristics of the token copy."; likewise Molten Echoes, 2020-04-17.

### Reading NO
- *Cranial Insertion*, "Horsing Around", 6 May 2024, Carsten Haese (former Level 2 judge; not official; the site marks the article as possibly out of date): "If I saddle Calamity … with a creature and that creature dies before I attack with Calamity, can I still copy the creature? A: No. When the attack trigger resolves, you have to choose a nonlegendary creature that saddled Calamity this turn. No creature matching that description is present on the battlefield at that time, so you can't choose such a creature, and the rest of the ability doesn't do anything." https://www.cranial-insertion.com/article/4225
- CR 109.2: "a creature" without a zone "means a permanent of that card type … on the battlefield"; 608.2d: no illegal option may be chosen. No source applies 608.2i to a *choice*; its example and all rulings above count, or check a condition.
- Wizards' rulings on the nearest "choose" and "copy" wordings, both older than 609.8: **Sakashima's Protege**, 2020-11-10 ("enter as a copy of any permanent that entered this turn"): "You may choose only a creature that's already on the battlefield and entered the battlefield this turn."; Metzali, 2018-01-19 ("Choose a creature at random that attacked this turn. Destroy that creature."): "a creature at random that attacked this turn and has survived combat damage" (that one acts on the creature).
- Golden Argosy, 2022-09-09 ("exile each creature that crewed it"): "will only exile creatures that are still on the battlefield": agrees with both readings.

Not relevant: Mindlink Mech, Giant Beaver, Getaway Car, Turtle Van, Subterranean Schooner target the creature, so it must be on the battlefield (115). Calamity's own rulings and release notes (https://magic.wizards.com/en/news/feature/outlaws-of-thunder-junction-release-notes) are silent. Searched without result: posts of Tabak, Dunks, Levine; judge forum; update bulletins since 2021.

Why 70 and not more: the words of 608.2i cover the case, but a published judge answer and an official ruling on a near-identical wording point the other way.

### Test situation
P0: Calamity (4/6) and Grizzly Bears (2/2), nothing else untapped. Tap the Bears for saddle 1, attack P1 with Calamity; with the trigger on the stack P1 casts Lightning Bolt on the Bears.
- YES: P0 gets two tapped, attacking Grizzly Bears tokens, one after the other (the process repeats once); unblocked, P1 takes 4 + 2 + 2 = 8; the tokens are sacrificed at the end step.
- NO: no token; P1 takes 4.
- Second board, with Elvish Mystic also saddling: YES lets P0 choose Bears or Mystic each time; NO only the Mystic (twice).
- Both readings: a creature that saddled Calamity and has *become* legendary: 608.2i ("nor do they need to currently meet the criteria") concerns the action's criteria, so "nonlegendary" is best read from its present (or last) state; not tested by any source.

## B5 (id 137). Shai-Hulud: one search or several?

Text checked in data/oracle_cards (Secret Lair, released 2026-11-30; 9 mana, 12/12, no rulings): "Trample, indestructible / When this creature enters, destroy all artifacts and enchantments. For each player who controlled a permanent destroyed this way, search your library for a basic land card or a Desert card. Put those cards onto the battlefield tapped, then shuffle." As in the question.

**Verdict: SETTLED on the main point.** It is ONE search for up to N cards (each a basic land card or a Desert card), N = the number of players who controlled at least one permanent that was really destroyed; the cards enter together, then one shuffle. Only the zero case (nothing destroyed) is OPEN.

### One search
- **CR 701.23h**: "An effect may instruct a player to search a library for one or more cards more than once before instructing a player to shuffle that library. This is the same as a single instruction for that player to search that library for all those cards. The player searches that library only once." (Made with Modern Horizons, June 2019, then 701.18h: https://api.academyruins.com/cr/trace/701.23h .)
- Wizards on why: *Core Set 2020 Comprehensive Rules Changes*, 3 July 2019, on Winds of Abandon ("For each creature exiled this way, its controller searches their library for a basic land card. Those players put those cards onto the battlefield tapped, then shuffle."): "It should cause each player to search their library once, not several times … The solution we landed on is to make the rules support how it should work …; the difference only matters in edge cases, mostly involving Aven Mindcensor." https://archive.ormos.uk/en/articles/feature/2019/07-03-core-set-2020-comprehensive-rules-changes
- Same template, official rulings: **Clarion Ultimatum** ("For each of those permanents, you may search your library for a card with the same name as that permanent. Put those cards onto the battlefield tapped, then shuffle."), 2008-10-01: "You make just one search. (This could matter for cards like Aven Mindcensor, for example.)" and "The cards all enter at the same time." **Dichotomancy**, 2007-02-01: "The cards all enter simultaneously." **Sylvan Primordial**, 2013-01-24: "You search and shuffle your library only once."
- Newest word: Jess Dunks, *Reality Fracture Update Bulletin*, 21 Sep 2026: Sylvan Primordial's "For each permanent destroyed this way, search your library for a Forest card …" was reworded to "Search your library for up to X Forest cards, where X is the number of permanents destroyed this way …" "to make it clear that you'll only search once and that all the Forests will enter simultaneously." https://magic.wizards.com/en/news/announcements/reality-fracture-update-bulletin (Shai-Hulud, two months later, says "Put those cards", so even the doubt named there, one by one or together, doesn't arise.)
- Against (outdated): judge forum topic 15685, Callum Milne, 24 Jan 2015: Firemind's Foresight makes Ob Nixilis, Unshackled trigger "Thrice" ("three separate times"). That was before 701.23h, which now says the opposite. https://apps.magicjudges.org/forum/topic/15685/
- "Up to": the cards have a stated quality, so the player may find fewer (701.23b).

### Effects that limit, replace or watch the search
| Effect | Result | Source |
|---|---|---|
| Aven Mindcensor | one look at the top four cards; up to N cards from among those four; then the whole library is shuffled | 701.23f; rulings 2021-03-19: "the top four cards remain the same throughout the entire search"; "the entire library is shuffled" |
| Opposition Agent | its controller controls the searcher for that one search; every card found is exiled and may be played by the Agent's controller; nothing enters; the shuffle still happens | rulings 2020-11-10: "If such an effect refers to the found cards, it can't see them in exile." |
| Ob Nixilis, Unshackled; Archivist of Oghma; Wan Shi Tong, Librarian; River Song | trigger ONCE, and go on the stack after the ability has finished resolving | 701.23h; rulings 2014-07-18, 2022-06-10, 2025-10-02 |
| Archive Trap | its condition is met, even if no card was found, or under Mindcensor | rulings 2009-10-01 |
| Stranglehold, Leonin Arbiter, Mindlock Orb, Ashiok | no search, no card; the library is still shuffled (the text isn't "you may search") | rulings 2008-10-01, 2011-01-01, 2011-09-22, 2019-05-03 |

### Whose permanents count
- "Controlled": the player who controlled it as it was destroyed, not its owner and not a later or earlier controller: 608.2h (last known information) and 608.2i; e.g. Relic Putrescence, 2011-01-01: "its last existence on the battlefield is checked to determine its controller"; Oversimplify, 2021-04-16 ("creatures they controlled that were exiled this way"): "as they last existed on the battlefield". Shai-Hulud's own controller counts too ("each player"). Several permanents of one player count once ("for each player"). Tokens count (they are permanents). LIKELY 97% (plain words, no ruling on this card).
- Not destroyed, not counted: Sylvan Primordial, 2013-07-01: "one of the target noncreature permanents isn't destroyed (perhaps because it has indestructible or it regenerated), it won't count"; Bane of Progress ("destroy all artifacts and enchantments"), 2013-10-17, the same, "However, if an artifact or enchantment is destroyed but doesn't go to its owner's graveyard due to a replacement effect (like the one Rest in Peace creates), it will count." SETTLED.

### Sub-question left OPEN: nothing was destroyed (N = 0)
- *No search, but the library is shuffled* (55%): "for each" of zero players gives no instruction to search; Reap Intellect, 2013-04-15 ("For each card exiled this way, search …"): "If you don't exile any cards from the player's hand, you don't search that player's library."
- *A search that can find nothing, and a shuffle* (45%): Doubling Chant, 2011-09-22 (the same template as Shai-Hulud): "If you control no creatures when Doubling Chant resolves, you may still search your library and you must shuffle your library."; the "up to X" cards say the same for X = 0 (Surveyor's Scope 2013-10-17, Oreskos Explorer 2015-11-04, Kyoshi Island Plaza 2025-10-02), and 701.23h treats the two templates as one.
- It shows only with Archive Trap / "whenever an opponent searches". Both readings shuffle.

### Test situation
Four players. P0 (casts Shai-Hulud) controls no artifact or enchantment. P1 controls Sol Ring and Howling Mine; P2 controls only Darksteel Ingot (indestructible); P3 controls an Ornithopter owned by P1 (stolen). P0's library: 5 Forests, 2 Deserts. P1 also has Ob Nixilis, Unshackled and P0 a spare creature.
- Correct: destroyed = Sol Ring, Howling Mine, Ornithopter; players counted = P1 and P3; one search for up to 2 cards, entering tapped together; one shuffle; Ob Nixilis triggers once (P0 loses 10).
- "One search per permanent": 3 cards. "Several searches": Ob Nixilis triggers twice (20 life). "Owners": only P1 counts, 1 card. "Indestructible counts": 3 cards.
- With Aven Mindcensor (P1's) and P0's top five cards Forest, Shock, Forest, Bear, Forest: P0 may find the first and third card, not the fifth.

## B6 (id 138). The Ur-Sphinx: order of the free spells, and when each card is chosen

Text checked (FRC, 2026-10-02): "Whenever one or more Sphinxes you control attack, each player mills that many cards. For each player, you may cast a card that player milled this way without paying its mana cost."

**Verdict: the order is SETTLED (the caster's own choice, not turn order). Choosing as you go, not all in advance: LIKELY 93%.**

### Order of casting
- **CR 608.2g, last sentence, new with the CR of 6 Nov 2026** (absent from the one before, Reality Fracture's): "If an effect specifically instructs or allows a player to cast more than one spell during resolution, that player may cast those spells in the order of their choice." History: https://api.academyruins.com/cr/trace/608.2g (edited FRA → TRK). The *Star Trek Update Bulletin* (Eric Levine, 6 Nov 2026) doesn't comment on it. It is the specific rule beside 608.2f (actions on several players that can't be simultaneous go in APNAP order), so 608.2f doesn't set the order here.
- Same answer in rulings long before: **Etali, Primal Storm** ("exiles the top card of each player's library, then you may cast any number of spells from among those cards"), 2021-03-19: "If you cast more than one of the exiled cards, you choose the order in which to cast them. A spell you cast this way can be the target of a later spell you cast this way."; Fevered Suspicion, 2021-07-23 ("in any order, not just the order they were exiled"); Plargg and Nassari, 2023-05-12; Thousand-Year Storm, 2018-10-05: "If an effect instructs you to cast multiple spells, they're cast one at a time in any order."; Izzet Chemister, 2018-03-16.
- Against: 608.2f read alone, with "For each player", suggests APNAP order (active player's milled card first). 608.2g's new sentence answers it. The rulings of The Ur-Sphinx (2026-08-21, before that CR) say nothing of order: https://magic.wizards.com/en/news/feature/reality-fracture-release-notes

### Chosen before the first cast, or as you go?
Reading A: *as you go* (the card for a player, and whether to cast at all, are chosen when that spell is about to be cast). Reading B: *all chosen first*, then cast.
- For A: 608.2d: a player "announces these while applying the effect"; each choice belongs to its own "you may cast". 608.2g: the ability "continues to resolve, which may include casting other spells this way". **Chandra Ablaze**, 2009-10-01 (the only ruling that says it outright): "You don't choose which ones to cast until you're actually doing so as the ability resolves. You cast only the ones you want to, and you may cast them in any order." **Arcane Bombardment**, 2022-04-29: "You choose the order of copies as you cast them." **Diluvian Primordial**, 2013-01-24 ("for each opponent, you may cast up to one target …"): "You cast the cards one at a time, choosing modes, targets and so on."; Kefka, Dancing Mad 2025-06-06 and Jace, Architect of Thought 2012-10-01, same words.
- For A, by contrast: where Wizards wants the choice first, the text says so: Ensign Pavel Chekov (2026-11-13): "For each opponent, choose a land card that player owns exiled this way. You may play the chosen cards …".
- For B: nothing direct. One could say the ability makes one choice per player "simultaneously" (608.2f first sentence), and that Chandra's ruling concerns "any number", not "for each player … a card". No official statement on this card or on Flotsam // Jetsam ("you may cast a spell from each opponent's graveyard"; ruling 2024-02-02: "You choose whether to cast spells from opponents' graveyards as Jetsam resolves", no more).
- Both agree: at most one card per player, only among the cards that player milled this time and that are still in the public zone they went to (701.17c), each cast is optional, all are cast before any resolves, and the last cast resolves first. Lands can't be cast.

Staff on Bluesky (posts of Tabak, Dunks, Levine), judge forum: nothing on this card.

### Test situation
P0 attacks with The Ur-Sphinx and another Sphinx: each player mills 2. P0 mills Twincast and Grizzly Bears; P1 mills Lightning Bolt and Divination.
- Free order: P0 may cast P1's Lightning Bolt first, then P0's own Twincast copying it. APNAP order (wrong) would allow only Twincast first, with no target, so Twincast couldn't be cast. The reverse order (P0's Bears, then Bolt) must be allowed too.
- As you go: after casting Bolt, P0 is still asked which of P0's own cards to cast (Twincast, Bears or none). Reading B would have fixed Twincast or Bears before Bolt was cast. With full information the results differ only when casting the first spell shows something new (a draw, a coin flip, a player's choice while casting, e.g. an opponent choosing a target), so a wrong reading is rarely visible in results; what can be tested is the sequence of decisions.

## Where I looked, what was refused, what I saw by accident

**Searched:** CR, Oracle texts, all rulings; 9 rule histories and 28 old CRs (2004–2011) at api.academyruins.com; Wizards' release notes, bulletins and rules-change articles (magic.wizards.com, archive.ormos.uk, the archive also by full text); posts of Matt Tabak, Jess Dunks and Eric Levine on Bluesky (public API); judge forum (16 topics); Cranial Insertion (5 articles); blogs.magicjudges.org; the rules newsgroup rec.games.trading-cards.magic.rules on Google Groups. The staff posts, the judge forum and the judge blogs have nothing on Calamity, Shai-Hulud, The Ur-Sphinx, Zombie Boa or how long a spliced card stays revealed.

**Refused or not available (left alone, not reached another way):**
- web.archive.org: connection cut off; api.stackexchange.com: "too many requests from this IP"; www.essentialmagic.com: connection reset, then 503; crystalkeep.com: no connection.
- Not found (404): the Saviors of Kamigawa CR at academyruins; bulletins at magic.wizards.com for Modern Horizons, Modern Horizons 3 and Bloomburrow (addresses guessed); the Khans of Tarkir bulletin and the Champions and Betrayers FAQs in the archive (Champions read from a mirror).
- robots.txt was read first for every site; none of those used has a rule against Claude.

**Seen by accident.** In the repository, nothing about these questions: a few lines next to the permitted sections of docs/agents/worker.md (start of "Item briefs", rulings batches) and docs/agents/worker-session.md (neighbouring paragraphs). On the web, about two of them: search summaries quoted other engines' pull requests, one about The Ur-Sphinx and (after B4 was written) some about Calamity (a saddler that left and came back is a new object; each repetition chooses anew), and named an XMage issue; none was opened or used. Search result lists named sites that are to be left alone; none was opened. Nothing in the repository was changed.

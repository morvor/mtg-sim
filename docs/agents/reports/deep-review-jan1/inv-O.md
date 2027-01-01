# Investigator's report O (O1, O2, O3)

CR used: data/comprehensive-rules.txt, effective November 6, 2026. Oracle texts and rulings: data/. Every online quotation below was read on the page itself and compared by script with my saved copy (dl-O; scripts-O/verify.py with checks1.json, checks2.json).

Who is quoted:
- Jess Dunks, wotcjess.bsky.social: "Magic's Game Rules Architect. I lead the team that updates Magic's big book of rules". Signs #WotCstaff.
- Matt Tabak, wotcmatt.bsky.social: former rules manager, now a game designer and not on the rules team. Signs #WotCstaff.
- Nathan Long: Magic Rules NetRep (judge forum), natedogg.bsky.social, co-author of Cranial Insertion (CI).
- Callum Milne: official answerer of the judge forum's Rules Q&A, earlier a CI author. Daniel Kitachewsky: L3, Rules NetRep 2013-14. Eli Shiffrin: CI author, later rules manager.
- Isaac King (author of RulesGuru, outsidetheasylum.blog) and Simon Matthee (blog "The Name of the Rule", retired judge): experts, no official standing.

Misquotes in QO.md (the other quoted texts are exact):
- Ravenous Slime: "If a creature an opponent controls would die, instead exile it and put a number of +1/+1 counters equal to that creature's power on this creature."
- Blightbeetle: "Creatures your opponents control can't have +1/+1 counters put on them." (+1/+1 counters only, not "counters").

Summary of verdicts
| | Verdict | Confidence |
|---|---|---|
| O1 Ferocidon alone | P0 gains 2 | 88% (official answer on this board, but hedged) |
| O1 Ferocidon + another creature | 4 life in all | 80% (0: 12%, 2: 8%) |
| O1 Ravenous Slime + Blightbeetle | the counters are put | 85% (by analogy only) |
| O2a Deadpool + Containment Priest | P0 may exchange first; Deadpool enters | 90% (two official answers on this board) |
| O2b Ixidron + Grizzly Bears, Grumgully out | the Bears gets the counter in any order | 75% |
| O3 Norn's Annex | home, P2 unpaid, Gideon paid: legal; P1 paid: illegal | 95% |
| O3 Propaganda | only attacking Gideon Jura (free) is legal | 92% |
| O3 Brainwash | home legal (99%); paid: only Gideon is legal (85%) | |

---------------------------------------------------------------------------------------------------

## O1. The Darkness Crystal and a dying Rampaging Ferocidon: LIKELY, P0 gains 2 life (88%)

### Readings
- A. The modified event has two actions done in order: exile the Ferocidon, then gain 2. When the gain is carried out the Ferocidon's "can't" no longer exists. P0 gains 2.
- B. The modified event is one event judged before anything happens (or both parts happen at once). The Ferocidon's effect exists "before the appropriate event occurs" (614.17a), so the gain is an impossible instruction and is ignored (614.6). P0 gains 0.

### For A
- DECIDING. Jess Dunks, 2026-01-18, https://bsky.app/profile/wotcjess.bsky.social/post/3mcoavnxqj22m. Asked (2026-01-17): "I control The Darkness Crystal, and an opponent controls Rampaging Ferocidon. If the Ferocidon would die, will I gain 2 life?" Answer: "I'd expect you to gain two life here, but that is admittedly a very weird situation. #WotCstaff". Exactly this board, from the head of the rules team, but worded as an expectation: hence 88%, not more.
- Matt Tabak, 2025-06-27, https://bsky.app/profile/wotcmatt.bsky.social/post/3lsmaq6bfmk22 and .../3lsmaq6hrps22 (on Kalitas and a dying Thalia, Heretic Cathar): "Not sure why rulings for Thalia/Kalitas ever had the two actions being performed simultaneously. I can't find any rules to support that. The event gets replaced and then has two actions (exile Thalia, create the tapped token), but when it's finally performed, the two things should happen / sequentially, just like everything else."
- Tabak, 2025-06-28, .../3lsncbsu4722w: "Multiple verbs always indicate separate actions." 2025-06-26, .../3lsjzo5tio22n: "Each verb is its own action. They're pretty much always sequential."
- Tabak, 2026-03-10, .../3mgourkgza222: "Instructions are followed in order. You will gain life if your Vengeant Vampire eats an opposing Quakebringer." (A resolving ability, not a replaced event; Quakebringer says "Your opponents can't gain life.")
- Nathan Long, 2026-05-05, https://bsky.app/profile/natedogg.bsky.social/post/3ml33loz3e22d (does "and" make things simultaneous?): "You always follow the instructions in the order listed on the card."
- CR 611.3a: the effect of a static ability "isn't 'locked in'; it applies at any given moment to whatever its text indicates"; 611.3b: it applies "at all times that the permanent generating it is on the battlefield". Where the CR times the added part of such an effect, it puts it afterwards: 615.5 (prevention effects) "the rest of the effect takes place immediately afterward"; 121.7, card draws after "any parts of the original event that haven't been replaced". No rule says it for replacement effects in general.
- CI 2020-11-02, https://www.cranial-insertion.com/article/3411 (Haese, Long, Hovdenes), on Ravenous Slime: the creature "gets exiled by Ravenous Slime's ability, and then you put a number of +1/+1 counters equal to its power" on the Slime.
- For spells the order is undisputed: CI https://www.cranial-insertion.com/article/3445 (Swords to Plowshares on the Ferocidon): "The Ferocidon isn't on the battlefield when the life is gained"; also articles 2487 and 2472.

### Against A (strongest first)
- Nathan Long as Rules NetRep, 2018-01-04, https://apps.magicjudges.org/forum/topic/40342/ (Kalitas exiles Thalia, Heretic Cathar; the Zombie enters tapped): "before Thalia actually leaves the battlefield, we apply the Kalitas effect to have Thalia go to exile instead of the graveyard and create a token, then (since Thalia still has not left the battlefield yet), we apply Thalia's ability to the token entering." CI 2016-12-12, https://www.cranial-insertion.com/article/2156: the same.
- Tabak, 2025-06-28, .../3lso7qawu3c2w: "The two actions are still part of the same event. You apply the replacement to the event before carrying out any of its instructions." If "can't" effects are checked at that point like replacement effects (614.17 "follow similar rules"; 614.17a), the gain is impossible.
- Long, 2018-10-15, https://apps.magicjudges.org/forum/topic/46286/ calls the two parts of a surveil simultaneous; but Milne, 2018-10-22, https://apps.magicjudges.org/forum/topic/46176/ calls draw and discard sequential. L3 Lev Kotlyar asked for the rule behind the difference (topic 46602): never answered.
- How they fit together: Thalia's is a replacement effect, which changes the event beforehand. A "can't" effect is no replacement effect (614.17); it matters when the instruction is carried out (614.6), and by then the Ferocidon is gone. Dunks's answer fits this; no rule says it in words.
- Dunks's caveat, 2026-03-10, https://bsky.app/profile/wotcjess.bsky.social/post/3mgprjsteos2d: "action" "isn't a well-defined term in the rules, so that generalization doesn't necessarily extend to all other cases."

### Another creature of P1's dying at the same time
No source answers it. (A user asked Tabak just this about state-based actions with replaced steps on 2025-07-13, under .../3lsnci27lqs2w: unanswered.) State-based actions happen "simultaneously as a single event" (704.3) and so do the exiles; the gains follow. The Crystal's own ruling (2025-06-06) counts per creature: "you'll gain 2 life for each of them." So 4 (80%). 0 under reading B (12%). 2 only if each creature's whole modified event were carried out separately with the other creature first (8%).

### Ravenous Slime and Blightbeetle
Same structure (exile, then something a "can't" effect of the exiled creature forbids). Nobody has answered it. By analogy the counters are put (85%). "The exiled creature's last known existence on the battlefield is checked to determine its power." (ruling 2018-07-13).

### Test boards (P0 at 20 life)
| Board | A | B |
|---|---|---|
| Crystal; P1's Ferocidon is destroyed | exiled, P0 at 22 | exiled, P0 at 20 |
| the same, with P1's nontoken Grizzly Bears destroyed at the same time | both exiled, P0 at 24 | both exiled, P0 at 20 (22 in the creature-by-creature variant) |
| P0's Ravenous Slime 1/1; P1's Blightbeetle 1/1 dies | Slime 2/2 (1 counter) | Slime 1/1 |
| the same with Grizzly Bears 2/2 dying too | Slime 4/4 (3 counters) | Slime 1/1 |
| contrast, both readings: Kalitas exiles Thalia, Heretic Cathar | Zombie enters tapped | Zombie enters tapped |

CR history: 614.4, 614.6, 614.17a-c, 611.3b, 608.2c unchanged in substance since 2017 (api.academyruins.com diffs), so the older answers were given under the same text.

---------------------------------------------------------------------------------------------------

## O2. Containment Priest and Deadpool; a source that loses its ability while effects are being applied

### O2a. Deadpool: SETTLED by two official answers on exactly this board (90%)
P0 may apply Deadpool's effect first and exchange with the Priest. Deadpool then enters, and the Priest's effect no longer applies. If the Priest's effect is chosen first, Deadpool is exiled and nothing is exchanged.

For:
- DECIDING. Tabak, 2025-05-08, https://bsky.app/profile/wotcmatt.bsky.social/post/3lop3ouirbk2w (his post carries a screenshot of two questions, which I viewed: Containment Priest on the battlefield, Deadpool put onto it without being cast, may the text boxes be exchanged before he is exiled?): "It depends on the order in which you apply the replacements, but yes, you can have DP yoink the text box in time to have it not apply to himself. #WotCstaff"
- Tabak, 2025-05-09, .../3lopq2m63gc2z: "DP with Containment Priest's text box won't exile himself, if that's the question". .../3loqwxgid6c2i (Priest's effect first): "Right. The event is complete. DP has already been exiled so he's no longer trying to enter the battlefield." .../3loqx3vmrfc2i: "They're all trying to apply replacements to the event of entering the battlefield, so they apply in order". Nathan Long had meant to ask the same (natedogg.bsky.social/post/3lop6d24jwc2x: "this saves me the ask").
- Jess Dunks, 2026-03-24, https://bsky.app/profile/wotcjess.bsky.social/post/3mht4on325k2w (Reanimate on Deadpool, the Priest flashed in; "May I apply Deadpool's replacement first?"): "I don't think 616.1g applies to any of these situations. Clone's effect must be applied first, per 616.1c. You may choose between the other two, per 616.1e. That can produce weird results for sure. #WotCstaff"
- CR 616.1f: the process is repeated "taking into account only replacement or prevention effects that would now be applicable".
- CI 2025-05-05 (Nathan Long's Deadpool article), https://www.cranial-insertion.com/article/4392: with two Deadpools entering together from Saw in Half and choosing the same creature, "You apply the replacement effect of Deadpool A, and that creature has Deadpool A's text box"; the second then finds that text box. The exchange counts as soon as it is applied.

Against (Deadpool exiled in either order, 10%): the general principle below, which both staff answers pass over; a user objected so to Tabak on 2026-03-22 and got no reply. Dunks on rule 614.12, 2026-05-22 (wotcjess/3mmft2j4lac2x), to the new rules manager: "will you please get around to fixing my issues with rule 614.12?" The rule may yet be rewritten.

### The general principle: applying is planning, not doing (about 93%)
A source that leaves, or stops qualifying, through something DONE as the permanent enters (sacrifice, return to hand, exile, payment) still has its effect applied.
- Ruling, Rhythm of the Wild, 2019-05-03 (repeated in the Ravnica Remastered release notes, 2023-12-13, https://archive.ormos.uk/en/articles/feature/2023/12-13-ravnica-remastered-release-notes): "If Rhythm of the Wild leaves the battlefield at the same time that a nontoken creature enters the battlefield (most likely because that creature has a replacement effect, such as that of Rescuer Sphinx), that creature still gets a +1/+1 counter or haste."
- CR 614.13a as reworded on 2026-11-06: you can't choose "the object that will become that permanent or any other object entering or leaving any zone at the same time that object is entering." So what these effects move leaves at the same time as the permanent enters. (Before: "entering the battlefield at the same time as that object". The Star Trek bulletin doesn't mention the change.) Dunks had said of devour on 2026-04-09 (wotcjess/3mj3ncq4tis2y): "I'd expect it to be simultaneous, though looking at the devour rules, there may be some ambiguity that needs to be cleaned up."
- Dunks, 2026-04-24, https://bsky.app/profile/wotcjess.bsky.social/post/3mkb7xjsr6c2j (Gorma, the Gullet and devour): "Even though you've chosen which creatures to devour at that point, they aren't actually sacrificed until the moment the creature enters." And 2026-04-09, .../3mj3h4qsq7s2y: "Because all replacement effects need to exist before the event occurs (in this case the event is entering)", it doesn't count them.
- Long, 2026-04-25, https://bsky.app/profile/natedogg.bsky.social/post/3mkdrdnpekd2u: "Effectively, we apply all of the replacement effects first, before Mycoloth actually enters and the creatures are sacrificed."
- Milne, official answer, 2017-01-06, https://apps.magicjudges.org/forum/topic/31843/: to "apply" "a replacement effect is not to perform the actions it describes, but instead to modify the set of instructions you're about to carry out". (Erebos, devour and the opponent's Imposing Sovereign: he enters tapped although the devoured creatures gave him his devotion.) His reason is 614.12: one checks "what the object would look like on the battlefield". So changes to the entering object itself count at once, changes to other objects don't. By that logic the Priest's loss of its text would not count either: this is the real conflict with the Deadpool answers.
- "Enter the Arena" (Kitachewsky, Lee), 2013-12-31, https://blogs.magicjudges.org/articles/2013/12/31/enter-the-arena/: "Even if Apple chooses to apply Devour first, at this point we only choose what's going to happen, so the three Agents are still on the battlefield." The same article limits it: effects happen simultaneously "so long as they do not chain or preclude each other".

Does it also hold for an effect that only takes the ability away, as Ixidron's does? Ixidron entering alone, P1 controls Imposing Sovereign:
- CI 2014-12-29, https://www.cranial-insertion.com/article/1487, a holiday quiz signed by the magazine's mascot, so of less weight, on exactly this board: "There's no order involved here, so there's no choice for anyone to make. Both effects will apply, and Imposing Sovereign will be turned face down and Ixidron will be tapped."
- The Deadpool answers point the other way (the controller could turn the Sovereign face down first). Ixidron tapped: 70%. Depends on the order: 30%.
So Deadpool's exchange is the one officially answered exception. I would not carry it over to other effects.

CR history: 614.12 was changed in September 2017 (continuous effects already in existence now count too); 616.1e-f only renumbered (2022); 614.12b new in September 2025; 614.13a reworded on 2026-11-06. The articles of 2013-14 are older than the first change, which doesn't touch the point they are cited for.

### O2b. Ixidron and Grizzly Bears entering together, P0 controls Grumgully: LIKELY, the Bears gets the counter in any order (75%)
No source answers this board.
For:
- CR 616.1 orders effects that modify how an event "affects an object": one process for each entering permanent. Ixidron's effect doesn't modify how the Bears enters, so it has no place in the Bears' process.
- "Enter the Arena": an Imposing Sovereign devoured by Mycoloth still taps the opponent's creature that Show and Tell puts in at the same time: "As first you're making the choice and basically working out how everything is going to unfold, and only then carrying out the actions, the Imposing Sovereign is still there when your opponent determines what replacement effects affect their creature."
- Ruling 2024-09-20 (Lakeside Shack's cycle): enters at the same time as a shock land: "use the life totals of all players before choices are made for that shock land's replacement effect".
- CI 2014-12-08, https://www.cranial-insertion.com/article/1470 (Tooth and Nail for Mycoloth and Sutured Ghoul): "you first need to lay out exactly how all the involved replacements are going to affect the event that's about to happen, and only after making all of those decisions will anything actually happen".
- Wizards' Edge of Eternities Update Bulletin (2025), https://magic.wizards.com/en/news/announcements/edge-of-eternities-update-bulletin: "if you have two creatures with devour enter at the same time, you cannot sacrifice the same creature to both instances of devour." A rule was needed: the first choice doesn't remove the creature. Mycoloth ruling 2008-10-01: "All creatures devoured this way are sacrificed at the same time."
- RulesTips 2019-02-22, https://blogs.magicjudges.org/rulestips/2019/02/objects-entering-simultaneously/: "replacement effects that modify how the object enters are going to look at things immediately BEFORE the object enters".
- Experts: King, https://outsidetheasylum.blog/replacement-effect-lookahead/: "this process is carried out for them each independently". Matthee, 2026-01-23, https://blogs.magicjudges.org/nametherule/rules-quiz-ecl/ (Painter's Servant and another creature entering together): the order matters for the Servant itself and never for the other creature.
Against:
- Ruling, Thief of Blood, 2015-11-04: "If more than one Thief of Blood enters the battlefield at the same time, you can apply the replacement effect of any of them. That one will enter with additional +1/+1 counters due to its own ability and the others will not." Here one permanent's applied effect is seen by the next one's. (It can be explained otherwise: a counter can be removed only once.)
- Ruling, Ixidron, 2006-09-25: "that creature will be face down before Ixidron enters." With 614.4 ("must exist before the appropriate event occurs") Grumgully's effect would then be gone in time.
- CI 4392's two Deadpools (above): an exchange seen across two permanents entering together.
CI 2019-09-09, https://www.cranial-insertion.com/article/3105 (Clone and Ixidron entering together: Clone may copy a creature Ixidron turns face down) fits both readings, because 616.1c puts copy effects first anyway.

### Test boards
| Board | Main reading | Other reading |
|---|---|---|
| a. P1: Containment Priest. P0 reanimates Deadpool, applies his effect first, exchanges with the Priest | Deadpool 5/3 on the battlefield with "Flash" and the Priest's ability; the Priest 2/2 with Deadpool's text (P1 loses 3 life at P1's upkeep); P0's Deadpool now exiles other uncast creatures | Deadpool in exile |
| a. the same, the Priest's effect first | Deadpool in exile, no exchange | the same |
| a. the same, exchange with another creature (Grizzly Bears) | the Priest's effect still applies: exile | the same |
| b. P0: Grumgully. Ixidron and Grizzly Bears enter together under P0, Ixidron's effect first | Bears face up 3/3 with a counter; Grumgully a face-down 2/2; Ixidron 2/2 (one face-down creature, and its own counter) | Bears 2/2, no counter (Ixidron 1/1 or 2/2, by what was applied first to it) |
| c. P0: Rhythm of the Wild. Rescuer Sphinx 3/2 enters and returns Rhythm to hand | riot still applies (ruling): 5/4, or 4/3 with haste | only its own counter: 4/3, no haste |
| d. P1: Imposing Sovereign. P0 casts Ixidron | Ixidron tapped (70%) | untapped if P0 applies Ixidron's effect first (30%) |
In b the Bears enters face up by Ixidron's ruling: "If Ixidron and another creature are entering at the same time, the other creature enters face up." In b and d Ixidron's own part (its counter from Grumgully; tapped) rests on the 70% answer; the Bears' counter on the 75% one. A test for b should look at the Bears only.

---------------------------------------------------------------------------------------------------

## O3. Gideon Jura and a tax on attacking

### The principle
A cost the player doesn't accept acts as a restriction: that attack is out, and what it would have obeyed doesn't count. A cost the player accepts is taken as given: among the declarations with the same costs the one obeying most requirements must be made. Tabak:
- 2025-02-07, https://bsky.app/profile/wotcmatt.bsky.social/post/3lhmmnqo5fs24: "You have to obey as many requirements as possible, but you're never forced to pay costs to increase this number. What the rules aren't great at expressing is if you agree to pay a cost, that's factored in, as legality is always looked at in terms of the whole set of attackers."
- 2025-02-08, .../3lho6f6q3k222: "I think individual effects yields more intuitive results. You take accepted costs as givens and see if you're doing the max without adding new costs."

### Norn's Annex: SETTLED (95%)
- Staying home: LEGAL. Attacking P2 without paying: LEGAL. Paying {W/P} and attacking Gideon Jura: LEGAL. Paying {W/P} and attacking P1: ILLEGAL.
- DECIDING. Tabak, 2026-02-25, https://bsky.app/profile/wotcmatt.bsky.social/post/3mfnvu4iys22z, on exactly this board (a multiplayer game, Gideon's +2 and the Annex), agreeing with another user ("If you don't pay for the Annex, then satisfying the only Requirement on your Creature is impossible and is ignored. / You can attack other Players or Permanents, or simply not attack."): "Right. What you can't do is pay the cost to attack and attack Gideon's controller."
- CI 2023-11-06, https://www.cranial-insertion.com/article/4124 (Haese, Long, Hovdenes), Onakke Oathkeeper (a tax on attacking planeswalkers) and Gideon Jura: "You can pay to attack Gideon if you want, or you can not pay and attack other players or planeswalkers, and you can even choose not to have your creatures attack at all."
- Rulings: Gideon Jura 2010-06-15: "If there's a cost associated with having a creature attack, the player isn't forced to pay that cost, so the creature doesn't have to attack in that case either." Norn's Annex 2011-06-01: "your opponents can choose not to attack with a creature with an ability that says it must attack." CI https://www.cranial-insertion.com/article/335: "the creature is not able to attack, and the player is not forced to enable it".

### Propaganda instead: LIKELY (92%), only attacking Gideon Jura is legal
- Propaganda taxes attacks on the player only, so attacking Gideon is free (ruling 2014-02-01). Attacking Gideon, unpaid: LEGAL. Staying home, attacking P2, and paying {2} to attack P1: ILLEGAL.
- DECIDING. Tabak, 2026-02-24, https://bsky.app/profile/wotcmatt.bsky.social/post/3mfmrc7w4gk23: "So, I'm pretty sure the answer wants to be that Propaganda is irrelevant and you're attacking Gideon Jura. That rule has some things that likely need updating. Not mentioning attackable permanents seems to be an oversight." ("That rule" is 802.3a.)
- Same principle: Long, 2026-12-19, https://bsky.app/profile/natedogg.bsky.social/post/3n52dedpvl224 and .../3n52dedpwkd24 (A's creature goaded by B, C has Ghostly Prison): "Either they pay to attack C, or they attack B." "if A doesn't want to pay the tax, then the goaded creature has to attack the player who goaded it - B." CI 2016-12-05, https://www.cranial-insertion.com/article/2150 (Fumiko and Propaganda): "If they're not paying—and it's legal for them to attack something else, that's what they're going to have to do." Baird ruling 2023-07-28: "If there's no other player, planeswalker, or battle to attack, that creature simply doesn't attack."
- Against: the letter of 802.3a, unchanged since: "Restrictions and requirements that apply to attacking a specific player apply only to creatures attacking that player." Read strictly it would free a creature that attacks P2. Tabak calls the gap an oversight.

### A cost to attack at all (Brainwash on P0's creature, {3})
- Staying home: LEGAL (99%). 508.1d; Oppressive Rays ruling 2014-07-18: "The enchanted creature's controller can choose to not attack or block with it even if it must attack or block if able." Long as NetRep, 2016-02-17, https://apps.magicjudges.org/forum/topic/24874/, and on Toski with Brainwash, 2025-08-31, https://bsky.app/profile/natedogg.bsky.social/post/3lxpwknsajk23. Wizards' Saturday School, 2004-10-16, https://archive.ormos.uk/en/articles/saturdayschool/2004/10-16-deathcurse-you-captain-obvious: "if you don't pay the two mana to bail out a Battle-Mad Ronin, he won't be 'able' to attack."
- Attacking P2 without paying: impossible, Brainwash covers every attack.
- Paying {3} and attacking Gideon Jura: LEGAL. Paying {3} and attacking P2 or P1: ILLEGAL (85%): by Tabak's "accepted costs as givens" the same {3} allows an attack that obeys one requirement instead of none. No official answer on this board.
- The same structure, experts: RulesTips 2019-02-18 (Trevor Nunez), https://blogs.magicjudges.org/rulestips/2019/02/multiple-forbidding-spirits/: "You can pay if you want to, and if you do the creature will have to attack". King, https://outsidetheasylum.blog/declaring-attackers/, question 2 (Qal Sisma Behemoth, {2} to attack at all, goaded by Alice): "You can either attack Bob or not attack at all. You cannot attack Alice."; and on War Tax: "if you do pay it, then the creature must attack Alice and you don't have the choice to attack Bob."

### Strongest evidence against the principle
The letter of 508.1d: "If a creature can't attack unless a player pays a cost, that player is not required to pay that cost, even if attacking with that creature would increase the number of requirements being obeyed." It says nothing about a player who does pay, and Gideon's second ruling says that a creature that "can't attack Gideon Jura" may "attack you, another one of your planeswalkers, or nothing at all". Read so, a creature whose requirement is taxed is free, and paying to attack P1 (Annex) or P1/P2 (Brainwash) would be legal. Tabak's answer refutes this for the Annex board; Long 2026 and CI 2016 refute the wider form (an unpaid tax doesn't free the creature elsewhere). For Brainwash only the stated principle and the experts speak.

### Test boards (three players; P0 has one untapped Grizzly Bears, {W} and {3} available, 20 life)
| Declaration | Annex | Propaganda | Brainwash on the Bears |
|---|---|---|---|
| stays home | legal | ILLEGAL | legal |
| attacks P2, unpaid | legal | ILLEGAL | impossible |
| attacks P2, paid | no cost to pay | no cost to pay | ILLEGAL (other reading: legal) |
| attacks Gideon Jura | legal, {W} or 2 life (20 -> 18) | legal, free | legal, {3} |
| attacks P1, paid | ILLEGAL (other reading: legal) | ILLEGAL | ILLEGAL (other reading: legal) |
CR history: 508.1d only reworded (2017, 2018), 802.3a unchanged.

---------------------------------------------------------------------------------------------------

## What was searched
- Bluesky, public API: the whole feeds of wotcjess, wotcmatt, raginglevine.com (Eric Levine, rules manager since May 2026; nothing on these boards) and natedogg, with the parents of replies.
- Judge forum, Rules Q&A, by keyword: nothing on the Ferocidon, Ravenous Slime, Blightbeetle, Grumgully, Rescuer Sphinx, Norn's Annex, Brainwash, goad with a tax.
- Cranial Insertion (264 articles fetched), RulesTips (eight pages), "The Name of the Rule", outsidetheasylum.blog, Wizards' update bulletins 2025-26 (magic.wizards.com), the Ormos archive of Wizards' articles (Saturday School, Ask Wizards, update bulletins 2009-2017, release notes), rule history at api.academyruins.com, six web searches.
- Usenet: Google Groups' robots.txt closes its search pages, so I used only what web searches brought up; one thread read, nothing relevant.

## Refused or not read
- No site refused a request. Two addresses I guessed for Wizards' Spider-Man bulletin don't exist (404). The judge blog page .../ftw/l3-prep/advanced-rules-and-policy/enters-the-battlefield-replacement-effects/ came back empty (200, 0 bytes).
- Not used, as ordered: rulesguru.org, the Stack Exchange API, Bluesky's searchPosts, and the sites named in the task. Nathan Long's long Deadpool FAQ is on reddit: left alone, unread.
- From the repository I read only what the brief allows. The project's CLAUDE.md was put into my context automatically; it says nothing about these questions.

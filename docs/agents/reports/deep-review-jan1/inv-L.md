# Investigation L (questions L1, L2, L3)

CR used: data/comprehensive-rules.txt, effective November 6, 2026. Rulings and Oracle texts: the Scryfall files in data/.
"Ormos" = https://archive.ormos.uk, a copy of Wizards' own articles. "JF" = the judge forum (apps.magicjudges.org, forum 73).
Nothing was refused. No request went to rulesguru.org or to the Stack Exchange API.

---------------------------------------------------------------------------------------------------

## L1 (id 178). Space Beleren: does a phased-out creature keep its sector when the last space sculptor leaves?

**VERDICT: LIKELY, 86 %: the old sector is lost; a sector is chosen again once the creature has phased in.**
(13 %: it still has its old sector. 1 %: the sector was already lost by phasing out.)
No rule, ruling, release note, staff answer or forum answer names the case.

### The texts

- 702.158b: "A sector designation is a designation a permanent can have. [...] Only permanents can have a sector designation. Once a
  permanent gets a sector designation, it keeps it until no player controls a permanent with space sculptor or an ability whose source
  has space sculptor."
- 702.158c / 704.5u: a state-based action has the controller of each creature "without a sector designation" choose one while a permanent
  with space sculptor is on the battlefield (players without a space sculptor first).
- 702.26b: "Except for rules and effects that specifically mention phased-out permanents, a phased-out permanent is treated as though it
  does not exist. It can't affect or be affected by anything else in the game."
- 702.26d: "Counters and stickers remain on a permanent while it's phased out." (Designations aren't mentioned.) 702.26f: "Continuous
  effects that affect a phased-out permanent may expire while that permanent is phased out. If so, they will no longer affect that
  permanent once it's phased in."
- 723.3c: "As a permanent with a prepare spell gains the prepared designation or phases in prepared [...]": a designation as such
  survives phasing out and in.
- History (https://api.academyruins.com/cr/trace/702.158b): 702.158 and 704.5u came with Unfinity (October 2022). The only change since:
  The Brothers' War (November 2022) added "or an ability whose source has space sculptor" to 702.158b; that bulletin doesn't explain it.
  Unfinity's rules changes say only: "Technically, dividing the battlefield into sectors means giving each creature a sector designation
  that Mr. Beleren's other abilities can refer to." (https://archive.ormos.uk/en/articles/feature/2022/10-18-comprehensive-rules-changes)

### Reading A: lost; a sector is chosen again

1. 702.158b writes the end into the designation itself, as a condition of the whole game ("until no player controls a permanent with
   space sculptor ..."), not as something that happens to each creature. For a while nobody controlled one, so the "until" has passed. The
   phased-out permanent needn't be seen or affected for that.
2. Ruling 2022-10-07 (Space Beleren; the same text in the Unfinity release notes,
   https://archive.ormos.uk/en/articles/feature/2022/10-07-unfinity-release-notes): "As soon as there are no permanents with space sculptor
   on the battlefield, **all** sector assignments are lost. [...] If another (or the same) Space Beleren returns to the battlefield,
   creatures on the battlefield at that time will once again be assigned to sectors, but their new sector assignments are not influenced
   by any previous sector assignments they may have had." This is the official source nearest to the question. It says "all", and it wants
   nothing of the first Space Beleren's time to carry over into the second's. (It speaks of creatures "on the battlefield at that time",
   and a phased-out creature is treated as though it weren't there: so it isn't literally the case.)
3. What has a built-in end runs out on a phased-out permanent as usual: 702.26f, and Mark Gottlieb (rules manager then) when the present
   phasing rules were made, July 2009 Update Bulletin (https://archive.ormos.uk/en/articles/feature/2009/07-08-july-2009-update-bulletin-3,
   at 702.23): "if a continuous effect with a limited duration affects a permanent that phases out, the effect won't automatically end. The
   effect will just expire as normal (for example, if it lasts "until end of turn," it'll probably expire while the permanent is phased
   out)." Likewise Nathan Long (L2, answers questions daily), Bluesky, 2026-05-24
   (https://bsky.app/profile/natedogg.bsky.social/post/3mmmqnuduy22r): "even while it's phased out, continuous effects that are affecting it can
   still wear off like normal". A designation isn't a continuous effect, so this is the nearest analogy, not the rule itself.
4. Reading B proves too much. Other designations carry their end in the same way: goaded "until the next turn of the controller of that
   spell or ability" (701.15a), saddled "stays saddled until the end of the turn or it leaves the battlefield" (702.171b), Ring-bearer
   "until another creature becomes your Ring-bearer or another player gains control of it" (701.54a). None of them mentions phased-out
   permanents. Under B a creature that was phased out at the decisive moment would come back goaded, saddled for good, or as a second
   Ring-bearer, against the ruling of 2023-06-16 ("Each player can have only one emblem named The Ring and only one Ring-bearer at a
   time").

### Reading B: it keeps the old sector (no choice is made)

1. 702.26b taken at its word: losing the designation would be "affecting" a permanent that is treated as though it didn't exist, and
   702.158b doesn't "specifically mention phased-out permanents". Where the rules want to reach them, they say so: 514.2 ("all damage
   marked on permanents (including phased-out permanents) is removed"), 708.5 ("even if it's phased out"), 702.26k.
2. 702.26f speaks of continuous effects only, and a designation isn't one.
3. Bestow is a precedent for a "lasts until" that a phased-out permanent missed: 702.103g ("If a bestowed Aura phases in unattached, it ceases
   to be bestowed"), explained by Eli Shiffrin (rules manager then) in Core Set 2020's rules changes, 2019-07-03
   (https://archive.ormos.uk/en/articles/feature/2019/07-03-core-set-2020-comprehensive-rules-changes, at 702.102f): "It didn't "become unattached"
   since it was phased out when the attachment was broken, but we definitely want the bestow effect to end. This rule makes that happen." Space
   sculptor has no such extra rule. But there the end is an event of the phased-out Aura itself (it "becomes unattached"), here it is a state of other
   permanents; and the wish was the same as in A: it should end.
4. A judge's view of another designation: Simon Matthee, "The Name of the Rule", 2026-08-20 (https://blogs.magicjudges.org/nametherule/pra-sos/), on a proposed rule by which a
   permanent would become unprepared: "the phased-out permanent retains its designation. Also, this rule couldn't find the permanent while it's phased out even if it wanted to
   [CR 702.26b]." (A private proposal; and that rule would take the designation away from the permanent, an action, whereas 702.158b only says how long it lasts.)
5. Against B: 514.2 performs an action on each permanent (it removes damage), so it has to name those it reaches; 702.158b performs none,
   it only says how long the designation lasts. And 514.2 itself names the phased-out ones only for the damage: for "until end of turn"
   effects it doesn't, and those end for phased-out permanents all the same (702.26f).

### Reading C: lost by phasing out as such

Nothing supports it: 723.3c ("phases in prepared") and 702.26d (the permanent doesn't change zones, its history isn't touched) are
against it.

### Nearest staff answer

Jess Dunks (Wizards' rules team), Bluesky, 2026-04-28, https://bsky.app/profile/wotcjess.bsky.social/post/3mklrs5yjcs2a, on what is now
723.3c: "The copy exists only as long as the permanent is on the battlefield. That duration ends at the time it phases out because the game
doesn't see it on the battlefield anymore (except for rules and effects that specifically mention phased out objects)". It shows two things: a
duration in a rule ends the moment its condition fails (for A), and the staff do take 702.26b's "specifically mention" seriously (for B).
It isn't about a designation of the phased-out permanent itself.

Searched without result: the whole public feeds of Jess Dunks (209 posts), Matt Tabak (2904), Eric Levine (223) and Nathan Long (4590); JF ("space sculptor", "sector
Beleren", "Ring-bearer phased", "goaded phased", "designation phased", "phasing"); the archive's 89,703 articles for "Space Beleren" (6, only the
release notes and the rules changes say anything); the 41 posts of "The Name of the Rule" (2025 to 2026); the newest release notes with phasing (Reality Fracture); the web.

### Test

P0: Space Beleren. P1: Grizzly Bears, assigned by P1 to alpha. Reality Ripple phases the Bears out. Space Beleren leaves the battlefield
(no space sculptor anywhere), then P0 gets another Space Beleren. On P1's next untap step the Bears phase in.
- A: the Bears have no sector; the state-based action at the next priority (P1's upkeep) asks P1 once more, and P1 may answer beta. P0's -1 on
  alpha then gives the Bears nothing; on beta a +1/+1 counter.
- B: nobody is asked; the Bears are still in alpha.
Control case without a gap (a second Space Beleren enters before the first one leaves): the Bears phase in with their old sector, and nobody is asked.


---------------------------------------------------------------------------------------------------

## L2 (id 180). Rock Hydra with two +1/+1 counters, 2 damage with lifelink and 2 without at the same time

**VERDICT: LIKELY, 89 %: two of the four points are prevented, and the controller of Rock Hydra chooses which two, point by point (also one
from each source).** So the lifelinker's controller gains 0, 1 or 2 life, as Rock Hydra's controller decides.
(5 %: same player, but source by source, so 0 or 2, never 1. 3 %: all four points are prevented, gain 0. 3 %: somebody else decides.)
That it is two points and not four is practically settled (rules team, 1994, below); who chooses rests on analogy.
**If some of it can't be prevented: LIKELY, 80 %:** a counter spent on an unpreventable point is lost and prevents nothing; the same player may
let the counters go to the preventable points instead. No source states the case itself; no rule names the chooser for a static ability in so many words.

### The texts

- Rock Hydra is the only card with this template. Its one ruling on it, 2008-08-01: "If damage that would be dealt to Rock Hydra can't be
  prevented, you still remove a +1/+1 counter from it for each 1 damage dealt."
- **WotC Rules Team, January 24, 1994**, in Stephen D'Angelo's "Rulings Summary: Cards" (08/07/95) on the Usenet rules group
  (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/YK3GhuLzaM8; the same in the summary of 12/19/94): "The Rock Hydra loses counters
  instead of taking damage until it runs out of counters. Then damage is applied normally. [...] Losing a counter is another way to prevent the damage."
  Today's Oracle text says the same in today's words. Nothing there on several sources.
- 615.7 (effects "generated by the resolution of a spell or ability" only): "Each 1 damage that would be dealt to the "shielded" permanent or
  player is prevented. Preventing 1 damage reduces the remaining shield by 1. If damage would be dealt to the shielded permanent or player by
  two or more applicable sources at the same time, the player or the controller of the permanent chooses which damage the shield prevents."
- 615.10 (static abilities): "Such an effect prevents only the indicated amount of damage in any applicable damage event at any given time. It
  will apply separately to damage from other applicable events that would happen at the same time, or at a different time." Silent on who chooses.
- 616.1: "If two or more replacement and/or prevention effects are attempting to modify the way an event affects an object or player, the
  affected object's controller [...] or the affected player chooses one to apply"; 616.1f: repeat with those "that would now be applicable".
- 615.12: "If unpreventable damage would be dealt, any applicable prevention effects are still applied to it. Those effects won't prevent any
  damage, but any additional effects they have will take place. Existing damage prevention shields won't be reduced by damage that can't be
  prevented." 615.12a: just once per unpreventable damage event.
- 510.2: all combat damage is dealt simultaneously. 120.3f / 615.6: lifelink counts damage dealt; prevented damage "never happens".
- History: 615.7 is the old 419.7b (only reworded since: "any target", "permanent"); 615.10 and 615.12 were 615.9 and 615.11 until Hour of Devastation.

### Reading A: point by point, Rock Hydra's controller chooses

1. The card's words: "For each 1 damage [...], if it has a +1/+1 counter on it, remove a +1/+1 counter from it and prevent that 1 damage." Each
   point is its own application, and the condition is asked for each. After two applications there is no counter and the rest is dealt ("until it
   runs out of counters. Then damage is applied normally"). With four applications waiting for one event, 616.1/616.1f give the order to the affected object's controller.
2. The nearest official source, because it too is a **static** ability that prevents a limited amount: **Cover of Winter, ruling 2006-07-15**
   ("If a creature would deal combat damage to you and/or one or more creatures you control, prevent X of that damage"): "If a creature's combat
   damage is assigned to multiple recipients [...], **you decide how to divide the prevention effect.** You may prevent damage that would be dealt
   to the first creature, the second creature, and/or you, as long as the total amount of that creature's damage that would be prevented is X."
   So the free division of 615.7 isn't confined to shields from resolved effects. ("You" is there both the ability's controller and the
   controller of what is damaged, as with Rock Hydra.)
3. Official rulings on limited prevention by resolved effects all say the same and split single points: Vengeful Archon 2010-08-15 ("you choose which
   of that damage to prevent [...] you might choose to prevent 1 damage from the Scroll Thief and 2 damage from the Siege Mastodon"), Acolyte's
   Reward 2014-02-01, Divine Deflection 2012-05-01, Refraction Trap 2010-03-01, Remedy 2022-12-08 ("that target or that target's controller
   chooses which source's damage to prevent for each "shield"").
4. The lifelink case itself, with a resolved shield: John Carter, Saturday School, 2004-10-16
   (https://archive.ormos.uk/en/articles/saturdayschool/2004/10-16-deathcurse-you-captain-obvious): "You, as the player being damaged, decide which
   damage gets prevented [CR 419.7b]. Preventing the Warhammered Cub's six would mean the gain life trigger wouldn't happen for your opponent."
   Nathan Long, Magic Rules Tips, 2013-07-04 (https://blogs.magicjudges.org/rulestips/2013/07/test-of-faith-and-multiple-blockers/), a 6/6 with Test of Faith blocked by a
   Vampire Nighthawk (lifelink, deathtouch) and a 4/4: "the controller of the creature will get to choose which damage is prevented. [...] if I choose to prevent two damage
   from the Nighthawk and one damage from the 4/4, [...] you won't gain any life, since the damage the Nighthawk would deal is prevented." Carsten Haese, Cranial Insertion,
   2014-03-03 (https://www.cranial-insertion.com/article/1223): "you could prevent 3 from the 3/3 and 4 from the 8/8, or none from the 3/3 and 7 from the 8/8, or any other combination in between."
   Also Rune Horvik, 2003-02-22 (https://archive.ormos.uk/en/articles/saturdayschool/2003/02-22-saturday-school-16): "the affected player (or the
   player who controls the creature if the shield is on a creature) chooses which damage to prevent [...] he can choose which points of damage are
   prevented"; Nathan Long (L2, NetRep), JF 10258, 2014-05-29 (https://apps.magicjudges.org/forum/topic/10258/): "the controller of the object that
   would be damaged gets to choose which damage is prevented."
   For two static prevention effects on one creature: Nathan Long, Bluesky, 2025-12-25 (https://bsky.app/profile/natedogg.bsky.social/post/3matiaffbik2t):
   "you (the controller of Anti-Venom) get to choose the order those prevention effects are applied in"; the same in Phyrexian Hydra's ruling, 2011-06-01.
5. The principle, from the staff: Matt Tabak, Bluesky, 2026-06-20 (https://bsky.app/profile/wotcmatt.bsky.social/post/3moqm7g4izk2d): "You need a
   consistent, fairly easy-to-apply standard [...] and referencing the affected object's controller or player, which is always one person, is easier
   than trying to untangle effects that often come from sources controlled by multiples."
Against A: 615.7's sentence is confined by its first words to effects of resolved spells and abilities, and 615.10 says nothing of a choice.

### Reading B: the counters are asked once, all four points are prevented

For B: 615.5 ("The prevention takes place at the time the original event would have happened; the rest of the effect takes place immediately
afterward"): if the counters leave only afterwards, every point finds a counter. And the Phantoms, Undergrowth Champion, Oathsworn Knight, Protean
Hydra, Ugin's Conjurant and Polukranos do prevent all simultaneous damage, even more than they have counters.
Against B: the rules team's sentence of 1994 ("until it runs out of counters. Then damage is applied normally"). And those cards say "If damage would be dealt to this
creature [...], prevent that damage", all of it in one application (Phantom ruling 2022-12-08:
"all of the damage is prevented and only one +1/+1 counter is removed"). Rock Hydra says "For each 1 damage", names the removal before the prevention and
ties it to a counter being there; under B that condition would never limit anything within one event. Compare Soul Echo ("for each 1 damage [...] remove
an echo counter [...] instead", without "if it has one"): only there does the ruling of 2004-10-04 let an empty card go on working.

### Reading C: source by source

615.10 treats the damage of each source as its own event, and for "If a source would deal damage" cards that is right. Rock Hydra doesn't say "a source",
and the unit it names is 1 damage. C and A give the choice to the same player; they differ only for the split 1 + 1.

### When some of the damage can't be prevented

- 615.12 and the 2008 ruling: the ability is applied to an unpreventable point too; the counter goes, the point is dealt. Wizards repeat it for every
  relative (Undergrowth Champion 2015-08-25, Oathsworn Knight 2019-10-04, Polukranos 2020-01-24, Phantoms 2022-12-08, Bloatfly Swarm 2024-03-08).
- The last sentence of 615.12 ("shields won't be reduced") doesn't save the counters: it is about 615.7's shields (Magic 2013 bulletin, 2012-07-04,
  https://archive.ormos.uk/en/articles/feature/2012/07-04-magic-2013-update-bulletin-3: "rule 615.7 makes it clear that a damage prevention shield is
  reduced by actually preventing damage"), while here the removal is an effect of the ability, and the 2008 ruling still stands.
- Preventable and unpreventable damage of one event are treated apart (Stormwild Capridor, 2020-04-17). So with two counters, 2 unpreventable and 2
  preventable points, the order of 616.1 decides: counters to the preventable points first = 2 prevented, 2 dealt; to the unpreventable first = 0
  prevented, 4 dealt. Nothing forces or forbids either order. With four counters there is no choice to make: all four go, 2 prevented, 2 dealt.

Searched without result: JF ("Rock Hydra", "Soul Echo", "Cover of Winter", "Protean Hydra lifelink", "Phantom creature multiple blockers", "static prevention
simultaneous sources", "Daunting Defender choose" and others); the 42 archive articles naming Rock Hydra; the three staff feeds and Nathan Long's; the Usenet
rules group (the rulings summaries of 1994 to 1997, found through a web search); Cranial Insertion; "The Name of the Rule"; the web. (A web search summary
mentioned how another program divides the counters; not opened and not used here.)

### Test

P0: Rock Hydra with two +1/+1 counters and Divine Transformation (+3/+3, so that it survives) attacks. P1 blocks with Ajani's Sunstriker (2/2 lifelink) and
Grizzly Bears (2/2). Both deal 2.
- A: P0 is asked. 2 damage marked on the Hydra, no counters left; P1 gains 0 (both counters for the Sunstriker's damage), 1 (one each) or 2.
- B: nobody is asked, 0 damage marked, no counters, P1 gains 0. C: P0 is asked for a source: P1 gains 0 or 2.
Second case: Excruciator (7/7, its damage can't be prevented) instead of the Bears, more toughness for the Hydra: P0 may prevent the Sunstriker's 2 (7 damage marked, P1
gains 0), or lose both counters to Excruciator's damage (9 marked, P1 gains 2), or one each (8 marked, P1 gains 1). Always no counters left.

---------------------------------------------------------------------------------------------------

## L3 (id 181). Dominion Saboteur as a copy of Everflowing Chalice / Tumble Magnet that Essence of the Wild then turns into an Essence of the Wild

**VERDICT, Chalice: LIKELY, 84 %: 0 charge counters** (6 counters: 16 %).
**VERDICT, Tumble Magnet: LIKELY, 76 %: 6 charge counters**, the Magnet's own three doubled (10: 16 %. 0: 8 %).
707.9e decides the first by its purpose, not quite by its letter: Saboteur's counters stand in a sentence of their own ("If you do, ..."), not in the "except"
clause. No source names Saboteur with a later copy effect.

### The texts

- Saboteur: "You may have this creature enter as a copy of any artifact or creature on the battlefield, except it isn't legendary. If you do, it enters with
  additional counters on it equal to the same number and kinds of counters the copied permanent has on it." Chalice: "enters with a charge counter on it for each
  time it was kicked" (a copy isn't kicked, ruling 2024-11-08: 0 of its own). Magnet: "enters with three charge counters on it."
- 616.1c, 616.1f, 616.2, 614.12: copy effects come first; after each effect one looks again at what is applicable now, "taking into account replacement effects that
  have already modified how it enters the battlefield". So: Saboteur's copy effect; then, in any order its controller likes, the Magnet's own ability, Doubling
  Season (614.16: also for counters from replacement effects) and Displaced Dinosaurs; once the Dinosaurs have made it a creature, Essence of the Wild's effect is
  applicable and as a copy effect must be taken next. 614.5: each effect once.
- **707.9e**: "Some replacement effects that generate copy effects include an exception that's an additional effect rather than a modification of the affected object's
  characteristics. If another copy effect is applied to that object after applying the copy effect with that exception, the exception's effect doesn't happen."
  (Example: Altered Ego, "except it enters with X additional +1/+1 counters on it", copies Clone, which copies something else: no counters.)
- 707.9g: the same for a triggered ability "written in the same paragraph" and linked to the copy effect: "the ability doesn't trigger."
- History: 707.9e was made in June 2019 (Modern Horizons, as 706.9e), its text is unchanged since. 707.9g came two months later (Commander 2019, as 706.9f) and got its present
  words with Throne of Eldraine.

### The deciding source

**Eli Shiffrin, rules manager then, Core Set 2020 Comprehensive Rules Changes, 2019-07-03, on 706.9e (now 707.9e)**,
https://archive.ormos.uk/en/articles/feature/2019/07-03-core-set-2020-comprehensive-rules-changes : "Until Spark Double, there was no way to get a benefit out of having a
Clone copy another Clone (which is itself not copying anything) over and over and over. If it gained an ability from doing so (like Progenitor Mimic), it overwrote
that each time. [...] But Spark Double would add a counter each time, and that was just silly. [...] This new rule changes that so it does: **copying something else wipes
out the other bonuses of the first copy effect.**"
It gives both halves of the answer:
(i) the aim is general, "the other bonuses of the first copy effect" (that this includes a bonus in a sentence of its own is an inference, see A1 to A3);
(ii) without the rule, counters that an already applied replacement effect has added stay, although the object becomes a copy of something else afterwards.
(ii) is said outright for the time before the rule: Nathan Long (L2, NetRep), JF 50139, 2019-05-14 (https://apps.magicjudges.org/forum/topic/50139/): "yes, this currently works.
The counter is not part of the copy effect, so it's not overwritten when you apply the new copy effect, so it will accumulate counters", with the rules manager's own words
from Twitter: "Apply replacement, then it sets up a replacement for a counter and a copy effect. The copy effect makes a new replacement applicable. Apply
replacement, [...]". (i) again: Nathan Long, Bluesky, 2026-01-08 (https://bsky.app/profile/natedogg.bsky.social/post/3mbx3xhu2jc2i): "applying a new copy effect erased the gains from the
previous copy effect so Spark Double wouldn't keep gaining counters".

### Reading A: Chalice 0, Magnet 6 (707.9e covers Saboteur's counters; what other effects have added stays)

1. Saboteur's second sentence is an additional effect of the same replacement effect that makes the copy: "If you do" ties it to the copying. Essence's effect is "another copy
   effect" applied afterwards, so it "doesn't happen"; what doesn't happen can't be doubled either. (So not 10 - 2 = 8 for the Magnet.)
2. The loop that 707.9e was made against exists with Saboteur word for word: it copies a Saboteur that copies nothing and has one +1/+1 counter, gains its "You may have this creature
   enter as a copy", copies it again, and so on, one more counter each time. If the second sentence weren't covered, 707.9e would fail at the very thing it is for.
3. Throne of Eldraine's changes, 2019-09-27 (https://archive.ormos.uk/en/articles/feature/2019/09-27-comprehensive-rules-changes), on today's 707.9g, for a separate sentence of the same paragraph:
   "This rule spells out that Wall of Stolen Identity only gets to trigger if its copy effect is the last one to copy the creature. This stops any sort of awful loops [...]" Same aim.
4. The Magnet's three come from another effect, the ability it had at that moment (707.5: "those abilities will take effect"); it isn't part of any copy effect. It has been applied,
   and nothing undoes an applied effect: 616.1f only asks which effects "would now be applicable"; 614.12 reckons with those that "have already modified how it enters". Callum Milne
   (forum moderator), JF 31843, 2017-01-06 (https://apps.magicjudges.org/forum/topic/31843/): "to "apply" a replacement effect is not to perform the actions it describes, but instead to modify
   the set of instructions you're about to carry out." Simon Matthee, rules quiz, 2026-04-29 (https://blogs.magicjudges.org/nametherule/rules-quiz-sos/, question 16), where a later effect takes
   the counters away again: "It still enters the battlefield tapped, since this part has already been applied to the upcoming event".
5. Daniel Kitachewsky (L3 then, NetRep) and James Do Hung Lee, "Enter the Arena", 2013-12-31 (https://blogs.magicjudges.org/articles/2013/12/31/enter-the-arena/): "if you cast a Triskelion while you
   control Essence of the Wild, your Triskelion will enter the battlefield as an Essence of the Wild with no +1/+1 counters, since that replacement effect isn't around anymore after you apply Essence of
   the Wild, **and you can't choose it first.**" With the Dinosaurs one can: the Magnet's ability is chosen first, because Essence isn't applicable yet.
6. Why 616.1c exists (September 2011 bulletin, https://archive.ormos.uk/en/articles/feature/2011/09-22-september-2011-update-bulletin, and Essence's ruling 2011-09-22: "a minor rules change to make
   Essence of the Wild and similar cards in the future work intuitively"): putting copy effects first was needed only if an "enters with" effect applied before them would have stayed.
   (That is my inference; the bulletin gives no reason.)

### Reading B: Chalice 6, Magnet (2 + 3) x 2 = 10 (707.9e taken literally)

For B: 707.9e speaks of "an exception", and its model card says "except it enters with"; Saboteur's sentence isn't one. Its rulings (2026-10-07; release notes,
https://magic.wizards.com/en/news/feature/star-trek-release-notes) speak three times of "the listed exception" in the singular: not being legendary. For Wall of Stolen Identity's separate
sentence a rule of its own (707.9g) was thought necessary, and the Star Trek update bulletin (2026-11-06, https://magic.wizards.com/en/news/announcements/star-trek-update-bulletin) has none for Saboteur.
Against B: points 1 to 3 above; B brings back the endless loop.

### Reading C: 0 and 0 (becoming Essence of the Wild wipes out every "enters with")

For C: Essence's ruling 2011-09-22: "a creature that would normally enter with counters on it will enter as an Essence of the Wild with no counters" (Infinite Reflection 2012-05-01 alike).
Against C: the same ruling gives the reason, "won't be applied because the creature will already be Essence of the Wild at that point": not applied, as opposed to applied and wiped. Here they
were applied before. And (ii) above. That another ruling of that day lets "external abilities" still work shows that nothing is wiped as such.

### Order

The Chalice's number doesn't depend on the order. The Magnet's does: whoever applies the Dinosaurs before the Magnet's own ability has to apply Essence at once, and the Magnet's ability is
gone: A 0, B 2 x 2 = 4. Doubling Season applied before the Magnet's own ability: A 3, B 2 x 2 + 3 = 7. The question's numbers are for: Saboteur, Magnet, Doubling Season, Dinosaurs, Essence.
Jess Dunks, Bluesky, 2026-03-24 (https://bsky.app/profile/wotcjess.bsky.social/post/3mht4on325k2w), on a similar case: "Clone's effect must be applied first, per 616.1c. You may choose between the other
two, per 616.1e. That can produce weird results for sure." That a type change by a static ability makes Essence applicable: JF 38627, Callum Milne, 2017-10-03.

Searched without result: the feeds of Jess Dunks, Matt Tabak, Eric Levine and Nathan Long ("Saboteur", "Spark Double", "Altered Ego", "Essence of the Wild", "707.9e", "enters with" and copies); JF (Essence, Progenitor
Mimic, Spark Double, Mimeoplasm, Doubling Season with entering permanents; topics 4737 and 50275 ask near questions and were closed unanswered); Cranial Insertion (23 articles; 2873: Genesis
Hydra + Essence = the ruling's order); "The Name of the Rule"; the archive; four web searches for Saboteur.

### Test

P0: Doubling Season, Displaced Dinosaurs, Essence of the Wild, and the artifact to copy; P0 casts Dominion Saboteur.
1. Everflowing Chalice with three charge counters. Order: Saboteur, Doubling Season, Dinosaurs, Essence. An Essence of the Wild with A/C 0, B 6 charge counters.
2. Tumble Magnet with two. Order: Saboteur, Magnet, Doubling Season, Dinosaurs, Essence. A 6, B 10, C 0.
3. Without Doubling Season: Chalice A/C 0, B 3; Magnet A 3, B 5, C 0.
4. The loop, without all that: Saboteur copies a Saboteur that copies nothing and has one +1/+1 counter, twice in a row, then nothing: A 1 counter, B 2.
Control, the same in every reading: without Essence of the Wild the Saboteur is a Chalice with 6, or a Magnet with 10.

---------------------------------------------------------------------------------------------------

## Notes

- Refused: nothing. No request went to rulesguru.org or to the Stack Exchange API; Bluesky's searchPosts wasn't used.
- Seen by accident, and not used: the end of docs/agents/worker.md beyond the allowed section (general remarks on batches of rulings, nothing on these questions); web search summaries that named
  other programs' issue pages on Rock Hydra and said how one of them divides the counters (the pages weren't opened).
- The percentages are judgments, not measurements. Nobody in authority was found answering any of the three cases itself.

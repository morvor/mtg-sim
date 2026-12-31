# Investigation F (ids 157, 158, 159): result

2026-12-31. Rules are quoted from data/comprehensive-rules.txt (effective 2026-11-06), Oracle texts and rulings from data/.
Every quotation below was compared by script with the downloaded original, except where it says "not read".
"Staff" = Wizards of the Coast (posts tagged #WotCstaff). Judges' answers are marked as such: they support, they don't decide.

| Question | Verdict | |
|---|---|---|
| F1a plain Equipment, attached, becomes a copy of Rabbit Battery | a creature, so unattached by 704.5p | LIKELY 95% |
| F1b attached with reconfigure, loses its abilities | still not a creature, stays attached | SETTLED (ruling) |
| F1b' attached with reconfigure, becomes a copy of an Equipment without it | same: not a creature, stays attached | LIKELY 95% |
| F1c as F1b, then moved to another creature by an effect | effect ended, a creature, unattached by 704.5p | LIKELY 85% |
| F2 replacement effects as it enters (Authority, Containment Priest) | not a creature: untapped, not exiled | LIKELY 90% |
| F2 "whenever a creature enters" | doesn't trigger | LIKELY 97% |
| F2 afterwards | not a creature | SETTLED (staff + ruling) |
| F3 Treetop Village copy with changeling, animated | only an Ape | LIKELY 95% |
| F3' same, animated by an effect that sets no creature type | no creature types | LIKELY 85% |
| F3 changeling given by an ordinary effect, before or after | only an Ape both ways | LIKELY 95% |

---

## F1 (id 157): reconfigure and copying

### Rules
- 702.151b: "Attaching an Equipment with reconfigure to another creature causes the Equipment to stop being a creature until it becomes
  unattached from that creature." 702.151 has only subrules a and b. Both were created with NEO (Feb 2022) and never changed
  (https://api.academyruins.com/cr/trace/702.151b).
- 301.5c: "An Equipment that's also a creature can't equip a creature unless that Equipment has reconfigure" (the exception came with NEO).
- 701.3d: an Equipment that "ceases to be attached" to an object counts as "becoming unattached [from that object or player]".
- 704.5p: "If a battle or creature is attached to an object or player, it becomes unattached and remains on the battlefield."
- 707.4: becoming a copy "doesn't change any noncopy effects presently affecting the permanent."

### Readings
- A. The effect is made by the ACT of attaching an Equipment that has reconfigure, and lasts until it becomes unattached from that creature.
- B. It works like a static ability: while an Equipment with reconfigure is attached, it isn't a creature.

### F1a. A plain Equipment, already attached, becomes a copy of Rabbit Battery
For A (it is a creature, and is unattached):
- **Deciding: Jess Dunks, then rules manager, staff, Jan 27, 2022.** Asked whether reconfigure has "a static ability of 'While attached,
  this isn't a creature' as implied by the reminder text": "Any effect that attaches a creature with reconfigure to another creature will
  cause it it to stop being a creature until it becomes unattached. This isn't technically a static ability, just part of the rules for
  reconfigure." https://x.com/Dunkatog/status/1486777069316960256 . X was NOT opened (its robots.txt disallows everything); the text was read as
  quoted in https://boardgames.stackexchange.com/a/57039 (through the Stack Exchange API).
- 702.151b's verb: "Attaching ... causes". Here nothing with reconfigure was ever attached, so no effect exists. 707.4: copying makes none.
- Dunks, "Comprehensive Rules Changes", Feb 9, 2022: "when an effect attaches an Equipment with reconfigure to another creature, it also
  causes the Equipment to stop being a creature" (https://magic.wizards.com/en/news/announcements/comprehensive-rules-changes-2-9-22).
- Tabak, mechanics article, Jan 28, 2022: "a rule that says an Equipment with reconfigure that becomes attached to a creature stops being a
  creature itself" (https://magic.wizards.com/en/news/feature/kamigawa-neon-dynasty-mechanics-2022-01-27).
- Ruling 2022-02-18: "If a permanent with reconfigure is somehow still a creature after it becomes attached (perhaps due to an effect like
  that of March of the Machines), it immediately becomes unattached". Having reconfigure and being attached is not enough by itself.

For B:
- Reminder text: "While attached, this isn't a creature." The same bulletin goes on "as long as its attached" [sic]. Reminder text has no rules
  force, and Dunks was asked about exactly this reminder text and denied that it is a static ability.

No source names the copy case itself. **LIKELY A, 95%** (B 5%).

Test: Grizzly Bears (2/2) wearing Bonesplitter, plus an unattached Rabbit Battery. Cast Masterful Replication (second mode) on the Battery; the
Bonesplitter becomes a Rabbit Battery until end of turn. A: it is an unattached 1/1 haste creature, Bears 2/2. B: attached noncreature, Bears 3/3 haste.

### F1b. Attached with reconfigure, then loses its abilities, or becomes a copy of something without reconfigure
- Ruling 2022-02-18 (16 reconfigure cards; NEO release notes, https://magic.wizards.com/en/news/feature/kamigawa-neon-dynasty-release-notes-2022-02-09):
  "If an Equipment with reconfigure somehow loses its abilities while it is attached, the effect causing it to not be a creature continues to
  apply until it becomes unattached."
- Ruling 2022-02-18, Tamiyo's Compleation: "An attached Equipment with reconfigure that loses its reconfigure ability doesn't become a creature again
  until it becomes unattached". **SETTLED** for losing abilities.
- Becoming a copy: 707.4, and ruling 2017-07-14 (Mirage Mirror; same on Crystalline Resonance, 2020-04-17): "If an effect begins to apply to Mirage
  Mirror before it becomes a copy of another permanent, that effect will continue to apply." Also Assimilation Aegis, 2024-04-12. **LIKELY 95%.**
- Limit: if it becomes a copy of something that is not an Equipment, 704.5p's second sentence unattaches it, and the effect ends with that (judges' column,
  same mechanism: https://www.cranial-insertion.com/article/3778 , a Battery copy that stops being an Equipment "will unattach").

Test: Rabbit Battery reconfigured onto Grizzly Bears becomes a copy of Bonesplitter until end of turn: attached, Bears 4/2. After the turn it is a
Battery again: still attached and not a creature, Bears 3/3 haste. (If the effect had needed reconfigure all along: 1/1 creature, unattached, Bears 2/2.)

### F1c. Lost its abilities while attached, then an effect moves it to another creature
Step by step: (1) It may move: it isn't a creature now, so 301.5c doesn't bar it. (2) Moving ends the effect: 702.151b says "from that creature", and 701.3d
counts a move as becoming unattached from the old creature. (3) The new attaching is not of "an Equipment with reconfigure", so no new effect. (4) It is a creature
again, so 704.5p unattaches it.
- For (2): ruling 2020-11-10, "Grafted Wargear becomes unattached from the creature it's equipping if you equip it to a new creature". Judge Nathan Long,
  2026-12-16, on such a move: "since the Wargear became unattached from it, the Wargear's triggered ability will trigger"
  (https://bsky.app/profile/natedogg.bsky.social/post/3n4so5bh7ck2p).
- Against (2): the rulings shorten the duration to "until it becomes unattached"; a judges' column says of Cloudsteel Kirin moving from one creature to
  another "It's never unattached between the two" (https://www.cranial-insertion.com/article/3722 ). On that reading it stays attached as a noncreature.
- Against (1): ruling 2022-02-18, "An Equipment creature that loses its reconfigure ability cannot be attached to a creature by any effect". But that is about one
  that is a creature at the time. The same column (Lizard Blades and Dress Down) also checks the status before the attaching, without looking ahead.
- **LIKELY 85%** creature and unattached; 11% stays attached as a noncreature; 4% can't move at all.

Test with numbers: the F1b board during that turn (the Battery is a Bonesplitter); pay Bonesplitter's equip {1} to move it to Hill Giant. When the copy effect
ends: main reading, an unattached 1/1 haste creature, Hill Giant 3/3; other reading, attached noncreature, Hill Giant 4/4 haste.
Test as asked: Tamiyo's Compleation on an attached Battery with its trigger countered, then Brass Squire moves the Battery: unattached 1/1 creature without
abilities, against attached noncreature (no power or toughness differs elsewhere).

---

## F2 (id 158): Danitha puts Rabbit Battery onto the battlefield attached

### Rules
- 614.12: to see which replacement effects apply, "check the characteristics of the permanent as it would exist on the battlefield, taking into account"
  (i) replacement effects already applied, (ii) continuous effects from its own static abilities, (iii) "continuous effects that already exist and would
  apply to the permanent".
- 701.3a: to attach is "to take it from where it currently is and put it onto that object or player". So entering attached is attaching. Rulings agree: Brood
  Keeper 2014-07-18, Siona 2020-01-24, Cloud, Midgar Mercenary 2025-06-06.
- 301.5c/301.5e: the Battery can legally equip Danitha because it has reconfigure, so it enters attached. (Judges' column, Danitha with another Equipment: "You put the
  equipment onto the battlefield attached to Danitha", https://www.cranial-insertion.com/article/3951 .)
- 603.10 for triggers: objects are checked "immediately after an event", and "continuous effects that exist at that time are used to determine ... what the
  objects involved in the event look like". Also 611.3c and 603.6a.
- Compare bestow (702.103b, rulings 2013-09-15): its change comes from being CAST bestowed, so a bestow card put onto the battlefield is a creature. Reconfigure's comes
  from being ATTACHED, however that happens. Compare 303.4d/303.4i: an Aura that would enter as a creature can't enter attached at all (Tabak, staff, 2024-11-17,
  https://bsky.app/profile/wotcmatt.bsky.social/post/3lb5wgydxrc23 ); 301.5c's exception spares reconfigure this.

### Readings
- A. Not a creature from the start: untapped, not exiled, no creature-enters trigger.
- B. A creature only for replacement effects: tapped by Authority, exiled by Containment Priest, no trigger.
- C. It enters as a creature and stops being one just after: tapped or exiled, and creature-enters abilities trigger.

### (a) As it enters, for replacement effects
For A:
- **Deciding: Matt Tabak, staff, March 12-13, 2025**, on the same gap in 614.12: an effect that comes into being with the entering itself (Valkyrie's Call returns
  a creature that "is an Angel"; does Giada's replacement effect see an Angel?). "The effect is created simultaneously with the permanent entering per
  611.3c, which should be in time to qualify for the last part of 614.12." https://bsky.app/profile/wotcmatt.bsky.social/post/3lk7tt2diec2j
  Told that an older post by Dunks seemed to say otherwise, Tabak said they would seek a consensus and then wrote: "Reviewed and determined my answer is what
  happens." https://bsky.app/profile/wotcmatt.bsky.social/post/3lkbvihqdes2i
- The official ruling on Xu-Ifit, Osteoharmonist (2025-07-25) applies the same principle to a card returned with "has no abilities": "If it has an ability that causes it
  to enter tapped, it will lose that ability before it can apply." Wizards' bulletin (Eliana Rabinowitz, page dated Aug 21, 2025) changed 611.2e for it:
  https://magic.wizards.com/en/news/announcements/edge-of-eternities-update-bulletin . Older ruling, same principle: Bronzehide Lion, 2020-01-24.
- Tabak, 2025-03-28: "You consider what the permanent will be, including continuous effects that will apply to it"
  (https://bsky.app/profile/wotcmatt.bsky.social/post/3llfy5r22qs2v ); on Arixmethes, "the game should see a land entering and behave accordingly"
  (.../post/3llhhsddirc27); 2026-05-22, Grist under Authority of the Consuls "enters untapped" (.../post/3mmfnbl65s22k).
- Eli Shiffrin, then rules manager, on the 2017 rewrite of 614.12 (https://archive.ormos.uk/en/articles/feature/2017/09-28-ixalan-comprehensive-rules-changes ).
- Containment Priest ruling 2021-03-19: "if a creature card wasn't cast and is entering the battlefield as a noncreature permanent ..., it won't be exiled".

Against A (for B):
- 614.12's list names no effect caused by the entering itself. Tabak conceded "maybe enough ambiguity to doubt". Dunks asked the new rules manager on
  2026-05-22 to fix "my issues with rule 614.12" (https://bsky.app/profile/wotcjess.bsky.social/post/3mmft2j4lac2x ). The rule still has its 2017 wording today.
- The look-ahead may ignore state that isn't a characteristic. The Arixmethes ruling (2020-08-07, still in the data) has its counters unseen: such effects "will see
  Arixmethes entering as a creature rather than a land". Tabak: "that ruling doesn't seem right to me" (.../post/3llhhg2cd2227). Judges' answers of 2025 follow
  the ruling: Kaito and Containment Priest (https://www.cranial-insertion.com/article/4344 ), impending and Authority of the Consuls
  (https://www.cranial-insertion.com/article/4395 : enters tapped "as an enchantment", no life). If "attached" is treated like a counter, B follows. The difference:
  counters come from another replacement effect; being attached is part of the event itself.
- 611.2e: effects worded "becomes" or "gains" apply only after the permanent is on the battlefield. Nothing says which kind "causes the Equipment to stop
  being a creature" is; 611.2e speaks only of effects a resolving spell or ability creates.
- The older post by Dunks (March 5, 2024, dated from its id: https://x.com/Dunkatog/status/1765029135410508271 ) was not read. The person who cited it to Tabak said
  it "seems to contradict this answer".
- **LIKELY A, 90%** (B 8%, C 2%). No source names reconfigure here.

### (b) Creature-enters triggers
603.10 looks just after the event, when the Equipment is attached and the effect exists. Even the Arixmethes ruling has triggers see the land and not a creature.
Closest ruling: Siona, 2020-01-24, "If an Aura becomes attached to a creature you control that causes it to no longer be a creature ..., Siona's last ability doesn't
trigger". **LIKELY: no trigger, 97%.**

### (c) Afterwards
Not a creature. Dunks (above): "Any effect that attaches ...". Ruling 2022-02-18: "An Equipment creature with reconfigure can be attached to creatures by effects other
than its reconfigure ability, such as the activated ability of Brass Squire." **SETTLED** (98%).

### Test
You cast Danitha, Benalia's Hope (4/4) with Rabbit Battery in hand; an opponent has Authority of the Consuls. Danitha itself enters tapped and gives them 1 life.
- A: Battery untapped, attached, not a creature; Danitha 5/5 haste; opponent gained 1 in all.
- B: the same but the Battery is tapped; gained 1. - C: Battery tapped, then a noncreature; gained 2.
With Containment Priest instead: A, the Battery stays attached, Danitha 5/5; B and C, the Battery is exiled, Danitha 4/4.

---

## F3 (id 159): Treetop Village copied with changeling, then animated

### Real cards
Omni-Changeling (ECL): "enter as a copy of any creature on the battlefield, except it has changeling". Dominion Infiltration (TRK): token copies, "except it has
changeling". Moritte of the Frost gives it only "if it's a creature", so 707.9f's example (a copy of an animated land "won't have changeling") is no precedent here.
Copying an animated Treetop Village gives a noncreature land that does have changeling (707.9a: the ability is part of its copiable values).

### Readings
- A. Only an Ape. - B. Every creature type.

### For A
- **Deciding: 613.3 with 205.3d.** 613.3: "Within layers 2-6, apply effects from characteristic-defining abilities first". An ability from a copy effect is still one
  (604.3a(2)). So in layer 4 changeling is applied while the object is only a land, and 205.3d says: "An object can't gain a subtype that doesn't correspond to one of
  that object's types." It gives nothing. Then the animation makes it an Ape creature. Changeling can't wait for the animation: 613.8a(c) bars dependency between a
  characteristic-defining effect and another.
- "It's still a land" (205.1b) keeps prior subtypes, but there are no creature types to keep.
- Kindred exists for this: ruling 2025-11-17 (Firdoch Core, a Kindred Artifact with changeling): "Kindred is a card type that allows noncreature cards to have creature
  types." All eight noncreature cards printed with changeling are kindred.
- Judges: Callum Milne, forum moderator, Dec 29, 2014 (Changeling "will always be applied first", https://apps.magicjudges.org/forum/topic/14796/ ); Cranial Insertion, Aug 30,
  2021, a noncreature Moritte: "Since Moritte isn't a creature (or a tribal card), it can't have any creature types"
  (https://www.cranial-insertion.com/article/3620 ) and Apr 27, 2020 on the layers (.../article/3280); The Name of the Rule, 2026
  (https://blogs.magicjudges.org/nametherule/rules-quiz-ecl/ , https://blogs.magicjudges.org/nametherule/rules-quiz-tmt/ ).

### For B
- It does have changeling, which says "is every creature type", and changeling isn't locked in (611.3a). Dominion Infiltration's reminder text says "(They're every
  creature type.)", assuming creatures. Nothing found argues B for an animated land.
- Caution: the ruling of 2025-11-17 on Omni-Changeling ("it will be only that new creature type (unless the effect says 'in addition' or similar)") does not settle it
  alone, because "It's still a land" is such wording under 205.1b. The result rests on 205.3d.

### Does Tabak's statement of Sept 24, 2025 reach changeling?
Asked about copies "with an exception" that doesn't fit the new card type, Tabak (staff) wrote: "an object can't gain a subtype for a type it doesn't have. The effect won't
apply later if the object picks up the appropriate card type." (https://bsky.app/profile/wotcmatt.bsky.social/post/3lzm437tf622t ). Not literally: that is about
SUBTYPES an exception gives, which are lost for good. Changeling is an ABILITY the exception gives; it stays, and is applied afresh each time. But the rule behind the
statement (205.3d) stops changeling's effect each time, so the answer is the same here. The difference shows only if the object is a creature or
kindred before changeling is applied (a copy of Dryad Arbor, a land creature by its printed types, is every creature type at once).

### An animation that sets no creature type (crewed Vehicle, Living Plane)
The same three rules give no creature types at all. Rulings of 2017-09-29 on Vehicles say only: "A Vehicle that's crewed won't normally have any creature type."
No source names a Vehicle or land with changeling, and intuition runs the other way: **LIKELY 85%.** This is the likeliest real case (Omni-Changeling copying a
crewed Vehicle that is crewed again later).

### Changeling given by an ordinary effect
- Only joke cards grant the keyword. One admits it: Everyone's an Impostor, "All creatures have changeling. (Yes, we know this doesn't actually work. ...)".
- Such changeling isn't characteristic-defining (604.3a(2)) and is gained in layer 6, after types are done. Daniel Kitachewsky, L3, Rules NetRep, Dec 3, 2013: "If Mutavault
  was giving itself Changeling, it wouldn't gain any creature types, since adding an ability happens in layer 6 while changing creature types happens in layer 4"
  (https://apps.magicjudges.org/forum/topic/7295/ ). So before or after the animation makes no difference: only an Ape. **LIKELY 95%.**
- Effects that say "gains all creature types" or "are every creature type" do differ: on a land that isn't a creature they fail for good (Tabak, 2026-03-28: the effect
  "fails to come into existence. If the permanent later animates, it won't be an Angel", https://bsky.app/profile/wotcmatt.bsky.social/post/3mi5evxxsyk2p );
  applied after the animation, every creature type; a static effect like Maskwood Nexus depends on the animation (613.8a), so every creature type.

### Verdict and tests
**LIKELY A, 95%** (B 5%): the rules' text decides it, but no official answer names the case.
- Omni-Changeling enters as a copy of an animated Treetop Village (it enters tapped, a land with changeling). Later pay {1}{G}, with Goblin King ("Other Goblins get
  +1/+1 and have mountainwalk") on the battlefield. A: 3/3 Ape, not a Goblin. B: 4/4 with mountainwalk.
- Omni-Changeling copies a crewed Smuggler's Copter; crew the copy later, with Goblin King. A: 3/3. B: 4/4.
- Ordinary effect, after: Amoeboid Changeling's first ability on the animated Village copy, with Goblin King: a Goblin as well, 4/4.

---

## What was searched, refused or not opened
- No source names the exact case of F1a, F1c, F2(a) or F3. Bluesky feeds read whole and searched locally: wotcmatt (2881 posts), wotcjess (195), raginglevine.com (Eric
  Levine, 175), natedogg.bsky.social (Nathan Long, judge, 4528). Eliana Rabinowitz has no account that could be found.
- Judge forum 73: nothing for "reconfigure", "Rabbit Battery" or "Danitha" (a control search worked). Cranial Insertion's archive ends in July 2025.
- X (Twitter): not opened, its robots.txt disallows everything. Two posts by Dunks matter: one read as quoted elsewhere, one not read at all.
- Stack Exchange API: first answered 429 (rate limit), later 5 requests went through. One blog page of blogs.magicjudges.org ("Enters-the-battlefield replacement
  effects") came back empty and was left alone.
- Usenet rules group: Google Groups' robots.txt allows thread pages but not its search, so only three threads named by a web search were read. Nothing on changeling and
  noncreatures. One answer (Daniel W. Johnson, Feb 15, 2003) says a noncreature turned into a creature "has no creature type unless the spell or ability gives it one"
  (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/XmIgwHI79Oc ); today's CR has no such sentence. Not a search of the whole group.
- The ormos archive's search runs only in a browser, so its author and column pages were used.
- None of the sites to leave alone was contacted, nor the eight added during the work; RulesGuru wasn't either. The first web search listed two of them (aetherhub, mtgassist)
  among its results: neither opened nor used.
- One article used only as a pointer describes what a digital client does with Valkyrie's Call; that was not used as evidence.
- Nothing of the repository was read beyond the files the brief allows, and nothing in it was changed. (CLAUDE.md came loaded with the session; it says nothing on
  these questions.) No text showing what somebody here chose was seen.

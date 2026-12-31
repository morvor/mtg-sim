# Skeptic, batch F (F1 = id 157, F2 = id 158, F3 = id 159)

## PART 1. My own answers, written BEFORE opening inv-F.md

CR = data/comprehensive-rules.txt, effective Nov 6, 2026. "Ruling" = rulings.jsonl.gz (Wizards).

### F1. Attached Equipment becomes a copy of Rabbit Battery; the reverse; loses abilities and is moved

**(a) Non-reconfigure Equipment, attached, becomes a copy of Rabbit Battery: it IS a creature, and
becomes unattached (704.5p). LIKELY 80–85%.**
702.151b ties the loss of the type to an act ("*Attaching* an Equipment with reconfigure to another
creature causes ..."), and at the time of that act the Equipment had no reconfigure. Later gaining the
ability is not attaching. The ruling of 2022-02-18 that an Equipment which loses its abilities while
attached stays a noncreature ("the effect causing it to not be a creature continues to apply until it
becomes unattached") shows it's an effect made by the act, not a state read off the ability.
Against: reminder text "While attached, this isn't a creature."; Dunks 9 Feb 2022 "as long as its
attached"; copy rulings that say an attached Equipment that becomes a copy of an Equipment "remains
attached" (Saheeli 2019-05-03, Masterful Replication 2019-07-12, True Polymorph 2021-07-23), but all three
are older than reconfigure (Feb 2022), when no card was printed as both; Masterful Replication's other half
("An Equipment that becomes a copy of a creature becomes unattached") points the other way for a card that
is both.

**(b) Attached with reconfigure, then becomes a copy of an Equipment without it: still not a creature, stays
attached. LIKELY ~92%.** 707.4 ("doesn't change any noncopy effects presently affecting the permanent") + the
same ruling. If the copy is not an Equipment, it falls off (704.5p, second sentence) and the effect ends.
NB the test must look after the copy effect ends (a Bonesplitter copy is no creature either way).

**(c) Attached with reconfigure, loses all abilities: stays a noncreature, stays attached: SETTLED (two
rulings, 2022-02-18). Then moved to another creature by an effect: the move is legal (it isn't a creature),
the old effect ends ("until it becomes unattached *from that creature*", 702.151b; 701.3d "ceases to be
attached to it ... counts as becoming unattached [from that object ...]"), no new one starts (no reconfigure
at that moment), so it's a creature and falls off: LIKELY ~78–80%.** Against: Cloudsteel Kirin's release note
uses "becomes unattached" in a sense that excludes moving from one creature to another.

Tests: Bonesplitter on Grizzly Bears, Saheeli's −2 copying Rabbit Battery: creature reading = Bears 2/2, a
1/1 haste Rabbit unattached; other = Bears 3/3 haste, Equipment attached. (b) Rabbit Battery reconfigured onto
Bears, Saheeli's −2 copying Bonesplitter: Bears 4/2, next turn Bears 3/3 haste and still attached (other
reading: 2/2, Battery a creature). (c) Tamiyo's Compleation on the attached Battery, its trigger on the stack,
Brass Squire moves the Battery: Battery ends as an unattached 1/1 creature / or attached to the second creature.

### F2. Rabbit Battery put onto the battlefield attached (Danitha)

**Not a creature as it enters, nor afterwards while attached.**
- Afterwards: ~96%. 702.151b speaks of attaching, not of the ability; ruling "can be attached ... by effects
  other than its reconfigure ability, such as ... Brass Squire" with "Attaching ... causes"; Dunks "when an
  effect attaches". Entering attached is being attached (701.3a; Brood Keeper 2014-07-18, Siona 2020-01-24).
- "Whenever a creature enters" triggers: doesn't trigger, ~92% (603.6b, 611.3c; even the Arixmethes ruling
  says triggers see the finished permanent).
- Replacement effects (Authority of the Consuls, Containment Priest): not tapped, not exiled, ~85%.
  614.12 asks for "the permanent as it would exist on the battlefield"; its list doesn't name an effect
  created by the entry itself, but Wizards has counted such effects each time it was asked: Bronzehide Lion
  2020-01-24 ("If it has any enters-the-battlefield replacement effects, those won't apply"), Xu-Ifit
  2025-07-25 ("it will lose that ability before it can apply"), Tabak on Giada + Valkyrie's Call.
  Against: Arixmethes 2020-08-07, never withdrawn.

**Tabak's threads of March 2025.**
1. 12–13 March, Giada + Valkyrie's Call. Asked: does a Grizzly Bears that Valkyrie's Call returns (as an
   Angel) get Giada's counter? First answer: yes, "The Bear will be an Angel for determining what replacement
   effects apply to its entering". Told that a post of Jess Dunks's seemed to contradict: "Possible I'm wrong,
   but I'm more likely to think the rule's at fault." Settled 13 March 20:06: "Reviewed and determined my
   answer is what happens. ... If the rule doesn't cover this situation (and I'd argue it does, but there's
   maybe enough ambiguity to doubt), it should." Nothing about counters or attachments.
2. 28–29 March, impending + Authority of the Consuls (the asker's post is deleted). First: the controller
   chooses the order; time counters first = noncreature, untapped; hedged "It may also be wrong. Also, I may be
   wrong." Then, on Arixmethes: "Yeah, that ruling doesn't seem right to me" and "the game should see a land
   entering and behave accordingly." NOT settled: 3 April "Don't have any answers yet"; 19 May "I'm not
   convinced the current rule actually cover this case fully ... (hi, Arixmethes)"; 9 June "I haven't seen
   one"; the ruling is still published; Dunks on 22 May 2026 still speaks of "my issues with rule 614.12".
So thread 1 supports F2 by analogy; thread 2 concerns counters placed by a separate replacement effect
(ordering choice), which F2 doesn't have: "attached to Danitha" is part of the event itself.

Outside view against certainty: Isaac King, "Step By Step: Replacement Effect Lookahead"
(outsidetheasylum.blog, no date; built on the old rulings): the list in 614.12 "is not exhaustive and doesn't
explain"; his model ignores counters (Arixmethes + Containment Priest: "It gets exiled").

Test: opponent has Authority of the Consuls, Danitha enters, puts Rabbit Battery from hand onto the
battlefield attached: noncreature = Battery untapped, opponent gained 1 (Danitha only), Danitha 5/5 haste;
creature = Battery tapped, opponent gained 2. With Containment Priest: attached / exiled.

### F3. Treetop Village copy with changeling, animated

**Only an Ape. LIKELY ~93% (copy with changeling); ~96% (changeling from an ordinary effect, before or after).**
- Cards: Omni-Changeling ("except it has changeling") copying an animated Treetop Village enters as a
  noncreature land with changeling. Dominion Infiltration makes such tokens. Moritte doesn't give a land
  changeling at all (707.9f example).
- The copy's changeling is a CDA (604.3a(2), 707.9a), so it applies first in layer 4 (613.3), when the object
  is only a land: no creature type can be gained (205.3d). The animation applies later and can't be a
  dependency (613.8a(c)). It makes the land an Ape creature. 205.1b ("still a land" keeps prior subtypes) keeps
  nothing, as there were none. If changeling were NOT a CDA here, it would depend on the animation and give
  every type; the answer hangs on 604.3a.
- Tabak 24 Sept 2025 is about a *subtype* given by an exception ("an object can't gain a subtype for a type it
  doesn't have. The effect won't apply later"). It doesn't reach changeling literally: a land can have the
  ability, the copy keeps it. Same principle, same result.
- Nearer: Tabak 19 May 2025, Grizzly Bears under Swift Reconfiguration, crewed: "It won't have its original
  creature types until Swift Recon goes away."
- Ordinary effect: layer 6 adds the ability after layer 4 is over, so nothing, before or after (Rules NetRep
  Kitachewsky, 3 Dec 2013: "it's too late for the Changeling ability to do anything"; playtest conspiracy
  Everyone's an Impostor: "Yes, we know this doesn't actually work"; Oddric, Lunar Marquis 2024-11-08, a
  playtest card, winks the same way). "Gains all creature types" (Velis Vel, Mutavault's own text) is another
  thing: layer 4, timestamp order.

Test: Omni-Changeling copying an animated Treetop Village, next turn {1}{G}, with Goblin King: 3/3 (Ape only)
or 4/4 mountainwalk (every type). Dominion Infiltration likewise.

---

## PART 2. Check of inv-F.md (opened only after Part 1 was finished)

Standing: Jess Dunks = staff, rules manager until about May 2026; Matt Tabak = staff, earlier rules manager; Eric Levine = rules
manager since then; Eli Shiffrin = rules manager in 2017-2019. Judges (Cranial Insertion, Nathan Long, Kitachewsky, Milne, King)
support, they don't decide. Bluesky times are UTC.

### 2.1 Verdicts

| Question | Investigator | Mine | Verdict |
|---|---|---|---|
| F1a plain Equipment, attached, becomes a copy of Rabbit Battery: a creature, falls off | 95% | **LIKELY 90%** | confirmed, a little lower |
| F1b attached with reconfigure, loses its abilities: noncreature, stays attached | SETTLED | **SETTLED** | confirmed |
| F1b' same, becomes a copy of an Equipment without reconfigure | 95% | **LIKELY 94%** | confirmed |
| F1c as F1b, then moved to another creature: a creature, falls off | 85 / 11 / 4 | **LIKELY 80%** (15 stays attached, 5 doesn't move) | confirmed, lower |
| F2 as it enters, for replacement effects: not a creature | 90 / 8 / 2 | **LIKELY 87%** (B 10, C 3) | confirmed, a little lower |
| F2 "whenever a creature enters": no trigger | 97% | **LIKELY 96%** | confirmed |
| F2 afterwards: not a creature | SETTLED | **SETTLED** | confirmed |
| F3 Treetop Village copy with changeling, animated: only an Ape | 95% | **LIKELY 95%** | confirmed |
| F3' same, animation that names no creature type: no creature type | 85% | **LIKELY 90%** | confirmed, higher |
| F3 changeling from an ordinary effect, before or after: nothing | 95% | **LIKELY 97%** | confirmed, higher |

The two SETTLED were attacked first and hold:
- F1b: the ruling of 2022-02-18 is word for word this case, and Wizards repeated it on 2024-06-07 (Razorfield Ripper).
- F2 afterwards: the only way out is to say that entering attached is not attaching. 701.3a says attaching is taking it "from where it
  currently is" and putting it onto the creature; Tabak's article says an Equipment "that becomes attached to a creature stops being a
  creature itself"; and Wizards counts entering attached as becoming attached (Brood Keeper, 2014-07-18; Siona, 2020-01-24).
  If it weren't so, the Battery would fall off at once (704.5p) and Danitha couldn't carry it at all.

### 2.2 Corrections to inv-F.md (none changes a result)

1. Tabak's two sentences of 28 March 2025 ("You consider what the permanent will be ..." and "the game should see a land entering
   and behave accordingly") are listed for F2 as if they stated the general rule. Both are about COUNTERS (impending, Arixmethes), and
   Tabak left that question open afterwards (2.4). Only the Giada answer of 13 March was settled.
2. Shiffrin's article of 28 Sept 2017 is listed "for A" without a quotation. It isn't: it only paraphrases 614.12's short list, "those
   that already exist and will affect that permanent", and says of the system "Is this new system perfect? Probably not."
3. Nathan Long's sentence on Grafted Wargear is real, but the link is to the next post. Right one:
   https://bsky.app/profile/natedogg.bsky.social/post/3n4so5bh6dc2p
4. Cloud's ruling (2025-06-06) says only that Strata Scythe "somehow entered attached to Cloud"; it doesn't say that this is attaching.
   Brood Keeper and Siona do.
5. For F2 the rule that excludes reading C isn't cited: 603.6b, "The permanent is never on the battlefield with its unmodified
   characteristics."
6. Tabak's answer of 24 Sept 2025 begins "If you're asking what I think you're asking": a hedge the investigator left out.
7. My own Part 1 test for F2 merged readings B and C. The investigator's three-way test is the right one.

### 2.3 What inv-F.md missed

1. **F1a: three official rulings that look contrary, one of them on the card of its own test.** Masterful Replication (2019-07-12): "An
   Equipment that becomes a copy of another Equipment remains attached if it was attached to a creature." So also Saheeli, Sublime
   Artificer (2019-05-03) and True Polymorph (2021-07-23), "If it becomes a copy of an Equipment, it remains attached." Taken literally they
   say the Bonesplitter stays on. They don't decide: the sentence before it says "An Equipment that becomes a copy of a creature becomes
   unattached if it was attached to a creature", Rabbit Battery is both, and the notes of Neon Dynasty say that set presents "for the
   first time, printed cards that are both Equipment and creatures". Whoever adopts A should record that these rulings, read
   literally, are outdated for reconfigure cards.
2. **F1c: official wording against it.** Two places in the Neon Dynasty release notes use "become unattached" for ending up on nothing,
   and set it apart from moving: reconfigure lets the card "become attached to another creature, move from creature to creature, or become
   unattached and become a creature itself again"; Cloudsteel Kirin: moving it "doesn't cause you to lose the game. You would lose the game
   if Cloudsteel Kirin becomes unattached or becomes attached to a creature you don't control." The investigator had only a judges' column
   for this.
3. **F2: the state of the counters question and of 614.12 itself** (2.4), and Isaac King's article (2.5, F2). Also **two official rulings for A**
   that I had missed too: Chainer, Dementia Master (2022-12-08), "As it enters the battlefield, it is already a black Nightmare (and perhaps some other
   creature types); it doesn't enter and then become a black Nightmare."; and Curator Beastie (2024-09-20), where a card the Beastie manifests "is a
   colorless creature you control entering the battlefield" and so gets the counters: a state set by the entering instruction itself is seen (though
   708.3 says so expressly for face-down cards, and no rule does for attached ones).
4. **F3: the one opening for "every creature type".** 604.3a(4) says a characteristic-defining ability is "not an ability that an object
   grants to itself", and the CR's example under 707.9a says of a copy exception that it's an ability "that the Shapeshifter gave
   itself". If Omni-Changeling's changeling failed that test, it would no longer be barred from depending on the animation (613.8a(c)), would
   wait for it, and would give every type. It doesn't hold: 702.73a says flatly "Changeling is a characteristic-defining ability"; 604.3a(2)
   names copy effects; the same reading would take Tarmogoyf's own ability away from every Clone of it; and the case (4) is for is an
   ability like that of Svogthos (Nathan Long, 10 March 2016, https://apps.magicjudges.org/forum/topic/25351/ ). **Dominion Infiltration avoids
   the doubt altogether**: there the token gets changeling from the spell. Better to test both cards.
5. **F3': the nearest official answer.** Tabak, 19 May 2025, on Grizzly Bears under Swift Reconfiguration, then crewed: "It won't have its
   original creature types until Swift Recon goes away." (https://bsky.app/profile/wotcmatt.bsky.social/post/3lpkftcfdwk2b )
6. **F3, ordinary effect:** Oddric, Lunar Marquis (playtest card, 2024-11-08): "Gaining changeling or devoid works exactly how you would
   expect it to unless you've spent too much time looking at the Magic rules." With Everyone's an Impostor these are Wizards' two
   admissions that by the rules gaining the keyword does nothing. I searched all Oracle texts: no other card gives changeling to something
   already on the battlefield, so this part matters for no ordinary card.

### 2.4 Tabak's threads of March 2025

**Thread 1, 12-13 March: Giada, Font of Hope + Valkyrie's Call.** https://bsky.app/profile/wotcmatt.bsky.social/post/3lk7gxzywz22a
- Asked: "if I control Giada, and Valkyrie's Call, and a Grizzly Bears I control dies, will it return with a +1/+1 counter from Giada?"
- First said (12 March, 20:41): "The Bear will be an Angel for determining what replacement effects apply to its entering, so yes".
- Challenged with 611.2e, answered (13 March, 00:31): "Pretty sure this is a 614.12 situation. The effect is created simultaneously with the permanent
  entering per 611.3c, which should be in time to qualify for the last part of 614.12." (.../post/3lk7tt2diec2j )
- Told that a tweet of Dunks's seems to contradict this, answered (04:00): "Possible I'm wrong, but I'm more likely to think the rule's at fault."
- **Settled (13 March, 20:06):** "Reviewed and determined my answer is what happens. What Jess said about 614.12 being prickly is right. If the
  rule doesn't cover this situation (and I'd argue it does, but there's maybe enough ambiguity to doubt), it should."
  (.../post/3lkbvihqdes2i ) Nothing in this thread is about counters it enters with, or about attaching.

**Thread 2, 28-29 March: an impending Overlord + Authority of the Consuls.** https://bsky.app/profile/wotcmatt.bsky.social/post/3llfmdffaes2a
(the question itself is deleted; it's known only from the answer)
- First said (28 March, 00:58): "you can choose whether it enters tapped or untapped, although it will always be not a creature". "If you
  apply the impending one, Authority's no longer applies as the game now sees a noncreature entering, so untapped." With it: "It may also be
  wrong. Also, I may be wrong."
- Told that counters shouldn't be considered, answered (28 March, 04:30): "You consider what the permanent will be, including continuous effects that will
  apply to it." (.../post/3llfy5r22qs2v )
- Shown the Arixmethes ruling, answered (28 March, 18:36 and 18:43): "Yeah, that ruling doesn't seem right to me." "So, the game should see a land entering and behave
  accordingly." (.../post/3llhhg2cd2227 , .../post/3llhhsddirc27 )
- **Not settled.** 29 March: "Always possible I'm wrong" (.../post/3llirdy7jls2n ). 3 April: "It's on their radar. Don't have any answers yet."
  (.../post/3llwahtkj622z ). 19 May, Kaito and Solemnity: "I'm not convinced the current rule actually cover this case fully, especially when
  you consider other similar cases (hi, Arixmethes)" (.../post/3lpkg5qhyjc2b ). 9 June, asked for an update: "I haven't seen one."
  (.../post/3lr62irj2522c ). Dunks, 22 May 2026, to Levine: "will you please get around to fixing my issues with rule 614.12?"
  (https://bsky.app/profile/wotcjess.bsky.social/post/3mmft2j4lac2x ). 614.12 has its 2017 wording today; five update bulletins of 2026 don't touch it.

**A third thread that month, 15-16 March: impending under Dress Down.** The Overlord "will enter with no counters and just be a creature with no
abilities". Asked whether the rules need a change: "The rules team doesn't believe an update is necessary. 614.12 adequately handles the situation as far as
looking ahead to the permanent as it will exist." (.../post/3lkhnngao7c2b ) That fits both readings of the counters question, since the ability that
would add the counters is gone before they're added.

**So, for something that would be something else because of counters it enters with:** Tabak leaned to letting the game see the
finished permanent (Arixmethes a land; the Overlord's controller chooses), but the official ruling of 2020-08-07 says the opposite ("will see
Arixmethes entering as a creature rather than a land"), was never withdrawn, and the judges' columns of 2025 follow it ("they gain no life
and the Balemurk enters tapped", https://www.cranial-insertion.com/article/4395 ; Kaito, https://www.cranial-insertion.com/article/4344 ). That
is a separate question and it is **OPEN, about even** on what Wizards would answer today; until they change it, the published ruling is the
only official text on it, and I'd keep to it. It doesn't decide F2: counters are put on by a further
replacement effect, while "attached to Danitha" is part of the very instruction that puts the Battery onto the battlefield.

### 2.5 For the person who decides

Links used more than once: NEO notes = https://magic.wizards.com/en/news/feature/kamigawa-neon-dynasty-release-notes-2022-02-09 (Dunks);
rulings without a link are in data/rulings.jsonl.gz under the card and date given.

#### F1a. A plain Equipment, already attached, becomes a copy of Rabbit Battery
**Situation.** Grizzly Bears wears a Bonesplitter. Masterful Replication, aimed at an unattached Rabbit Battery (an Equipment that is also a creature),
turns the Bonesplitter into a copy of it until end of turn. Does the Bonesplitter become a creature and fall off, or stay on as a noncreature?

**A. It's a creature and falls off** (Bears 2/2, beside it an unattached 1/1 with haste).
- For: 702.151b, "Attaching an Equipment with reconfigure to another creature causes the Equipment to stop being a creature". When the Bonesplitter
  was attached it had no reconfigure, so nothing ever caused this.
- For: Dunks, 27 Jan 2022, asked if it works like a static ability: "This isn't technically a static ability, just part of the rules for
  reconfigure." (https://x.com/Dunkatog/status/1486777069316960256 , read as quoted in https://boardgames.stackexchange.com/a/57039 )
- For: ruling 2022-02-18 (NEO notes): an attached one that loses its abilities still isn't a creature, because "the effect causing it to not be a
  creature continues to apply until it becomes unattached". So the act makes the effect, not having the ability.
- Against: what speaks for B.

**B. It isn't a creature and stays on** (Bears 3/3 with haste).
- For: the reminder text, "While attached, this isn't a creature." Dunks, 9 Feb 2022: it stops being a creature "as long as its attached"
  (https://magic.wizards.com/en/news/announcements/comprehensive-rules-changes-2-9-22 ).
- For: Masterful Replication, 2019-07-12, "An Equipment that becomes a copy of another Equipment remains attached if it was attached to a creature."
  (https://magic.wizards.com/en/news/feature/core-set-2020-release-notes-2019-06-25 ); so also Saheeli, 2019-05-03
  (https://magic.wizards.com/en/news/feature/war-spark-release-notes-2019-04-19 ) and True Polymorph, 2021-07-23.
- Against: reminder text isn't a rule; Dunks's sentence itself begins "when an effect attaches an Equipment with reconfigure to another creature, it also
  causes" this; those rulings are older than the first cards that are both Equipment and creature, and the sentence before the one quoted says "An
  Equipment that becomes a copy of a creature becomes unattached".

**Recommendation: A, 90%.** No source names the copy.

#### F1b'. Attached with reconfigure, then a copy of an Equipment without it
**Situation.** Rabbit Battery was attached to Grizzly Bears with reconfigure. Masterful Replication, aimed at a Bonesplitter, makes it a copy of that until
end of turn. When the turn is over and it's a Rabbit Battery again, is it still an attached noncreature?

- **A. Yes** (Bears 4/2 that turn, then 3/3 with haste). For: 707.4, copying "doesn't change any noncopy effects presently affecting the
  permanent"; Mirage Mirror, 2017-07-14, "If an effect begins to apply to Mirage Mirror before it becomes a copy of another permanent, that effect
  will continue to apply."; and the ruling on lost abilities just quoted. Against: none of these names reconfigure and copying together.
- **B. No, it's a creature and falls off** (Bears 2/2). For: only the reminder text, read as something the ability must keep up. Against: the ruling on
  lost abilities says the opposite for the nearest case.

**Recommendation: A, 94%.** If the copy is of something that isn't an Equipment, it falls off (704.5p) and the effect ends with that.

#### F1c. It lost its abilities while attached, and an effect moves it to another creature
**Situation.** Rabbit Battery was attached to Grizzly Bears with reconfigure and then lost all abilities to Tamiyo's Compleation. With that Aura's
trigger still on the stack, Brass Squire moves the Battery to Hill Giant. Does it stay there as a noncreature, or is it a creature again and fall off?

**A. A creature again, falls off** (an unattached 1/1 without haste).
- For: 702.151b, "until it becomes unattached from that creature"; 701.3d, an Equipment that "ceases to be attached to it, that counts as
  'becoming unattached [from that object or player]'". So leaving the Bears ends the old effect, and a new one needs "an Equipment with
  reconfigure", which it no longer is.
- For: Grafted Wargear, 2020-11-10, "Grafted Wargear becomes unattached from the creature it's equipping if you equip it to a new creature".
- Against: what speaks for B.

**B. Stays on Hill Giant, not a creature.**
- For: the ruling leaves out "from that creature": "until it becomes unattached". The NEO notes set the two apart: "move from creature to creature, or
  become unattached and become a creature itself again", and so does the note on Cloudsteel Kirin (2.3, 2). Judges, 14 Feb 2022, on such a move:
  "It's never unattached between the two" (https://www.cranial-insertion.com/article/3722 ).
- Against: these are descriptions of the ordinary case, where both readings give the same result; the rule itself says "from that creature".

**C. It doesn't move.** For: Tamiyo's Compleation, 2022-02-18, "An Equipment creature that loses its reconfigure ability cannot be attached to a
creature by any effect." Against: at that moment it isn't an Equipment creature.

**Recommendation: A, 80%** (B 15, C 5). Test with numbers: the Battery as a Bonesplitter for the turn (F1b'), equip {1} to Hill Giant; after the turn A
gives Hill Giant 3/3 and an unattached 1/1 with haste, B gives Hill Giant 4/4 with haste.

#### F2 (a). Rabbit Battery put onto the battlefield attached: a creature for replacement effects?
**Situation.** An opponent controls Authority of the Consuls ("Creatures your opponents control enter tapped"). You cast Danitha, Benalia's Hope, and its
ability puts Rabbit Battery from your hand onto the battlefield attached to Danitha. Does the Battery enter tapped (or, with Containment Priest, get exiled)?

**A. It isn't a creature as it enters: untapped, not exiled.**
- For: 614.12 looks at "the permanent as it would exist on the battlefield", and there it's attached, so no creature.
- For: Tabak, 13 March 2025, on another effect that begins with the entering itself (Valkyrie's Call): "The effect is created simultaneously with the
  permanent entering per 611.3c, which should be in time to qualify for the last part of 614.12." Then: "Reviewed and determined my answer is what
  happens." (links in 2.4)
- For: official rulings on such effects: Xu-Ifit, Osteoharmonist, 2025-07-25, "If it has an ability that causes it to enter tapped, it will lose that
  ability before it can apply."; Bronzehide Lion, 2020-01-24, "If it has any enters-the-battlefield replacement effects, those won't apply"; Chainer,
  Dementia Master, 2022-12-08, "it doesn't enter and then become a black Nightmare".
- For: Isaac King, judge, undated: "pretend that that's already happened (ignoring any replacement effects you haven't applied yet), and look at what
  would apply to the permanent on the battlefield after it entered" (https://outsidetheasylum.blog/replacement-effect-lookahead/ ).
- Against: 614.12's list has only "continuous effects that already exist"; staff themselves see faults in the rule ("my issues with rule 614.12",
  Dunks, 22 May 2026); a tweet of Dunks's of 5 March 2024, which nobody here has read, is said to "contradict this answer"; no source names
  reconfigure or attaching.

**B. A creature for replacement effects only: tapped or exiled, but no "creature enters" trigger.**
- For: the letter of that list. Arixmethes, 2020-08-07: "replacement effects that modify how creatures you control enter the battlefield will see
  Arixmethes entering as a creature rather than a land". If being attached is treated like the counters, B follows.
- Against: counters are added by a further replacement effect, being attached is part of the instruction; and in every official text found on a change
  that begins with the entering itself (Bronzehide Lion, Chainer, Valkyrie's Call, Xu-Ifit) the change is seen.

**C. It enters as a creature and then stops being one.** Against: 603.6b, "The permanent is never on the battlefield with its unmodified characteristics."

**Recommendation: A, 87%** (B 10, C 3). Test: A Battery untapped, opponent gained 1 in all (for Danitha); B tapped, gained 1; C tapped, gained 2. With
Containment Priest: A attached, Danitha 5/5 with haste; B and C exiled, Danitha 4/4.
The same answer then holds for One Last Job, Rohirrim Chargers, Unfinished Business, Magnetic Snuffler, Mantle of the Ancients and Forum Filibuster, and for
tokens made attached (Arna Kennerüd, Skycaptain; Stangg, Echo Warrior). Not for Stonehewer Giant or Quest for the Holy Relic ("put it onto the
battlefield, attach it to a creature you control"): there it enters unattached, as a creature.

#### F2 (b). Does "whenever a creature enters" trigger for it?
**Situation.** Danitha puts Rabbit Battery onto the battlefield attached, and somebody controls Soul Warden ("Whenever another creature enters, you gain 1
life"). Does Soul Warden trigger for the Battery?

- **A. No** (1 life in all, for Danitha). For: 603.10, objects are looked at "immediately after an event"; 603.6b (above); even the Arixmethes ruling says
  "triggered abilities (such as landfall abilities) will see that a land has entered the battlefield and not a creature". Against: no source names
  reconfigure.
- **B. Yes** (2 life). For: only the thought that it stops being a creature a moment after entering. Against: 603.6b excludes that moment.

**Recommendation: A, 96%.**

#### F3. A copy of Treetop Village that has changeling, animated
**Situation.** Omni-Changeling ("except it has changeling") enters as a copy of an animated Treetop Village: a land with changeling, not a creature. You pay
{1}{G} and it becomes a 3/3 green Ape creature. Is it only an Ape, or every creature type, so that your Goblin King makes it 4/4?

**A. Only an Ape** (3/3).
- For: 613.3, "apply effects from characteristic-defining abilities first"; at that point it's only a land, and 205.3d says "An object can't gain a
  subtype that doesn't correspond to one of that object's types." Then the animation adds Ape. 613.8a(c) doesn't let changeling wait for it.
- For: Tabak, 28 March 2026, on the same rule for another effect: it "fails to come into existence. If the permanent later animates, it won't be an
  Angel." (https://bsky.app/profile/wotcmatt.bsky.social/post/3mi5evxxsyk2p )
- For: judges, 30 Aug 2021, a noncreature copy with changeling: "it can't have any creature types. Changeling is just sort of... there, doing nothing."
  (https://www.cranial-insertion.com/article/3620 )
- Against: no source names a land or Vehicle with changeling that is animated.

**B. Every creature type** (4/4 with mountainwalk).
- For: it does have changeling, "This object is every creature type"; and one could argue that an ability Omni-Changeling gives itself fails 604.3a(4)
  and so waits for the animation (2.3, 4).
- Against: 702.73a and 604.3a(2). For a token made by Dominion Infiltration even that argument is gone.

**Recommendation: A, 95%.** Tests: the one above; and Dominion Infiltration on an opponent's animated Treetop Village (the token enters tapped, pay {1}{G} at
once), with Goblin King: 3/3 or 4/4.

Tabak's statement of 24 Sept 2025 ("an object can't gain a subtype for a type it doesn't have. The effect won't apply later")
doesn't reach changeling by its words: it's about a subtype an exception gives, which is lost for good, while changeling is an ability that stays on the
copy. But it rests on the same 205.3d, and the result is the same.

#### F3'. The same with an animation that names no creature type
**Situation.** Omni-Changeling entered as a copy of a crewed Smuggler's Copter, so it's an artifact with changeling and not a creature. You crew it, which makes
it an artifact creature without naming a creature type. Does it have every creature type, or none?

- **A. None** (3/3 beside Goblin King). For: the same three rules; Vehicles, 2017-09-29, "A Vehicle that's crewed won't normally have any creature type.";
  Tabak, 19 May 2025, a crewed Grizzly Bears under Swift Reconfiguration "won't have its original creature types until Swift Recon goes away".
  Against: that answer is about types taken away, not about changeling.
- **B. Every type** (4/4). For: players will expect it, since the card says changeling and is a creature; the ruling says only "normally". Against: 613.3.

**Recommendation: A, 90%.** Decide it together with F3: the same rules carry both, and an answer A there with B here can't be explained.

#### F3, changeling from an ordinary effect
Nothing to decide for ordinary cards (2.3, 6). By the rules it does nothing, before or after the animation: it comes in layer 6, creature types are done in
layer 4. Kitachewsky, L3, Rules NetRep, 3 Dec 2013: "it's too late for the Changeling ability to do anything" (https://apps.magicjudges.org/forum/topic/7295/ ).
An effect that says "gains all creature types" (Amoeboid Changeling, used on the animated land) is different: that works. On something that isn't a creature
such an effect fails for good (Tabak, 28 March 2026, above).

### 2.6 What I opened to check inv-F.md

- By script against data/: every ruling it quotes, with card and date; the Oracle texts of its test cards; the rules. All verbatim, apart from 2.2.
- Read again at the source: both March 2025 threads whole and the later ones in 2.4; Tabak 2024-11-17, 2025-05-19 (twice), 2025-09-24, 2026-03-28, 2026-05-22;
  Dunks 2026-05-22; Nathan Long 2026-12-16; Dunks's CR article of 9 Feb 2022; Tabak's mechanics article of 28 Jan 2022; the NEO notes; the Edge of
  Eternities bulletin (611.2e, 613.7n; Eliana Rabinowitz, 21 Aug 2025); Shiffrin's article of 28 Sept 2017; answer 57039 through the Stack Exchange
  API (it quotes Dunks's tweet; second-hand); Cranial Insertion 3280, 3620, 3722, 3778, 3951, 4344, 4395; judge forum 7295, 14796; the two quizzes of The
  Name of the Rule; the Usenet post of Daniel W. Johnson, 15 Feb 2003, in whose thread David DeLaney says "Daniel's correct".
- Opened beyond it: judge forum 25351, 7807, 40612; Isaac King's article; the release notes of War of the Spark, Core Set 2020 and Forgotten Realms;
  five update bulletins of 2026 (none touches 614.12, 702.151 or 604.3); the history of the rules at Academy Ruins; all rulings in data/ on attached
  Equipment that becomes a copy, on Equipment entering attached, and on effects that change what they put onto the battlefield.
- 702.151b is unchanged since it was made (Feb 2022), 614.12 since Ixalan (Sept 2017). 701.3d and 604.3a show no change in that history.

### 2.7 Not opened, refused, not checked

- Refused by a permission check, proxy or site: nothing. No site on the list to leave alone was opened (some stood in web search results), nor X,
  web.archive.org or RulesGuru.
- So two tweets of Dunks's were not read at the source: 27 Jan 2022 (read as quoted elsewhere) and 5 March 2024 (not read by anybody here; by the person
  who cited it "Jess wasn't very sure back then"). Someone with an X account could settle a little of F2 (a) by reading the second:
  https://x.com/Dunkatog/status/1765029135410508271
- Not checked: that Cranial Insertion's archive ends in July 2025. No other language edition was needed: 702.151b's words aren't in doubt.
- I changed nothing in the repository. I saw no text that shows what this project chose. `git status`, run at the end to confirm the first point, listed
  changed files of others under docs/agents (names only; I opened none).

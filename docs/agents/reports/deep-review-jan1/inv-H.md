# Investigation H (H1, H2, H3)

Rule numbers are those of data/comprehensive-rules.txt (effective November 6, 2026). "Ruling" = an official
ruling in data/rulings.jsonl.gz with its date. "Read directly" = I opened the page itself; anything I know only
from a search result is marked. Staff posts carry the tag #WotCstaff. They/them for everybody whose pronouns I
don't know.

## H1 (id 161). Is there a game state between the parts of one modified event?

### Short answer
| Situation | Verdict | |
|---|---|---|
| (a) Day of Judgment, Kalitas, Porphyry Nodes | LIKELY: **Porphyry Nodes triggers** (first exile/destroy, then create) | 80% |
| (b) Banisher Priest exiled by Kalitas / The Darkness Crystal | LIKELY: **the card held by the Priest is back before the second action**: Soul Warden sees the Zombie; Rampaging Ferocidon stops the life gain | 75% |
| (c) Mycoloth devours the last creatures | LIKELY: **no moment without creatures**, nothing triggers | 92% |

The two halves don't contradict each other: "instead do X and do Y" puts two instructions in place of the event,
which are performed in the order written; "as this enters, do X" makes X a part of the entering itself.

### Readings
- **R1 (in order).** The modified event is settled first as a whole; when it happens, its instructions are performed
  one after the other, like any others. There is a game state between them, which state triggers (603.8), "until"
  effects (610.3) and "can't gain life" effects see.
- **R2 (at once).** The modified event is one indivisible event; the game sees the state before it and the state after
  it, never one in between.

### (a) and (b): "instead exile it and create a token / and you gain 2 life"

**For R1**
1. Matt Tabak (Wizards, former rules manager), June 27, 2025, asked about this very card and these very words ("are
   past rulings re: Kalitas v. Thalia fully outdated, and the 'exile ... and create' are NOT considered simultaneous
   anymore?"): "Not sure why rulings for Thalia/Kalitas ever had the two actions being performed simultaneously. I can't
   find any rules to support that. The event gets replaced and then has two actions (exile Thalia, create the tapped
   token), but when it's finally performed, the two things should happen sequentially, just like everything else. If
   there's a rule that says otherwise, someone should point it out to me. #WotCstaff"
   https://bsky.app/profile/wotcmatt.bsky.social/post/3lsmaq6bfmk22 and .../3lsmaq6hrps22 (read directly).
   June 26: "Each verb is its own action. They're pretty much always sequential." (.../3lsjzo5tio22n). June 28: "Multiple
   verbs always indicate separate actions." (.../3lsncbsu4722w).
2. Jess Dunks (Wizards, Magic rules architect), January 18, 2026: The Darkness Crystal, and the opponent's Rampaging
   Ferocidon ("Players can't gain life") itself would die. "I'd expect you to gain two life here, but that is
   admittedly a very weird situation. #WotCstaff" https://bsky.app/profile/wotcjess.bsky.social/post/3mcoavnxqj22m
   (read directly). That fits only if the Ferocidon is gone when the life is gained: R1.
3. CR 608.2c: "The controller of the spell or ability follows its instructions in the order written. However,
   replacement effects may modify these actions." The modified actions are still "these actions". CR 616.1g speaks of
   "an event contained within the first event", 614.11a of "all actions required by the replacement", 121.7 of parts of
   a modified event that "occur first, then the card draws happen one at a time": a modified event may have a sequence
   inside.
4. CR 603.8: "These abilities trigger as soon as the game state matches the condition." Its example: the ability triggers
   during the resolution "because the player's hand was momentarily empty". Rulings on the trigger: Porphyry Nodes and
   Drop of Honey 2021-03-19 ("If all creatures on the battlefield leave and immediately return ... triggers"), Emperor
   Crocodile 2016-06-08 ("even if it's only for a brief moment during the resolution of another spell or ability").
   So once R1 holds, (a) follows.
5. For (b), CR 610.3: "A second one-shot effect is created immediately after the specified event." The specified event is
   "this creature leaves the battlefield", i.e. the exiling, not the whole instruction. Magic 2014 Update Bulletin (Matt
   Tabak, July 12, 2013): "one that is delayed until just after the specified event ... It just happens as soon as the
   Banisher Priest leaves the battlefield." https://archive.ormos.uk/en/articles/feature/2013/07-12-magic-2014-update-bulletin-4
   (read directly). Ruling Austere Command 2020-11-10: the card "returns to the battlefield immediately after that
   permanent leaves the battlefield during Austere Command's resolution, and it may be destroyed by a later mode": the
   return squeezes in between two instructions of one resolution. Judge forum, Callum Milne (moderator), July 12, 2017:
   "As soon as Banisher Priest ... leaves the battlefield, everything stops. The exiled card is returned to the
   battlefield immediately, before anything else can possibly happen. Only then will the rest of the game resume."
   https://apps.magicjudges.org/forum/topic/36018/ . Daniel Kitachewsky (Rules NetRep), March 26, 2014: between the Priest
   leaving and the card returning "there is such a moment", Porphyry Nodes triggers in it.
   https://apps.magicjudges.org/forum/topic/9153/ (both read directly).

**For R2**
1. CR 614.6: "A modified event occurs instead", singular. Tabak, June 28, 2025: "The two actions are still part of the
   same event. You apply the replacement to the event before carrying out any of its instructions." (.../3lso7qawu3c2w).
   He was explaining why the token enters tapped, not taking back "sequentially"; the same sentence speaks of
   "carrying out" its "instructions".
2. Ruling on the umbra armor cards 2024-06-07 (older ones say the same of totem armor): if a spell would destroy both the
   Aura and the creature, "the spell or ability will destroy the Aura in two different ways at the same time". Umbra
   armor's own text is "instead remove all damage from it and destroy this Aura", so here the second action of a
   replacement happens together with the rest of the event. The ruling adds that "the result is the same as destroying it
   once", so nothing was decided by it.
3. CR 701.24g with its example: Darksteel Colossus ("reveal ... and shuffle it into its owner's library instead") and
   Gravebane Zombie ("put it on top") at the same time. The example treats the second verb of one replacement as
   simultaneous with the only verb of the other. But these are two objects moved by one original action, and the rule
   exists because that result isn't obvious. Nathan Long's NetRep answer of October 15, 2018 on surveil
   (https://apps.magicjudges.org/forum/topic/46286/) is of the same kind: one keyword action moving several cards.
4. "Enter the Arena", December 31, 2013, revised January 8, 2014, Daniel Kitachewsky (NetRep) and James Do Hung Lee: "replacement effects, so long
   as they do not chain or preclude each other, all happen simultaneously with the event they affect" and "The game
   doesn't see any intermediate states." https://blogs.magicjudges.org/articles/2013/12/31/enter-the-arena/ (read
   directly). The article is about "as/with enters" effects, older than Tabak's answer, and not official.
5. Simon Matthee's blog, August 20, 2026: "each verb ... constitutes a distinct action" but "this guideline does not
   apply to instructions in replacement effects. Those should follow the exact opposite and be all processed
   simultaneously, if able." No rule is named, and the author has no official role.
   https://blogs.magicjudges.org/nametherule/uub-sos/
6. Nathan Long (Rules NetRep), January 4, 2018, Kalitas and Thalia (https://apps.magicjudges.org/forum/topic/40342/): only
   about applying both effects before Thalia leaves. Tabak calls its language "a little loose".

**Does it still hold?** 603.8, 608.2c, 610.3 and 614.6 have no recorded change since (rule history
https://api.academyruins.com/cr/trace/603.8 and so on). No later bulletin took up the point (Star Trek, Reality Fracture,
Mystery Booster Commander, Edge of Eternities bulletins read). No official ruling describes (a) or (b) itself. What is
left open: Tabak invites a counter-argument, and both answers are posts, not rulings; hence not SETTLED.

**Test (a).** You control Kalitas, Traitor of Ghet and Porphyry Nodes, an opponent controls one nontoken Grizzly Bears; no
other creatures. You cast Day of Judgment. Both readings: Bears exiled, Kalitas in the graveyard (ruling 2016-01-22),
one 2/2 Zombie. R1: Porphyry Nodes' last ability goes on the stack after Day of Judgment and it is sacrificed, Zombie or
not. R2: no trigger, Porphyry Nodes stays.

**Test (b).** You have 20 life and Kalitas; the opponent's Banisher Priest holds your Soul Warden. Destroy the Priest (Go for
the Throat). R1: Priest exiled, Soul Warden returns, Zombie enters, Soul Warden triggers: 21 life. R2: Priest exiled and
Zombie created, then Soul Warden returns: 20 life. Second test: The Darkness Crystal instead of Kalitas, Rampaging
Ferocidon held by the Priest. R1: Ferocidon is back before the life gain: 20 life. R2: 22 life.

### (c) "As this creature enters, you may sacrifice any number of creatures"

**For "at the same time" (no moment)**
1. Jess Dunks, April 24, 2026, on Mycoloth's devour and Gorma, the Gullet: "Even though you've chosen which creatures to
   devour at that point, they aren't actually sacrificed until the moment the creature enters. #WotCstaff"
   https://bsky.app/profile/wotcjess.bsky.social/post/3mkb7xjsr6c2j . April 9, 2026, asked "Are the sacrificing and entering
   sequential or simultenuous?": "Off the top of my head, I'd expect it to be simultaneous, though looking at the devour
   rules, there may be some ambiguity that needs to be cleaned up. #WotCstaff" .../3mj3ncq4tis2y (whole thread read).
2. Ruling Rhythm of the Wild 2019-05-03: "If Rhythm of the Wild leaves the battlefield at the same time that a nontoken
   creature enters the battlefield (most likely because that creature has a replacement effect, such as that of Rescuer
   Sphinx) ..." Rescuer Sphinx: "As this creature enters, you may return a nonland permanent you control to its owner's
   hand." An official ruling that says outright that what an "as ... enters" effect moves leaves **at the same time** as
   the creature enters. Ruling Monstrous War-Leech 2022-09-09 (as it enters, mill four cards): "It happens at the same time
   that Monstrous War-Leech enters the battlefield".
   Ruling Daxos, Blessed by the Sun 2020-01-24 knows the same case: "in the unusual case that Daxos dies at the same time that
   another creature enters the battlefield or vice versa".
3. Prophecy FAQ, May 26, 2000, Paul Barclay for Wizards, on Heightened Awareness ("As this enchantment enters, discard your
   hand"): "You discard your hand **at the same time as the card comes into play**. If you Replenish this into play, the cards from
   your hand are going to the graveyard at the same time as the cards from your graveyard are going into play."
   https://archive.ormos.uk/en/articles/feature/2000/05-26-prophecy-faq2 (read directly). The same template as devour, and the
   official answer has a consequence. John Carter (rules manager), February 12, 2005: "'As Sutured Ghoul comes into play...' means
   'While you are putting Sutured Ghoul into play do this...'"
   https://archive.ormos.uk/en/articles/saturdayschool/2005/02-12-the-year-of-the-rising-sun
4. CR 603.6d: such text is a static ability "whose effect occurs as part of the event that puts the permanent onto the
   battlefield". 614.12a: only the **choice** is made "before the permanent enters the battlefield". 614.13a: you choose
   objects "that will also change zones". 702.82b: "sacrificed ... as it entered the battlefield".
5. "Enter the Arena" (above): replacement effects "happen 'during' the move, but choices for them have to be made
   beforehand"; the example is Mycoloth devouring. James Do Hung Lee on it, January 1, 2014: "the game does not have an
   in-between game state" (https://apps.magicjudges.org/forum/topic/7667/).
6. Older cards that really act first say so: Lotus Vale, Scorched Ruins, Lake of the Dead ("If this land would enter, sacrifice
   a Swamp instead. If you do, put this land onto the battlefield"); ruling Lake of the Dead 2004-10-04: "You have to sacrifice a
   swamp before this card is put onto the battlefield." Devour doesn't have that wording.

**For "before" (a moment)**
1. Rulings Wood Elemental 2004-10-04 ("sacrificed ... right before it enters"), Overlaid Terrain 2004-10-04 ("You sacrifice
   your lands right before this enchantment enters"), Shimatsu the Bloodcloaked 2004-12-01 ("You sacrifice the permanents
   before Shimatsu enters, so you can't sacrifice any creatures that enter at the same time it does"), Ixidron 2006-09-25
   ("that creature will be face down before Ixidron enters"). Each uses "before" to explain something else (what can be
   chosen; no mana from the lands); 614.13a now gives Shimatsu's result by its own rule, whatever the timing.
2. Tabak, May 9, 2025, asked whether "As ~ enters, X" is a synonym for "If ~ would enter, instead X and then ~ enters":
   "It gets technical, but basically yes." https://bsky.app/profile/wotcmatt.bsky.social/post/3loqx3vmrfc2i . The
   conversation was about which replacement effects apply, not about timing.
3. 614.13b (Ashiok and Breeding Pool: the entering land is skipped "even though those cards are in the library as the
   effect is applied") can be read as "the exiling comes first"; a reader argued that in the Gorma thread. It is as well
   explained by the clash of two moves of one card in one event.
4. The wording of 702.82a is unchanged since a template edit in 2024 (https://api.academyruins.com/cr/trace/702.82a), so the
   "clean-up" Dunks mentioned hasn't happened.

The official statements that address the timing itself (2000, 2019, 2022, 2026) all say "at the same time"; the 2004 and 2006
rulings say "before" in passing.

**Test (c).** You control Porphyry Nodes (or Drop of Honey) and two Grizzly Bears, the only creatures. You cast Mycoloth and
devour both: 8/8 with four +1/+1 counters. "At the same time": no trigger. "Before": the enchantment's ability triggers and it
is sacrificed. With Emperor Crocodile and one Grizzly Bears as your only creatures, Mycoloth devours the Bears (6/6 with two
counters): "at the same time": you always control another creature, the Crocodile stays; "before": it is sacrificed.

## H2 (id 162). Rooms and copy exceptions: name and colors

### Short answer
In all three cases the permanent starts with both doors locked (709.5d: neither half was cast). Rooms: for Absorbing Man Roaring Furnace
{1}{R} // Steaming Sauna {3}{U}{U}; for Anikthea Surgical Suite {1}{W} // Hospital Room {3}{W}; for The Jolly Balloon Man Restricted Office
{2}{W}{W} // Lecture Hall {5}{U}{U} (made a creature, see the test).

| Permanent | both locked | left unlocked | right unlocked | both unlocked | Verdict |
|---|---|---|---|---|---|
| Absorbing Man, name | Absorbing Man | Absorbing Man | Absorbing Man | Absorbing Man | LIKELY 87% |
| Absorbing Man, colors | colorless | red | blue | red and blue | LIKELY 95% |
| Anikthea's token, name | none | Surgical Suite | Hospital Room | both names | SETTLED (ruling on Rooms) |
| Anikthea's token, colors | black | black | black | black | LIKELY 93% |
| The Jolly Balloon Man's token, name | none | Restricted Office | Lecture Hall | both names | SETTLED (ruling on Rooms) |
| The Jolly Balloon Man's token, colors | red | red, white | red, blue | red, white, blue | LIKELY 82% |

The principle: an exception belongs to the permanent as a whole, not to a half, so locking a door never takes it away. What
a locked door takes away is only "the name, mana cost, or rules text of this object's left half" (or right half), and colors
that come from that mana cost go with it.

### Readings
- **R1 (whole object).** The exception's name, color or ability is a copiable value of the permanent that lies in neither half;
  locked doors don't touch it.
- **R2 (in each half).** The exception changes each half's characteristic (both halves are named "Absorbing Man"), so with both
  doors locked it's gone: no name. About 8% for Absorbing Man's name.
- **R4 (name added).** Like R1, but an unlocked half's name comes on top: "Absorbing Man" and "Roaring Furnace". About 5%.
- **R3 (colors fixed at creation, for "in addition to its other colors").** The set of colors is worked out once from the copied
  values: red plus the colors of both halves whatever the doors (R3a), or red alone forever because the token enters with both
  doors locked (R3b).

### For R1
1. CR 709.5, whole text: the shared type line "represents two static abilities that function on the battlefield. These are 'As
   long as this permanent doesn't have the "left half unlocked" designation, it doesn't have the name, mana cost, or rules text
   of this object's left half' and ['... right half']. These abilities, as well as **which half of that permanent a
   characteristic is in**, are part of that object's copiable values." A name given by an exception is in no half. Color isn't in
   the list of what a locked half loses. The rule is as created for Duskmourn (never changed:
   https://api.academyruins.com/cr/trace/709.5).
2. Matt Tabak (Wizards), November 15, 2024, Machine God's Effigy ("except it's an artifact and it has '{T}: Add {U}'") as a
   copy of an animated Room: "You end up with an artifact (and no other types) with the shared type line, no names, and only the
   mana ability. Both halves are locked, but you can pay to unlock them as normal. Unlocking them will add names, mana cost, and
   abilities. #WotCstaff" https://bsky.app/profile/wotcmatt.bsky.social/post/3lazgfnlid22r . The exception's type and ability are
   there with both doors locked: R1, for an ability and a type. (Effigy has no name exception, hence "no names".)
3. Tabak, March 31, 2025, on an animated Room with a creature mutated onto it: "Abilities that aren't associated with a half, such
   as that of the mutate card itself, are essentially half-agnostic and just work normally. #WotCstaff"
   https://bsky.app/profile/wotcmatt.bsky.social/post/3llozcrtlts27 .
4. Tabak, December 17, 2025, Promising Stairs wearing Spy Kit: the names from Spy Kit, which belong to the whole permanent, count
   "among unlocked doors"; "'Unlocked door' just means look at the designations each Room has and ignore the appropriate
   characteristics. Doors are not objects unto themselves ... #WotCstaff" .../3ma75yubdwc2b . Only the locked half's own
   characteristics are ignored.
   The CR's own example of an exception on a permanent with two sets of characteristics, 723.3c (Croaking Counterpart's "1/1 green
   Frog" token of a preparation creature), needs a special rule to keep the exception away from the second set.
5. CR 707.9b: "The final set of values for that characteristic becomes part of the copiable values of the copy." For Absorbing
   Man that set of names is {Absorbing Man}: the halves' names aren't in it, so unlocking adds no name.
6. Colors: 202.2 and 105.2 (an object has the colors of its mana cost), 202.2b (none: colorless), 707.2a (a copy's color "is derived
   from its mana cost or color indicator"). Tabak, December 4, 2024, on Anikthea's own Room token: "A Room with no unlocked doors
   has no mana cost and mana value 0" .../3lcisu4g4i22f ; 709.4b (a split card's colors come from its combined mana cost). Absorbing Man has no color exception, so his green and blue are gone and
   he has the colors of the unlocked halves.
7. Anikthea: ruling 2023-07-28: "The token is a Zombie creature in addition to its other types and is **black instead of its other
   colors**. ... These are copiable values of the tokens". 105.3: "the new color replaces all previous colors the object had
   (unless the effect said the object became that color 'in addition' to its other colors)". 707.9d: where the exception
   "provides a specific set of values", what defined that characteristic isn't copied. A white enchantment's token keeps its white
   mana cost and is still only black, so a Room's mana cost coming back changes nothing either.
8. The Jolly Balloon Man says "in addition to its other colors and types": red, plus whatever colors it otherwise has. By 105.2 it
   otherwise has the colors of its current mana cost: none, then those of the unlocked halves.
9. Rulings for every Room 2024-09-20: "If neither door of a Room is unlocked, it's a Room enchantment with no name and no abilities";
   "While on the battlefield, a Room's characteristics are a combination of the characteristics of its unlocked doors." That settles
   the names of both tokens, whose exceptions don't touch the name. A copy of a Room that wasn't a Room, or a token copy of one,
   starts locked: 709.5d; also Tabak on X, September 2024, as quoted at https://note.com/escargo/n/n11dce58b9cb9 (that page read
   directly, X itself not).

### Against R1 (for R2 or R3)
1. For two-faced objects an exception does go into each part: ruling Soul Separator 2025-01-24, "The listed exceptions will apply to
   both the front and back faces"; 707.8a. 723.3c has to say that a prepare spell's copy ignores "other exceptions to the copying
   process". By analogy "his name is Absorbing Man" could be written into both halves, and a locked half loses its name (R2). But
   faces and prepare spells are complete sets of characteristics of which one is used at a time; a Room's halves are parts of one
   set, and 709.5 speaks of "which half ... a characteristic is in".
2. The ruling in 9 says flatly "no name and no abilities" with both doors locked. It is about ordinary Rooms; Tabak's Effigy, with an
   ability and both doors locked, shows that it isn't meant for exceptions.
3. For R3a: 709.5 takes away "name, mana cost, or rules text", not color, and 707.9b fixes a "final set of values". But 707.2 doesn't
   list color among the copiable values, and 707.2a has it follow from the mana cost. R3b would have the exception look at the
   token's state on the battlefield, which copying doesn't do.

Nobody from Wizards has answered on a **name** or **color** exception: no staff post mentions Absorbing Man at all (5,340 posts in the
Bluesky feeds of Tabak, Dunks, Levine and other rules people searched), the card has no rulings in the data, and the Marvel Super
Heroes release notes only say "Except for the listed exceptions, Absorbing Man copies exactly what was printed on the target permanent"
(https://magic.wizards.com/en/news/feature/marvel-super-heroes-release-notes, read directly). That
is why the name stays at LIKELY. On adventurers and split cards I found staff answers only about casting and prepare spells, nothing
about exceptions; the CR's own statement is the example of 723.3c (Croaking Counterpart's token: the prepare spell's copy "is not green").

**Tests.**
- Absorbing Man at the beginning of your first main phase, target Roaring Furnace // Steaming Sauna: 4/4, vigilance, named Absorbing Man, colorless, mana
  value 0. Pay {1}{R}: still named Absorbing Man only, red, mana value 2, with Roaring Furnace's text. Pay {3}{U}{U}: red and blue, mana value 7. Under R2
  he has no name until a door opens; under R4 he is also named Roaring Furnace after the first payment. The legend rule shows R1 against R2 as well: a second
  Absorbing Man of yours while the first is a locked Room: R1 one of them goes (704.5j), R2 both stay (201.2a: an object with no name shares it with none).
- Anikthea exiling Surgical Suite // Hospital Room: 3/3, black, no name. Pay {1}{W}: named Surgical Suite, black and not white. Pay {3}{W}: both names, black.
- The Jolly Balloon Man: cast Restricted Office, make it a creature with Zur, Eternal Schemer ({1}{W}; 4/4), copy it: a 1/1 that is red, no name. Pay {2}{W}{W}:
  red and white, named Restricted Office. Pay {5}{U}{U}: red, white and blue. R3a: all three colors from the start. R3b: red throughout. On Anikthea's token instead:
  black and red in every state (her black is copiable, ruling 2023-07-28).
- Don't use Restricted Office for Absorbing Man or Anikthea: unlocking it destroys all creatures with power 3 or greater, them included.

## H3 (id 163). A token "except it enters with an additional +1/+1 counter" and Essence of the Wild

### Short answer
| Situation | Verdict | |
|---|---|---|
| Littjara Mirrorlake on Hill Giant, Essence of the Wild out | LIKELY: **7/7 with the +1/+1 counter** | 78% |
| Ochre Jelly's delayed trigger, Essence of the Wild out | LIKELY: **the counters stay** (four counters before: 8/8 with two) | 90% |

In both cases the token is a copy of Essence of the Wild (616.1c, 616.1f with its Rusted Sentinel example); only the counter is in doubt.

### Readings
- **R1 (counter stays).** "It enters with an additional +1/+1 counter" is an instruction of the resolving ability about the token, an
  effect from outside. The token's own text is replaced by Essence's, outside effects still apply.
- **R2 (counter lost).** The counter is an exception of a copy effect; the next copy effect wipes it out, as 707.9e says of Altered Ego.

### 707.9e word by word
"**Some replacement effects that generate copy effects** include an exception that's an additional effect rather than a modification of the
affected object's characteristics. If another copy effect is applied to that object after applying **the copy effect with that exception**, the
exception's effect doesn't happen."
- "replacement effects that generate copy effects": "You may have this creature enter as a copy of ..., except it enters with X additional +1/+1
  counters" (Altered Ego, Spark Double, Moritte of the Frost; 614.1c). Littjara Mirrorlake's ability is an activated ability whose one-shot effect
  creates a token (610.1); nothing is replaced. Jess Dunks drew just this line for 616.1c on January 22, 2026: it "is applying to replacement effects
  that cause an object entering to become a copy of something, not to creating a token that is already a copy of something as it enters.
  #WotCstaff" https://bsky.app/profile/wotcjess.bsky.social/post/3mczprg3rds2m (read directly).
- "exception that's an additional effect rather than a modification of the affected object's characteristics": this does describe the
  Mirrorlake's exception.
- "another copy effect is applied to that object": Essence of the Wild's. So only the first words keep the Mirrorlake out.

**History.** Created in 2019 as 706.9e, renumbered in 2021, the wording never changed (https://api.academyruins.com/cr/trace/707.9e). Littjara Mirrorlake
(2021) is younger than the rule. The Kaldheim update that brought the card added 707.9f for Moritte of the Frost, its set mate, worded for any "exceptions
to the copying process", and left 707.9e at "some replacement effects" (https://api.academyruins.com/cr/trace/707.9f). Eli Shiffrin (rules
manager), "Core Set 2020 Comprehensive Rules Changes", July 3, 2019: "Until Spark Double, there was no way to get a benefit out of having a
Clone copy another Clone ... over and over and over. ... But Spark Double would add a counter each time, and that was just silly. ... This new rule
changes that so it does: copying something else wipes out the other bonuses of the first copy effect."
https://archive.ormos.uk/en/articles/feature/2019/07-03-core-set-2020-comprehensive-rules-changes (read directly).
**Before the rule** the principle was the opposite: Nathan Long (Rules NetRep), May 14, 2019, on Spark Double copying Spark Double: "As mentioned by the
rules manager on Twitter yesterday, yes, this currently works. The counter is not part of the copy effect, so it's not overwritten when you apply the new
copy effect" https://apps.magicjudges.org/forum/topic/50139/ (read directly). So 707.9e is a special rule against the general principle and reaches only
what its words name.

### For R1
1. The general principle just quoted, plus the wording of 707.9e. The same principle in the standard case: Phantasmal Image returned by undying ("return it
   ... with a +1/+1 counter on it") "will be a new object with the +1/+1 counter on it, and you choose something to copy at that time" (Magic Rules Tips, March 28,
   2012, https://blogs.magicjudges.org/rulestips/2012/03/you-choose-something-new-to-copy-when-your-phantasmal-image-comes-back-from-undying/): a counter given by the
   resolving ability survives the copy effect applied as the creature enters.
2. CR 614.12: effects that modify how a permanent enters "may come from the permanent itself ... They may also come from other sources." Ruling Essence of
   the Wild 2011-09-22 (the same for Infinite Reflection 2012-05-01): "**External abilities may still affect how a creature enters.** For example ... a
   tapped Essence of the Wild." What is lost is only "'enters' replacement abilities **printed on the creature entering** ... because the creature will
   already be Essence of the Wild at that point (and therefore it won't have those abilities)". The counter is no ability of the token: the exception
   isn't one of its characteristics, so there is nothing for Essence to overwrite.
3. Ruling Divine Visitation 2018-10-05, on tokens whose characteristics are replaced while they are created: "It doesn't have any abilities the token would
   have been created with. Anything else specified in the effect creating the token (such as tapped, attacking, 'That token gains haste,' ...) still
   applies."
4. Order (616.1): Essence first (616.1c), then the process repeats with what is still applicable (616.1f). The Mirrorlake's "it" is still the token.
5. 111.3 lets the creating effect define the token's **characteristics**; counters aren't characteristics (109.3).
6. Ochre Jelly: "create a token that's a copy of it ... **The token enters with half that many +1/+1 counters on it**, rounded down" is a sentence of its own,
   no exception of a copy effect, so 707.9e can't reach it by any reading except the widest. Ruling 2021-07-23: "the token you create will enter the
   battlefield with two +1/+1 counters on it" (from five).

### For R2
1. The purpose in Shiffrin's words: "copying something else wipes out the other bonuses of the first copy effect." The Mirrorlake's sentence is worded like
   Altered Ego's and Spark Double's ("except it enters with an additional +1/+1 counter on it"), and 707.9e's second sentence fits it. A reader of the rule's
   idea rather than its first words gets a 6/6.
2. CR 707.5 treats both kinds alike: an object that enters "'as a copy' or 'that's a copy' of another object becomes a copy as it enters the battlefield", and
   707.1 counts "create a token that's a copy" among the copying effects. So "the copy effect with that exception" could be read to include the Mirrorlake's.

### Comparison
- Altered Ego, Spark Double with Essence of the Wild: own replacement effect, 707.9e or the loss of the ability: no counter, 6/6.
- The Mimeoplasm: "it enters as a copy of one of those cards **with** a number of additional +1/+1 counters": its own replacement effect too; whether Essence is applied
  first (the ability is gone) or second (707.9e), no counters.
- Littjara Mirrorlake, Ochre Jelly, Printlifter Ooze ("The token enters with X +1/+1 counters on it"): the counter comes from a resolving ability of another object.

No ruling, staff post, forum topic or article on Littjara Mirrorlake or Ochre Jelly with Essence of the Wild (or with a Clone as the copied creature) was found: the five
rulings on the Mirrorlake are the general ones. The nearest question, Worldheart Phoenix with Essence of the Wild (forum topic 4737, 2013), was never answered. Hence LIKELY.

**Test.** You control Essence of the Wild (6/6) and Hill Giant (3/3) and activate Littjara Mirrorlake targeting Hill Giant: the token is named Essence of the Wild and is 7/7 with one
+1/+1 counter (R1) or 6/6 without a counter (R2). Ochre Jelly with four +1/+1 counters (on the battlefield before Essence of the Wild) dies while Essence is out; at the
next end step the token is an 8/8 Essence with two counters (R1) or 6/6 (R2). The same question without Essence: Littjara Mirrorlake on a Clone that copied nothing; the token may copy Hill Giant
as it enters: 4/4 with a counter (R1) or 3/3 (R2).

## What was refused, and what is missing
- lemmy.world answered HTTP 403 with a challenge page (its robots.txt allowed the page): left alone.
- Board Games Stack Exchange's API stopped after 20 of 21 searches ("too many requests from this IP"; the daily allowance is shared): left alone. The 20
  answered searches had nothing on H1, H2 or H3; the one missing is "Kalitas Banisher Priest".
- Tabak's X posts of September 2024 (Rooms start locked when something becomes a copy) were read only as quoted on note.com; X wasn't opened.
- No text that shows what this repository or another program does was opened. One web search listed another engine's pull request about Littjara
  Mirrorlake by title; I didn't open it or use it.

# Skeptic's check of inv-H (questions H1, H2, H3)

Own answers, written down BEFORE reading inv-H.md, from data/ only (CR of Nov 6, 2026; Oracle; rulings).

- H1 (a) own first answer: nothing in the CR says outright whether "exile that card AND create a token" is one instant or two. 614.6 calls it "a modified event" that "may contain
  instructions", 608.2c follows instructions in order, 615.5 (prevention only) puts the additional effect "immediately afterward", 701.24g's example treats the parts of two
  replacements as happening "at the same time". Lean: the token comes after the exile, so Porphyry Nodes triggers, about 60%. OPEN from the CR alone.
- H1 (b) own first answer: follows (a). If the exile and the token are two steps, 610.3 ("immediately after the specified event") and the rulings ("Nothing happens between the two
  events") put Soul Warden back first, so it sees the Zombie (and Ferocidon stops the 2 life). About 55%. OPEN from the CR alone.
- H1 (c) own first answer: two official rulings of the same template say "before": Shimatsu (2004-12-01) "You sacrifice the permanents before Shimatsu enters", Wood Elemental
  (2004-10-04) "right before it enters"; against it 614.13a's "any other object entering or leaving any zone at the same time that object is entering" with the Jund example. Lean: there is
  a moment, Nodes/Honey/Crocodile trigger, about 65%.
- H2 own first answer: 709.5's two static abilities take away only "the name, mana cost, or rules text of this object's left/right half". A name or color the copy effect sets is in no half:
  Absorbing Man is named Absorbing Man and nothing else in every state (75%); Anikthea's token is black and only black in every state (85%); the Balloon is red always, plus the colors
  of the mana costs of the unlocked halves (75%).
- H3 own first answer: 707.9e speaks only of "replacement effects that generate copy effects"; Mirrorlake's and Ochre Jelly's copy is made by a resolving ability, so the rule's words don't reach them,
  and the "enters with" part comes from outside the token: 7/7 with the counter (Mirrorlake 58%, Ochre Jelly 80%). Rule history wanted.

----------------------------------------------------------------------
Everything below was written after reading inv-H.md. "Read directly" = I opened the page, thread or file myself.

## H1: what I checked

### The investigator's sources
All quotations checked are verbatim, with the right date and author (threads, articles and forum topics opened by me; rulings and rules in data/):
- Tabak June 26, 27 and 28, 2025 (3lsjzo5tio22n, 3lsmaq6bfmk22, 3lsmaq6hrps22, 3lsncbsu4722w, 3lso7qawu3c2w), asked about Kalitas and Thalia by name.
- Dunks January 18, 2026 (3mcoavnxqj22m), The Darkness Crystal and Rampaging Ferocidon.
- Dunks April 9 and 24, 2026 (3mj3ncq4tis2y, 3mkb7xjsr6c2j), devour and Gorma. Tabak May 9, 2025 (3loqx3vmrfc2i).
- Magic 2014 Update Bulletin (Tabak, July 12, 2013) on 610.3; Prophecy FAQ2 (Paul Barclay, May 26, 2000); Carter February 12, 2005.
- Forum: Milne July 12, 2017 (36018), Kitachewsky March 26, 2014 (9153), Long January 4, 2018 (40342), Long October 15, 2018 (46286), "Enter the Arena" and its thread (7667).
- Matthee August 20, 2026: the parenthesis is there as quoted, no rule named.
- CR 121.7, 608.2c, 610.3, 614.6, 614.11a, 616.1g, 701.24g: as quoted. Umbra armor ruling 2024-06-07: as quoted.

### What it missed
1. **An official ruling on the very template.** Megatron, Destructive Force: "If excess damage would be dealt to that creature this way, **instead** that damage is dealt to that
   creature's controller **and** you convert Megatron." Ruling 2022-10-14: "Megatron **simultaneously** deals damage to the creature and to that creature's controller, **then** converts."
   So in "instead X and Y" X happens together with the rest of the original event and Y afterwards. That is exactly the structure of (a): the exile together with Kalitas's death, then the Zombie.
   It's a ruling, so it ranks above the posts. (data/rulings.jsonl.gz)
2. More rulings of the same kind: Blood Scrivener 2013-04-15 ("If you would draw a card ..., instead you draw two cards and you lose 1 life"): with two Scriveners "You'll draw two cards
   and lose 1 life, then draw another card and lose another 1 life." Guile 2007-10-01 ("instead exile that spell and you may play that card"): "You have the option to cast it immediately upon its exile."
3. CR 615.5, the sister rule for prevention effects: "The prevention takes place at the time the original event would have happened; the rest of the effect takes place immediately afterward."
4. Tabak speaks of game states between actions, three times: June 28, 2025, same thread, answering a question about "a gamestate" between "gets +3/+3" and "gains flying": "Continuous effects are not like
   one-shot effects. The two parts of the CE have the same timestamp. There's no game state where it has flying but not +3/+3." (https://bsky.app/profile/wotcmatt.bsky.social/post/3lsohy22q3k2w).
   March 10, 2026, on "destroy target creature ... and you gain 4 life": "You will gain life if your Vengeant Vampire eats an opposing Quakebringer. For the most part, each verb is its own game action." Only
   "shuffle and put on top" is for Tabak one action "w/ no intervening ... game state" (3mgourkgza222, 3mgourkrn3222). February 15, 2026, Endangered Armodon (a state trigger) and Tishana's Tidebinder:
   "This case is pretty similar to the example of 603.8. There is a moment where EA has the ability and the previous trigger is no longer on the stack." (3mew6reqoyc2g); Dunks the next day: "this seems right to me" (3meyx4ruma22d).
5. Situation (b) was put to Tabak in the Kalitas thread and never answered: "How can two instructions be the same event, but performed sequentially? What if instead we Doom Blade a Banisher Priest
   that's exiling Thalia? Ending a 'one-shot until...' interrupts everything." (@minordeviation, June 28, 2025, 3lsoankxq4k2u, asked again 3lsoiuiaaos2u). So no staff answer to (b) exists; the inference is ours.
6. **(c): the CR was changed on November 6, 2026.** inv-H says the clean-up Dunks spoke of "hasn't happened" and that "no later bulletin took up the point". The second is true of the bulletins, the first is wrong:
   614.13a said until the September 25, 2026 rules "You can't choose the object that will become that permanent or any other object **entering the battlefield at the same time as that object**"; today it says "...
   or any other object **entering or leaving any zone at the same time that object is entering**", and the old 614.13b ("The same object can't be chosen to change zones more than once ...") is gone, its example (Jund,
   Thunder-Thrash Elder: a devoured Runeclaw Bear can't be devoured twice) now standing under the new 614.13a. The example only illustrates the new words if the devoured Bear **leaves at the same time that the Elder is
   entering**. So the CR itself now says "at the same time" of devour. (Both full texts from https://api.academyruins.com/file/cr/FRA and .../TRK, compared by me; the Star Trek bulletin doesn't mention it.)

### What speaks against the verdicts, and how much
- (a) Umbra armor 2024-06-07: "instead remove all damage from it and destroy this Aura", yet the ruling lets the second verb happen "at the same time" as the rest of the event. Nothing depends on it there ("the result is
  the same"). Tabak: "should", "pretty much always", "still part of the same event". Nobody at Wizards was asked about a state trigger in such a gap.
- (b) needs one step more than (a): that the "specified event" of 610.3 is the exiling alone and not the whole modified event, of which Tabak says "The two actions are still part of the same event".
- (c) The rulings with "before" (Shimatsu 2004-12-01, Wood Elemental and Overlaid Terrain 2004-10-04, Ixidron 2006-09-25) are still shown; their result is given by 614.13a whatever the timing.


### Found in the last round (H1)
7. **The same enchantment, the same two verbs, without a replacement effect.** Cranial Insertion, May 16, 2016 (Haese, Bennett, Milne, Long), https://www.cranial-insertion.com/article/1951, Beast Within
   on the last creature with Porphyry Nodes out: "You follow Beast Within's instructions in the order written, so the last creature is destroyed before you put a token onto the battlefield, resulting in an
   ever-so-brief moment when no creatures are on the battlefield. This triggers Porphyry Nodes, and it will be sacrificed." So once the two actions of (a) are sequential, the trigger isn't in doubt.
8. Cranial Insertion, May 22, 2017, https://www.cranial-insertion.com/article/2319, on how Kalitas's replacement works: it changes the "list" of what the spell does, and "that thing follows the thus-altered list".
9. On the return in the middle of things: Cranial Insertion, January 12, 2015, https://www.cranial-insertion.com/article/1504 (Banishing Light): "Be it ever so brief, there's a fraction of a second in between"
   the leaving and the returning. March 23, 2020, .../article/3254: "immediately after **the effect that removes Banishing Light** happens": a loose wording that somebody could use for the other reading of (b).
10. Searched without finding (a), (b) or (c) themselves: all rulings with "devour", the judges' "Kalitas Week" (February 2016), forum topics 34023 and 35701, seven Cranial Insertion answers on Kalitas, the Japanese
   Magic wiki's pages on Kalitas, Porphyry Nodes, devour, replacement effects and state triggers.

## H1: verdicts

| | Investigator | Skeptic |
|---|---|---|
| (a) Porphyry Nodes triggers | LIKELY 80% | **confirmed, LIKELY 88%** (an official ruling on the same template, Megatron, was missed) |
| (b) The held card is back before the second action | LIKELY 75% | **confirmed, LIKELY 77%** |
| (c) Devour: no moment without creatures | LIKELY 92% | **confirmed, LIKELY 95%; one statement corrected** (the rule was cleaned up on November 6, 2026) |

Does the staff statement speak of a game state between the two actions? Not in those words. Tabak (June 27, 2025) says of Kalitas that "the two things should happen sequentially, just like everything else"; of a
"game state" in between Tabak speaks only elsewhere (item 4). But "sequentially" can mean nothing else here: 608.2c's order is what makes 603.8's own example ("the player's hand was momentarily empty") trigger.
614.6 doesn't contradict it (one modified event that "may contain instructions"), 121.7 says it outright for draws ("those parts occur first, then the card draws happen one at a time"). Later statements
(Dunks, January 18 and March 10, 2026; Tabak, March 10, 2026) agree; none takes it back.

### H1 (a), for the person who decides
**Situation.** You control Kalitas, Traitor of Ghet and Porphyry Nodes ("When there are no creatures on the battlefield, sacrifice this enchantment"); your opponent's Grizzly Bears is the only other creature.
You cast Day of Judgment: Kalitas dies, and the Bears are "instead" exiled and you create a 2/2 Zombie. Was the battlefield empty for an instant, so that Porphyry Nodes is sacrificed although the Zombie is there?

**Yes: exile first, Zombie afterwards; Nodes is sacrificed**
- For: Matt Tabak (Wizards), June 27, 2025, about Kalitas: "when it's finally performed, the two things should happen sequentially, just like everything else."
  https://bsky.app/profile/wotcmatt.bsky.social/post/3lsmaq6bfmk22 and .../3lsmaq6hrps22
- For: ruling on Megatron, Destructive Force, October 14, 2022 ("instead that damage is dealt to that creature's controller and you convert Megatron"): "Megatron simultaneously deals damage to the creature and to that
  creature's controller, **then** converts." (official ruling; data/rulings.jsonl.gz)
- For: Jess Dunks (Wizards), January 18, 2026, The Darkness Crystal ("instead exile it and you gain 2 life") when Rampaging Ferocidon ("Players can't gain life") itself would die: "I'd expect you to gain two life here".
  https://bsky.app/profile/wotcjess.bsky.social/post/3mcoavnxqj22m . That works only if the Ferocidon is gone before the second action.
- For: Cranial Insertion, May 16, 2016, Beast Within: "an ever-so-brief moment when no creatures are on the battlefield. This triggers Porphyry Nodes". https://www.cranial-insertion.com/article/1951
- Against: Tabak says "should" and asks for a rule that says otherwise; nobody at Wizards was asked about a trigger in this gap; posts aren't rulings.

**No: one event, nothing in between; Nodes stays**
- For: CR 614.6, "**A** modified event occurs instead"; Tabak, June 28, 2025: "The two actions are still part of the same event." https://bsky.app/profile/wotcmatt.bsky.social/post/3lso7qawu3c2w
- For: two judges' articles, neither official: "Enter the Arena", December 31, 2013: "The game doesn't see any intermediate states." (https://blogs.magicjudges.org/articles/2013/12/31/enter-the-arena/); Simon Matthee,
  August 20, 2026: replacement instructions "should follow the exact opposite and be all processed simultaneously, if able" (https://blogs.magicjudges.org/nametherule/uub-sos/).
- For: umbra armor rulings, June 7, 2024: the Aura is destroyed "in two different ways at the same time", the second verb of a replacement included.
- Against: Tabak's sentence goes on "before carrying out any of its **instructions**" and explains why the token enters tapped; the 2013 article is about "as this enters"; Matthee names no rule; the umbra ruling adds
  "the result is the same as destroying it once".

**Recommendation.** Porphyry Nodes triggers and is sacrificed: **88%**.

### H1 (b), for the person who decides
**Situation.** Your opponent's Banisher Priest has exiled your Soul Warden "until this creature leaves the battlefield"; you control Kalitas and have 20 life. You cast Go for the Throat on the Priest, which Kalitas
exiles instead, creating a Zombie. Is Soul Warden back before the Zombie enters (21 life) or only afterwards (20 life)?
(The same answer decides The Darkness Crystal with Rampaging Ferocidon under the Priest: 20 life if the Ferocidon is back before "you gain 2 life", 22 if not.)

**Back in between: 21 (Ferocidon: 20)**
- For: everything under "Yes" in (a): two actions, one after the other.
- For: CR 610.3: the return "is created **immediately after the specified event**". Magic 2014 Update Bulletin, Tabak, July 12, 2013: "It just happens as soon as the Banisher Priest leaves the battlefield."
  https://archive.ormos.uk/en/articles/feature/2013/07-12-magic-2014-update-bulletin-4
- For: ruling on Austere Command, November 10, 2020: the card "returns to the battlefield immediately after that permanent leaves the battlefield **during Austere Command's resolution**, and it may be destroyed by a later mode":
  the return squeezes in between two instructions.
- For: Callum Milne (forum moderator), July 12, 2017: "everything stops. The exiled card is returned to the battlefield immediately, before anything else can possibly happen." https://apps.magicjudges.org/forum/topic/36018/
- Against: in none of these does the Priest leave by an event that was itself replaced by two actions.

**Only afterwards: 20 (Ferocidon: 22)**
- For: Tabak, June 28, 2025: "The two actions are still part of the same event." If the "specified event" is that whole event, "immediately after" it is after the Zombie.
- Neutral: this very case was put to Tabak the same day ("What if instead we Doom Blade a Banisher Priest that's exiling Thalia?", @minordeviation, https://bsky.app/profile/minordeviation.bsky.social/post/3lsoankxq4k2u)
  and never answered.
- Against: what the Priest names is "this creature leaves the battlefield", which is the exile alone; CR 616.1g knows "an event contained within the first event".

**Recommendation.** Soul Warden is back first and sees the Zombie; the Ferocidon is back first and stops the life: **77%**. If (a) is decided the other way, (b) falls with it. When the Priest dies to lethal damage instead of a
spell, "simultaneously as a single event" (704.3) makes it a little less certain; no source separates the two cases.

### H1 (c), for the person who decides
**Situation.** You control Porphyry Nodes and two Grizzly Bears, the only creatures. You cast Mycoloth and devour both Bears as it enters (8/8 with four counters). Is there an instant without creatures before Mycoloth is there?

**No: they leave as Mycoloth enters; nothing triggers**
- For: Dunks, April 24, 2026, about Mycoloth's devour: "they aren't actually sacrificed until the moment the creature enters." https://bsky.app/profile/wotcjess.bsky.social/post/3mkb7xjsr6c2j
- For: rulings on the same wording: Monstrous War-Leech, September 9, 2022 ("As this creature enters, ... mill four cards"): "It happens **at the same time** that Monstrous War-Leech enters the battlefield"; Rhythm of the Wild,
  May 3, 2019: it "leaves the battlefield at the same time that a nontoken creature enters the battlefield (most likely because that creature has a replacement effect, such as that of Rescuer Sphinx)".
- For: CR 614.13a as rewritten on November 6, 2026: no "other object entering **or leaving any zone at the same time that object is entering**", with a devoured Runeclaw Bear as the example.
- Against: Dunks, April 9, 2026: "there may be some ambiguity that needs to be cleaned up." (3mj3ncq4tis2y). That was before the rewrite.

**Yes: they're sacrificed before; Nodes (and Emperor Crocodile) are sacrificed**
- For: rulings on Shimatsu, December 1, 2004: "You sacrifice the permanents **before** Shimatsu enters"; Wood Elemental, October 4, 2004: "right before it enters"; Ixidron, September 25, 2006.
- For: Tabak, May 9, 2025, whether "As ~ enters, X" means "instead X and then ~ enters": "It gets technical, but basically yes." https://bsky.app/profile/wotcmatt.bsky.social/post/3loqx3vmrfc2i
- Against: those rulings explain which permanents can be chosen, which 614.13a now settles by itself; Tabak was explaining which replacement effects apply.

**Recommendation.** No instant without creatures, nothing triggers: **95%**.

----------------------------------------------------------------------
## H2: what I checked

### The investigator's sources
Verbatim, right date and author (threads, release notes and the note.com page opened by me; rules and rulings in data/): Tabak November 15, 2024 (3lazgfnlid22r), March 31, 2025 (3llozcrtlts27), December 17, 2025
(3ma75yubdwc2b), December 4, 2024 (3lcisu4g4i22f); the Room rulings of September 20, 2024; Anikthea 2023-07-28; Soul Separator 2025-01-24; the Marvel Super Heroes release notes; CR 105.3, 202.2, 707.2a, 707.9b, 707.9d, 709.4b,
709.5, 723.3c. The statements are about similar cases (an artifact exception, a mutated Room, Spy Kit); none is about a name or color exception, as inv-H says.

### What it missed or has to be read differently
1. **"Starts with both doors locked" holds for Absorbing Man only the first time.** The unlocked designations belong to the permanent (709.5c), aren't copied and aren't lost when it changes. Tabak on X, September 2024, as quoted at
   https://note.com/escargo/n/n11dce58b9cb9, on Mirage Mirror: "That permanent has its own "left/right unlocked" designations" which it takes along; "Starts locked, but can change." So if he unlocked the left door this turn and becomes a
   copy of another Room on a later turn, that Room's left half is unlocked at once. A test must use a fresh Absorbing Man. Same principle in Cranial Insertion, October 28, 2024, https://www.cranial-insertion.com/article/4309:
   "Which halves are unlocked are designations of a permanent, and designations are not part of a permanent's copiable values."
2. Tabak first answered the Effigy question differently: earlier the same day it "would be a Room that's also an artifact" (3laxe53qak72i); then corrected: no types but artifact, "it's no longer a Room" (3lazgfnlid22r, 3lazghpgxmg2y). The
   later answer stands, and only it bears on us. It is closer to H2 than inv-H shows: the question was whether the ability from the exception is there "**or not until I unlock either half?**" (@hexooze, 3laxnq7aqqs2z), and the
   answer is that it's there with both halves locked. So a staff answer does say that an exception isn't in the halves, for an ability.
3. Tabak, March 31, 2025, same thread as inv-H's (3llp7a6xbus2x): a locked half can be unlocked "by paying the mana cost that isn't actually there. The rules need to be clarified there". Nothing since.
4. For the reading "fixed when copied" (R3a), not in inv-H: Tabak, September 24, 2025, on a copy exception giving a subtype: "The effect won't apply later if the object picks up the appropriate card type."
   (https://bsky.app/profile/wotcmatt.bsky.social/post/3lzm437tf622t): exceptions are worked out once, at the copying.
5. Other copies "in addition to its other colors" (Ratadrabik of Urborg, Olag, Lazotep Convert, Arteeoh): no ruling on how the other colors are found. 4,711 staff posts, Cranial Insertion and the Japanese Magic wiki (pages on Rooms and
   on Absorbing Man): nothing on a name or color exception together with Rooms, split cards or adventurers.

## H2: verdicts

| | Investigator | Skeptic |
|---|---|---|
| Absorbing Man: named Absorbing Man and nothing else in every state | LIKELY 87% | **confirmed, LIKELY 85%** |
| Absorbing Man: colors of the unlocked halves (none, one, both) | LIKELY 95% | **confirmed, LIKELY 95%** |
| Anikthea's token: names of the unlocked halves (none, one, both) | SETTLED | **confirmed, SETTLED**: the Room rulings; her exception doesn't touch the name |
| Anikthea's token: black and only black in every state | LIKELY 93% | **confirmed, LIKELY 94%** |
| The Jolly Balloon Man's token: names of the unlocked halves | SETTLED | **confirmed, SETTLED**, same reason |
| The Jolly Balloon Man's token: red, plus the colors of the unlocked halves | LIKELY 82% | **confirmed, LIKELY 80%** |

I attacked the two SETTLED ones: "If neither door of a Room is unlocked, it's a Room enchantment with no name and no abilities" and "If a Room enters from any zone other than the stack, it will enter with both halves locked"
(rulings, September 20, 2024) leave nothing open for a token whose exception says nothing about a name; 709.5 and 709.5d say the same.

### Absorbing Man's name, for the person who decides
**Situation.** Absorbing Man becomes a copy of Roaring Furnace // Steaming Sauna "except his name is Absorbing Man"; he has unlocked no door, and a Room with both doors locked has no name. Then you pay {1}{R} and
unlock Roaring Furnace. What is he called before and after?

**Absorbing Man both times, and nothing else**
- For: CR 709.5: a locked half takes away only "the name, mana cost, or rules text **of this object's left half**" (or right half). The name from the exception is in neither half.
- For: Tabak (Wizards), November 15, 2024, Machine God's Effigy ("except it's an artifact and it has ...") as a copy of a Room that was a creature, asked whether it has the exception's ability "or not until I unlock either half?": "You end up with
  an artifact ... no names, and only the mana ability. Both halves are locked": the exceptions are there although both doors are locked. https://bsky.app/profile/wotcmatt.bsky.social/post/3lazgfnlid22r . March 31, 2025: what isn't "associated with a half" is "half-agnostic" and works normally (.../3llozcrtlts27).
- For: CR 707.9b: "The **final** set of values for that characteristic becomes part of the copiable values of the copy": here {Absorbing Man}.
- Against: nobody at Wizards was asked about a name.

**No name until a door opens (the exception renames each half)**
- For: on objects with two parts exceptions can go into each: ruling Soul Separator, January 24, 2025: "The listed exceptions will apply to both the front and back faces". And the Room ruling says flatly "no name and no abilities".
- Against: faces are two complete sets of characteristics, halves are parts of one; the Effigy has an ability with both doors locked, so the ruling isn't meant for exceptions.

**Absorbing Man, then Absorbing Man and Roaring Furnace**
- For: Tabak, same post: "Unlocking them will add **names**, mana cost, and abilities."
- Against: the Effigy has no name exception; Absorbing Man's sets the name instead of the copied ones.

**Recommendation.** Absorbing Man in every state and nothing else: **85%** (no name while locked 9%, both names 6%). His colors follow from 202.2 and 709.5 without an exception of his own: colorless, then red, then red and blue: **95%**;
against it only that 709.5 doesn't name color, which 707.2a answers ("that value is derived from its mana cost").

### The Jolly Balloon Man's colors, for the person who decides
**Situation.** Your Restricted Office // Lecture Hall (white and blue) was made a creature with Zur, Eternal Schemer, and The Jolly Balloon Man makes a token copy, "a 1/1 red Balloon creature in addition to its other colors and types".
The token enters with both doors locked, so without a mana cost. What are its colors now, and what when you pay {2}{W}{W} and unlock Restricted Office?

**Red; then red and white (and blue with both open)**
- For: CR 707.2a: a copy has the color of what it copies "because that value is derived from its mana cost"; 709.5: a locked half's mana cost isn't there; 709.4b: a split card's colors "are determined from its combined mana cost". So its "other colors" are
  those its mana cost gives it at the time. Ruling, September 20, 2024: "a Room's characteristics are a combination of the characteristics of its unlocked doors."
- Against: no source on a color exception.

**Red, white and blue from the start**
- For: CR 707.9b: "The **final set of values** for that characteristic becomes part of the copiable values of the copy"; a locked half loses "name, mana cost, or rules text", color isn't named. Tabak, September 24, 2025, on a subtype from a copy
  exception: "The effect won't apply later if the object picks up the appropriate card type." https://bsky.app/profile/wotcmatt.bsky.social/post/3lzm437tf622t
- Against: 707.2 doesn't count color among the copied values at all, because it follows from the mana cost.

**Red and never anything else**: only if "its other colors" were looked up once on the token as it enters, locked. Nothing supports that.

**Recommendation.** Red, plus the colors of the unlocked halves: **80%** (all three from the start 14%, red only 6%).

### Anikthea's token, for the person who decides
**Situation.** Anikthea exiles Surgical Suite // Hospital Room (white) from your graveyard and makes a token copy, "a 3/3 black Zombie creature in addition to its other types". You pay {1}{W} and unlock Surgical Suite: the token has a white
mana cost again. Is it still only black?

- **Yes.** For: ruling, July 28, 2023: the token "is black **instead of its other colors**. ... These are copiable values of the tokens". CR 105.3: "the new color replaces all previous colors the object had". The token of an ordinary white
  enchantment has a white mana cost all the time and is black only. Against: nobody was asked about a mana cost that comes back.
- **No, white too.** For: 709.4b (colors from the mana cost), which comes back with the door. Against: then an ordinary white enchantment's token would be white too, which the ruling excludes.

**Recommendation.** Black and only black in every state: **94%**.

----------------------------------------------------------------------
## H3: what I checked

### The investigator's sources
Verbatim, right date and author (articles, topics and posts opened by me): Shiffrin July 3, 2019; Long May 14, 2019 (topic 50139); Magic Rules Tips March 28, 2012; Dunks January 22, 2026 (3mczprg3rds2m); topic 4737 (2013, no answer); rulings of
Essence of the Wild 2011-09-22, Divine Visitation 2018-10-05, Ochre Jelly 2021-07-23, Littjara Mirrorlake 2021-02-05; the history of 707.9e (created as 706.9e in June 2019, wording never changed); CR 614.12, 616.1c-f, 707.1, 707.5.

### What it missed or left out
1. **Long's answer of May 14, 2019 has an end that inv-H leaves out**: "However, there is a fix in the works ... that will close this loophole and it will no longer work." It is no contradiction (707.9e is that fix), but it shows what the rule was
   made for. The rules manager's explanation quoted there also says how the counter was seen before: "Apply replacement, then it sets up a replacement for a counter and a copy effect." Two things, not one.
2. Shiffrin on the sister rule with the same first words (today 707.9g, "Some replacement effects that generate copy effects ..."), September 27, 2019, https://archive.ormos.uk/en/articles/feature/2019/09-27-comprehensive-rules-changes :
   "This stops any sort of awful loops where Wall of Stolen Identity can tap down multiple creatures." Both rules are aimed at one permanent copying itself again and again. The Mirrorlake can't do that: its exception isn't an ability of the token.
3. The Kaldheim rules changes (Tabak, February 2, 2021, https://archive.ormos.uk/en/articles/feature/2021/02-02-comprehensive-rules-changes), the Mirrorlake's own set, went through 706.9, reordered it, and left 706.9e at "Some replacement effects".
4. **Mystic Reflection**, same set as the Mirrorlake ("they enter as copies of the chosen creature"), ruling February 5, 2021, the same principle as Essence's ten years later: only abilities "**printed on the creatures entering**" are lost; "External
   abilities may still affect how those permanents enter the battlefield."
5. Divine Visitation's principle is repeated in Jinnie Fay 2022-04-29, Fisher's Talent 2024-07-26, Draconic Visitor 2026-08-21 and Holo-Engineer 2026-10-07: it is current.
6. CR 707.8a, last sentence, separates the two kinds of copying as Dunks does: tokens "created with their own set of characteristics" that "enter the battlefield as a copy ... due to a replacement effect" are something else than "a token that is a copy".
7. Littjara Mirrorlake is the only card whose token copy has such a counter as an exception, Ochre Jelly the only one with a sentence of its own (Oracle search). No ruling mentions 707.9e's case. Nothing on either card with Essence of the Wild,
   Infinite Reflection or Mystic Reflection in the staff feeds, the forum, Cranial Insertion or the Japanese wiki. Nearest: Cranial Insertion, article 2873, Genesis Hydra's **own** counters are lost to Essence of the Wild
   (https://www.cranial-insertion.com/article/2873): agreed, and no help for a counter from outside.

## H3: verdicts

| | Investigator | Skeptic |
|---|---|---|
| Littjara Mirrorlake: 7/7 with the counter | LIKELY 78% | **confirmed, LIKELY 79%** |
| Ochre Jelly's delayed trigger: the counters stay | LIKELY 90% | **confirmed, LIKELY 90%** |

### Littjara Mirrorlake, for the person who decides
**Situation.** You control Essence of the Wild (6/6, "Creatures you control enter as a copy of this creature") and Hill Giant. You activate Littjara Mirrorlake on Hill Giant: "Create a token that's a copy of target creature you control, except it
enters with an additional +1/+1 counter on it." The token enters as a copy of Essence of the Wild: with the counter (7/7) or without it (6/6)?

**With the counter, 7/7**
- For: the only rule that takes such a counter away, CR 707.9e, speaks of "Some **replacement effects** that generate copy effects" (Altered Ego, Spark Double). The Mirrorlake's is an activated ability that creates a token. Jess Dunks (Wizards),
  January 22, 2026, draws the same line for 616.1c: it applies "to replacement effects that cause an object entering to become a copy of something, not to creating a token that is already a copy of something as it enters."
  https://bsky.app/profile/wotcjess.bsky.social/post/3mczprg3rds2m
- For: rulings Essence of the Wild, September 22, 2011: "External abilities may still affect how a creature enters"; lost are only abilities "printed on the creature entering". Divine Visitation, October 5, 2018: "Anything else specified in the
  effect creating the token ... still applies."
- For: before the rule the rules manager's answer was the same for Spark Double; Nathan Long (Rules NetRep), May 14, 2019: "The counter is not part of the copy effect, so it's not overwritten when you apply the new copy effect".
  https://apps.magicjudges.org/forum/topic/50139/
- Against: no source on this card or on a token's exception.

**Without it, 6/6**
- For: Eli Shiffrin (rules manager), July 3, 2019, on what 707.9e does: "copying something else wipes out the other bonuses of the first copy effect." The Mirrorlake's words are those of Altered Ego and Spark Double ("except it enters with an
  additional +1/+1 counter on it"). https://archive.ormos.uk/en/articles/feature/2019/07-03-core-set-2020-comprehensive-rules-changes
- For: CR 707.5 treats an object that enters "as a copy" and one "that's a copy" alike.
- Against: Shiffrin's reason was a loop ("over and over and over") that the Mirrorlake can't make, and the rule's first words leave it out.

**Recommendation.** 7/7 with the counter: **79%**.

### Ochre Jelly, for the person who decides
**Situation.** Ochre Jelly with four +1/+1 counters dies while you control Essence of the Wild. At the beginning of the next end step you create a token that's a copy of it, and "The token enters with half that many +1/+1 counters on it, rounded down."
The token enters as a copy of Essence of the Wild: 8/8 with two counters, or 6/6 without?

- **8/8 with two counters.** For: the counters are in a sentence of their own, no exception of a copy effect, so 707.9e doesn't reach them; they come from the resolving ability, not from an ability printed on the token (ruling Essence of the Wild,
  "External abilities may still affect how a creature enters"; CR 614.12, "They may also come from other sources"). Ruling Ochre Jelly, July 23, 2021: "the token you create will enter the battlefield with two +1/+1 counters on it" (from five).
- **6/6.** For: ruling Essence of the Wild, September 22, 2011: "a creature that would normally enter with counters on it will enter as an Essence of the Wild with no counters." Against: the ruling gives as its reason abilities "printed on the creature
  entering"; the Jelly's own "enters with X +1/+1 counters" is lost that way, the delayed trigger's instruction isn't.

**Recommendation.** 8/8 with two counters: **90%**.

----------------------------------------------------------------------
## Corrections to inv-H, in one place
1. H1 (c), "For 'before'", point 4: "the 'clean-up' Dunks mentioned hasn't happened" is wrong. CR 614.13a was rewritten on November 6, 2026 ("entering or leaving any zone at the same time that object is entering"), the old 614.13b deleted and its devour
   example put under 614.13a. That also weakens its point 1 (the rulings with "before").
2. H1 (a), (b): the official ruling on Megatron (2022-10-14) on the same template was missed; it is the best single source, above the posts.
3. H2: "In all three cases the permanent starts with both doors locked" holds for Absorbing Man only until he has unlocked a door; the designations stay with him.
4. H3: Long's answer is quoted without its last sentence (the fix was already announced).
No quotation was found to be false, and no verdict turns over.

## What was refused
Nothing. Left alone as told: the Stack Exchange API (daily limit used up), the sites on the list. Not reached: X itself (Tabak's posts of September 2024 only as quoted on note.com). A few guessed addresses gave 404. No text that shows what this repository or another
program does was seen. Nothing in the repository was changed.

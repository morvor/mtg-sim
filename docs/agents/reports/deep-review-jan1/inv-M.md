# Investigator M: transforming twice, and "If you do" (M1 = id 182, M2 = id 183)

Date of work: 2027-01-01. CR used: the one effective Nov 6, 2026 (data/comprehensive-rules.txt); rulings: data/rulings.jsonl.gz.
Numbering: today's 701.27g was 701.27f in Nov 2025 (that is the number in the staff answer), 701.28f before, and 701.25f
when it was made in April 2016. Today's 701.27d was 701.27c until the Star Trek update. (Source: rule histories at
api.academyruins.com/cr/trace/701.27g and /701.27d.) QM.md's "701.27f/g" and "701.27c-d" mean these two rules.

---------------------------------------------------------------------------------------------------------------------------
## M1. The second instance of "you may transform [this]. If you do, ..." after the first has transformed it

### Oracle texts
- **Aang, Master of Elements** (back of Avatar Aang; Legendary Creature - Avatar Ally 6/6): "At the beginning of each upkeep, you may
  transform Aang, Master of Elements. If you do, you gain 4 life, draw four cards, put four +1/+1 counters on him, and he deals
  4 damage to each opponent." Eleven rulings (2025-10-02), none about a doubled trigger.
- **Katara, the Fearless**: "If a triggered ability of an Ally you control triggers, that ability triggers an additional time."
  Ruling 2025-10-02: "Any choices made on resolution, such as whether to put counters on a permanent, are also made individually."
- The whole list of cards with the template (searched in the data: transform/convert/flip/meld + "If/When you do"):
  - optional: Aang, Master of Elements; **Megatron, Tyrant** ("you may convert Megatron. If you do, add {C} for each 1 life your
    opponents have lost this turn."); **Soul Seizer** ("you may transform it. If you do, attach it to target creature that player
    controls."); **Ratchet, Field Medic** ("you may convert Ratchet. When you do, ..." = reflexive trigger, 603.12);
  - mandatory: **Soundwave, Superior Captain** ("convert Soundwave. If you do, create Ravage", and the same with
    Laserbeak); **Cyclonus, Cybertronian
    Fighter** ("convert it. If you do, there is an additional beginning phase after this phase.");
  - exile and return, not transform: Liliana, Heretical Healer; Ral, Monsoon Mage.

### Rules (today's text)
- 701.27g: "If an activated or triggered ability of a permanent that isn't a delayed triggered ability of that permanent tries to
  transform it, the permanent does so only if it hasn't transformed or converted since the ability was put onto the stack. [...] In both
  cases, if the permanent has already transformed or converted, an instruction to do either is ignored." (701.28f: the same for convert.)
- 608.2d: "The player can't choose an option that's illegal or impossible, with the exception that having a library with no cards in it
  doesn't make drawing a card an impossible action". Example: "You may sacrifice a creature. If you don't, you lose 4 life." A player
  who controls no creatures "can't choose the sacrifice option."
- 118.12: "The action [do something] is a cost, paid when the spell or ability resolves. The "If [a player] [does, doesn't, or can't]"
  clause checks whether the player chose to pay an optional cost or started to pay a mandatory cost, regardless of what events actually
  occurred." Its first example is the mandatory form with the action no longer possible (Standstill exiled in response): "you're unable to
  pay the "sacrifice Standstill" cost. No player will draw cards." Its second example is a possible action that a replacement effect
  changed (Dermoplasm under Gather Specimens): "since you chose to pay the cost, Dermoplasm is still returned to its owner's hand."
- What "an instruction [...] is ignored" means in the CR. I checked every use of the word: apart from 701.27g/701.28f, an *instruction* is
  ignored only where the action can't be done: 101.3 ("Any part of an instruction that's impossible to perform is ignored."), 614.6 and 615.6
  ("the impossible instruction is simply ignored"), 713.1c ("Meld cards cannot be transformed or converted. Any instructions to do so are
  ignored."), 305.2b and 305.3 ("A player can't play a land, for any reason, if it isn't their turn. Ignore any part of an effect that instructs a
  player to do so."). For the last one there is a card with the same structure and a ruling: Djinn of Wishes ("You may play that card without
  paying its mana cost. If you don't, exile it."), 2018-07-13: "If the revealed card is a land, you can play it only if it's your turn and you
  haven't yet played a land this turn." - the ignored instruction can't be chosen; it isn't "chosen and then nothing happens".
- 614.17b: "If an event can't happen, a player can't choose to pay a cost that includes that event." (Written for "can't" effects.)
  118.3: "a permanent that's already tapped can't be tapped to pay a cost."
- 609.3 only says that an impossible effect "does only as much as possible"; here that is nothing. 608.2c (follow the instructions in
  order) decides nothing between the readings.
- Where the CR wants an impossible option to be choosable it says so: 701.55b (villainous choice, "This is an exception to rule
  608.2d"), 701.23g/118.12b (search). There is no such exception for transform or convert.

### History
- 701.27g was made for Shadows over Innistrad. Its first text ended "the instruction to transform is ignored. This is a change from
  previous rules."; the last sentence went with Ixalan, "or converted" came with The Brothers' War, nothing else changed.
- Release notes of that set (Wizards, 2016-03-30, https://magic.wizards.com/en/news/feature/shadows-over-innistrad-release-notes-2016-03-30),
  on Elusive Tormentor activated four times: "the first ability to resolve will cause it to transform and the other three instances of the
  ability will have no effect." (That ability has no "if you do".)
- Update bulletin of that set (Matt Tabak, then rules manager, 2016-04-07,
  https://archive.ormos.uk/en/articles/feature/2016/04-07-shadows-over-innistrad-update-bulletincomprehensive-rule-changes): only "Clarified
  how a permanent's activated, triggered, or delayed triggered abilities behave if the permanent has already transformed."
- 118.12: "or can't" added with Aether Revolt (2017); the sentence "regardless of what events actually occurred" is older. 608.2d's ban on
  impossible options stood in 413.2c already in 2008 (bulletin quoted below). I found no change to either in the bulletins since, up to the
  last one (Oct 19, 2026).

### The readings
- **R1**: you may choose to transform again; the instruction is ignored; "if you do" asks only whether you chose to pay. Second round
  of bonuses.
- **R2**: transforming is not possible for this ability any more, so it can't be chosen (608.2d), and "if you do" is not met. Nothing.
  (A variant - you may say yes, but nothing was done, so "if you do" fails - gives the same game.)
- **R3**: he transforms a second time. Excluded by 701.27g.

### For R1
1. **Matt Tabak on this very case**, 2025-11-19, https://bsky.app/profile/wotcmatt.bsky.social/post/3m5wzglbgmc2p (question by @ramida-ryu
   the day before: Katara doubles Aang's trigger, yes to both): "Checking on this, but my read on 701.27f would indicate yes. It doesn't stop
   you from paying the cost of transforming Aang. The result is nothing happens, but "if you do" refers to paying that cost, which you did,
   so you would get the second round of bonuses. #WotCstaff"
   Standing: Wizards staff and former rules manager, but a provisional answer ("Checking on this") with no follow-up in the thread or
   anywhere in Tabak's feed; a week later (https://bsky.app/profile/wotcmatt.bsky.social/post/3m6kmi45hrs2b): "remember I'm no longer on the
   rules team". A reader's objection with 608.2d in the same thread (2025-11-28, post 3m6o6doppms2y, not staff) got no answer.
   Tabak doesn't mention 608.2d. The silence proves nothing either way: on another question Tabak wrote "And I totally forgot to check in with the
   rules team." (2025-07-05, post 3lta5u2kp622z).
2. The last sentence of 118.12 ("regardless of what events actually occurred").
3. Ruling on **Dominus of Fealty** (2008-08-01; "you may gain control of target permanent until end of turn. If you do, untap it and it
   gains haste"): "If you already control the targeted permanent when the ability resolves, you still need to choose whether or not to apply
   the effect. If you choose to apply it, the permanent untaps and gains haste." (But a control effect does start there.)
4. Invigorate (2020-08-07) and Devoted Druid (2018-12-07) let you pay a cost whose action a replacement effect turns into nothing. Both
   rulings contrast this with an action that can't happen, where the cost can't be paid - so they help R1 only if 701.27g is seen as
   modifying the action and not as making it impossible.

### For R2
1. Rule text: 608.2d with 701.27g ("does so only if it hasn't transformed"; "ignored", the CR's word for instructions that can't be followed,
   see above with Djinn of Wishes).
2. **Already in the state asked for = the option can't be chosen**, same kind of wording. Charismatic Conqueror ("they may tap that permanent.
   If they don't, ..."), 2023-11-10: "If the permanent is tapped as the ability resolves, the opponent can't choose to tap it". The Rooms
   (25 cards), 2024-09-20: "You can't choose to unlock a door that's already unlocked with such an ability." (For both, the rules define the action
   by the other state: 701.26a "Only untapped permanents can be tapped", 709.5f "a locked half"; 701.27g does it with "does so only if".) Update bulletin of
   September 2008 (Mark Gottlieb, rules manager,
   https://archive.ormos.uk/en/articles/feature/2008/09-24-september-2008-update-bulletin-4, on Turnabout): "Rule 413.2c [now 608.2d] says that if
   a spell or ability offers you a choice as it resolves, you can't choose an option that's impossible. [...] Tapping a tapped permanent is
   impossible."
3. **Several instances of "[do something]. If you do"**: the later ones do nothing. Ajani's Last Stand ("you may sacrifice this enchantment.
   If you do, ..."), 2018-07-13: "the first ability of Ajani's Last Stand triggers that many times. However, you can sacrifice it only once,
   so you'll get only one token." Mandatory form: Standstill (2004-10-04: "Any additional triggers on the stack will do nothing when they
   resolve because you will be unable to sacrifice it additional times."), Booby Trap (2005-08-01; also 2004-10-04: "The "if you do" part is
   only done if you successfully sacrifice this card."), Flame-Kin War Scout (2006-05-01), Liliana, Heretical Healer (2015-06-22: "only the
   first ability to resolve will create a Zombie token."). In all of these the object is gone, not merely turned over.
4. Why "if you do" is printed after a mandatory action: Lat-Nam's Legacy (2008-10-01): "The effect says "if you do" because performing that
   action might have been impossible."; Thought Gorger (2010-06-15) the same.
5. Transform itself: Soul Seizer (same template), 2011-01-22: "If Soul Seizer leaves the battlefield in response to its triggered ability, you
   won't be able to transform it" - so "you may transform" can be unpayable. Ratchet, Field Medic, 2022-10-14 (also in The Brothers' War release
   notes): "it can convert only once when that happens. Once it has converted due to that triggered ability, the rest of the abilities will resolve
   and do nothing." (Supports "nothing", but that card says "When you do", which needs the action itself, so it doesn't refute R1.)
6. **Jess Dunks (Magic Rules Architect) on the same structure, later and with more authority**: Kain, Traitorous Dragoon ("that player gains
   control of Kain. If they do, you draw that many cards, ...") triggering an additional time. 2026-05-24,
   https://bsky.app/profile/wotcjess.bsky.social/post/3mmmlrgioqk2c: "If the opponent that was dealt damage already controls Kain as the ability
   resolves (which can happen a number of ways, including your scenario), you will not draw any cards, create any treasures, or lose any life.
   #WotCstaff"; 2026-05-27, https://bsky.app/profile/wotcjess.bsky.social/post/3mmsmi5oidc2q: "The "If they do" here is looking for that
   player to actually gain control of Kain from another player". Tabak in the same thread (2026-05-24, post 3mmmmtuzcac2l): "The real trick is to
   regain control of Kain in between the resolution of the two abilities." - which goes with Dunks's answer, not with Tabak's own of November.
   **Dunks's own caveat**, after a reader held 118.12 and Dominus of Fealty against it
   (https://bsky.app/profile/wotcjess.bsky.social/post/3mmsmpuwor22q): "This is a good point; an inconsistency to be considered and remedied for
   sure. [...] that distinction might not be founded in precedent." 118.12 has not been changed since.
7. Dunks, 2026-02-21, https://bsky.app/profile/wotcjess.bsky.social/post/3mfdd6vejtk24, asked about something that "a rule or effect prevents":
   "rule 608.2d's language about impossible actions [...] Impossible actions should be impossible all the time, not just while a spell or
   ability is resolving." So for Dunks an action that a rule prevents is an impossible one in the sense of 608.2d.
8. Tabak, 2026-04-06, https://bsky.app/profile/wotcmatt.bsky.social/post/3mis3nfjboc2x, on "you may untap" effects when creatures are untapped
   already: "Seems like we've held to the interpretation that an optional effect has to be completely impossible in order to not be able to be
   chosen, as long as they're not costs." Here the action is completely impossible, and by 118.12 a cost as well. ("I'll have to check" follows.)
9. Judge forum (forum 73, the official answerer Callum Milne) on "you may [X]. If you do" with X impossible: topic 49953 (2019-05-04,
   https://apps.magicjudges.org/forum/topic/49953/, Mask of Memory under Narset): "drawing two cards is impossible, so your opponent is forced to choose "Do nothing"."; the same in 39158, 36610, 42765.
   Nothing there on transform.

### Checked, decides nothing
- The Name of the Rule, TLA quiz, question 18 = exactly this case (Simon Matthee, judge blogger, 2025-11-20,
  https://blogs.magicjudges.org/nametherule/rules-quiz-tla/): "the permanent will not transform under any circumstances" in the second
  resolution, "regardless of Alex's choices"; whether the bonuses come again is left open.
- Lorwyn Eclipsed double-faced cards (2025-11-17): the later instance's mana can still be paid, it just doesn't transform; there the cost is
  the mana, not the transforming. Likewise Cranial Insertion 2022-04-18 (Smoldering Egg with Veyran).
- Old answers that no longer hold: judge forum 5485 (2013, Huntmaster transforms twice) is from before the 2016 rule.

### Verdict M1: LIKELY, not settled. R2 (no choice, no second bonuses) 75 %, R1 (second bonuses) 25 %, R3 0 %
Rule text, the nearest rulings and the Rules Architect's answer on the same structure point one way; the only staff answer on this very card
points the other, provisionally and without looking at 608.2d. An official word could still go either way, since Dunks calls the
area inconsistent. For Megatron and Soul Seizer the same figures. For the mandatory form (Soundwave, Cyclonus) R2 about 80 %: Kain,
Standstill and the first example of 118.12 are that form. Ratchet: nothing the second time under every reading (ruling).

### Test situation M1
P0 (20 life) controls Aang, Master of Elements (back face up) and Katara, the Fearless; P1 has 20 life. P1's upkeep begins, the ability
triggers twice, P0 says yes whenever asked. (P1's upkeep, so that no draw step of P0 blurs the count.)
| | P0 life | cards drawn | counters | permanent | P1 life | asked |
|---|---|---|---|---|---|---|
| R2 | 24 | 4 | 4 | Avatar Aang (front) 8/8 | 16 | once |
| R1 | 28 | 8 | 8 | Avatar Aang (front) 12/12 | 12 | twice |
| R3 (excluded) | 28 | 8 | 8 | Aang, Master of Elements 14/14 | 12 | twice |
Saying no to the first instance leaves the second free (he hasn't transformed yet): 24 / 4 / 8/8 / 16 under every reading.
Others: Soul Seizer with its trigger doubled, targets A then B: R2 the Aura stays on the first one resolved, R1 it moves to the second.
Megatron: mana once / twice. Cyclonus: one / two additional beginning phases. Soundwave: one / two tokens made (Ravage is legendary, so count
the creations). Neighbours that pin the same principle: Kain triggered twice, the player already controls Kain at the second: bonuses once
(Dunks); Charismatic Conqueror with the permanent already tapped: the token comes (ruling).

---------------------------------------------------------------------------------------------------------------------------
## M2. A single-faced permanent that is a copy of Aang, Master of Elements

### Rules
- 701.27a: "Only permanents represented by double-faced tokens and double-faced cards can transform." 712.7 says the same again ("can transform or
  convert").
- 701.27d: "If a spell or ability instructs a player to transform a permanent that isn't represented by a double-faced token or a double-faced
  card, nothing happens." First example, the very situation (copy of a *back* face): "A Clone enters the battlefield as a copy of Wildblood Pack
  (the back face of a double-faced card). [...] Because the Clone is itself not a double-faced card, it can't transform." 701.27j's example repeats
  "that permanent can't transform because it isn't represented by a double-faced card."
- 608.2d: an impossible option can't be chosen. 614.17b: a cost that includes an event that can't happen can't be chosen to be paid. 118.12: "if
  you do" asks whether the player chose to pay.
- Limits: a token *created* as a copy of Aang is a double-faced token and can transform (707.8a); a double-faced card that has become a copy of
  Aang can transform too and stays a copy (701.27d, second example, Kruin Outlaw). For those "if you do" works. The 2021-09-24 rulings of Enduring Angel
  say both halves for that card. Since September 2025 this includes modal double-faced cards: Glasspool Mimic // Glasspool Shore as a copy of Aang can
  transform (its 2020 ruling to the contrary is outdated), unless the other face is an instant or sorcery (701.27e: "nothing happens"). A token or
  single-faced card that *becomes* a copy, or enters as one (Clone), can't.

### History
"Can't transform" and "nothing happens" have stood side by side since 2011. Wizards, Aug 28, 2011
(https://magic.wizards.com/en/news/feature/double-faced-card-rules): "Even if a token or non-double-faced card is a copy of one face of a
double-faced card, it can't transform." The rule itself dates from April 2016 (701.25c then). Later edits changed which *double-faced* objects can
transform - Zendikar Rising: not the modal ones; March of the Machine: double-faced tokens too; Marvel's Spider-Man (September 2025): every
double-faced card, modal ones included - but never the single-faced case. Wizards' bulletin of Oct 19, 2026 (Eric Levine,
https://magic.wizards.com/en/news/announcements/mystery-booster-commander-edition-update-bulletin) confirms the last: "we allowed all double-faced
cards to transform, with the exception of meld cards."

### Readings and sources
- **R2: can't be chosen, nothing happens.** Besides the rules:
  - Official rulings that such a copy "can't / won't be able to" transform: Identity Thief (2016-07-13: "it won't be able to transform or meld"),
    Altered Ego (2025-01-24: "Because Altered Ego is not a double-faced card, it won't be able to transform."), Animate Graveyard (2022-10-07).
    (Outdated, don't use: Back from the Brink, 2011-09-22, on a token, overtaken by 707.8a; the 2020-2024 rulings that "A modal double-faced card
    can't be transformed", overtaken in September 2025.)
  - An official ruling that an effect tied to the transforming fails for such a copy: Enduring Angel (2021-09-24): "Applying the replacement
    effect can't cause Enduring Angel to transform if it isn't a double-faced permanent; that is, if it's a token or if a single-faced permanent
    has become a copy of it. In that situation, you will lose the game." (Its text: "Then if this creature didn't transform this way, you lose the
    game.", not "if you do".)
  - "You may [X]. If you do" with X impossible for the object: Gamekeeper (2022-12-08): "you can't choose to exile it. You won't reveal cards from
    your library."; Dead Reckoning (2010-03-01); Blossombind (2025-11-17: "that player can't choose to do so"); Shadow of Doubt and the other
    "can't search" cards. General: How Is This a Par Three?! (2022-10-07): "if you are given a choice and one of the options is impossible, you
    can't choose the impossible option."
  - Nathan Long (long-time rules answerer, not Wizards staff), 2026-01-27, https://bsky.app/profile/natedogg.bsky.social/post/3mdgh4x6s4c2x, on a
    Greenwarden token: "Since you can't exile the token when the dies trigger resolves, the "if you do" condition won't happen".
- **R1: may say yes, nothing happens, bonuses anyway** (every upkeep, for good). Only support: Tabak's argument for M1 carried over, leaning on
  "nothing happens" in 701.27d. But Tabak argued from the already-transformed rule, which doesn't say "can't"; here the rules say it three times.
- Unanswered: judge forum 32131 (2016-12-14, a clone of Liliana, Heretical Healer and "If you do") was closed without an answer.

### Verdict M2: LIKELY, R2 95 %, R1 5 %
Rule text decides it in practice (701.27a and d with its Clone example, 712.7, 608.2d); I don't call it settled only because no official source
says it of a "you may transform. If you do" card.

### Test situation M2
P0 (20 life) controls a Clone that entered as a copy of P1's Aang, Master of Elements; the original has left since. P1 (20 life) has an upkeep.
R2: no choice offered; P0 20 life, no cards, Clone still Aang, Master of Elements 6/6, P1 20. R1: P0 24, four cards, 10/10, P1 16, again each
upkeep. Control cases: a token created as a copy of Aang, and a double-faced card (say Kruin Outlaw) turned into a copy of him: may transform, full
bonuses; the latter remains a copy of Aang, Master of Elements with its other face up (so it can do it again next upkeep). Same for Glasspool Mimic.

---------------------------------------------------------------------------------------------------------------------------
## Searched, and what was refused
- Read: all rulings in the data matching transform/convert with can't/ignored/nothing, "can't choose to", "impossible", "if you do because";
  rule histories (api.academyruins.com); release notes of SOI, BRO, TLA and others; some 220 pages of Wizards' rules bulletins 2007-2024 (searched by word) on
  archive.ormos.uk and the later ones on magic.wizards.com; the complete Bluesky feeds of Tabak, Dunks, Levine and Nathan Long; judge forum 73
  (searches for each card and rule number); Cranial Insertion (its archive search ends July 2025); blogs.magicjudges.org; one player
  article on "If you do" (guildmagesforum.tw, nothing on this point); seven web searches.
- Refused: nothing. Not contacted, as told: rulesguru.org, Stack Exchange, Bluesky's searchPosts. One sitemap of blogs.magicjudges.org gave HTTP 501
  (server error); I used the blog's own page lists. The Usenet rules group was not searched (its search pages are closed to robots), and no
  account of Eliana Rabinowitz was found.
- Nothing from the repository beyond what the brief allows was read.

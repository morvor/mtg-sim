# Skeptic on investigator C's answers (C1–C7)

Read: `data/` (CR effective 2026-11-06, Oracle texts, rulings), QC.md, inv-C.md, the investigator's downloads (dl-C) as copies. Every quotation an answer rests on
was fetched again at its source (directory dl-SC): the staff posts through public.api.bsky.app (getPosts, getPostThread), the judge forum, Cranial Insertion, magic.wizards.com,
archive.ormos.uk, api.academyruins.com. My own answer to each question was written down before reading the investigator's.

**Standing of the people cited** (checked): Nathan Long was "the Wizard.Com Boards NetRep (meaning that I give official answers on complex or unclear situations)"
(his Judge of the Week interview, 2012, https://blogs.magicjudges.org/jotw/judge-of-the-week-4/). Daniel Kitachewsky was Rules NetRep until 2014-09-23, when he
announced: "Please give a warm welcome to Callum Milne" as the "new Rules NetRep", and "Nathan Long will still help out as a Wizards Boards NetRep"
(https://apps.magicjudges.org/forum/topic/12795/). Scott Marshall, 2018-01-30: "My compatriot and fellow NetRep, Callum Milne" (topic 41214). So **Callum Milne's answers in forum 73 are
official Rules-NetRep answers, not only a moderator's**: the investigator understated this (it matters for C4 and C7). The NetRep contract ended on 2019-10-01 (Scott Marshall, 2019-10-29,
topic 53134): what Nathan Long posts on Bluesky since then is expert opinion, not official. Matt Tabak wrote on 2025-11-26 that he is "no longer on the rules team".

---

## C1 (id 139): "if no spells were cast last turn" in the first upkeep of a game

**CONFIRMED: SETTLED, it does not trigger (~95%).** (My blind answer was the opposite, 70% "vacuously true": wrong, two sources say otherwise.)

- Judge forum, topic 10528, fetched: question of June 7, 2014 (Karn Liberated, Huntmaster of the Fells, first upkeep of the restarted game); Nathan Long, June 10, 2014, signed
  "Wizards.Com Boards NetRep": "Nope, it will not transform. There is no “last turn” in the restarted game, so the Huntmaster would not transform in the first upkeep of the restarted game."
  Verbatim, date, author and standing right; it is exactly this case. The condition's text is unchanged since.
- **Missed by the investigator, a second and independent answer, with the principle**: Cranial Insertion, "Gourd Evening!", Carsten Haese, Oct 31, 2011
  (https://www.cranial-insertion.com/article/356): "No, they do not. The restarted game doesn't know anything about what happened before the restart, so there is no previous turn. Since there is
  no previous turn, the game can't positively determine whether there were or weren't any spells cast, so the trigger condition is false."
- Against: only the plain reading of the negation (nothing was cast, so "no spells were cast" is true) and 107.2 ("uses 0"). No source takes it; searched: the judge forum (five searches), the 8693 staff
  posts, the rulings (26 texts about first or previous turns, none on this), the web.
- The same principle answers the mirror condition ("if a player cast two or more spells last turn": false too) and the day/night check of 502.2 (no "previous turn's active player": nothing changes).

Test (as the investigator's): Karn restarts the game with Hinterland Logger exiled; first upkeep: no trigger, stays 2/1. No spell in turn 1: upkeep of turn 2 it triggers and becomes 4/2.

---

## C2 (id 140): two "The first time you would draw a card each turn, instead ..." effects

**CONFIRMED and RAISED: both apply, one after the other: LIKELY 95% (investigator: 82%).** (My blind answer: the same, 75%.) The investigator wrote "No official statement on this pair was found";
there is a published judge answer on exactly this card, and an official ruling on the same construction. Both were missed.

- **Exactly this case**: Cranial Insertion, June 20, 2022, Carsten Haese (https://www.cranial-insertion.com/article/3795), two partner commanders and Scion of Halaster: "As you draw for the turn, both effects
  want to apply to that draw, so you choose one to apply. ... Since you're still drawing a card, the second replacement effect is still applicable, so you look at the new top two cards ..., put one into your
  graveyard and the other on top, and then you draw the card you chose to put on top." (A judges' column, not Wizards.)
- **Official ruling, same construction** ("The next time you would draw a card this turn, instead look at the top X cards ..., then draw a card"): Aladdin's Lamp, 2004-10-04: "If you use more than one Lamp
  effect, the second one will end up replacing the card being drawn with the first one."
- Official rulings where a condition that is true of the first draw only is met again by the draw inside the replacement: Phial of Galadriel, 2023-06-16: "The effect of the other Phial of Galadriel will replace the
  drawing of the first of those two cards with “draw two cards.”"; Blood Scrivener, 2013-04-15, the same. Two "next time" effects on one event: Dark Sphere, 2013-04-15: "you apply them sequentially".
- Jess Dunks (rules team), 2026-01-22, on Esix ("The first time you would create one or more tokens"): with Academy Manufactor "You can apply Academy Manufactor's replacement effect first", asked whether Esix's then applies to the
  three tokens (https://bsky.app/profile/wotcjess.bsky.social/post/3mczprg3rds2m, thread read): so an event another effect has already modified is still "the first time".
- Rules: 614.5, 614.6, 616.1f, 616.2, checked verbatim.

**For a decision**
- Situation: Scion of Halaster gives both your commander creatures "The first time you would draw a card each turn, instead look at the top two cards ... Then draw a card." You draw for the turn. Do you do it once or twice before the card is drawn?
- For twice: the quotations above. For once: "first time you would" can be read as used up by the first occasion; the nearest texts are Esix, 2021-04-16: "If you choose not to apply the replacement effect, you will not get the choice to apply it
  again until your next turn" (there tokens were really created, so it decides nothing). No source takes this reading.
- Recommendation: twice, 95%. In general: two different "first time you would X" effects both apply as long as the first one's result still contains an X (each then replaces one X: with Reed Richards, Smartest Man and Scion, the
  second to apply replaces only the first of the draws the other makes, as with Phial); if the first leaves no X, the other finds nothing. The affected player picks the order (616.1).

Test: as the investigator's (library A, B, C; two cards in the graveyard, one drawn; the other reading: one and one).

---

## C3 (id 141): Skyshroud War Beast after the chosen player left the game

**CONFIRMED: SETTLED, 0/0 (~92%).** (My blind answer: the same, 80%.)

- Checked verbatim in the rulings: Sewer Nemesis 2011-09-22 ("If the chosen player leaves the game, Sewer Nemesis's power and toughness each become 0. ..."), Entropic Specter 2004-10-04 ("It becomes 0/0 if the chosen player leaves the game."),
  Nyxathid 2009-02-01, Black Vise, The Rack, Cursed Rack, Haunting Apparition 2004-10-04. The first two are the same template ("power and toughness are each equal to the number of ... the chosen player ...").
- The dates hold: the sentence of today's 800.4i is in the CR texts of Lorwyn (2007-10-01), Conflux (2009, 600.4e), New Phyrexia (2011-05-01, 800.4f) and Innistrad (2011-09-30, 800.4f), word for word; bulletin of 2007-09-26 fetched at archive.ormos.uk,
  history fetched at api.academyruins.com. So Wizards wrote "each become 0" with that rule in force. The rule has since only been extended (Commander 2019, Marvel Super Heroes 2026), its first sentence never touched.
- Missed by the investigator, same direction: Cranial Insertion 341 (July 18, 2011, Carsten Haese), Sewer Nemesis with no player chosen: "an ability uses 0 when it needs a number that's undefined"; Saskia the Unyielding, 2016-11-08: "Once the chosen player has left the game, Saskia's triggered ability will have no effect."; Bow to My Command, 2017-06-13: "its middle ability won't have any effect
  anymore"; Stuffy Doll, Nathan Long, 2025-08-28 ("will just do nothing").
- Against, one more than the investigator had: Nathan Long as NetRep, 2015-10-29, Predatory Advantage (https://apps.magicjudges.org/forum/topic/22289/): the end step of a player who has left is still "an opponent's end step", "(using LKI)". So last known information about a player also
  serves a trigger condition, not only a resolving effect (Planet Killer, 2026-11-22, verified; expert opinion by then, not official). Neither is a static ability that sets a creature's size, where the rulings say 0.
- Nobody was found applying 800.4i to such an ability (judge forum, Cranial Insertion's archive read for "left the game", "leaves the game", "chosen player": some forty articles; staff posts). A judge with the literal 800.4i in hand could ask, but the card rulings answer.

Test: as the investigator's (three nonbasic lands; 0/0 and dies; the other reading 3/3).

---


## C4 (id 142): Cursed Mirror copying Primal Clay, and what is left when the turn ends

**First half CONFIRMED: SETTLED (~98%), Primal Clay's own "as this enters" choice is made.** Cursed Mirror ruling 2021-04-16, verbatim: "Any "As [this creature] enters the battlefield" or "[This creature] enters the battlefield with"
abilities of the copied creature will also work."; CR 707.5; Primal Clay 2021-03-19 ("This can cause you to have a 3/3 creature with flying").

**Second half CONFIRMED and slightly raised: LIKELY ~90% that the choice goes on** (investigator ~87%; my blind answer the same, 75%): from the next turn a red Cursed Mirror with its own mana ability that is a 3/3 artifact creature.

- Checked at the source: Matt Tabak, 2025-05-02, whole thread (Cursed Mirror as a copy of Deadpool, text boxes exchanged with Grizzly Bears): "I would think it would still look like a Grizzly Bears. The copy effect wore off, but the
  text-changing effect still applies." The investigator quoted only the second sentence; the first is hedged ("I would think"). 2025-04-02 posts, 613.2a and its history (sentence added with Core Set 2021), Corrupted Shapeshifter 2024-06-07 ("there will be two copy
  effects to apply to it"), Callum Milne 2015-02-10 (topic 15833): verbatim. Milne was then the Rules NetRep: under Humility the replacement ability "never applies and therefore never creates a copy effect", so normally it creates one as it applies.
- **Missed by the investigator, same direction:**
  - Cranial Insertion, May 3, 2010, Brian Paskoff (https://www.cranial-insertion.com/article/278), an effect a creature got while it was a temporary copy: "Renegade Doppelganger's copy effect wearing off doesn't make the copy effect given to it when it was a
    Shapesharer wear off. It'll be a Crusher until your next turn!"
  - Cranial Insertion, May 5, 2025, Nathan Long, Deadpool (article 4392): "The exchange effect lasts as long as that creature is in play."
  - Cranial Insertion, April 27, 2020, on layers (article 3280): "effects like Aquamorph Entity's that are generated by a replacement effect that replaces coming onto the battlefield or being turned face up": the effect comes from the replacement, not from the ability as it stands.
- Against: 604.2 (static abilities' effects "are active as long as the permanent with the ability remains on the battlefield and has the ability"), 611.3a–b; 707.2 and 208.2b treat the choice as the object's copiable values. Everyday wording "goes back to being Cursed Mirror"
  (Cranial Insertion 3552, 3830; neither about a size chosen on entering). Nobody was found naming Primal Clay with a temporary copy.

**For a decision (second half)**
- Situation: Cursed Mirror enters as a copy of Primal Clay until end of turn and you choose 3/3. The turn ends. Is it a 3/3 artifact creature named Cursed Mirror, or a plain artifact?
- For "still 3/3": Tabak, 2025-05-02, https://bsky.app/profile/wotcmatt.bsky.social/post/3lo7wtupbqs2g : "The copy effect wore off, but the text-changing effect still applies."; CR 613.2a: such abilities "generate copiable effects if they set power and toughness";
  the 2010 answer above. An exchanged text box and a chosen size are both made by a copied "as this enters" ability, with no duration printed.
- For "plain artifact": CR 604.2, quoted above: the ability is gone, so its effect is gone. No ruling applies this to an "as this enters" ability; it would also undo Clone, whose own ability is gone the moment it is a copy.
- Recommendation: still 3/3, 90%.

Test: the investigator's. (Primal Clay's flying or defender, copied, ends with the copy; only the Mirror's own choice stays. "Wall" only for the 1/6.)

---

## C5 (id 143): Vanish into Memory on Chittering Host: how many cards are discarded

**CONFIRMED: LIKELY ~90%, four (1 + 3).** (My blind answer: the same, 80%.)

- Checked verbatim: 713.8c with both examples, 607.3, 701.17d, 731.3c; Vanish into Memory 2017-03-14; the meld rulings 2022-10-14 and 2025-06-06 ("it affects both cards"); Skyclave Apparition 2020-09-25 ("equal to the sum of those cards' mana values"); Strionic
  Resonator 2018-03-16; Not Dead After All 2023-09-01; Paradoxical Outcome 2021-03-19. Histories at api.academyruins.com: 713.8c unchanged since Eldritch Moon (2016); 607.3's sum for characteristics stands there since before Core Set 2021; 701.17d was made with Core Set 2021 and
  last reworded in 2026: the rule makers keep adding up, and extended it to a case without linked abilities.
- Flickerform (topic 36124, June 13, 2017): verbatim, and Nathan Long signed "Magic Rules NetRep": official then. It gives a choice only because "An Aura can't enchant more than one object".
- Added, same direction: Tawnos, Urza's Apprentice 2018-07-13 (the sum, again), Luminous Broodmoth 2020-04-17 ("each card that was part of that merged creature is returned to the battlefield") and Cranial Insertion 4352 (Feb 3, 2025, Carsten Haese: undying on a merged creature "will return each of them to the battlefield with a +1/+1 counter on it"): every returned card counts.
- Contrary cases looked for, all with a reason of their own: Duplicant (last card exiled), Mimic Vat ("a card"), Oubliette and Gift of Immortality (one Aura). A judge asked in 2018 why Mimic Vat chooses while Prototype Portal copies each (topic 46487, unanswered); today's 607.3 answers it:
  "the" card: each; "a" card: one. Here it's "that card", "that creature".
- Cranial Insertion 4185 (Feb 12, 2024, Carsten Haese; https://www.cranial-insertion.com/article/4185) puts the same reading into words for Skyclave Apparition with two cards: ""the mana value of the exiled card" is interpreted as "the total mana value of the exiled cards.""
- No answer on this pair was found (judge forum, some thirty Cranial Insertion articles on melded and merged permanents, four on Vanish into Memory, staff posts, web). A forum thread of a site left alone, seen only in a search summary, has a player reason that each returned creature makes you
  discard its toughness: also 4.

**For a decision**
- Situation: Vanish into Memory exiles Chittering Host, a creature made of Graf Rats (2/1) and Midnight Scavengers (3/3). At your next upkeep both cards come back. "Discard cards equal to that creature's toughness": how many?
- For 4: CR 701.17d (mill): "it gets information from each milled card and will get multiple answers. If these answers are used to determine the value of a variable, the sum of the answers is used."; 607.3 the same; 713.8c: "it finds both cards".
- For one of the two, 1 or 3: neither rule names this spell; effects that can use only one card let a player pick (Mimic Vat, 2016-07-13: its controller "chooses one of those cards").
- Recommendation: 4, 90%.

Test: the investigator's (draw 5, later discard 4; with only one of the two cards returned, that one's toughness).

---

## C6 (no id): Breath of Fury when the creature can't be sacrificed

**"If you do": CONFIRMED, SETTLED ~96%: it doesn't hold** (no untap, no additional combat phase). (Blind answer: the same, 93%.)
**The Aura: CONFIRMED, LIKELY ~70% that it stays where it is**, ~26% that it moves, ~4% that it moves and "if you do" holds. (Blind answer: stays, 65%.)

- Checked verbatim: 118.12 with the Standstill example ("you're unable to pay the "sacrifice Standstill" cost. No player will draw cards."), 118.3, 101.3, 609.3, 608.2c; Breath of Fury 2005-10-01; Assault Suit 2014-11-07; Thought Gorger 2010-06-15; Reweave 2005-11-01; Lat-Nam's Legacy
  2008-10-01; Knowledge Vault 2009-10-01; Dreamshaper Shaman 2020-01-24; Timothar 2021-11-19; Egon 2021-02-05; Triumph of Saint Katherine 2024-01-12 against its release note, fetched at magic.wizards.com ("it exiles as many of the relevant cards as possible"; "They will remain exiled
  face-down"): the reversal is real. The bulletin of 2008-09-24 fetched ("where [X] is mandatory"); staff posts fetched; topics 39954 and 32131 fetched: both closed without an answer, the first is exactly this question ("Is {sacrifice it and attach Breath of Fury to a creature you control} all a single cost?").
- **Correction, how it comes up.** The investigator: "The question needs a creature that "can't be sacrificed"." Not only: move the Aura in response with Simic Guildmage ("Attach target Aura attached to a permanent to another permanent with the same controller"), Aura Finesse or Autumn-Tail, and then
  the creature that dealt the damage dies or is returned to its owner's hand. The Aura is still there on another creature you control, "it" is gone, and the sacrifice is just as impossible. The same answer applies.
- **Missed, for "stays"**: a mandatory cost that can't be paid in full isn't paid in part, one more card: Greenbelt Rampager ("pay {E}{E}. If you can't, ..."), 2017-02-09: "If you have only one {E}, you can't pay it even if you want to."; Liliana, Heretical Healer, the only other mandatory two-verb "If you do"
  ("exile ..., then return her ... transformed"), 2015-06-22: later instances "will resolve but won't do anything". An action a "can't" effect forbids can't pay a cost: Nathan Long, 2026-10-02 (https://bsky.app/profile/natedogg.bsky.social/post/3mwvyammzjc2g).
- **Missed, for "if you do holds"**: Matt Tabak, 2025-11-19, on "you may transform Aang ... If you do" when the transforming is ignored (https://bsky.app/profile/wotcmatt.bsky.social/post/3m5wzglbgmc2p): "Checking on this, but my read ... would indicate yes ... "if you do" refers to paying that cost, which you did". There
  the instruction can be followed and does nothing (701.27g); a creature that can't be sacrificed can't pay at all (Assault Suit: "You also can't sacrifice it to pay a cost"). No later word on it was found. So the first half stays settled, at 96% and not higher.
- **For "moves"**, as the investigator has it: the card's own ruling lets the first verb happen although the second then fails, which strict "all or nothing" wouldn't; it dates from before mandatory actions became costs (2008) but still stands. Added: Goblin Welder with Assault Suit, James Bennett, Feb 23, 2015
  (https://www.cranial-insertion.com/article/1539): "you do as much as is legal, returning your Wurmcoil Engine and not sacrificing your Slash Panther"; that text has no "if you do", so no cost.
- The pool was searched for every mandatory action followed by "if you do / can't" (372 texts, 128 with two verbs): besides Breath of Fury only Liliana, Heretical Healer, Scion of the Ur-Dragon (a search, 118.12b) and Roots of Wisdom ("If you can't") join two different actions. None has a ruling
  for "the first is impossible, the second isn't".

**For a decision (the Aura)**
- Situation: Grizzly Bears wears Breath of Fury and Assault Suit ("can't be sacrificed") and connects. "Sacrifice it and attach this Aura to a creature you control. If you do, ...": the sacrifice is impossible. May Breath of Fury still go to your Hill Giant?
- For "it stays": CR 118.12 "The action [do something] is a cost", 118.3 "A player can't pay a cost without having the necessary resources to pay it fully"; Triumph of Saint Katherine, 2024-01-12: "no cards will be exiled and the ability will do nothing"; Egon, 2021-02-05: "If there's only one card in your graveyard, you won't exile it."
- For "it moves": CR 609.3 "it does only as much as possible"; Breath of Fury, 2005-10-01: "If there isn't a legal creature to attach Breath of Fury to after the enchanted creature is sacrificed, ..." (half of it is done); Tabak, 2025-06-26, https://bsky.app/profile/wotcmatt.bsky.social/post/3lsjzo5tio22n : "Each verb is its own action."
- Recommendation: it stays, 70%. Keep the 2005 ruling as a test of its own (there the first action is possible). Under both readings nothing untaps and there is no second combat.

Tests: the investigator's; and the one without Assault Suit: Breath of Fury on Grizzly Bears, damage dealt, Simic Guildmage moves the Aura to Hill Giant in response, Unsummon on the Bears; with a third creature around the Aura stays on the Giant (other reading: it may go to the third).

---

## C7 (no id): "only once each turn" and an ability lost and regained in the same turn

| Part | Investigator | Here |
|---|---|---|
| (a) printed ability back (Humility leaves, face down and up, copy ends, transformed twice) | SETTLED 96% not again; triggered 93% | **CONFIRMED, raised: SETTLED ~98% not again; "triggers only once each turn" ~95%** |
| (b) copied again, granted again by a new effect or a new source object | SETTLED 95% again | **CONFIRMED: SETTLED ~97% again** |
| (c) the same static ability of the same source gives it again after a gap | Koh settled, others LIKELY 78% not again | **CONFIRMED: Koh SETTLED ~95%; others LIKELY ~78% not again** (evidence added on both sides) |
| (d) Volrath's Shapeshifter, same card on top of the graveyard again | OPEN 50/50 | **OPEN, 55% not again, 45% again**; another card with the same name on top: again, LIKELY ~88% |

(Blind answers: (a) not again 75%, (b) again 85%.) Checked verbatim at the source: topics 42824, 42839, 7236; the rulings Wolfbitten Captive 2011-01-22, Lazav 2018-10-05, Likeness Looter 2023-09-01, Volrath, the Shapestealer 2019-08-23, Quicksilver Elemental 2004-10-04, Nadu and Cursed Wombat 2024-06-07,
Dionus 2024-11-08, Tyvar 2023-05-12, Conspicuous Snoop 2020-06-23, Thranduil 2026-06-29, Akki Avalanchers, Patron of the Orochi; all staff posts with their threads; 602.5b–c, 603.2h, 113.2c, 607.5.

**(a)**
- **Missed: a second published answer to exactly this question**, Cranial Insertion, Jan 1, 2018, Callum Milne (https://www.cranial-insertion.com/article/2543), Rootwalla activated, Humility comes and goes: "No, you cannot. When Humility leaves the battlefield, your Rootwalla isn't gaining a new instance of its activated ability—instead,
  the same old instance that it already had earlier in the turn is being revealed again. And since it's the same instance of the ability, it knows it's been activated already this turn and won't allow you to activate it again."
- **Correction of standing**: Milne's forum answer of April 23, 2018 is a Rules NetRep's, so official when given, not only "forum moderator". It covers removed abilities, expiring copies, and face down and up.
- For "This ability triggers only once each turn" no source uses these words, but the reason given ("the same old instance") is the same; Tabak, asked whether "triggers only X times" goes like "activate only X times", 2025-11-26: "Same result for Koh, yeah."
- Against: nothing found (judge forum, some 150 Cranial Insertion articles, staff posts, rulings).

**(b)** Missed, same direction: Tabak, 2025-01-30, on Mimeoplasm copying A, B, A (https://bsky.app/profile/wotcmatt.bsky.social/post/3lgygpv72kk2y): "You can. It's same interaction as "activate only once each turn" abilities."; 2026-06-22 (.../post/3movfyabirk2e): "The new suite of abilities doesn't have any particular relation to the old copies.";
for a **triggered** ability, Nathan Long, 2025-02-04 (https://bsky.app/profile/natedogg.bsky.social/post/3lhewumaxjc2d): "it has a new instance of the triggered ability, in which none of the modes have been chosen yet that turn"; Kitachewsky, Rules NetRep, 2014-09-13, topic 12523; Cranial Insertion 3558 (Dermotaxi) and 4273 (Shifting Woodland).

**(c)** Missed, for "not again":
- Four official rulings say how long linked abilities had through a static ability stay linked, and they go by the objects involved (the card the abilities come from, or the permanent that has them), not by having them without a break: Manascape Refractor, 2020-04-17: "linked for as long as that card remains on the battlefield"; Robaran Mercenaries, 2022-09-09: "for as long as that creature remains on the battlefield"; Mairsil,
  2017-08-25, and Vazal, 2019-11-12: "for as long as Mairsil [Vazal] remains on the battlefield". They stand against the two the investigator quotes the other way (Snoop, Thranduil: "If it loses the abilities and then regains them, the link is lost"), which can be read of a card that left and came back, a new object.
- Koh: five more posts by Tabak (four of 2025-11-07, one of 2025-11-18). **The last is exactly an "only once each turn" ability with A, B, A** (https://bsky.app/profile/wotcmatt.bsky.social/post/3m5wbgvfgkk2z), two Vivi Ornitiers exiled with Koh: "You can activate each Vivi's ability once during your turn. But if you switch back to the original Vivi, Koh
  will have the ability that's already been activated that turn again, so it can't be activated one more time in the same turn." In the thread about an ability that "trigger[s] once a turn", 2025-11-07: "Going back to the same creature gives it the same abilities it had before." (.../post/3m52ott543c2r). On 2025-11-26 Tabak called it "the final result from the rules team".
- 2025-11-08 (.../post/3m55ckg6i6k2r): to a player who wrote that this is "in-line with how removing, then restoring Nadu's ability in the same turn doesn't reset "spent" triggers", Tabak answered: "My guess is this is derivable from existing rules and rulings". No objection, but no ruling on Nadu either.
- Missed, for "again": Jess Dunks, 2026-01-27, on (d), leaves the whole group unsettled: "worth our time to flesh out in the future, though, especially because of similar questions with Koh and cards in exile". Asked and never answered: an Aura that gives the ability, moved off and on (Well Rested, 2025-11-26); a +1/+1 counter taken off and put back with Experiment Kraj (judge forum, topic 45661, Sept. 10, 2018).

**(d)** Missed: Tabak, 2026-01-03 (.../post/3mbjxyvm65s2f): "it's the same card feeding VS the ability, just at different times, so I believe it's a different case" (that is, the same ability); Dunks, 2026-02-04 (https://bsky.app/profile/wotcjess.bsky.social/post/3me2xekzf6c2i), on another card with the same name, or the same card after it left and returned:
"fairly straightforward, as those are different objects and it should have those abilities"; judge forum, topic 56566, "Ability Instantiation", Jan. 13, 2026: a judge argues at length for the same instance (also under Humility); closed without an official answer. A request to the rules team for a ruling (June 2026) is unanswered.

**For a decision, (c)**
- Situation: Dionus, Elvish Archdruid gives your Llanowar Elves "Whenever this creature becomes tapped during your turn, untap it ... This ability triggers only once each turn." It has triggered. Unnatural Selection makes the Elves a Goblin and then an Elf again, all this turn. They are tapped: does it trigger a second time?
- For "no": Tabak on Koh, 2025-11-26, https://bsky.app/profile/wotcmatt.bsky.social/post/3m6kieomwks2b : "choosing the same creature doesn't give you new instances of abilities, even if you choose a different creature in between"; "The difference is likely the originating object"; the four rulings above.
- For "yes": Thranduil, 2026-06-29: "If it loses the abilities and then regains them, the link is lost."; Dunks, 2026-01-27, https://bsky.app/profile/wotcjess.bsky.social/post/3mdejlvlk3c2b : "rules don't cover this". And Tabak vouches for Koh only, 2025-11-26, .../post/3m6kmi45hrs2b : "I can give you the Koh ruling with 100% confidence, further extrapolation is
  dealing in areas I haven't actively thought about in a few years."
- Recommendation: no, 78%. One rule for all of it: same giver, same origin, same instance; a new object or a newly resolved effect gives a new one (Nadu 2024-06-07, Lazav 2018-10-05).

**For a decision, (d)**
- Situation: Wall of Roots is on top of your graveyard and Volrath's Shapeshifter has used its once-a-turn ability. Another card covers the Wall and is removed the same turn, so the same Wall is on top again. May the Shapeshifter use it again?
- For "no": Tabak, 2026-01-01, https://bsky.app/profile/wotcmatt.bsky.social/post/3mbfggeq37c2s : "I seem to recall that the activation restrictions stick around as long as it's the same Scrounger so you can't activate the ability again, but I'm not 100% sure", and the post of 2026-01-03.
- For "yes": Dunks, 2026-01-27, to a proposal to treat it like a copy effect: "I *think* that makes sense, though that's more "tentative directional agreement" than "ruling,"".
- Recommendation: follow (c), not again, 55%.

Tests: the investigator's. (a) could also use the published case itself: Rootwalla, Humility exiled by Cast Out, Cast Out destroyed, Humility exiled again. For (d) add another Wall of Roots on top of the first: usable again.

---

## What was refused, and what I didn't read
- Nothing was refused to me. Not used, as told: the Board Games Stack Exchange API, web.archive.org, media.ormos.uk. The sites left alone weren't opened; one of their threads shows in C5 only as a search summary gave it, and counts for nothing.
- Two web searches' summaries named issues of other programs (C5, C7). Their pages weren't opened and nothing of them is used.
- Of the repository: `data/`, and the two sections BRIEF.md names in docs/agents/worker-session.md and docs/agents/worker.md. Nothing in it was changed.
- Three Cranial Insertion pages (1149, 4276, 4277; translations into Chinese and Spanish) came without their text and weren't read. Cranial Insertion is a judges' column, not Wizards: it supports a reading, it doesn't settle one.

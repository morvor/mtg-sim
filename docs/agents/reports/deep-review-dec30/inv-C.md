# Investigator C: results

Sources read: `data/` (CR effective 2026-11-06, Oracle texts, rulings); the full public Bluesky feeds of Matt Tabak
(wotcmatt, Principal Game Experience Designer, "#WotCstaff"), Jess Dunks (wotcjess, Game Rules Architect; the account's
posts go back only to 2026-01), Eric Levine (raginglevine.com, Game Rules Manager), Nathan Long (natedogg, NetRep) and
Lyz Liddell, 8693 posts in all, paged once and searched locally; the judge forum (apps.magicjudges.org, forum 73);
release notes and CR bulletins (magic.wizards.com, archive.ormos.uk); rule histories (api.academyruins.com).
"NetRep" = Nathan Long, Scott Marshall or Daniel Kitachewsky; with Callum Milne they are the ones who answer in forum 73, which
closes each question until there is an official answer. Also read: Cranial Insertion articles (www.cranial-insertion.com)
and the unofficial update bulletins of blogs.magicjudges.org/nametherule.

---

## C1 (id 139): "if no spells were cast last turn" in the first upkeep of a game

**Verdict: SETTLED (by an official NetRep answer to exactly this question): it does NOT trigger. ~92%.**

Readings
- **A. There is no last turn, so the condition isn't true: no trigger.**
- B. Vacuously true ("no spells were cast" in a turn that didn't exist): it triggers and transforms.

For A
- Judge forum, "Werewolves and restarting the game", https://apps.magicjudges.org/forum/topic/10528/ (read directly).
  Question (June 2014): Karn Liberated restarts the game with Huntmaster of the Fells left in exile; does it flip in the first
  upkeep? Nathan Long (forum moderator, signed "Wizards.Com Boards NetRep"), June 10, 2014: "Nope, it will not transform.
  There is no “last turn” in the restarted game, so the Huntmaster would not transform in the first upkeep of the restarted game."
- CR 603.4: "When the trigger event occurs, the ability checks whether the stated condition is true. The ability triggers only if it is".
- CR 728.1 (the old game "immediately ends", the players "start a new game"); Karn ruling 2020-08-07: "No actions taken in the game
  that was restarted apply to the new game." So the old game's turns can't serve as "last turn".

For B / against A
- No rule says what "last turn" means when there was none; 107.2 ("uses 0" for a number that can't be determined) could be stretched to
  "0 spells were cast". Werewolf ruling 2016-04-08: the abilities "look at the entire previous turn, even if the Werewolf with that ability
  wasn't on the battlefield for some or all of that turn" (says nothing about a missing turn). No source states B.

Does the 2014 answer still hold? Yes: the Oracle condition, 603.4 and the restart rules (713 in 2011, 717 in 2017, now 728) read the same.
The day/night rules (502.2, 732.2) also speak of "the previous turn's active player" and give no rule for a missing turn.
Rulings on other look-back cards, the staff feeds and the web search gave nothing further.

Test: Karn (-14) with Hinterland Logger exiled with Karn. First upkeep of the new game: no trigger, it stays Hinterland Logger 2/1 (B: Timber Shredder 4/2).
Nobody casts a spell in turn 1; upkeep of turn 2: it triggers and becomes Timber Shredder 4/2.

---

## C2 (id 140): two "The first time you would draw a card each turn, instead ..." effects

**Verdict: LIKELY both apply, one after the other (~82%).** No official statement on this pair was found.

Oracle (Scion of Halaster) as quoted in the question. Rulings 2022-06-10, generic: "If you control a Background that grants an ability to commander creatures
you own, and you own more than one commander creature, each of them will have that ability." The Commander Legends: Battle for Baldur's Gate release notes
(https://magic.wizards.com/en/news/feature/commander-legends-battle-baldurs-gate-release-notes-2022-06-01, read) add only the example of Acolyte of Bahamut: with two commander
creatures "the first Dragon spell you cast each turn costs {4} less to cast", i.e. two "first ... each turn" abilities both see the same first event. No note on Scion itself.

Readings
- **A. Both apply.** The first replaces the draw; the draw in its instructions is still (a modification of) the first time you would draw this turn, and the second effect gets its one opportunity.
- B. Only one applies: having "would draw" once, the draw inside the instructions is the second time you would draw.

For A
- 614.6: "If an event is replaced, it never happens. A modified event occurs instead". 614.5: "it gets only one opportunity to affect an event or any modified events that may replace that event"
  (per effect; the example has two doublers making 2 damage 8). 616.1f: "this process is repeated (taking into account only replacement or prevention effects that would now be applicable) until there are no more left to apply".
  616.2: an effect "can become applicable to an event as the result of another replacement or prevention effect that modifies the event" (example with a draw).
- Same structure, rulings: Narset, Parter of Veils 2019-05-03: "if an opponent's first draw is replaced (by Underrealm Lich's ability, for example), that draw didn't happen and Narset won't stop the next draw".
  Chains of Mephistopheles 2004-10-04: "The effect is cumulative. If there are two of these on the battlefield, each of them will modify each draw". Teferi's Ageless Insight 2020-06-23 and Alhammarret's Archive 2015-06-22: two of them make four draws.
  Notion Thief 2018-03-16: repeat "among the remaining Notion Thief effects ... Each effect can be applied to the card draw only once this way."
  (These say "except the first one you draw", not "the first time you would draw".)

For B / caution
- "The first time you would" can be read as counting the occasions, replaced or not. Esix 2021-04-16 and Moonlit Meditation 2025-07-25: "If you choose not to apply the replacement effect, you will not get the choice to apply it
  again until [your next / the next] turn" (there the tokens were really created, so it doesn't decide). Words of Worship 2004-10-04: "you can choose which one to apply (and use up) each time you draw a card" (a "next time" shield whose modified event is no draw).

Generally: two different "first time you would X" effects: both apply if the first one's result is still an X ("copies instead of tokens": still creating tokens; "look at ..., then draw": still a draw); once a replacement leaves no X, the other has
nothing to apply to. The affected player picks the order (616.1). Jess Dunks (Game Rules Architect), 2026-01-22, on Esix/Mirrormind Crown next to Academy Manufactor/Chatterfang: no prescribed order
(https://bsky.app/profile/wotcjess.bsky.social/post/3mczprg3rds2m, .../3mczsqumgh22j).

Test: library top A, B, C (, D); two commander creatures you own on the battlefield; you draw for the turn. A: look at A, B: one to the graveyard, one back; look at the top two again: one to the graveyard, one back; draw. Two cards in the graveyard, one drawn.
B: one card in the graveyard, one drawn. The turn's second draw is a plain draw in both.

---

## C3 (id 141): Skyshroud War Beast after the chosen player left the game

**Verdict: SETTLED by the ruling on the same template, against a literal reading of 800.4i: 0/0 (~90%).**

Oracle: "As this creature enters, choose an opponent. / Skyshroud War Beast's power and toughness are each equal to the number of nonbasic lands the chosen player controls." Its one ruling (2004-10-04): "The power and toughness are continuously recalculated."

Readings
- **A. 0/0**: the static ability counts what the player controls now; a player who left controls nothing.
- B. 3/3 for good: 800.4i, last known information about the player.

For A
- Sewer Nemesis (same template: "power and toughness are each equal to the number of cards in the chosen player's graveyard"), 2011-09-22: "If the chosen player leaves the game, Sewer Nemesis's power and toughness each become 0. Unless another effect is raising its
  toughness above 0, it will be put into its owner's graveyard as a state-based action."
- Entropic Specter (same template, same set as the War Beast, cards in the chosen player's hand), 2004-10-04: "It becomes 0/0 if the chosen player leaves the game."
- Nyxathid 2009-02-01: "In a multiplayer game, if the chosen player leaves the game, Nyxathid's second ability simply won't do anything anymore." Black Vise 2004-10-04: "It becomes useless but stays on the battlefield if that player leaves the game."
  (The Rack, Cursed Rack and Haunting Apparition the same.) Relic Golem and others 2020-09-25: "once an opponent leaves the game, they won't be considered for such an effect, no matter how many cards they had in their graveyard before leaving the game".
- The dates matter: 800.4i's first sentence was made with Lorwyn, as 600.4e, in the CR effective October 1, 2007 (bulletin 2007-09-26, https://archive.ormos.uk/en/articles/feature/2007/09-26-lorwyn-comprehensive-rules-changes: "This rule was created to establish that the game can use
  last known information about a player in a multiplayer game."; history https://api.academyruins.com/cr/trace/800.4i). The Nyxathid (2009) and Sewer Nemesis (2011) rulings were published with that sentence already in force: Wizards didn't read it as reaching such static abilities.
- 604.7: "Unlike spells and other kinds of abilities, static abilities can't use an object's last known information for purposes of determining how their effects are applied." (Speaks of objects, but the policy is the same.) 800.4a: the player's objects leave with them. 208.2a: use 0 for a number that can't be determined.

For B / against A
- 800.4i taken literally: "If an effect requires information about a specific player, the effect uses the current information about that player if they are still in the game; otherwise, the effect uses the last known information about that player before they left the game." A static ability's effect is an effect.
- "How many lands they controlled" does count as such information for a *resolving* ability: Nathan Long, 2026-11-22, on Planet Killer, citing 800.4i: "we use the last known information about how many lands they controlled when the were last in the game" (https://bsky.app/profile/natedogg.bsky.social/post/3n2wdv7v2ls2c).
  Not a static ability, so no conflict with the rulings.
- No ruling names the War Beast itself.

Test: three players; War Beast's chosen opponent controls three nonbasic lands and leaves (concedes). A: the War Beast is 0/0 and goes to its owner's graveyard as a state-based action. B: it stays, 3/3. Contrast in the same test file: a triggered ability on the stack about that player's lands uses last known information.

---

## C4 (id 142): Cursed Mirror copying Primal Clay, and what is left when the turn ends

Oracle checked. Cursed Mirror {2}{R} Artifact: "{T}: Add {R}. / As this artifact enters, you may have it become a copy of any creature on the battlefield until end of turn, except it has haste."
Primal Clay {4} Artifact Creature — Shapeshifter: "As this creature enters, it becomes your choice of a 3/3 artifact creature, a 2/2 artifact creature with flying, or a 1/6 **Wall** artifact creature with defender in addition to its other types."

### First half: does Primal Clay's "as this enters" apply? SETTLED: yes.
- Cursed Mirror ruling 2021-04-16 (also in the Commander 2021 release notes): "Any "As [this creature] enters the battlefield" or "[This creature] enters the battlefield with" abilities of the copied creature will also work." CR 707.5 says the same; order: copy effect first (616.1c), then repeat with what now applies (616.1f).
- Primal Clay ruling 2021-03-19: "If an object enters the battlefield as a copy of Primal Clay, it copies the values determined by its enters-the-battlefield replacement effect, but its power and toughness are determined by the copy's own enters-the-battlefield replacement effect. This can cause you to have a 3/3 creature with flying".
  So the Mirror has the copied Clay's values (with its flying or defender), then its own choice on top.

### Second half, after the copy effect ends. **Verdict: LIKELY (~87%): what it chose goes on.** It is then Cursed Mirror (name, {2}{R}, red, its own abilities, no haste) and a 3/3 artifact creature (or 2/2 flying, or 1/6 Wall with defender).

Readings
- **A. The choice made an effect of its own, without a duration; only the copy effect ends.**
- B. The choice is part of what was copied (or lives only while the ability does); at end of turn the permanent is Cursed Mirror, a noncreature artifact.

For A
- **Matt Tabak (#WotCstaff), 2025-05-02, on Cursed Mirror itself**, copying Deadpool, Trading Card ("As Deadpool enters, you may exchange his text box and another creature's"), asked what happens when it "reverts to a regular Cursed Mirror" at end of turn: "The copy effect wore off, but the text-changing effect still applies."
  https://bsky.app/profile/wotcmatt.bsky.social/post/3lo7wtupbqs2g . Same structure: an effect made by a copied "as ... enters" ability outlives the copy effect that supplied the ability. (Tabak calls the follow-up about the *other* creature "Kind of a guess"; the asker agrees about the Mirror.)
  On its duration, 2025-04-02: "The exchange is indefinite", "it doesn't depend on either creature remaining on the battlefield" (https://bsky.app/profile/wotcmatt.bsky.social/post/3lls3na455k2z , .../3lls4btqjvk22).
- CR 613.2a (sentence added with Core Set 2021): "“As . . . enters” and “as . . . is turned face up” abilities **generate copiable effects** if they set power and toughness, even if they also define other characteristics." An effect generated by the ability, in layer 1a beside the copy effect, not a part of the copy effect.
- Corrupted Shapeshifter ruling 2024-06-07 (same template; also in the Modern Horizons 3 release notes): "there will be **two copy effects** to apply to it. One will copy the values chosen for the Corrupted Shapeshifter being copied. And you'll choose the values for the copy's own enters-the-battlefield replacement effect. The resulting permanent will have the abilities from both effects". Two effects; only the first has Cursed Mirror's "until end of turn".
- An effect made by an "as enters" replacement doesn't need the ability that made it to stay: Clone loses its own ability the moment it is a copy, and stays a copy. Callum Milne (forum moderator), 2015-02-10, on an "as ... is turned face up" ability: the replacement ability, when it applies, "create[s]" the effect (https://apps.magicjudges.org/forum/topic/15833/). Default for an effect without a stated duration: until the end of the game (611.2a, written for resolving spells and abilities).

For B / against A
- 611.3a-b: a static ability's continuous effect "isn't "locked in"" and "applies at all times that the permanent generating it is on the battlefield"; one may say the effect ends with the ability. (The Deadpool answer rejects this for "as ... enters".)
- 208.2b/707.2 say the choice "affect[s] the creature's copiable values", which could be read as making it part of the copied card's values. No source applies this to a copy effect that ends.
- No ruling or staff answer names Primal Clay, Primal Plasma, Aquamorph Entity or Corrupted Shapeshifter with a temporary copy. Judge forum, Cranial Insertion (articles 3554, 3830, 4160, 4178 on Cursed Mirror; 4178: counters it entered with as a copy stay after it "goes back to being a Cursed Mirror") and web search: nothing on it.

Test: opponent's Primal Clay is 2/2 with flying. Cast Cursed Mirror, copy it, choose 3/3: this turn a 3/3 artifact creature "Primal Clay" with flying and haste. Next turn: A: "Cursed Mirror", red 3/3 artifact creature, no flying, no haste, taps for {R}. B: noncreature artifact Cursed Mirror.
A second object that becomes a copy of it next turn: under A it copies the 3/3 (copiable effect, 613.2a, 707.2).

---

## C5 (id 143): Vanish into Memory on Chittering Host: how many cards are discarded

**Verdict: LIKELY (~90%): the sum, 1 + 3 = 4.** (Drawn before: 5, Chittering Host's power.)

Oracle as quoted. Rulings of 2017-03-14: it "cares about the creature's power just before it left the battlefield and its toughness just after it returns to the battlefield"; no discard if nothing returns or if the returned card has no toughness.
So the Host's own toughness (6) is out: the values asked for are those of the returned creatures, Graf Rats 2/1 and Midnight Scavengers 3/3.

Readings
- **A. Both cards are "that card"/"that creature"; the question for a value gets two answers, which are added: 4.** ("Discard cards equal to its toughness" done for each creature gives the same total, 1 and 3.)
- B. One of them, of the player's choice: 1 or 3.
- C. Something undefined, 0; or the melded permanent's 6. (Against the 2017 ruling.)

For A
- CR 713.8c: "If an effect can find the new object that a melded permanent becomes as it leaves the battlefield, it finds both cards. (See rule 400.7.) If that effect causes actions to be taken upon those cards, the same actions are taken upon each of them." Its example, Otherworldly Journey, is the same kind of delayed "return that card" on Chittering Host itself. Rulings of 2022-10-14 and 2025-06-06 on the later meld cards: "If an effect moves a melded permanent to a new zone and then affects "that card," it affects both cards."
- The CR's stated policy whenever one object was expected and several were found, in two places:
  - 607.3 (linked abilities): "If that ability asks for any information about the exiled card, such as a characteristic or mana value, it gets multiple answers. If these answers are used to determine the value of a variable, **the sum of the answers is used**."
  - **701.17d** (one effect, no linked abilities; made with Core Set 2021, reworded for Secrets of Strixhaven, 2026): "Some spells and abilities mill a single card and then ask for information about the milled card. If more than one card is milled due to replacement effects and the effect ... asks for information about the milled card, such as a characteristic or mana value, it gets information from each milled card and will get multiple answers. If these answers are used to determine the value of a variable, the sum of the answers is used."
  - In both, a choice of one is given only for the word "a" ("If that effect performs any actions on “a” card, the controller ... chooses"), and here it's "that card", "that creature".
- Rulings with the sum: Skyclave Apparition 2020-09-25 ("a token with power and toughness equal to the sum of those cards' mana values"; it can exile a melded permanent), Strionic Resonator 2018-03-16, Panharmonicon 2021-03-19. Counting both cards: Paradoxical Outcome 2021-03-19 ("you'll draw a card for each of its components that are cards"); Not Dead After All 2023-09-01 ("a Wicked Role token will be created attached to each of them").

For B / caution
- Neither 607.3 nor 701.17d literally covers Vanish into Memory (one spell with a delayed trigger, no mill), and 713.8c speaks only of actions, not of values.
- Effects that can work with only one of the two do let a player pick: Duplicant (713.8b, ruling 2020-08-07: the "relative timestamp", then "the one with the latest"), Mimic Vat 2016-07-13 ("chooses one of those cards": "a card exiled with"), Flickerform (Nathan Long, 2017-06-13, https://apps.magicjudges.org/forum/topic/36124/: an Aura can't enchant both, so choose, 303.4d), Gift of Immortality (Cranial Insertion 3770, "attached to either one of them"). All have a reason of their own.
- No ruling, staff post, forum topic or Cranial Insertion answer on this pair was found.

Test: Vanish into Memory on Chittering Host: draw 5. At your next upkeep Graf Rats (2/1) and Midnight Scavengers (3/3) return; you discard 4 (B: 1 or 3; C: 0 or 6), given 4+ cards in hand as it resolves. The Scavengers' own enters trigger resolves afterwards. Second case, 713.8c with one card gone: Graf Rats' card taken out of exile first: only the Scavengers return, discard 3.

---

## C6 (no id): Breath of Fury when the creature can't be sacrificed

**Verdict, "if you do": SETTLED (~96%): it doesn't hold.** Nothing untaps, no additional combat phase.
**Verdict, the Aura: LIKELY (~70%): it stays where it is** (the sacrifice and the move are one cost, all or nothing). ~27%: it moves. ~3%: it moves and "if you do" holds.

When it comes up. If the enchanted creature is gone, or another player controls it, Breath of Fury ("Enchant creature you control") goes to the graveyard as a state-based action before the trigger resolves (303.4c, 704.5m), so nothing is left to move. The question needs a creature that "can't be sacrificed": Assault Suit ("Equipped creature ... can't be sacrificed"; ruling 2014-11-07: "The equipped creature can't be sacrificed for any reason. If an effect instructs you to sacrifice it, you can't and it remains on the battlefield. You also can't sacrifice it to pay a cost ..."). Also Alexios, Garland, Royal Kidnapper, Jon Irenicus's gift, Slicer.

Readings
- **A. As much as possible:** the Aura moves to a creature you control, of your choice; "if you do" fails.
- **B. All or nothing:** "sacrifice it and attach this Aura to a creature you control" is one cost; it can't be paid in full, so nothing happens and the Aura stays.
- C. You "started to pay a mandatory cost": the Aura moves, untap, additional combat phase.

"If you do" fails (A and B, against C)
- CR 118.12, the example: Standstill's mandatory sacrifice is impossible, "you're unable to pay the "sacrifice Standstill" cost. No player will draw cards."
- The card's only ruling (2005-10-01): "If there isn't a legal creature to attach Breath of Fury to after the enchanted creature is sacrificed, you don't untap your creatures or get an additional combat phase, and Breath of Fury is put into its owner's graveyard as a state-based action." One of the two done isn't enough.
- Same template: Thought Gorger 2010-06-15 ("The effect says "if you do" because performing that action might be impossible"), Reweave 2005-11-01, Lat-Nam's Legacy 2008-10-01, Knowledge Vault 2009-10-01. Nathan Long, 2026-01-27, https://bsky.app/profile/natedogg.bsky.social/post/3mdgh4x6s4c2x
- For C there are only 118.12's closing words "started to pay a mandatory cost, regardless of what events actually occurred"; the example right below them and the card's ruling go against it.

For B (the Aura stays)
- 118.12: "The action [do something] is a cost, paid when the spell or ability resolves." 118.3: "A player can't pay a cost without having the necessary resources to pay it fully." Mandatory actions became costs with Shards of Alara (2008; September 2008 bulletin, https://archive.ormos.uk/en/articles/feature/2008/09-24-september-2008-update-bulletin-2 : "It'll now cover "[X]. If you do, [Y]" effects, where [X] is mandatory"); the card's ruling is three years older.
- **For another mandatory "[X and Y]. If you do" Wizards first published A and then B.** Triumph of Saint Katherine: "exile it and the top six cards of your library in a face-down pile. If you do, shuffle that pile ..."
  - Release notes, 2022-09-19, https://magic.wizards.com/en/news/feature/warhammer-40000-commander-release-notes-2022-09-19 : "it exiles as many of the relevant cards as possible. If you weren't able to exile all of those cards ... They will remain exiled face-down."
  - Today's ruling (the 2022 text isn't among the card's rulings any more), **2024-01-12**: "If you have fewer than six cards in your library or if Triumph of Saint Katherine isn't in your graveyard as the triggered ability resolves, **no cards will be exiled and the ability will do nothing**."
  - No public reason for the change was found (only bug trackers of other Magic programs quote the ruling; not opened).
- Egon, God of Death ("exile two cards from your graveyard. If you can't, sacrifice Egon and draw a card"; also mandatory), 2021-02-05: "If there's only one card in your graveyard, you won't exile it."
- Matt Tabak, 2026-01-29, https://bsky.app/profile/wotcmatt.bsky.social/post/3mdleq5hck227 : "Any time you see "[Do something.] If you do, [do something else]," that first action is a cost, per 118.12". 2026-04-06, .../post/3mis3nfjboc2x : partly impossible optional effects may be chosen "as long as they're not costs".
- Optional two-part costs: Dreamshaper Shaman 2020-01-24 ("The cost must be paid in full or not at all."), Timothar 2021-11-19.

For A (the Aura moves)
- **The card's own ruling is not all-or-nothing:** the creature is sacrificed although the attaching then turns out impossible. (It can be squared with B: the first action was possible and was done; here the first one is impossible from the start.)
- 101.3 "Any part of an instruction that's impossible to perform is ignored"; 609.3 "it does only as much as possible"; 608.2c, in the order written. Tabak, 2025-06-26, .../post/3lsjzo5tio22n : "Each verb is its own action." Triumph's exile is one verb with two objects, Breath of Fury has two verbs.
- Roots of Wisdom ("Mill three cards, then return a land card or Elf card ... If you can't, draw a card."): a two-verb action of this template that plainly isn't all or nothing.

No answer on the exact pair: it was asked by a judge on Nov. 26, 2017 (https://apps.magicjudges.org/forum/topic/39954/, Assault Suit) and closed unanswered; so was the sister question on Liliana, Heretical Healer (topic 32131). No staff post or Cranial Insertion article on Breath of Fury was found.

Test: Grizzly Bears with Breath of Fury and Assault Suit, attacks unblocked; you also control a tapped Hill Giant. The trigger resolves: the Bears stay on the battlefield. B: Breath of Fury still enchants the Bears, the Giant stays tapped, one combat phase. A: Breath of Fury may be put on the Giant, the rest the same. C: on the Giant, everything untaps, second combat. Keep the 2005 ruling as a test of its own: without the Suit and with no other creature the Bears are sacrificed, the Aura goes to the graveyard, no second combat.

---

## C7 (no id): "only once each turn" and an ability lost and regained in the same turn

**Verdict by part**
- **(a) A printed ability comes back (Humility leaves; face down, then up; a copy effect ends; transformed twice; Blood Moon leaves): SETTLED (~96%): it can't be activated again.** The same for "This ability triggers only once each turn" (~93%: no rule or ruling uses those words for it, the reasoning is the same).
- **(b) The permanent becomes a copy of the same card again, or a new effect grants the ability again, or a new source object does: SETTLED (~95%): a new instance, usable again.**
- **(c) The same static ability of the same source grants it again after a gap: Koh, the Face Stealer: SETTLED by staff: not again. Others (Nadu under Humility and back; an Aura moved off and on; "Elves you control have ..." when a color or type effect starts and ends): LIKELY (~78%): not again.**
- (d) Volrath's Shapeshifter (same card on top of the graveyard again): OPEN, about 50/50.

CR. No rule names the case. 602.5b: "the restriction continues to apply to that object even if its controller changes." 602.5c: "If an object acquires an activated ability with a restriction on its use from another object, that restriction applies only to that ability as acquired from that object. It doesn't apply to other, identically worded abilities." 113.2c: "each instance functions independently." An ability-removing effect is applied in layer 6 for as long as it lasts and doesn't change what's printed (613.1f), a permanent turned face up "regains its normal characteristics" (702.37e; 708.8), a transformed permanent isn't a new object (701.27c). "Do this only once each turn" is about the action its controller has taken that turn (603.2h).

For (a)
- **Callum Milne, forum moderator, in the judge forum's Rules Q&A, April 23, 2018, https://apps.magicjudges.org/forum/topic/42824/ .** Asked exactly this (Turn to Frog, Deep Freeze, Mirrorweave, Ixidron and Ixidor; "Do one-per-turn restrictions (Rootwalla) still count as having been activated ...?"): "Effects that remove abilities (or make copies) that then expire (or turn things face-down that later turn face-up again) don't break linked abilities, **nor do they reset activation restrictions**. When the effect expires (or the creature turns face-up), the creature isn't gaining a new instance of its abilities–it's just having the same old instance of the ability revealed once more." Standing: that forum closes each question "while we prepare an official answer" (sticky, topic 7420).
- Ruling, Wolfbitten Captive // Krallenhorde Killer, 2011-01-22: "If you activate one face's ability, and some effect causes the card to transform twice that turn, you won't be able to activate that face's ability again that turn."
- Matt Tabak, 2025-11-26, on Humility: "The Humility case seems most similar to the Koh case, I believe. I might be misremembering" (https://bsky.app/profile/wotcmatt.bsky.social/post/3m6klcwu7qs2b), and that "triggers only X times" goes like "activate only X times": "Same result for Koh, yeah" (.../post/3m6klaesics2b).
- Against: nothing found. Changes of control don't reset it either (Akki Avalanchers 2004-12-01, Patron of the Orochi 2005-02-01).
- While the permanent is a copy, the copied ability is another instance and may be used, even if it's worded alike.

For (b)
- Copying again: Lazav, the Multifarious 2018-10-05 and Likeness Looter 2023-09-01: "copying that card a second time will allow you to activate the new instance of that ability"; Volrath, the Shapestealer 2019-08-23: "If Volrath then becomes a copy of that same creature, you can activate that ability another time, and so on." Callum Milne, April 24, 2018, https://apps.magicjudges.org/forum/topic/42839/ : "It doesn't matter that the new ability looks the same as the old one–it's not the same as the old one." Nathan Long, 2025-02-17, on exhaust, https://bsky.app/profile/natedogg.bsky.social/post/3lidn2lmy422k
- Granted again by a resolving ability: Quicksilver Elemental 2004-10-04 ("If you make two copies of an ability that can be activated once a turn, you can activate each of them once a turn."); Cranial Insertion, June 16, 2025, https://www.cranial-insertion.com/article/4410 (Vivi Ornitier): "each new instance of the ability is an instance that hasn't been activated yet".
- New source object (also Dionus, Elvish Archdruid 2024-11-08, Tyvar the Bellicose 2023-05-12, Cursed Wombat 2024-06-07): Nadu, Winged Wisdom 2024-06-07: "If Nadu leaves the battlefield and returns to the battlefield in the same turn ... the triggered ability granted by the new one is different than the triggered ability granted by the old one", and may trigger twice again.

For (c)
- Koh ("Koh has all activated and triggered abilities of the last chosen card"). Tabak, 2025-11-26, https://bsky.app/profile/wotcmatt.bsky.social/post/3m6kieomwks2b : "I can definitively tell you that choosing the same creature doesn't give you new instances of abilities, even if you choose a different creature in between." The test Tabak offers: "The difference is likely the originating object". Tabak is no longer on the rules team and vouches for Koh only (.../post/3m6kmi45hrs2b).
- The same test in 2013: Daniel Kitachewsky, Rules NetRep, Dec. 12, 2013, https://apps.magicjudges.org/forum/topic/7236/ (Skill Borrower): another card on top, or the card hidden and revealed again (a new object), gives "a brand new ability"; "If the same card is left on top, Skill Borrower has the same ability".
- Against: Conspicuous Snoop 2020-06-23 and Thranduil, the Elvenking 2026-06-29, on linked abilities had through a static ability: "If it loses the abilities and then regains them, the link is lost." That treats regained ones as new, at least for links.
- (d): Tabak, 2026-01-01, .../post/3mbfggeq37c2s : no, "but I'm not 100% sure". Jess Dunks (rules team), 2026-01-27, https://bsky.app/profile/wotcjess.bsky.social/post/3mdejlvlk3c2b , towards yes: "more "tentative directional agreement" than "ruling," as rules don't cover this"; 2026-02-05, .../post/3me3fl3nu4c23 : "I don't think the rules cover very well whether that's the "same ability" or a new ability". The November 2026 CR hasn't added anything on it.

Tests
- (a) Wolfbitten Captive: activate, transform twice, activate again: illegal. Rootwalla: activate; Dress Down ("Creatures lose all abilities", sacrificed at the beginning of the end step) or Humility comes and goes the same turn; activate again: illegal. (Not Wall of Roots, the forum's example: with its -0/-1 counter it dies under Humility.) Rootwalla activated, turned face down by Ixidron and up by Ixidor, Reality Sculptor: illegal. Rootwalla activated, then Mirrorweave makes it another creature: the copy ends in the cleanup step, and if players get priority there (514.3a) it still can't be activated.
- (a, triggered) Tataru Taru ("This ability triggers only once each turn"): triggered this turn, Dress Down comes and goes, an opponent draws again: no second Treasure.
- (b) Lazav copies the same once-a-turn creature card twice: two activations. Quicksilver Elemental takes the same ability twice: two activations. Nadu triggered twice for a creature, then leaves and returns: up to two more.
- (c) Koh: choose A, use its once-a-turn ability, choose B, choose A: illegal. Nadu triggered twice for a creature, loses its abilities and has them back: no third trigger (other reading: two more). Type effect: Dionus ("Elves you control have "Whenever this creature becomes tapped during your turn, untap it and put a +1/+1 counter on it. This ability triggers only once each turn.""): Llanowar Elves has triggered, Unnatural Selection makes it a Goblin and then an Elf again, it's tapped: no second trigger (other reading: untaps, second counter).

---

## What was refused or left alone
- Board Games Stack Exchange's API answered HTTP 429 (limit reached); not asked again.
- One Bluesky thread root (3m52k5m7ru22z) answered HTTP 400; the staff's own replies in it were read from their feeds.
- Search results on mtgsalvation, tappedout, aetherhub, tumblr, fandom, mtgassist, draftsim, cardsrealm were not opened. A search summary said a mtgsalvation thread has the Aura of C6 not moving; not read, not counted.

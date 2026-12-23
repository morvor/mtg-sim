# Online research on brief 2's medium-confidence rows (Dec 23, 2026)

Fifty rows of `decisions-brief-2.md`, researched online before they're put to the user (docs/agents/worker.md, "Research a reading online").
The recommendations are the researchers', not decisions; the user's answers are in `docs/agents/items/user-decisions-dec23.md`.
Quotes marked (search) weren't read on their page: check them before they go into the register.

## Online research (Dec 23): rows 1, 3, 4, 7, 8, 9, 10, 11, 13, 14

How to read this. "Read directly" = the page was fetched and the quote is verbatim from it. "Search only" = the host refuses automated
reads or isn't reachable here (mtgsalvation.com, tappedout.net, mtgnexus.com, mtggoldfish.com, github.com pages), so the wording is what the
search result showed; treat it as a report of the page, not a checked quote.

Searched for every row: WebSearch (mode extended, with and without domain filters); and, where a card or term was worth a keyword search, the
judge forum's own search (Rules Q&A), Cranial Insertion's archive search and The Name of the Rule's search. Rulings were searched in the
repo's data and in the newer Dec 22 Scryfall data.

---

##### 1. `entry-types-added-after-what-the-effect-says-it-is`

**Question.** Otherworldly Escort dies and comes back saying "It's a Spirit Detective." while Master Biomancer has it enter "as a Mutant in
addition to its other types". Is it a Spirit Detective Mutant, or only a Spirit Detective?

**Engine.** Spirit Detective Mutant. **Alternative.** The Mutant part is dated by Master Biomancer (613.7a), so "It's a Spirit Detective"
overwrites it.

**Found.** Nothing decides it.
- The Name of the Rule, "Edge of Eternities" unofficial bulletin, Sept 5, 2025, Simon Matthee (judge blog, not official), read directly
  (https://blogs.magicjudges.org/nametherule/eoe-uub/), on 613.7n: "The subrule covers only the relative order of that specific permanent
  and that specific effect though; the relative order between the effect and other permanents (and maybe even other effects) is still
  unclear." So the gap is known and open.
- For the alternative, weak: MTG Salvation thread "Displaced Dinosaurs + Gods" (search only,
  https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/831045-displaced-dinosaurs-gods). A reply gives an "as it enters, it
  becomes ..." replacement effect an earlier timestamp than the entering God's own ability, because it was created first. The thread itself
  disputes the point and shows no judge.
- Related: Callum Milne (Rules NetRep), Oct 23, 2014, read directly (https://apps.magicjudges.org/forum/topic/13523/), orders Grave Betrayal's
  "is a black Zombie" by timestamp against other effects, dated from the trigger's resolution. He says nothing of replacement effects.
- Searched with nothing on point: Master Biomancer (11 judge-forum topics listed; those that looked relevant read), Metallic Mimic, Grumgully,
  Dread Slaver, Arbiter of the Ideal, Liliana, Death's Majesty, Displaced Dinosaurs.
  "Ever After + Metallic Mimic" (topic 34355, Mar 22, 2017) asks a neighbouring question and never got an answer.

**The brief's reasoning.** Sound but thin. Its best argument isn't stated: 613.7a dates an effect of a static ability that is still generating
it (611.3b), but the Mutant type stays after Master Biomancer leaves, so it isn't such an effect; it can only date from the entry. That
makes it simultaneous with the 611.2e effect, and no rule orders the two. "In addition to its other types" then favours the engine.

**Recommendation: keep. Confidence: low** (brief: keep, medium). No source; the CR has an acknowledged gap here. Decide it together with row 63.

---

##### 3. `keyword-counter-of-each-variant`

**Question.** Indominus Rex, Alpha discards a card with hexproof and Knight of Grace (hexproof from black). One hexproof counter, or a hexproof
counter and a "hexproof from black" counter?

**Engine.** One counter of each variant. **Alternatives.** One hexproof counter whatever the variant; or a counter only for plain hexproof.

**Found.**
- Official ruling on the same template, Kathril, Aspect Warper, June 23, 2020 (in the repo's data): "If cards in your graveyard have multiple
  hexproof abilities (such as hexproof, hexproof from white, and hexproof from black), a counter of each variant kind will be put onto a
  creature."
- MTGNexus thread on Indominus Rex itself (search only, https://www.mtgnexus.com/viewtopic.php?t=223343, about 2023, a forum answer): a
  discarded Knight of Malice gives Rex "Hexproof from White", not hexproof, citing 122.1b.
- A Tapped Out thread argues about Kathril and "hexproof from" (search only, https://tappedout.net/mtg-questions/is-hexproof-from-black-still-hexproof/);
  the official ruling settles that card.
- Cranial Insertion (archive searches for Kathril and Indominus): nothing on variants. Judge forum (Kathril): no hits.

**The brief's reasoning.** Checked, correct. 122.1b names "any variants of those keywords" as counters, and 702.11e makes the variant card count.

**Recommendation: keep. Confidence: high** (brief: keep, medium). An official ruling answers the identical wording and a forum answer applies it
to this card.

---

##### 4. `deathtouch-lethal-for-excess-by-damage-dealt`

**Question.** A deathtouch creature and another creature deal combat damage to the same creature, with Aegar, the Freezing Flame watching for
excess damage. If the deathtouch damage is reduced to 0 (Lashknife Barrier) or redirected away (Lancers en-Kor), is 1 still "lethal" for the
creature it was assigned to? And is redirected deathtouch damage lethal for the creature it lands on?

**Engine.** Goes by damage actually dealt: no, and yes. **Alternative.** Goes by 702.2c's word "assigned": yes, and no.

**Found.** Nobody discusses reduced or redirected damage. What bears on it:
- Official rulings say "dealt": Aegar (2021-02-05), Rith, Liberated Primeval (2022-09-09) and Windswift Slice (2023-06-16): "Even 1 damage
  dealt to a creature from a source with deathtouch is considered lethal damage, so any amount greater than that will cause excess damage to
  be dealt ..." The brief quotes only Aegar's. Read literally this answers the second half: damage redirected onto a creature is dealt to it.
- The Name of the Rule, Avatar: The Last Airbender unofficial bulletin, Dec 17, 2025, Simon Matthee (judge blog, not official), read directly
  (https://blogs.magicjudges.org/nametherule/tla-uub/), on the change that made 702.2c what it is now: "Instead of applying to legality
  checks of combat damage assignments, the rule now applies to checks for excess damage being dealt." and "If a creature with deathtouch
  deals combat damage to a creature, anything above 1 damage counts as excess, as well as all damage dealt by other sources at the same
  time." He too reads it by damage dealt.
- Cranial Insertion 3478 (read directly) answers the plain Aegar and deathtouch case: "Excess damage accounts for deathtouch damage."

**The brief's reasoning.** Right, and it can be put more strongly: "assigned" is a leftover of the rule's older job (checking assignments), and
702.2c says the assigned *damage* is considered lethal damage, so damage that is never dealt has nothing to contribute to 120.10's comparison of
damage dealt.
Side finding, outside the row: 702.2c speaks only of *combat* damage, and Matthee concludes "This only applies to combat damage from a creature
with deathtouch, though. Noncombat damage from any source with deathtouch is treated by those abilities exactly as before." The three rulings
above make no such limit. That is a CR/ruling tension for noncombat deathtouch damage with Aegar, worth its own check in the engine.

**Recommendation: keep. Confidence: medium** (high for redirected damage landing on a creature, which the rulings' wording covers). Same as the brief.

---

##### 7. `camouflage-piles-judged-creature-by-creature`

**Question.** Camouflage puts one lone creature in the pile of an attacker with menace. Does it block?

**Engine.** Yes: each creature is judged alone and menace is ignored. **Alternative.** No: a pile that is too small for menace blocks nothing.

**Found.** No official answer, but the question has been asked twice and both threads lean against the engine:
- Tapped Out, "Gorm the Great + Raving Dead + Camouflage", 2019 (search only,
  https://tappedout.net/mtg-questions/gorm-the-great-raving-dead-camouflage/). The accepted answer (Kogarashi), as the search shows it: Camouflage
  replaces the choosing of blockers (509.1a) but not the checks of 509.1b and c; "Flying, Intimidate, Shadow, etc. all restrict whether a
  creature can block its randomly assigned attacker because they're evasion abilities. So is Menace."; a one-creature pile isn't a legal block, so
  the attacker is unblocked. Other posters argue the engine's view (no declaration, so no menace check).
- MTG Salvation, "Camouflage", May 19, 2008 (search only,
  https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/261979-camouflage): an attacking Suntail Hawk with
  Imposing Visage (today's menace) against a one-creature pile. Repliers conclude it gets through: the pile's creature "isn't two creatures" and
  so doesn't block. Whether piles are judged singly or as a group is raised there and not settled by a judge.
- MTG Salvation, "Ye olde Camouflage and Raging River" (search only, .../magic-rulings/761915-ye-olde-camouflage-and-raging-river): other blocking
  restrictions do apply; a creature paired with an attacker it can't block doesn't block.
- Judge forum and The Name of the Rule: no hits for Camouflage. Cranial Insertion archive: none.

**The brief's reasoning.** This is its weakest row. It says menace is only checked against a declaration, "which Camouflage replaces". But flying is
checked in exactly the same place: 509.1b's "restriction may be created by an evasion ability", and 702.111a calls menace an evasion ability just
as 702.9a does flying. The engine applies flying to the piles and skips menace, and no rule draws that line. 702.111b also needs no
declaration: "A creature with menace can't be blocked except by two or more creatures." A lone creature can't block it, so it isn't a creature "that
can block" it. Row 6's menace part already leans the same way.
Still open after a switch: a pile with too many creatures for "can't be blocked by more than one creature". No source; let the defending player
choose which block.

**Recommendation: switch (a pile too small for menace doesn't block). Confidence: medium.** Differs from the brief (keep, low).

---

##### 8. `exiled-cards-copied-only-while-in-exile`

**Question.** Baron Helmut Zemo's boast exiles black cards as its cost: "Copy those exiled cards." One of them leaves exile before the ability
resolves. Is it still copied?

**Engine.** No. **Alternative.** Yes, from its last known information (608.2h).

**Found.** Sources on both sides; none about Zemo and this case.
- Zemo now has official rulings: Marvel Super Heroes release notes, read directly
  (https://magic.wizards.com/en/news/feature/marvel-super-heroes-release-notes). None covers a card that left exile. The nearest: "If you activate Baron
  Helmut Zemo's boast ability again, you copy only the cards exiled to activate the ability that time." (The brief says Zemo has none: true of Scryfall's rulings data, also the Dec 22 one, but the release notes and Gatherer have them.)
- For the engine, official: Isochron Scepter (2020-08-07, quoted in the brief) and one the brief lacks, Spellweaver Helix (2004-10-04): "If the
  imprinted card leaves the exile zone while the ability to make a copy is on the stack, then no copy will be made."
- For the engine, by analogy: Callum Milne (Rules NetRep), June 27, 2019, read directly (https://apps.magicjudges.org/forum/topic/50974/), on
  effects that refer to cards in exile: "If no cards actually ended up in the exile zone, there's no object(s) for them to reference and
  therefore they don't do anything."
- Against: Daniel Kitachewsky, L3, Rules NetRep, Apr 16, 2013, read directly (https://apps.magicjudges.org/forum/topic/3814/), on cipher: "Since we
  know exactly what card we are talking about ..., we don't need the creature to be on the battlefield (or the card to be in exile) at
  resolution of 2 in order to be able to carry out its effects. If the card is no longer in exile, we use its last known information to determine
  what it was."

**The brief's reasoning.** Its conclusion holds, but it should add 707.12: "the copy is created in the same zone the object is in". The Kitachewsky
answer is the real argument for the other side, stronger than Kefnet's ruling. It is about one card (cipher), older than the 2020 Scepter
ruling, and hard to square with it, so the official rulings weigh more.
Side finding: the engine's cipher also makes no copy once the card has left exile (from reading its code), which is against that NetRep answer. 702.99c
("remains encoded ... as long as the card with cipher remains exiled") can be read the engine's way. Worth a register note.

**Recommendation: keep. Confidence: medium.** Same as the brief. Two official rulings on the same shape outweigh one older NetRep answer about cipher.

---

##### 9. `kept-for-counters-none-able-all-sacrificed`

**Question.** Promise of Loyalty: "Each player puts a vow counter on a creature they control and sacrifices the rest." With Solemnity out, nobody can
put a vow counter on anything. Does each player keep one creature, or sacrifice them all?

**Engine.** Sacrifices them all. **Alternative.** Each player still chooses a creature and keeps it without a counter.

**Found.** Nothing on Solemnity or Melira's Keepers. One neighbouring forum answer:
- MTG Salvation, "Vow of Vorinclex", 2021 (search only, https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/823698-vow-of-vorinclex):
  under an opponent's Vorinclex, Monstrous Raider (half of one counter, rounded down, is none) the chosen creature is still exempt from the
  sacrifice, though it gets no counter. That is a replacement effect on a creature that *can* have the counter; Agitator Ant's ruling draws the
  same line ("If it can have counters put on it but replacement effects cause it not to receive ..."). It doesn't decide the "can't have" case.
- Judge forum: no hits for Agitator Ant; its Solemnity topic (36335, June 21, 2017) was only postponed. Cranial Insertion: nothing.

**The brief's reasoning.** Checked against 608.2d; it holds. The best counter-argument, which the brief lacks, is 701.47c on amass: "the Army
you amassed" is "the creature you chose, whether or not it received counters". But amass has a separate instruction "Choose an Army creature you
control"; Promise of Loyalty has none, so the only choice is where the counter goes.
Worth checking in the engine: with Vorinclex, the chosen creature must be kept.

**Recommendation: keep. Confidence: medium.** Same as the brief. No source decides it.

---

##### 10. `copy-effect-doesnt-see-an-original-out-of-range`

**Question.** Limited range of influence. Mystic Reflection chose a creature in range; before the next creature enters, a player out of range takes control
of it. Do the entering creatures still copy it?

**Engine.** No. **Alternatives.** Copy it anyway, or copy it as it last was in range.

**Found.** No judge or official answer. A bug report of another hobby engine discusses exactly this card
(https://github.com/parun-mtg/parun/issues/10159, search only) and reads 801.11 as stopping the copy; it is one developer's reading and has no
standing. Judge forum "range of influence" / "limited range": 4 topics, none on copying (Milne there says questions about Emperor games
belong elsewhere: https://apps.magicjudges.org/forum/topic/12976/). No Mystic Reflection hits there.

**The brief's reasoning.** Checked, correct: 801.11 is unqualified ("It doesn't see objects or events outside its controller's range of influence").
It should also cite 801.13a, on replacement effects reaching out of range: "that portion of the event does nothing" (its example: Captain's Maneuver
redirecting to a player out of the spell's range).

**Recommendation: keep. Confidence: medium.** Same as the brief. Rests on the CR alone.

---

##### 11. `processes-of-several-players-one-after-another`

**Question.** Divergent Transformations exiles one creature each of two players. Do both reveal and put their new creature onto the battlefield at the same
time, or one player after the other?

**Engine.** One player after the other, in turn order, for this card, Chaos Mutation and Chaotic Transformation. **Alternatives.** Step by step all at
once (608.2e/f) for all three; or only for the two cards without a ruling.

**Found.** Official, and it is the exact case:
- Commander 2016 release notes, Oct 28, 2016 (https://magic.wizards.com/en/news/feature/commander-2016-edition-release-notes-2016-10-28), repeated
  word for word in the Commander Masters release notes, 2023 (https://magic.wizards.com/en/news/feature/commander-masters-release-notes), both read
  directly: "If two players' creatures are exiled this way, start with the player whose turn it is. If that player controlled a creature exiled
  this way, that player follows the process on Divergent Transformations to replace it. If not, proceed to the next player in turn order." and "The
  two creatures that are put onto the battlefield are put onto the battlefield sequentially."
- For Chaos Mutation and Chaotic Transformation: nothing (judge forum, Cranial Insertion and WebSearch). No judge explains the ruling against 608.2e.
- Contrast: the similar cards that are done together say so in their text: Winds of Abandon and Indomitable Creativity ("Those players put those/the
  exiled cards onto the battlefield").

**The brief's reasoning.** Sound. It could add that contrast: when Wizards wants the entries together, the card has a separate sentence for it, and
these three cards don't. That supports treating Chaos Mutation and Chaotic Transformation like Divergent Transformations.

**Recommendation: keep. Confidence: high for Divergent Transformations (official), medium for the other two.** Same recommendation as the brief
(keep, medium). The tension with 608.2e stays on record.

---

##### 13. `departed-players-next-turn`

**Question.** A player used Chronatog ("You skip your next turn"), has an "until your next turn" effect running, and leaves the game. Does the effect
end when the skipped turn comes round, or a round later?

**Engine.** A round later: the skipped turn wouldn't have begun. **Alternative.** At the first turn that comes round, skipped or not.

**Found.** One report, against the engine, of low standing:
- MTGGoldfish deck page "Postmortem Spite Grouphug", about 2020 (search only, https://www.mtggoldfish.com/deck/3184363): on exactly this case (a turn-skipping
  effect, then losing), the author reports: "Current ruling is that whether or not you would have skipped your next turn, the effect ends." The
  author disagrees and means to ask more judges. Who ruled isn't shown.
- The general rule, no skip involved: Nathan Long, Rules NetRep, Nov 10, 2018, read directly (https://apps.magicjudges.org/forum/topic/46833/): "The
  creature only remains goaded until when your next turn would have begun." Cranial Insertion 2767 (read directly): "So, when the player to your
  right passes the turn to the player to your left, the detained creature will be no longer detained."; 2400: "just until the start of the turn that
  would have come directly after yours". Both picture the seat coming round, which fits the alternative slightly, but neither has a skip in mind.
- For the engine, slightly: Callum Milne (Rules NetRep), Feb 22, 2017, read directly (https://apps.magicjudges.org/forum/topic/33633/): "any effects
  previously set up by the resolution of that player's spells and abilities remain in force" after they leave. So the skip is still there to be used.
- Judge forum: no hits for Chronatog or Stranglehold; "skip your next turn" and Lethal Vapors gave nothing on it.

**The brief's reasoning.** Weaker than it sounds. "Would have begun" is also the CR's wording for an event about to be replaced: a skip replaces a turn
that "would begin" (Gerrard's Hourglass Pendant: "If a player would begin an extra turn, that player skips that turn instead"). In that
sense the skipped turn is one that "would have begun". What still favours the engine is 614.10a: anything scheduled for the "next" occurrence "waits for
the first occurrence that isn't skipped", which is how the same effect works for a player who stayed.

**Recommendation: keep. Confidence: low** (brief: keep, medium). The only answer found goes the other way, but it is second-hand and unnamed; the CR
argument is slightly better for the engine.

---

##### 14. `entry-effects-of-a-leaving-source`

**Question.** Rescuer Sphinx enters while you control Master Biomancer and Metallic Mimic naming Mutant. You apply the Sphinx's own effect first and return
the Mimic, then Biomancer's, which makes the Sphinx a Mutant. Does the Mimic's counter still apply? More generally: while an entry is being
worked out, is a permanent that one effect returns or sacrifices already gone for the next effects?

**Engine.** Already gone. It only remembers effects that applied just before their source left, so here the Mimic gives nothing. **Alternatives.** (A) Remember
only the effects determined as the event was proposed. (B) Work the whole entry out with every permanent still there; the returns and sacrifices
happen only as the permanent enters.

**Found.** Official-level answers for (B), and they contradict the engine's premise:
- Callum Milne, Rules NetRep, Jan 6, 2017, read directly (https://apps.magicjudges.org/forum/topic/31843/). Erebos, God of the Dead gains devour on
  Jund; the player applies devour first and sacrifices all three Agents of the Fates; does Imposing Sovereign still make Erebos enter tapped, though the
  devotion that makes it a creature is gone? Yes: "to "apply" a replacement effect is not to perform the actions it describes, but instead to
  modify the set of instructions you're about to carry out."
- "Enter the Arena", Judge Articles, Dec 31, 2013, Daniel Kitachewsky (then L3 and Rules NetRep) and James Do Hung Lee, read directly
  (https://blogs.magicjudges.org/articles/2013/12/31/enter-the-arena/), the article Milne endorses: "Even if Apple chooses to apply Devour first, at this
  point we only choose what's going to happen, so the three Agents are still on the battlefield. Then Imposing Sovereign's replacement effect is
  applied, making Erebos enter the battlefield tapped. Finally, the two Agents hit the graveyard ..." And with Show and Tell, devouring your own Imposing
  Sovereign: "As first you're making the choice and basically working out how everything is going to unfold, and only then carrying out the actions, the
  Imposing Sovereign is still there when your opponent determines what replacement effects affect their creature."
- Still the reading under today's rules: The Name of the Rule, Spider-Man unofficial bulletin, Nov 12, 2025, Simon Matthee (judge blog, not
  official), read directly (https://blogs.magicjudges.org/nametherule/spm-uub/), on 614.12b and two Temple Gardens: "since that life payment does not
  occur until the Temple Gardens actually enter the battlefield, the player could choose to also pay 2 life while applying the other Temple
  Garden's replacement effect."
- Cranial Insertion 2165 (read directly): "The event in question is that Lumberknot enters the battlefield while the chosen creatures die at the same time."

**Does it hold under the current CR?** Yes. 614.12 changed in 2017, but only about which continuous effects count. 616.1f is as it was. 614.12b and
the Thunder-Thrash Elder example of 614.13a (one creature can't be sacrificed to both devours) are only needed if the payments and sacrifices
haven't happened yet while the effects are being applied. Rhythm of the Wild's ruling says the source leaves "at the same time that a nontoken
creature enters", and Rescuer Sphinx's rulings fit too.

**The brief's reasoning.** It dismisses (B) as "more than the ruling says". That is the wrong turn: (B) is the official explanation of why the ruling is
true. The register's objection from 611.3b (an effect lasts only while its source is on the battlefield) falls away, because the source is still on the battlefield.
What would change: the Mimic example above (the Sphinx gets the Mimic's counter in either order), and the Erebos case. From reading the engine's
code (not run), it checks again what the permanent would be after the sacrifices, so Erebos would enter untapped if devour is applied first, against
both answers. The engine's two tested cases (Clone as Rescuer Sphinx returning Grumgully; Biomancer first, then the Sphinx) come out the same under (B).
It also backs the Nov 20 decision (row 61, low confidence, "Revisit later") that effects apply whatever happens to their source.
Not covered by these answers: effects that count something an earlier effect removed (Thief of Blood taking the counters off a Master Biomancer). (B)
taken strictly would count them as still there; check Thief of Blood's ruling before changing that part.

**Recommendation: switch to (B). Confidence: high.** Differs from the brief (keep, medium).

---

### Summary

| Row | Recommendation | Confidence | Online source decides it? | Differs from the brief? |
|---|---|---|---|---|
| 1 | keep | low | no (a judge blog calls the gap unclear) | same, lower confidence |
| 3 | keep | high | yes, official ruling on the same wording (Kathril) | same, higher confidence |
| 4 | keep | medium | partly (rulings say "dealt") | same |
| 7 | switch: a lone creature doesn't block a menace attacker | medium | no, but two forum threads agree | **yes** |
| 8 | keep | medium | no (official analogies for, one NetRep answer on cipher against) | same |
| 9 | keep | medium | no | same |
| 10 | keep | medium | no | same |
| 11 | keep | high / medium for the two other cards | yes, for Divergent Transformations | same |
| 13 | keep | low | no (one second-hand report against) | same, lower confidence |
| 14 | switch: permanents leave only as the entry happens | high | yes, NetRep answer and judge article | **yes** |

## Online research, rows 15, 18, 19, 21, 23, 24, 25, 26, 27, 30 (Dec 23)

"Read" = I read the page itself (or the PDF, or the repo's data). "Search only" = the host refuses this environment or
automated reads, so the words are as the web search showed them, not checked on the page.

Searched for every row: web search (several phrasings, the card and its relatives, with and without a site filter); the judge forum's own search
(apps.magicjudges.org, forum 73, Rules Q&A); The Name of the Rule (54 posts downloaded and searched for the cards and rules); data/rulings.jsonl.gz.
CR = data/comprehensive-rules.txt (Nov 6, 2026).

| Row | Recommendation | Confidence | Differs from the brief? | Online source decides it? |
|---|---|---|---|---|
| 15 | **Switch** | medium | **Yes** (brief: keep) | No, but the closest official answers point to switching |
| 18 | Keep one trigger; lean switch on Scars' "if it's a creature" | medium; low | Partly | No |
| 19 | **Switch to an exact per-source count** (the current one gives wrong answers) | high on the rule | **Yes** (brief: keep) | No (rules text does) |
| 21 | Keep | medium | No | No |
| 23 | Keep | high | Same, more confident | Nearly: Wizards' bulletin on rule 601.5 |
| 24 | Keep | high | Same, more confident | No, but the history of the rule supports it |
| 25 | Keep | medium (firmer) | No | Nearly: Wizards' bulletin on rule 107.3e |
| 26 | Keep, and fix one bug | high; high | Adds a bug | Yes for who chooses; the policy itself is ours |
| 27 | Keep | medium (firmer) | No | No; no printed card raises it |
| 30 | Keep | medium (firmer) | No | Nearly: Wizards' Arena article, same kind of text |

---

### 15. `face-down-entry-checked-as-the-face-down-card`

**Question.** You control Yedora; your opponent controls Grafdigger's Cage ("Creature cards in graveyards and libraries can't enter the
battlefield"). Your Grizzly Bears dies. Can Yedora return it face down as a Forest land?

**Engine.** Yes: it checks the face-down Forest land card. **Alternative.** No: the card in the graveyard is a creature card, so the Cage stops it.

**Found.**
- The exact question, one forum answer, for the alternative (search only; date and author not shown): "Weathered Runestone determines whether the
  card can go to the battlefield based on what the card looks like in the graveyard. Same with Grafdigger's Cage."
  https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/830985-question-about-yedora-grave-gardener-and-graveyard
- Same card, a creature card that enters as a noncreature (read). Nathan Long, NetRep, May 8, 2014: "Atheros is a creature card in your library, so you
  won't be able to put it on the battlefield with the Chord or the Birthing Pod, even if Atheros wouldn't be a creature on the battlefield."
  https://apps.magicjudges.org/forum/topic/9933/
- The same phrase, "creature card", on another card (read). Gatherer ruling on Anafenza, the Foremost, quoted by Callum Milne, NetRep, Sept 14, 2015: "Anafenza's
  last ability cares only what the card would be in the zone it's moving from". https://apps.magicjudges.org/forum/topic/21164/
- Manifest (read). Callum Milne, Aug 23, 2017: "If you attempt to manifest the top card of your library while Grafdigger's Cage is on the battlefield,
  nothing happens. At all." https://apps.magicjudges.org/forum/topic/36864/ (confirmed in /37780/; same answer May 13, 2015 in /18168/). None of these explains why.
- "Does 614.17d apply to Grafdigger's Cage? Or not because it says 'creature card'?" Asked Oct 29, 2017, closed with no answer (read):
  https://apps.magicjudges.org/forum/topic/39334/
- Secondhand (search only): a forum post says Matt Tabak wrote that a manifested instant that had become a copy of Ashcloud Phoenix doesn't come back when it dies,
  "because it is an instant card (not a creature card) and can't enter the battlefield, even face down". This looks at the face-up card.
  https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/584454-grafdiggers-cage-vs-manifest

**The brief's reasoning.** Weak in one place, incomplete in another.
- It argues from manifest, but manifest has its own words: "It becomes a 2/2 face-down creature **card** ... Put that card onto the battlefield" (701.40a). The card
  is changed first. Yedora's text has no such step. 708.2 gives face-down characteristics to "face-down spells and face-down permanents", and 110.5d says
  "Only permanents have status", so nothing says the card in the graveyard stops being a creature card. Manifest stays stopped under either reading.
- It doesn't mention **614.17d**, the best argument for the engine: for "can't" effects on entering, "check the characteristics of the permanent as it would exist on the
  battlefield". But the Cage's own 2019 ruling, made after that rule, doesn't follow it (Sculpting Steel copying a creature may enter, Phyrexian Metamorph copying a
  noncreature may not). That rule fits "Lands can't enter" (Worms of the Earth), not "creature cards in graveyards".
- Also for the engine: 701.40f speaks of an effect that "prohibits the face-down object from entering"; Magar of the Magic Strings puts an instant card onto
  the battlefield face down, which 400.4a would forbid if it looked at the face-up card (though Magar's own text could be overriding that rule).

**Recommendation: switch. Confidence: medium.** The Cage's ruling says to look at the card "as it exists in your graveyard", where it is a creature card; the only answer
found to the exact question and the independent reference agree. Applies to the "... cards in graveyards" cards (Cage, Kunoros, Weathered Runestone); Soulless Jailer stops
Yedora either way; keep the would-be permanent for Worms of the Earth and manifest as it is. **Differs from the brief (keep).**

---

### 18. `delayed-counters-for-damage-prevented-this-way`

**Question.** Sacred Boon shields a creature from the next 3 damage. It is dealt 1 damage in combat and later 2 more. At the end step, is there one trigger that puts three +0/+1
counters, or two triggers (one counter, then two)? For Scars of the Veteran: when is "if it's a creature" checked?

**Engine.** One trigger, all counters at once; "if it's a creature" checked at the end step. **Alternatives.** One trigger per prevention, or per 1 damage; or the creature check as
the spell resolves.

**Found.** Nothing on either card: neither has a ruling, and the judge forum has no thread on them. Nearest relative (read): Test of Faith, the same shield without the delay, puts counters
each time it prevents damage: "the two damage the Redcap would deal to my Cub is prevented, and my Cub gets two +1/+1 counters put on it ... the one damage will be prevented and
the Cub will get another +1/+1 counter." Nathan Long, Rules Tips, July 2013,
https://blogs.magicjudges.org/rulestips/2013/07/test-of-faith-and-multiple-damage-sources/. It shows how the shield is used up, not how a delayed ability counts.

**The brief's reasoning.** Sound on one trigger: "At the beginning of the next end step" is an instruction of the spell, so the ability is created as the spell resolves (603.7a), once, and triggers
once (603.7b). 615.7 only says a shield counts damage, so it is the lesser argument.
The creature check is less sound. "If it's a creature, put ... at the beginning of the next end step" puts the condition before the delayed part, and instructions are followed in order
(608.2c), so the plainer reading checks it as the spell resolves; 603.7c then says the delayed ability "still affects it even if the object changes characteristics". It matters only for
something that is a creature at one of those times and not the other (an animated land).

**Recommendation: keep one trigger, medium. For Scars' condition, lean switch to checking as the spell resolves, low.** The brief keeps both.

---

### 19. `single-source-lethal-damage-from-this-turns-damage`

**Question.** Ogre Enforcer (4/4) dies to damage only if "lethal damage dealt by a single source is marked on it". How is each source's share counted?

**Engine.** The damage each source dealt it this turn, capped by the total still marked. **Alternatives.** Only damage dealt while it had the ability; or an exact record of marked damage per source.

**Found.** No official answer beyond the 2004 ruling. A community answer says one source's damage adds up over the turn (search only, http://www.rarityguide.com/forums/magic-rules-questions/13691987-damage-marked-single-source-what-marked-means-magic-gathering-term-ogre-enforcer.html):
"if that same Tim manages to deal 3 more damage that turn, the Ogre will die". That matches the engine. The one judge-forum thread that names the card (https://apps.magicjudges.org/forum/topic/17344/, read) is
about Impact Resonance and doesn't settle it.

**The brief's reasoning.** "Exact in every case but a regeneration ... or damage kept past a cleanup step" is **wrong**: wither and infect damage is a third case.
Such damage "isn't marked on that creature" (702.80a, 120.3d), but the engine counts it (`survives_lethal_damage` in game_rules.rs adds up every damage event; `perform_damage` in actions.rs
emits one for wither and infect too). Example: a wither source deals the Ogre 2 (now 2/2, nothing marked), then two other sources deal 1 each. Two damage is marked, no source has more than 1
marked, so it should live; by the code, the engine credits the wither source with 2 and destroys it. (Read from the code; I ran nothing.)
Regeneration: a source deals 3, the Ogre regenerates, that source deals 1 and another deals 3. No source has 4 marked, but the engine counts 4 for the first.

**Recommendation: switch to the exact count. Confidence: high on what the text says; it rarely matters.** The card asks what is *marked*; the engine's method is a shortcut that gives wrong
answers, not a reading of an unclear rule. Smallest fix: leave out wither and infect damage, and damage from before the last time marked damage was removed; a per-source record also covers damage kept past
cleanup. Keep counting damage dealt before it had the ability. **Differs from the brief (keep).**

---

### 21. `create-verbs-of-one-sentence-separate-instructions`

**Question.** You control Peregrin Took (each creation of tokens also makes a Food). Frost Fair Lure Fish enters: "create two 1/1 blue Fish creature tokens and create two tapped Treasure tokens." One Food or two?

**Engine.** Two (one untapped, one tapped). **Alternative.** One.

**Found.** Nothing on Lure Fish or on two "create"s in one sentence (also searched Chatterfang, Academy Manufactor, Xorn, Anointed Procession, Doubling Season, Blaze Commando, Field-Tested Frying Pan). Nearest:
- Peregrin Took and Chatterfang "can only apply to the token-creation event once". Cranial Insertion, July 3, 2023 (read), https://www.cranial-insertion.com/article/4042. It doesn't say how many events two "create"s are.
- Wizards on another card (read): Sylvan Library's two put-backs count twice, while Brainstorm's single put-back counts once. Alex Werner, MTG Arena, Apr 6, 2026,
  https://magic.wizards.com/en/news/mtg-arena/dev-diary-sylvan-library. Separate actions of one effect, separate events; weak support.

**The brief's reasoning.** Sound but by analogy. It could add 608.2e, which speaks of "multiple steps or actions, denoted by separate sentences or **clauses**" (for effects involving several players).
One caution: The Name of the Rule (https://blogs.magicjudges.org/nametherule/uub-tmt/, read) says a ruling on Peregrin Took's page about who creates the tokens is wrong; that isn't the ruling used here.

**Recommendation: keep. Confidence: medium.** Two verbs are two actions, and one Food couldn't be both tapped and untapped. Same as the brief.

---

### 23. `choice-in-an-activation-cost-is-made-with-the-modes`

**Question.** Phyrexian Splicer's cost includes "Choose flying, first strike, trample, or shadow", and its first target must have the chosen ability. Targets come before costs. When is the keyword chosen?

**Engine.** At the start, before targets. **Alternative.** Targets first, the keyword while paying; the first target checked only on resolution.

**Found.**
- Wizards on the same problem (read), a choice in a cost that an earlier step needs: "In that case, you can choose any option that would be legal considering the costs you could pay. **You effectively decide how
  you're paying any costs a little earlier in the process than normal.**" Marvel Super Heroes Update Bulletin, Jess Dunks, June 30, 2026, on new rule 601.5,
  https://magic.wizards.com/en/news/announcements/marvel-super-heroes-update-bulletin. The example is Captain America's division of damage, but the rule itself covers "the choices of any targets" too.
- The first target must have the chosen ability to be legal: community answer (search only), https://tappedout.net/mtg-questions/does-phyrexian-splicer-require-a-target-with-the-named-ability/.
- The judge forum's one Splicer thread (7830) is about timestamps.
- A critic says 601.5's wording doesn't quite do what the bulletin says (Simon Matthee, Sept 12, 2026, https://blogs.magicjudges.org/nametherule/uub-msh/, read). The intent is clear.

**The brief's reasoning.** Right result, but it misses **601.5**, which is the real support. 601.2b's sentence is about variables such as X, not about a cost's other choices.

**Recommendation: keep. Confidence: high.** Wizards says such a choice is made early; the target is never left unchecked. Same as the brief, more confident. Add 601.5 and the bulletin to the entry.

---

### 24. `comparison-with-an-illegal-target-fails`

**Question.** Dead Ringers targets a red creature and a green one: "Destroy two target nonblack creatures unless either one is a color the other isn't." The red one is sacrificed in response. Is the green one destroyed?

**Engine.** No, nothing is destroyed. **Alternative.** Yes: nothing shows the colors differ, so the legal target is destroyed.

**Found.** Two old official rulings that Wizards has since removed; the brief doesn't mention them.
- Card sites still show them, dated Oct 4, 2004 (search only; https://aetherhub.com/Card/APC/Dead-Ringers/37, https://tappedout.net/mtg-questions/what-can-i-destroy-with-dead-ringers/): if a target became illegal "this spell will
  still check the color of that target even though it will not destroy that target. So if the other creature is still a legal target, it is still destroyed"; and for one that left the battlefield, use the colors it had then.
- They are **not on Gatherer now** (read, https://gatherer.wizards.com/AP/en-us/37/dead-ringers) nor in data/rulings.jsonl.gz.
- Their rule was reversed. CR of June 1, 2014, 608.2b (read): "The effect may still determine information about illegal targets". CR of July 17, 2015 and every later one checked, today's included (read): "it fails to determine any such information.
  Any part of the effect that requires that information won't happen." The 2015 CR's 608.2g still named "a target that's become illegal" among things to look up; the 2018 CR doesn't.
  (https://media.wizards.com/images/magic/tcg/resources/rules/MagicCompRules_20140601.pdf, https://media.wizards.com/2015/docs/MagicCompRules_20150717.pdf, https://media.wizards.com/2018/downloads/MagicCompRules%2020180810.pdf)
- No answer found for Dead Ringers under the present rule.

**The brief's reasoning.** Sound. The history adds to it: even the old rulings made the survivor's fate depend on the comparison. The alternative would make the spell *stronger* when a target is removed: the green creature above, safe while both are there, would
die because the red one left.

**Recommendation: keep. Confidence: high.** Destroying either creature requires the comparison, and 608.2b says that part doesn't happen. Same as the brief, more confident. Put the withdrawn rulings in the entry so nobody restores them.

---

### 25. `changed-x-on-the-stack-counts-in-mana-value`

**Question.** You cast Hangarback Walker ({X}{X}) with X=1, and Unbound Flourishing doubles X to 2. Is the spell's mana value now 4 or still 2?

**Engine.** 4. **Alternative.** 2: 202.3e says "the number chosen for it".

**Found.**
- Wizards (read), Secrets of Strixhaven Update Bulletin, Eric Levine, Apr 15, 2026, on 107.3e: "cards that reference the value of X for a spell on the stack, like Brass Infiniscope, **will see the modified value of X in cases where it's changed by effects like
  that of Unbound Flourishing**." https://magic.wizards.com/en/news/announcements/secrets-of-strixhaven-update-bulletin
- Nathan Long, NetRep, Sept 17, 2019 (read), on Hydroid Krasis: "the value of X for the Krasis has doubled, so the trigger will use the current value of X". https://apps.magicjudges.org/forum/topic/52254/
- The Name of the Rule, Aug 20, 2026 (read): "the value is now defined as twice the original value"; it also notes that 107.3a and 107.3h weren't updated to match. https://blogs.magicjudges.org/nametherule/uub-sos/
- No source states the mana value. The same set's release notes still say "use the value chosen for X" for mana value (read), without mentioning the doubling.

**The brief's reasoning.** Sound, but it misses **107.3e**, whose current text is "uses the value of X used by the other object". Against: 107.3e covers cards that mention X, not mana value, and 202.3e kept "chosen".

**Recommendation: keep. Confidence: medium, firmer than before.** Wizards treats the doubled number as the spell's X for anything looking at it, and an X with two values at once would break 107.3i. Same as the brief. Add 107.3e and the bulletin.

---

### 26. `word-of-command-lands-chosen-before-the-card-is-played` (a policy)

**Question.** You cast Word of Command and make your opponent cast Grizzly Bears. The ruling says you choose which lands they tap. How, when the engine pays costs automatically?

**Engine.** Before the card is cast, you pick lands one at a time; the rest is paid automatically; picks that make it uncastable are undone. **Alternatives.** Choose during casting; fully automatic; ask again after an undo.

**Found.** Callum Milne, NetRep, May 13, 2015 (read), https://apps.magicjudges.org/forum/topic/17851/: "Word of Command gives you control of your opponent during the casting process, which means that you make all of their game decisions for them ... as long as the
decisions you're making for your opponent abide by those restrictions, they're perfectly legal." With Gauntlet of Might you may have them tap two Mountains for Blood Knight and leave the extra mana unused, "because mana produced by each of the lands was spent to cast the spell".
Five Swamps may pay for Crystal Quarry, whose {B} casts Duress.

**The brief's reasoning.** Sound on the policy. 608.2g is the rule to cite: a spell cast during a resolution follows 601.2a-i, so the exact moment is 601.2g, during casting. The brief misses **a bug**: Oracle allows a mana ability only "if mana they produce is spent" on the card or on
another land's mana ability. `choose_lands_to_tap` (player_control.rs) keeps offering lands until you stop, and nothing checks that each land's mana was used. By the code, you could tap *all* the opponent's lands for a one-mana spell and waste the rest. (Read from the
code; I ran nothing.)

**Recommendation: keep the policy, high; fix the over-tapping, high.** The choice of lands is officially the caster's and the timing hardly matters, but tapping lands whose mana isn't spent is illegal. The brief keeps it without noticing the bug.

---

### 27. `tap-rather-than-pay-covers-any-mana-of-the-total-cost`

**Question.** Heirloom Epic costs {4}: "For each mana in this ability's activation cost, you may tap an untapped creature you control rather than pay that mana." If something added {B} to the cost, could a tapped creature pay the {B}?

**Engine.** Yes, any mana. **Alternative.** Generic mana only, or ask which mana each creature pays.

**Found.** No answer to the question. The Name of the Rule, May 2, 2025 (read), says only that Heirloom Epic "does the same [as convoke] for its ability's activation cost". https://blogs.magicjudges.org/nametherule/convoke-trinisphere-phyrexian/. The judge forum has no thread on it.

**The brief's reasoning.** Sound. A stronger comparison is waterbend (701.67a, 2025), which again says "For each **generic** mana in that cost" when it means that. I searched the card data for effects that add colored mana to an ability's cost and found none, so this doesn't arise with
printed cards today.

**Recommendation: keep. Confidence: medium, firmer.** "Each mana" has no limit, while convoke, improvise and waterbend all state theirs. Same as the brief.

---

### 30. `commander-tax-in-life-separate-payments`

**Question.** You cast Liesa from the command zone for the third time: "pay 2 life that many times". Is that one payment of 4 life or two payments of 2? With Font of Agonies ("Whenever you pay life"), one trigger or two?

**Engine.** Two payments, one after the other. **Alternative.** One payment of 4.

**Found.** Nothing on Liesa with these cards. Close official text on another card:
- **Wizards** (read): "paying 8 life for Sylvan Library is **really paying 4 life twice, so Font of Agonies will trigger twice**." Alex Werner, MTG Arena developer, Apr 6, 2026, https://magic.wizards.com/en/news/mtg-arena/dev-diary-sylvan-library.
  Sylvan Library says "For each of those cards, pay 4 life or ...". The article treats Ashiok, Wicked Manipulator the same way: exile four for the first payment, look, then decide on the second. He writes about Arena, not as the rules manager.
- Against (read): Simon Matthee's rules quiz, Apr 29, 2026, says Sylvan Library's two payments happen at once and Ashiok "sees an upcoming event of Alex paying 8 life". https://blogs.magicjudges.org/nametherule/rules-quiz-sos/. He relies on 608.2f, about actions on several objects, which Liesa's cost isn't.

**The brief's reasoning.** Sound but thin; "that many times" is even clearer than Sylvan Library's "for each". A small point against, missed by the brief: 702.24b's example calls "Pay 1 life" for two age counters paying "an additional 2 life". A point for: 702.24a calls repeated payments
"the entire **set of costs**". Paying one after another rests on 601.2h ("in any order").

**Recommendation: keep. Confidence: medium, firmer.** Wizards counts a repeated life payment as several payments, in just the case that matters here (Font of Agonies). Same as the brief. Add the article to the entry.

## Online research, rows 32–38, 43, 44, 47 (Dec 23, 2026)

How to read this. "Read directly" = the page was fetched and the words copied from it. "Search only" = seen through a web search's
summary, because the site refuses automated reads (mtgsalvation: 403) or the environment doesn't allow it (tappedout,
magicjudge.tumblr.com, outsidetheasylum.blog); those quotes are the search's rendering, so check them before putting them in the register.
Rulings and CR text come from the repo's data. Cranial Insertion (CI) and forum answers are secondary sources, even from strong authors.

Searched for every row: web search (extended, several phrasings); the judge forum's own search (all forums and Rules Q&A); the judge
blogs' search (Name the Rule, Rules Tips); the 1,055 Cranial Insertion articles linked from its archive pages (2005–2026), downloaded and
searched by text; and the rulings of every card in the data. So "nothing found" below covers all of these.

---

### 32. `that-opponent-fixed-as-it-triggers`

**Question.** Norn's Decree: "Whenever one or more creatures an opponent controls deal combat damage to you, that opponent gets a poison
counter." Ann's creature hits Bob, and Bob steals it before the ability resolves. Does Ann get the counter, or whoever controls the creature now?

**Engine:** Ann (fixed as it triggers) for "that player / that opponent"; the current controller for "its controller".
**Alternative:** the current controller for both.

**Found.**
- CI 4365, Mar 3, 2025, Nathan Long (L2; signed as Wizards' Magic Rules NetRep on the judge forum up to 2019), read directly
  (https://www.cranial-insertion.com/article/4365): "Ward says "that player pays X", so the player who cast the spell targeting the creature
  will be the one who pays. However, Frost Titan says "its controller pays ", which means that the spell's controller when the trigger resolves
  will have to pay." And: "C gains control of B's spell with Perplexing Chimera's trigger before the ward trigger resolves, B will still have to
  pay for the ward trigger ... But if A's creature was a Frost Titan instead ... C would have to pay for Frost Titan's trigger, not B."
  (Already known from Nov 20. The brief quotes only the first half; the second half is the control change itself.)
- Official ruling on the initiative (2022-06-10, on Explore the Underdark and 22 other cards): "whenever one or more creatures a player
  controls deal combat damage to the player who has the initiative, the first player takes the initiative."
- Nothing on Norn's Decree, Coveted Jewel, Blood Seeker, Michiko Konda etc. after a control change.

**CR check.** 702.21a's ward is word for word the same construction ("a spell or ability an opponent controls ... that player"), so the ward
answer is on the same template, not a loose analogy. 608.2h and 608.2k are about objects and don't touch a player word. For the initiative, 727.2's own
text ("the controller of those creatures") is an object wording, which by the engine's own rule would be read on resolution; the ruling's "the first
player" points the other way. The brief is right that this part is unsettled.

**Recommendation: keep. Confidence: high for "that player / that opponent"** (same template, answered by a former NetRep; nothing contradicts it);
**low for the initiative** (keep it fixed because of the ruling). It also confirms sub-question 4 for Frost Titan: the stolen spell's new controller pays.
Same recommendation as the brief (which said medium).

---

### 33. `delayed-abilities-arent-abilities-of-permanents`

**Question.** Elesh Norn: "Permanents entering don't cause abilities of permanents your opponents control to trigger." An opponent's Thunder of Unity
chapter has set up "Whenever a creature you control enters this turn, each opponent loses 1 life ...". Does Elesh Norn stop that?

**Engine:** no; a delayed triggered ability isn't an ability of a permanent. **Alternative:** yes, while its source is on the battlefield.

**Found.** No answer on Elesh Norn's second ability with a delayed trigger, but the same phrase is answered several times:
- CI 4389, Apr 28, 2025, Carsten Haese (former L2), read directly (https://www.cranial-insertion.com/article/4389), on Isshin and Dalkovan
  Encampment (a permanent whose ability creates "Whenever you attack this turn, ..."): "Dalkovan Encampment has an activated ability whose resolution
  creates a delayed triggered ability. That delayed triggered ability is not a triggered ability of a permanent you control, so it doesn't qualify
  for Isshin's ability-doubling effect."
- CI 3288, May 11, 2020, Andrew Villarrubia, read directly (https://www.cranial-insertion.com/article/3288), Teysa Karlov and Kelsien: "Since the
  delayed trigger isn't "a permanent you control," Teysa won't make it trigger an additional time." The same for Massacre Girl in CI 3060, Jul 15,
  2019 (https://www.cranial-insertion.com/article/3060).
- CI 4021, Jun 5, 2023, Carsten Haese, read directly (https://www.cranial-insertion.com/article/4021), Elesh Norn's first ability with Jailbreak's
  reflexive trigger: not doubled, but because "The resolving Jailbreak is a sorcery on the stack, not a permanent". It doesn't bear on a permanent's
  delayed trigger.

**CR check.** 603.2d now states the rule for "triggers additional times" effects. It says nothing about "don't cause ... to trigger" effects, so the
brief is right that this is an inference, but the inference is from identical words on the same card.

**Recommendation: keep. Confidence: high.** Judges read "a triggered ability of a permanent you control" as excluding delayed triggers even when a
permanent made them. Same as the brief (medium there).

---

### 34. `next-turns-upkeep-is-the-next-turns-first`

**Question.** Mishra's Bauble: "Draw a card at the beginning of the next turn's upkeep." What if that turn has two upkeeps (Paradox Haze), or none
(Eon Hub)?

**Engine:** the first upkeep of the next turn that isn't skipped; if that turn has no upkeep, no card. **Alternatives:** (b) with the upkeep skipped, wait
for a later upkeep; (c) if the next turn itself is skipped, never.

**Found: extra upkeeps are answered, exactly.**
- CI 203, Nov 24, 2008, credited to "Moko", the site's house name (https://www.cranial-insertion.com/article/203), Burnout with Paradox Haze:
  "You'll get your card at the beginning of the first upkeep, but by the time the second rolls around, the ability is no more."
- CI 117, Apr 9, 2007, Tom Fowler (https://www.cranial-insertion.com/article/117): "You'll get one card, regardless of how many upkeep steps you
  might actually have."
- CI 1294, May 19, 2014, Carsten Haese (https://www.cranial-insertion.com/article/1294), Ray of Erasure with Paradox Haze: "This happens during the
  first of your two upkeeps."
- CI 4216, Apr 15, 2024, Carsten Haese (https://www.cranial-insertion.com/article/4216), Mishra's Bauble with Obeka: same. All read directly.

**Found: a skipped upkeep, by official rulings on the same kind of wording.**
- Alchemist's Gambit (2021-11-19), "At the beginning of that turn's end step, you lose the game": "If you somehow skip the extra turn Alchemist's
  Gambit gives you or skip that turn's end step, the delayed triggered ability never triggers." Chance for Glory (2018-10-05) says the same. Neither is
  in the brief.
- The contrast: "the next" step waits. Day's Undoing (2015-06-22): "Those abilities will trigger at the beginning of the end step of the next turn." CI
  2784, Sep 10, 2018, Callum Milne, on Pact of Negation under Eon Hub: "they mean the next upkeep you end up taking, not the upkeep that happens to be
  "scheduled" to occur next." (https://www.cranial-insertion.com/article/2784; also CI 2598, 2018, and CI 1557, 2015; all read directly).
- No answer found on "the next turn's upkeep" itself under Eon Hub.

**CR check.** 614.10a has both halves: what is scheduled for a skipped step won't happen; what is scheduled for the "next" occurrence waits. In "the next
turn's upkeep", "next" belongs to the turn, so the turn waits for an unskipped one and the upkeep of that turn doesn't. (c) is against 614.10a:
the Gambit's "never" is about one particular extra turn, not "the next turn".

**Recommendation: keep. Confidence: high for extra upkeeps, medium-high for a skipped upkeep** (the wording differs a little: "that turn's" against
"the next turn's"). Same as the brief (medium there); cite the two rulings in the entry.

---

### 35. `phase-out-look-back-includes-attachments`

**Question.** Several permanents phase out together (Teferi's Protection). Does The War Doctor ("Whenever one or more other permanents phase out") see the
others? And would an Aura with "Whenever enchanted creature phases out" see its creature, which takes it along?

**Engine:** The War Doctor doesn't; the Aura does. **Alternatives:** (A) neither; (B) everyone sees everyone.

**Found.**
- CI 4106, Oct 9, 2023, Carsten Haese (former L2), read directly (https://www.cranial-insertion.com/article/4106): "From my understanding of how the
  rules are at the time of writing this, I'd say the answer is no. It is true that The War Doctor's ability triggers for the other permanents that phase
  out at the same time as it, since this ability looks back in time just like a leave-the-battlefield trigger does. However, when the ability resolves,
  The War Doctor is phased out ... and you can't put a counter on a permanent that doesn't exist."
- The official ruling is dated four days later (2023-10-13) and says "its first ability won't trigger". It wins over the article; the practical result
  (no counter) is the same.
- Nothing on an Aura or Equipment with a phase-out trigger.

**CR check.** 603.10b by itself, read like 603.10a, gives (B): that is how Haese read it. The brief should say so plainly: the ruling is the exception, and the
engine's rule (look-back covers itself and its attachments) is a compromise that no text states. With only the CR, an Aura leaving with its creature sees
it, which supports the engine against (A).

**Recommendation: keep. Confidence: medium that the Aura would trigger; it matters for no printed card.** Same as the brief (low there).

---

### 36. `rule-condition-source-left-battlefield`

**Question.** Johan: "attacking doesn't cause creatures you control to tap this combat if Johan is untapped." Johan is killed at the beginning of combat,
after the ability resolved. Do your attackers tap?

**Engine:** yes. **Alternative:** no, because Johan was untapped when last seen.

**Found.** Nothing from a judge or Wizards on Johan. The printed text as shop listings show it (search only,
https://www.tcgplayer.com/product/3922/magic-legends-johan) is a condition on Johan being there: if Johan does not attack and is not tapped, your creatures
may attack without tapping. Another hobby engine has attackers tap in this case (search only, https://github.com/wingedsheep/argentum-engine/pull/3423);
that is no authority.

**The brief's reason is wrong as stated.** It says "untapped" is a status only permanents have, so the condition is false once Johan is gone. Official rulings
use the last known tapped or untapped status of a permanent that has left:
- Howling Mine (2004-10-04): "If Howling Mine leaves the battlefield before it resolves, then the last known tap or untap state of the card is used for
  resolution." Likewise Voodoo Doll (2009), Sphinx Sovereign (2008) and the survival creatures (2024-09-20, 11 cards).
- Daniel Kitachewsky, L3, Rules NetRep, Jan 5, 2013, read directly (https://apps.magicjudges.org/forum/topic/2436/), on Genesis Chamber: "we just use what it
  looked like the last time it was on the battlefield - it was untapped."
Those are all checks made once, as an ability resolves. What saves the engine's reading is that Johan's condition is checked over time by an effect that already
exists, and there the closest official text goes the engine's way: Grand Marshal Macie (2022-10-07), an activated ability's effect that applies "As long as Macie
remains tapped": it ends "if Macie leaves the battlefield". (An acorn card, but the ruling is Wizards'.) 611.2b-type "for as long as ~ remains tapped" durations work the same way.

**Recommendation: keep. Confidence: medium-low.** The right reason is the continuing condition (Macie, and the original card's text), not 110.5; 608.2h's
last-known-information sentence is a real argument for the other side. Same recommendation as the brief, weaker confidence, and the entry's Why should be rewritten.

---

### 37. `delayed-this-way-triggers-once`

**Question.** Lagrella exiles creatures "until Lagrella leaves the battlefield. When an exiled card enters under your control this way, put two +1/+1 counters
on it." If two cards you own come back at once, do both get counters?

**Engine:** only one, your choice. **Alternative:** both.

**Found.**
- CI 3761, Apr 25, 2022, Nathan Long, read directly (https://www.cranial-insertion.com/article/3761): "Any creature that enters under your control (for
  example, the creature that you controlled and exiled with the trigger) will also get two +1/+1 counters from the delayed triggered ability from Lagrella."
  It reads the alternative's way, but it is a general description in answer to "please explain how Lagrella works", and two cards returning to you isn't considered.
- mtgsalvation, "One delayed trigger refering to several objects" (search only,
  https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/777014-one-delayed-trigger-refering-to-several-objects): two tokens tracked by one delayed
  trigger die together. Posters disagree; the post citing 603.7b says only one triggers and "the controller of the delayed triggered ability chooses which event
  causes the ability to trigger". (It says the sentence came with War of the Spark; a search of the CR's versions didn't confirm that.)

**CR check.** 603.7b's second sentence fits exactly. 603.12a adds a point the brief doesn't make: reflexive triggers trigger "once for each of those times", so the CR
separates the two kinds on purpose, and Lagrella's ruling (2022-04-29) calls hers "a delayed triggered ability". When rulings want each event to count, the
ability has a duration (Massacre Girl, 2019-05-03: "triggers that many times", "this turn").

**Recommendation: keep. Confidence: medium-high.** The CR's words decide it; a NetRep-level author's loose sentence points the other way. Same as the brief.

---

### 38. `choosing-targets-includes-changing-them`

**Question.** Psychic Battle: "Whenever a player chooses one or more targets, ..." Does it trigger when Deflection changes a spell's target, or for a copy? And when
Grip of Chaos reselects a target at random?

**Engine:** yes for a player changing or choosing new targets (at least one changed); no for a copy that keeps its targets, a target the effect names
(Spellskite), and Grip of Chaos. **Alternatives:** only targets chosen as something goes on the stack; also kept targets; also every copy.

**Found (all search only).**
- Copies whose targets the effect dictates: no. mtgsalvation, "Precursor Golem + Psychic Battle", 2010, Carsten Haese (shown as "Rules Guru")
  (https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/284546-precursor-golem-psychic-battle): "Psychic Battle's ability
  triggers when a player chooses targets. The Golem's ability dictates the targets, so there is no choice of targets involved." Other posters disagreed.
- Copies that may be retargeted: only if they are. tappedout, "Hivemind + Radiate" (https://tappedout.net/mtg-questions/hivemind-radiate/): it triggers for Hive Mind's
  copies, "but only if the controller of the copy decides to reselect the target". Exactly the engine's line.
- **Grip of Chaos: yes, against the engine.** mtgsalvation, "Grip of Chaos + Psychic Battle"
  (https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/275529-grip-of-chaos-psychic-battle): "Grip of Chaos instructs a player to
  choose a target (at random, yes, but they're still choosing it), so will trigger Psychic Battle." The tappedout page above agrees: "Grip of Chaos results in a player
  choosing a target, so it will always trigger Psychic Battle". No source says otherwise.

**Rulings and CR.** Willbender's ruling (2018-03-16) on a "change the target" effect: "You don't choose the new target for the spell until Willbender's triggered ability
resolves": changing is choosing, in official words, and better support than the card's last sentence alone (the brief misses it). 115.7d has "choose new targets". For
Grip: its ruling says "You determine the new target", and Magic's texts treat a random pick as a choice ("choose ... at random"; CI 1997, Jul 4, 2016, on Grip itself:
"you'd randomly choose a creature or planeswalker"). The crime rulings (2024-04-12: changing targets doesn't matter, "Only the initial targets chosen") are about a term
the CR defines, not this wording.

**Recommendation: keep the main reading, confidence medium-high; switch the Grip of Chaos part (a random reselection that changes the target counts as choosing),
confidence medium-low.** Differs from the brief on Grip only; the brief says the engine doesn't count it but doesn't argue it.

---

### 43. `aura-equipment-legal-as-each-subtype`

**Question.** With Mycosynth Lattice and Bludgeon Brawl, Wild Growth on a Forest becomes an Aura Equipment. Does it stay, go straight to the graveyard, or come unattached
first?

**Engine:** (a) it must be legal as each subtype; (b) unattached, then graveyard at the next check; (c) it enters by the Aura rules alone; (d) Animate Dead on a graveyard card
doesn't fall off. **Alternatives:** (b) one step, or (the Dec 11 reference) it stays on the Forest; (c) both subtypes on entering; (d) it falls off.

**Found.**
- (a) and (b): mtgsalvation, "Bludgeon Brawl with Auras" and "Aura-Equipment Enchanting One Permanent and Equipping Another" (search only;
  https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/791605-bludgeon-brawl-with-auras,
  https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/313053-aura-equipment-enchanting-one-permanent-and): "When you turn Spreading Seas into
  an equipment, the game sees that there is an equipment attached to a permanent that is not a creature, and unattaches it. Then on the next pass of SBAs, the game sees that
  there is an unattached aura floating around, and sends it to its owners graveyard." (The search didn't say which of the two threads has this sentence.) A thread on Chained to
  the Rocks (.../715634-what-if-chained-to-the-rocks-became-an-equipment) reaches the same end and adds that it stays if the Mountain is a creature. That is the engine's reading, step for step, and against the reference's.
- The same two steps for an Aura that's a creature: Nathan Long, Magic Rules NetRep, Jun 27, 2017, read directly (https://apps.magicjudges.org/forum/topic/36463/): "704.5q causes
  the aura to unattach, since a creature can't be attached to anything, then 704.5n sees an aura that's not attached to anything, and it goes to the graveyard." (704.5p and
  704.5m in today's numbering.)
- Such a permanent really is both: CI 332, May 16, 2011, Carsten Haese (https://www.cranial-insertion.com/article/332), Eldrazi Conscription is "Eldrazi Equipment Aura" and
  its creature is both enchanted and equipped.
- (c) and (d): nothing found.

**CR check.** Nothing in 704.5n exempts an Equipment that is also an Aura, while 301.5e does carve out exactly that case for entering ("an Equipment that isn't also an Aura"). So the
CR's writers thought of the overlap and exempted only entering: that supports (b) and (c) together, and tells against the reference. For (d), 704.5n names "an illegal permanent or ... a
player", and a card in a graveyard is neither; 301.5c's "illegal or nonexistent permanent" is the only text that could be read the other way. The brief doesn't mention it.

**Recommendation: keep. Confidence: medium-high for (a) and (b), medium for (c), low for (d).** Same as the brief (low there).

---

### 44. `unenterable-aura-not-chosen`

**Question.** Show and Tell lets you put an enchantment from your hand onto the battlefield. May you pick Pacifism when there is no creature (it then stays in hand), or can't you
pick it?

**Engine:** it isn't offered. **Alternative:** you may pick it and get nothing.

**Found: official rulings decide it, and neither the entry nor the brief has them.**
- Vault 101: Birthday Party (2024-03-08), "You may put an Aura or Equipment card from your hand or graveyard onto the battlefield", also on Armored Skyhunter (2020-11-10) and Knickknack Ouphe
  (2023-09-01): "If the Aura can't legally be attached to anything, you can't choose to put it onto the battlefield at all."
- Genesis Ultimatum (2025-04-04): "If the Aura can't legally be attached to anything, you can't choose to put it onto the battlefield; in this case, it would be put into your hand along
  with any other cards that weren't put onto the battlefield this way."
- Forum answers on Show and Tell itself (search only) say only that the Aura stays in hand and that it can't enchant a creature entering at the same time. CI 1151, Dec 30, 2013, and
  CI 1450, Nov 17, 2014 (read directly) say the second. None says whether it may be picked.

**CR check.** 608.2d is the rule and the brief doesn't cite it: "The player can't choose an option that's illegal or impossible". The brief leans on Thieves' Auction's 2004 ruling alone, though
the later 2005 ruling reads the other way; the newer rulings above make that unnecessary.

**One thing to check:** the entry leaves choices of several cards alone (the Aura may be picked and stays put). Genesis Ultimatum and Knickknack Ouphe are such choices ("any number"), and
their rulings say it can't be chosen. The result is usually the same (the card goes where unchosen cards go), but an effect counting or limiting the chosen cards would differ.
Eerie Ultimatum's ruling says only "it remains in its current zone".

**Recommendation: keep. Confidence: high.** Same as the brief (medium there); cite the four cards' rulings and 608.2d, and extend the entry to choices of several cards. This also
settles row 49's combined reading of Thieves' Auction.

---

### 47. One "create" naming several kinds of tokens is one creation

**Question.** Bestial Menace: "Create a 1/1 green Snake creature token, a 2/2 green Wolf creature token, and a 3/3 green Elephant creature token." With Peregrin Took, one extra Food or three?

**Engine:** one creation, one Food. **Alternative:** three creations, three Foods.

**Found: answered on this very card.**
- CI 4030, Jun 19, 2023, Justin Hovdenes (L2), read directly (https://www.cranial-insertion.com/article/4030), Marneus Calgar ("Whenever one or more tokens you control enter, draw a card") with
  Field-Tested Frying Pan: "You draw two cards. If this was worded like Bestial Menace you would only draw one card as all three of its tokens are created as one event. But Frying Pan creates a
  food token "and then" creates a Halfling token, triggering Calgar twice."
- Nothing on Bestial Menace with Peregrin Took, Chatterfang or Academy Manufactor by name.

**CR check.** One step remains from "one event" to "one Food": Peregrin Took replaces an event of one or more tokens being created, and 614.5 lets it apply once to an event, so one event gives one Food.
608.2f (the brief's first rule) is about actions on several players or objects and is weak here; 701.7a is nearer. The Frying Pan half also supports row 21's line
(separate instructions, separate creations), for "and then"; it doesn't speak of two "create"s joined by "and".

**Recommendation: accept the extension. Confidence: high.** Same as the brief (medium there).

---

### Corrections to the brief, in short

- **32:** quote the second half of the ward answer (the control change itself).
- **34:** add Alchemist's Gambit's and Chance for Glory's rulings and the four Paradox Haze / Obeka answers.
- **35:** say that 603.10b alone gives "everyone sees everyone", and that the ruling is the exception.
- **36:** the reason given ("only permanents have a status") is contradicted by Howling Mine's and others' rulings; use Grand Marshal Macie's instead.
- **37:** add 603.12a's contrast and the CI sentence that reads the other way.
- **38:** add Willbender's ruling; the Grip of Chaos part has two forum answers against it.
- **43:** add 301.5e's carve-out as an argument for (b), and 301.5c for (d).
- **44:** add the four cards' official rulings and 608.2d.
- **47:** add CI 4030.

## Online research: rows 62, 65, 66, 69, 70, 71, 73, 76, 77, 84 (Dec 23, 2026)

"Read directly" means I fetched the page and saw the words. "(search)" means I saw the words only as a web search quoted them.
groups.google.com, tappedout.net, aetherhub.com and outsidetheasylum.blog are blocked by this session's network settings,
and mtgsalvation.com and github.com pages answered 403, so those hosts are search only. CR quotes are from
`data/comprehensive-rules.txt`, rulings from `data/rulings.jsonl.gz`.

No official answer decides any of the ten rows. Row 70 comes closest: a dropped ruling answers its main case.

---

### 62. Grand Melee: when a departed player's next turn "would have begun"

**Question.** In Grand Melee several players take turns at once, each holding a turn marker. A player with Mass Diminish's "until your
next turn" effect running leaves the game. When their left-hand neighbour's marker passes over the empty seat, does the effect end
then, or only when the next remaining player begins their turn?

**Engine.** As the marker passes over the seat, or, if the departed player would have had to wait for another marker (807.4d), as
soon as they no longer would. **Alternative.** Only when the marker's new holder begins their turn.

**Found.** Nothing on point.
- GenCon 2014 Grand Melee, Head Judge Tournament Report, Oct 2, 2014
  (https://blogs.magicjudges.org/reports/2014/10/02/gencon-2014-grand-melee-head-judge-tournament-report/), read directly: reprints 807
  and lists marker mistakes; nothing about effects of departed players.
- "Lost in the Shuffle: The Grand Melee", Mar 14, 2011 (https://magic.wizards.com/en/news/feature/lost-shuffle-grand-melee-2011-03-14),
  searched for leaving players and next turns: old Melee scoring, nothing on this.
- Searches: Grand Melee with turn marker, player leaves, "until your next turn", "would have begun", 807.4, 800.4; with and without a
  site filter.

**Check against the CR.** The brief's reasoning holds. One more rule supports the waiting part: 807.4i says of an extra turn blocked by
a nearby marker that "the extra turn waits to begin until the player four seats to their left takes the other turn marker", so the CR
treats a waiting turn as one that has not begun.

**Recommendation: keep. Confidence: medium.** 800.4m asks when that player's own turn would have begun, and 807.4d and 807.4i say when a
marker's receiver begins or waits. Same as the brief.

---

### 65. Does "just after" move a dependent effect ahead of an older, unrelated one?

**Question.** Prismatic Omen, then Lignify on Dryad Arbor, then Life and Limb. Life and Limb depends on the Omen. Does it apply right
after the Omen, ahead of the older Lignify (the Arbor ends as only a Treefolk), or in its normal timestamp place (Treefolk Saproling)?

**Engine.** At each step the oldest effect that isn't waiting applies: Omen, Lignify, Life and Limb. **Alternative.** Omen, Life and Limb,
Lignify.

**Found.** One secondary source gives exactly the engine's procedure:
- "Step By Step: Dependency", Outside the Asylum (https://outsidetheasylum.blog/dependency/), date not seen, (search). It is the judge
  blog already used for row 64; not official. Its method, as the search reports it: list the effects in timestamp order, "find the first
  one that isn't dependent on anything else", apply it, then "start over from step 1" with a new list. Its graph version: "find all
  vertices that have no outgoing edges. Among those, the one with the earliest timestamp is the one to be applied." On this board that
  gives Omen, Lignify, Life and Limb. I saw no example there with an unrelated effect in between, so this follows from its method; the
  words may be partly the search's paraphrase.
- "Blood Moon, Progenitor of Dependency", The Judges of Southeast Asia, by Chuanjie Seow (described there as an uncertified L3), Jan 24,
  2019, updated June 6, 2025 (https://blogs.magicjudges.org/searegion/2019/01/24/blood-moon-progenitor-of-dependency/), read directly:
  only pairs of effects.
- Nothing official. Searched 613.8b, "just after", "three effects", "independent effect in between", and these cards.

**Check against the CR.** The brief's reasoning holds. 613.8b's own verb is "waits", and 613.8c speaks of "the order of remaining
effects" being re-evaluated after each one, which is a step-by-step procedure. This agrees with the row 64 finding: the same blog's
method also counts an outside dependency there.

**Recommendation: keep. Confidence: medium** (a little firmer than before). The one published step-by-step method is the engine's, and
nothing found reads it the other way. Same as the brief.

---

### 66. A condition that is true in an early layer and false in a later one

**Question.** A made-up creature has "As long as you control a creature with power 4 or greater, this creature gets +1/+1 and has
flying." Your only big creature is a Craw Wurm that Diminish made 1/1. Flying applies in layer 6, when the Wurm's power is still 6; the
+1/+1 applies in layer 7c, after it became 1. Does the creature get the +1/+1?

**Engine.** Yes: an effect that started to apply continues (3/3 flier). **Alternative.** Check again in each layer (2/2 flier).

**Found.** No judge or official answer.
- Another hobby engine chose the engine's reading: Majik issue #4966, Dec 8, 2026
  (https://github.com/Majik-Gaming/majik/issues/4966), (search): it "evaluates the condition when the effect's first part applies and not
  again in its later layers (CR 613.6)". A design note, not an authority.
- Outside the Asylum's dependency article (search) covers only the removed-ability case of 613.6.
- Searched 613.6, "starts to apply", "as long as", "checked again", March of the Machines; also judge class 6
  (blogs.magicjudges.org), read directly: nothing.

**Check against the CR.** The brief leaves out the best support, 613.6's own example: "The type-changing effect is applied to all
noncreature artifacts in layer 4 and the power- and toughness-setting effect is applied to those same permanents in layer 7b, even
though those permanents aren't noncreature artifacts by then." So what the text asks for may stop being true partway through and the
effect still finishes. March of the Machines does the same from a static ability ("Each noncreature artifact is an artifact creature with
power and toughness each equal to its mana value"), and its 2007-07-15 ruling has Chimeric Staff as a 4/4. So 611.3a's "at any given
moment", the brief's best argument against, doesn't make a static ability re-test its text in each layer. What remains open: 613.6
speaks of the "same set of objects", and a condition isn't a set of objects.

**Recommendation: keep. Confidence: medium** (firmer than before). 613.6's example and March of the Machines continue an effect whose own
words have stopped being true. Same as the brief. My Oracle text search also found no paper card that reaches this.

---

### 69. Banding against trample: may the defending player let damage through to themselves?

**Question.** Colossal Dreadmaw (6/6 trample) is blocked by Benalish Hero, so you, the defending player, assign its damage. May you put 1
on the Hero and 5 on yourself?

**Engine.** Yes; by default all of it stays on the blockers. **Alternative.** All of it must go to the blockers.

**Found.** Old but direct support:
- David DeLaney, "Trample and assignment of banding damage", rec.games.trading-cards.magic.rules
  (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/0upeRsPkP34), (search), about 2000 (date inferred, not shown). A 5/5
  trampler is blocked by a 2/2 with banding and a 1/1: "Instead of attacker assigning the 5/5's combat damage, you do, because your
  banding creature is blocking-or-blocked-by it. And you may assign it in any legal division he could have." The asker's "me" is one of
  the places in the split: "all 5 to the 1/1, none to me, none to the 2/2". DeLaney was the newsgroup's rules NetRep
  (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/aiGOCLNp6Bg, search) and is credited in the CR; I couldn't confirm
  he held the role on that date.
- Same thread, poster not identified by the search: "For any to get assigned to you, you have to assign at least lethal damage to ALL the
  blockers of that Trampler."
- Magic: The Gathering Rules FAQ, 1990s, same newsgroup (search; which version isn't clear): "Banding and Defensive Formation allow your
  opponent, instead of you, to assign your damage. Since Trample is always optional, he can choose not to use it."
- Against: a 2026 fan article (https://krakenthemeta.com/blog/mtg-banding/, search): a trampler blocked by a banding creature "doesn't
  trample over: the defending player assigns all of its damage to blockers". It names no rule for that.
- **A false lead to avoid.** A search summary said the Mystery Booster release notes stop trample under banding. I read them
  (https://magic.wizards.com/en/news/feature/mystery-booster-release-notes-2019-11-11): "it can't assign trample damage to the defending
  player" is about Seasoned Weaponsmith (creatures attacking a creature), not banding.

**Does it still hold?** The 2000-era rule simply handed over the assignment. Today's 702.22j adds "among any creatures blocking it", so the
old answer isn't proof. But 702.22j still says that player "chooses how the attacking creature's damage is assigned" and calls itself an
exception to 510.1c only, and the 2018 Thorn Elemental ruling, given under today's kind of wording, hands over the option to send damage
past the blockers.

**Recommendation: keep. Confidence: medium** (firmer than before). The NetRep-era answer and two rulings on the same template agree. Same as
the brief.

---

### 70. Lure on a flier in a band with a ground creature

**Question.** A Serra Angel with Lure attacks in a band with Benalish Hero. Your Grizzly Bears can't block the Angel, but blocking the
Hero makes them block the whole band. Must they block?

**Engine.** No. **Alternative.** Yes, because they can block the Angel by way of the Hero.

**Found.** The exact question, answered the engine's way:
- Lure ruling dated 2004-10-04, as shown on AetherHub (https://aetherhub.com/Card/CEI/Lure/), (search): "If a Lured creature is in a band,
  only blockers able to block the Lured creature are affected by the Lure."
- Its origin: "MTG Rulings Summary: Cards (2/22/94)", rec.games.deckmaster
  (https://groups.google.com/g/rec.games.deckmaster/c/wCTcZEg-r5A/m/G3EqU_DYCKEJ), (search), credited to "bethmo": the same sentence. That
  summary says many of its rulings are "_NOT_ 'official'".
- TappedOut Q&A, "I need to understand the finer points of banding"
  (https://tappedout.net/mtg-questions/i-need-to-understand-the-finer-points-of-banding/), (search): "With Cockatrice having Lure on it, all
  of your opponents creatures with flying or reach would block the band, but none of their other creatures would." The band seems to
  include the non-flying Predator Ooze, so this is the same case.
- Usenet, "Lure, Venom and Banding" (https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/Z4On0O3cAK0), (search): "Lure's effect
  isn't shared over the entire band, but it doesn't turn off. Any creature that can block the Skeletons, must block the skeletons". It
  too looks only at the Lured creature.

**Does it still hold?** Gatherer's page for Lure (https://gatherer.wizards.com/CHK/en-us/226/lure, read directly) and our data now have only
the 2017 rulings, so the old sentence has been dropped. Nothing found says it was reversed, and the 2017 text agrees with it: Lure "just
forces those creatures that are already able to block the creature to do so."

**Check against the CR.** The brief's reasoning holds (509.1a and 509.1c come before 702.22h spreads the block). Its second case, a block
on the Hero not satisfying "must be blocked if able" on the Angel, isn't covered by the old ruling, but it seldom changes anything: a
creature able to block the Angel can be declared on the Angel and ends up blocking the same band.

**Recommendation: keep. Confidence: high** for Lure, medium for the "must be blocked" half. A once-published ruling answers the question
and still fits the rules. Same as the brief, with higher confidence (it said medium, because the wording wasn't confirmed; two sources now
quote the same sentence).

---

### 71. Does the damage the defending player assigns under banding count for your trampler?

**Question.** Colossal Dreadmaw (6/6 trample) and Typhoid Rats (deathtouch) are both blocked by Palace Guard, and Benalish Hero also blocks
the Rats, so the defending player assigns the Rats' damage. If they put it on Palace Guard, may the Dreadmaw send all 6 to the player?

**Engine.** Yes: the Rats' damage is assigned first, then the Dreadmaw's. **Alternative.** You announce first and can't count on it, so at
least 4 must go to Palace Guard.

**Found.** Nothing on who goes first.
- "Trample + Banding", MTG Salvation (https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/805774-trample-banding), (search):
  "The 4/4 with trample can assign all 4 of its damage to the defending player" because a 6/6 in its band assigns lethal damage to the
  same blocker. That confirms 702.19b's counting, but one player assigns both creatures' damage there.
- Defensive Formation threads there (search), an apps.magicjudges.org search for banding, and Name the Rule posts that mention banding
  (three read directly): nothing on order.

**Check against the CR.** The brief is right that 702.19b counts damage "from other creatures that's being assigned during the same combat
damage step" whoever assigns it. But it understates the case against. If the two choices are simultaneous, 101.4 has the active player
choose first, and 101.4b says "A player knows the choices made by the previous players when making their choice": the defending player
would know your Dreadmaw's assignment, not the reverse. The engine does the opposite. The answer to that is 510.1, which puts every
attacking creature's assignment in one announcement led by the active player; 702.22j changes only who chooses for one creature in it, and
101.4c lets a player with several choices pick their order, so the active player can leave the trampler for last. That is reasonable, not
proven.

**Recommendation: keep. Confidence: low** (the brief said medium). The counting is right, but the order rests on inference and 101.4 points
the other way. Same recommendation as the brief, lower confidence.

---

### 73. Vesuvan Doppelganger: which color does it keep after another copy effect?

**Question.** Cytoshape makes the Doppelganger a copy of the red Hill Giant until end of turn. Then its upkeep ability makes it a copy of
Serra Angel, "except it doesn't copy that creature's color". Is it red or its printed blue this turn?

**Engine.** Red this turn, blue once Cytoshape ends. **Alternative.** Blue throughout.

**Found.** Nothing with two copy effects on the same Doppelganger.
- MTG Salvation, "Cloning a Doppelganger"
  (https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/262504-cloning-a-doppelganger), (search): a
  Clone of a Doppelganger copying Gray Ogre is "actually a blue creature though, since the color wasn't copied" and has "the same
  triggered ability". This is the set-up of the brief's Evil Twin case, but not its next upkeep.
- MTG Salvation, "Vesuvan Doppelganger", 2011
  (https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/292019-vesuvan-doppelganger), (search): "it will
  be blue, because that's what it was before it copied anything". Said of an ordinary Doppelganger; the words lean slightly to the
  alternative.
- Judge Classes, "Class 3 - Copying objects", Aug 2, 2017 (https://blogs.magicjudges.org/judgeclasses/english/class-3-en/), read directly: on
  effects that "retain their original values": "These effects use the phrase 'except its [characteristic] is still [value]' or 'except it's
  still [value(s)].' They may also simply state that certain characteristics are not copied."

**Check against the CR.** The brief's best argument against is the word "original" in 707.9c. That word is in the rule's first sentence,
about effects whose objects "instead retain their original values". The Doppelganger's text only says it "doesn't copy that creature's
color", which is the second sentence: "Copy effects may also simply state that certain characteristics are not copied." It has no
"original". (707.9d does group the two kinds, but only to say which abilities aren't copied.) So the color is simply left as it is when
the effect applies in layer 1a.

**Consistency with row 74.** You kept the token black and red, where an exception adds to what the copy already has. Keeping the color the
earlier copy effect gave fits that.

**Recommendation: keep. Confidence: medium.** The card says "doesn't copy", not "retains its original", so nothing resets the color to the
printed one. Same as the brief, with a better reason.

---

### 76. An illegal pick for "two cards from a single graveyard"

**Question.** For Jötun Grunt's upkeep a player picks one card from each of two graveyards, which isn't allowed. What does the engine do?

**Engine.** Keeps the first card and asks for its partner. **Alternatives.** Ignore the answer; treat it as not paying; undo the whole
action.

**Found.** This is about how a program handles a wrong answer, so no rules answer exists. The nearest official guidance is for judges:
- Annotated Infraction Procedure Guide 2.5, Game Rule Violation (https://blogs.magicjudges.org/rules/ipg2-5/), read directly: "First consider
  a simple back up"; only then the listed partial fixes, among them "If a player made an illegal choice (including no choice where
  required) for a static ability generating a continuous effect still on the battlefield, that player makes a legal choice." So the usual
  remedy is to go back and choose again, not to treat the choice as declined or choose for the player. The partial fix itself covers
  static abilities only.
- Jötun Grunt threads (search) only repeat that each age counter's two cards must come from one graveyard.

**Check against the CR.** The brief is fair. 702.24a adds that "each choice is made separately for each age counter, then either the entire
set of costs is paid, or none of them is paid. Partial payments aren't allowed." A strict replay would also let the player change the
first card or decline; the engine doesn't re-offer that.

**Recommendation: keep. Confidence: high** that it is a sound policy (it changes no legal play); no source can decide it. Same as the brief
(which said medium).

---

### 77. Two "a creature you control" values in one ability

**Question.** A made-up card: "Draw X cards, where X is the power of a creature you control. Then you gain X life, where X is the toughness
of a creature you control." One creature for both, or a choice each time?

**Engine.** A choice each time, made just before the instruction that uses it. **Alternatives.** One choice for both; or two choices made at
the start.

**Found.** No direct answer, but official rulings on close wordings agree. All three are in our data and missing from the brief:
- Kathril, Aspect Warper, Ikoria/Commander 2020 Release Notes, Apr 10, 2020
  (https://magic.wizards.com/en/news/feature/ikoria-lair-behemoths-and-commander-2020-edition-release-notes-2020-04-10), read directly: "For
  each applicable keyword, the appropriate counter may be put on any creature you control, including Kathril. The counters don't need to all
  be put on the same creature." (The card says "any creature you control" and repeats a process.)
- Dungeon Delver and similar cards (2022-06-10): "If something refers to your commander while you have two commanders, it refers to one of
  them of your choice. If you are instructed to perform an action on your commander ..., you choose one of your commanders at the time the
  effect happens." This favors choosing when each instruction is carried out, not at the start.
- You Will Know True Suffering (2024-09-20): "If you have more than one commander ..., you choose one of your commanders when the ability
  resolves to determine how much damage the ability deals."
- Searched judge forum, Cranial Insertion and forums for two untargeted choices in one spell: nothing.

**Check against the CR.** 608.2c (in the order written) and 608.2d (announced "while applying the effect") fit the engine. A small
correction to the brief: Stinging Study isn't the only card with such a value. You Will Know True Suffering ("equal to your commander's
mana value") is another. It has one phrase, so it doesn't change the row, but it's worth checking that the engine makes one choice for all
the creatures it damages.

**Recommendation: keep. Confidence: medium** (firmer than before). Official rulings treat repeated untargeted choices as separate, made when
the effect happens. Same as the brief.

---

### 84. Three players' parts damage the same creature at once

**Question.** A made-up card: "For each player, this spell deals 1 damage to each creature, then that player gains life equal to the damage
dealt this way." Three parts hit one Craw Wurm. How much did each part deal?

**Engine.** 1 each, 3 in all; extra damage goes to the first player in turn order, prevented damage comes off the last, and excess counts
once. **Alternative.** Every part counts all 3 (9 in all), or another way to share.

**Found.** Nothing. Searched "for each player/opponent" with "damage dealt this way", the same creature damaged more than once at once,
excess damage and a single source: only card lists and unrelated issues.

**Check against the CR.** The total is right: only 3 damage was dealt. Two weak points in the brief:
- It offers 615.7 as the best argument against. That rule is about "two or more applicable sources", and here there is one source, so it
  doesn't apply as written; it is only an analogy.
- It calls who gets the increase "arbitrary". For a doubling effect it isn't. With Furnace of Rath the Wurm takes 6, and
  `claim_damage` in `crates/mtg-engine/src/simultaneous.rs` gives the whole increase to the first part, so the parts count 4, 1 and 1.
  Doubling each part's 1 gives 2, 2 and 2, which is what a player would expect. Turn order is a fair tie-break only for what can't be
  split evenly.

**Recommendation: keep** the sharing and the total. **Confidence: medium** for those, **low** for the first-player rule on increases; sharing an
increase in proportion would be better if the code is touched again. No printed card reaches it, so it isn't urgent. Same as the brief
apart from that point.

## Online research: rows 87, 88, 90, 94, 96, 103, 105, 106, 107, 109 (Dec 23, 2026)

"Read directly" means I fetched the page and saw the words. "(search)" means I saw the words only as a web search quoted them.
mtgsalvation.com answers 403 to direct reads; mtgnexus.com, magicjudge.tumblr.com, cardmarket.com and outsidetheasylum.blog are
blocked by this session's network settings. CR quotes are from `data/comprehensive-rules.txt`, rulings from `data/rulings.jsonl.gz`,
older CR texts from the PDFs on media.wizards.com.

Useful for other rows: the judge forum has a working public search, better than a web search for card names:
`https://apps.magicjudges.org/forum/search/?action=search&keywords=Notion+Thief&author=&forum=73&search_in=all&sort_by=0&sort_dir=DESC&show_as=topics&search=Submit`
(forum 73 is Rules Q&A). `https://blogs.magicjudges.org/nametherule/?s=...` works too.

**Standing of the forum answers.** Daniel Kitachewsky (L3, later L4) was Rules NetRep until Sept 23, 2014, when he announced Callum Milne
as "a shiny new Rules NetRep" who had already been writing the answers of "this last month"
(https://apps.magicjudges.org/forum/topic/12795/). Nathan Long signs as Wizards.com Boards NetRep, later Magic Rules NetRep. The judge blog
says the NetRep system is "a program run by the Magic Rules Manager ... in order to spread official rules information"
(https://blogs.magicjudges.org/jotw/callum-milne-net-rep/). All read directly.

Sources that decide a row: 88, 94, 107. Decide part of one: 87, 96, 105, 106. Row 103 has weak support only; 90 and 109 have nothing direct.

---

### 87. As a permanent enters, may it choose something that is leaving at the same time?

**Question.** Eerie Ultimatum returns Phylactery Lich and Thunder-Thrash Elder together, and the Elder devours your Ornithopter. Can the
Lich put its phylactery counter on that Ornithopter? If Sutured Ghoul comes back too, can it exile the creature card just devoured?

**Engine.** Lich: yes, a counter moves nothing. Ghoul: no, that would move the card a second time.
**Alternatives.** No for both, or yes for both.

**Found.** Nothing on the Lich with devour. Two official explanations of the rule, both read directly:
- Mystery Booster Commander Edition Update Bulletin, Eric Levine, Wizards, Oct 19, 2026, on 614.13a
  (https://magic.wizards.com/en/news/announcements/mystery-booster-commander-edition-update-bulletin): "We've consolidated the former
  614.13b into this rule by allowing this rule to apply to objects entering and leaving any zone, as opposed to just objects entering the
  battlefield."
- Edge of Eternities Update Bulletin, Wizards, Aug 21, 2025, on that former 614.13b
  (https://magic.wizards.com/en/news/announcements/edge-of-eternities-update-bulletin): "This rule clarifies that the same object can't be
  chosen to change zones more than once when applying replacement effects that modify how one or more permanents enter the battlefield."
- Nearby: Callum Milne, Rules NetRep, Aug 4, 2015 (https://apps.magicjudges.org/forum/topic/19866/), read directly: a land "has already been
  chosen to be discarded to Mind Rot, and so cannot also be chosen to be discarded for the Moxodon's ability."
- Searched: Phylactery Lich with devour; Eerie Ultimatum with devour and as-enters choices; 614.13a "entering or leaving any zone"; the forum
  for Phylactery, devour, Ghoul, "sacrifice as enters", "simultaneously enter".

**Check against the CR.** The brief's reasoning holds and is now stronger: the words "or leaving any zone" are the old "not chosen to change
zones more than once" rule folded in, so they are about choosing things to move. For the Ghoul there is a second reason the brief omits:
614.12a has the choice made "before the permanent enters the battlefield", when the devoured creature isn't yet a card in the graveyard.

**Recommendation: keep. Confidence: high for the Ghoul, medium for the Lich.** Wizards' own account of the new words ties them to choosing
an object to change zones twice, which a counter doesn't do. Same as the brief, more confident on the Ghoul.

---

### 88. Does a failed draw from an empty library count as "the first card they draw"?

**Question.** Your opponent has Platinum Angel and an empty library. Their draw-step draw gets nothing, then Howling Mine tells them to draw
again. Does your Notion Thief take that second draw?

**Engine.** No: no card was drawn, so the next draw is still the first. **Alternative.** Yes: the failed draw was the first.

**Found.** Not the empty-library case itself, but an official answer to how these words are read.
- Callum Milne, Rules NetRep, Jan 6, 2017 (https://apps.magicjudges.org/forum/topic/32345/), read directly. Asked whether the words mean the
  turn-based draw or "should ... be read literally", he answered: "Notion Thief's ability should be interpreted literally: if the card being
  drawn would be the first card that player would draw during their draw step, the Thief's ability does not apply. It doesn't matter why that
  card's being drawn. If you dredge your normal draw with a Howling Mine on the battlefield, your opponent's Notion Thief will not steal your
  Howling Mine draw, because it's the first card you're drawing during your draw step."
- An official ruling the brief lacks, Gollum, Scheming Guide (2023-06-16): "That means you'll draw a card, or more accurately, attempt to draw a
  card from your empty library and therefore (usually) lose the game." It separates drawing from attempting to draw.
- Searched: Notion Thief, Hullbreacher, Orcish Bowmasters, Narset, Alhammarret's Archive and Chains of Mephistopheles with an empty library,
  "failed draw", Platinum Angel, Laboratory Maniac.

**Check against the CR.** 121.1 and 121.4 still read as the brief quotes them. The brief's best argument against, the Chains of
Mephistopheles ruling ("a player's normal card draw ... is exempt"), loses its force: the NetRep rejects tying the exemption to the normal draw.
614.11 and 121.6a only say that replacement effects apply to such a draw, not that a card was drawn.

**Recommendation: keep. Confidence: high.** The words count cards actually drawn, and here none was. Same as the brief, more confident.
The independent replacement-effects reference reads it the other way and should be noted as differing.

---

### 90. "Each land played this way enters tapped" with a land that replaces its own entering

**Question.** Lightstall Inquisitor exiled your Heart of Yavimaya and you play it from exile. The Inquisitor says it enters tapped; the Heart
says "sacrifice a Forest instead. If you do, put this land onto the battlefield." Do you order the two, and is the Heart tapped?

**Engine.** You order them. "Tapped" first: the Heart's effect discards it and the Heart enters untapped. The Heart's effect first: it enters
tapped. **Alternatives.** Always tapped, or always untapped.

**Found.** Nothing on the Inquisitor or on Kismet-type effects with these lands. But a close parallel tests the engine's first order:
Vesuva ("You may have this land enter tapped as a copy of any land on the battlefield") copying Lotus Vale. There too, one effect modifies how the
land enters, then the Vale's "instead" applies.
- Cranial Insertion, Aug 9, 2021 (https://www.cranial-insertion.com/article/3606), read directly: "After you apply Vesuva's replacement effect,
  it acquires Lotus Vale's replacement effect, which now applies to the event of it entering the battlefield, so you have to sacrifice two lands in
  order to put it onto the battlefield."
- Ask a Magic Judge, 2018 (https://magicjudge.tumblr.com/post/171603847055/when-using-a-vesuva-to-copy-a-lotus-vale-do-you) (search): "you'll have to
  sacrifice two untapped lands for your Vesuva/Lotus Vale to enter the battlefield."
- A forum post by a DCI judge, 2008, on Scapeshift fetching Lotus Vale
  (https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/264119-lotus-vale-tapped-into-play) (search): "Lotus Vale's
  ability creates an effect that modifies an event, which happened as a result of the instruction of Scapeshift. The instruction of the spell, the
  effect itself, isn't ever modified." Two search summaries give the thread's conclusion as tapped, one as possibly untapped, so I rely only
  on the quoted words.
- Callum Milne, Rules NetRep, Jan 6, 2017 (https://apps.magicjudges.org/forum/topic/31843/), read directly: "to 'apply' a replacement effect is not to
  perform the actions it describes, but instead to modify the set of instructions you're about to carry out."
- The ordering of tapped and untapped effects is confirmed again by the Star Trek Release Notes, Oct 30, 2026, on Warp Speed
  (https://magic.wizards.com/en/news/feature/star-trek-release-notes), read directly: "you choose
  the order in which that ability's effect and Warp Speed's effect apply."

**Check against the CR.** The part about order is right (614.1d, 616.1, 616.1e; the Heart's effect isn't a self-replacement effect under 614.15, so
nothing forces it first). The part about losing "tapped" is weak. 614.5 only stops the tapped effect from applying a second time; it doesn't say that
what it already did is lost. If the Vale's or Heart's "instead" did wipe out earlier changes, Vesuva would pay two lands and arrive as a plain Vesuva,
because 616.1c makes the copy effect apply first and 614.5 bars it from applying again. The answers above treat it as arriving as a Lotus Vale. (That step
is my inference; none of them discusses what is lost.)

**Recommendation: switch in part. Confidence: low to medium.** Keep "enters tapped" as a replacement effect the player orders against Spelunking,
Archelos and the like (high confidence). But let the Heart enter tapped in either order when nothing untaps it: its own "instead" adds a price for
entering and shouldn't erase a change already made. **Differs from the brief** (keep, medium).

**Worth testing.** Vesuva entering as a copy of Lotus Vale or Heart of Yavimaya: I found no engine test with both. The Vale's effect is a fresh
"move this to the battlefield" (`oracle/patterns/replacement_bodies.rs`, `enter_only_if_sacrificed`), so the copy may be lost. I ran nothing.

---

### 94. Awe Strike on a trampler: one life gain or one for each recipient?

**Question.** Awe Strike prevents 6 damage from an attacking trampler, 2 to your blocker and 4 to you. Do you gain 6 once, or 2 and 4?

**Engine.** 6, once; Ajani's Pridemate gets one counter. **Alternative.** Two gains, two counters.

**Found.** An official answer on the same structure, and a CR example the brief missed.
- Callum Milne, Rules NetRep, Feb 10, 2015, on Channel Harm (https://apps.magicjudges.org/forum/topic/15946/), read directly: "Since combat damage is
  simultaneous, there is only one instance of the event 'damage (being) dealt to you and permanents you control (…) by sources you don't control' to be
  found. When you apply a Channel Harm to that one event, it will prevent all of the applicable damage ... one of the 3/3s will be dealt 6 damage by the
  Channel Harm that targeted it ... It doesn't matter if one or both of the 3/3s is blocked." So damage to a player and to a blocker is one instance, with one
  follow-up for the whole amount.
- CR 120.4d, second example, is about Awe Strike itself: "Awe Strike's effect is applied, so the damage event becomes [5 damage is dealt to the
  defending player, the defending player gains 5 life]."
- Searched: Awe Strike, Reverse Damage, Samite Ministration, Comeuppance and Channel Harm with several recipients and with Pridemate.

**Check against the CR.** 615.8 (prevent "the next instance of damage from that source") and 615.13 ("applied to one or more simultaneous damage
events") agree. The brief says no source covers several recipients; the Channel Harm answer does.

**Recommendation: keep. Confidence: high.** Simultaneous damage is one instance, whoever receives it, and Awe Strike has one instruction to gain life.
Same as the brief, more confident.

---

### 96. May the engine always apply cost reductions in the cheapest order?

**Question.** With Morophon (naming Hydra) and Aang, Master of Elements, the order of reductions changes what Hydroid Krasis costs. May the engine
take the cheapest order without asking?

**Engine.** Cheapest order, never asks. **Alternatives.** (A) Ask when it matters. (B) The order the effects arrived in.

**Found.** An official answer that the dearer order is legal.
- Nathan Long, Wizards.com Boards NetRep, Jan 22, 2015, on Power Artifact with Ghostfire Blade (https://apps.magicjudges.org/forum/topic/15603/), read
  directly: "The player gets to choose the order to apply the effects. If you want to do things smart, you'll apply Power Artifact first, then the effect
  from the Blade to make the cost 0. If, for some reason, you want to apply the Blade first, then the cost is reduced to 1, then Power Artifact won't really
  do anything since it can't reduce the cost to below 1."
- Simon Matthee, The Name of the Rule, May 2, 2025 (https://blogs.magicjudges.org/nametherule/convoke-trinisphere-phyrexian/), read directly, about a different
  hypothetical, raises a reason to want the dearer cost: "Can I choose that {2/U}{2/U}{2/U} reduced by {U}{U}{U} doesn't automatically become nothing if my
  opponent controls Vexing Bauble?"

**Check against the CR.** 601.2f says "the player may apply them in any order". The brief's claim that the cheapest order is what a player wants "except to
spend extra mana on purpose" understates the exception. Example: an opponent has Vexing Bauble ("Whenever a player casts a spell, if no mana was spent to cast
it, counter that spell"). You cast Hydroid Krasis with X = 5, {5}{G}{U}. Morophon first leaves {5}, then Aang takes it all: {0}, and the Krasis is countered.
Aang first takes {G}{U} and three generic, leaving {2}, and it resolves. The engine's policy forces the countered line. Lavinia, Azorius Renegade; Boromir, Warden
of the Tower; Roiling Vortex; and Nix punish a free spell too, and "if five or more mana was spent" cards reward spending. The converge ruling doesn't help the
engine: it forbids ignoring a reduction, not ordering them.

**Recommendation: switch to (A), asking only when the orders give different totals, with the cheapest as the default. Confidence: medium.** The rules and a
NetRep give the player this choice, and it can decide whether the spell resolves; the question would come up rarely. **Differs from the brief** (keep, medium).
If the policy stays, the entry should name the Vexing Bauble case as its cost. (B) is wrong either way.

---

### 103. Was Lotus Vale "played" when its own effect puts it onto the battlefield?

**Question.** You play Lotus Vale and sacrifice two untapped lands. Do Horn of Greed and City of Traitors trigger, and does Deep Gnome Terramancer not?

**Engine.** It was played: Horn draws, City is sacrificed, Terramancer doesn't trigger. **Alternative.** It was put there by an effect, so not played.

**Found.** No official answer on Lotus Vale.
- The forum answer already recorded for row 104 is about this very card: "you took the action of playing a land and that's what City of Traitors cares about"
  (https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/281016-lotus-vale) (search).
- Newer official wording the brief lacks, Horn of Greed in the Marvel Super Heroes Release Notes, 2026
  (https://magic.wizards.com/en/news/feature/marvel-super-heroes-release-notes), read directly: "Horn of Greed's ability triggers whenever a player plays a land using
  the special action of playing a land. Lands that enter under a player's control due to effects other than taking the special action of playing a land won't cause
  Horn of Greed's ability to trigger." It makes the special action the test, which you took. The Name of the Rule calls it "an imprecise version" that hasn't
  replaced Gatherer's ruling (https://blogs.magicjudges.org/nametherule/uub-msh/).
- Searched: Lotus Vale and Scorched Ruins with City of Traitors, Horn of Greed, Fastbond, Burgeoning and Deep Gnome Terramancer.

**Check against the CR.** The brief's reasoning holds. 305.4 and 701.18a contrast playing with being put down "as the result of a spell or ability" instead of the
special action; here the action was taken and only its result replaced.

**Recommendation: keep. Confidence: high.** The user has decided that the land is played even when it never arrives (row 104), so it must be played when it does
arrive. Same as the brief, more confident because of row 104.

---

### 105. When is a revealed library card "reordered"?

**Question.** Temporal Aperture revealed your top card and lets you play it. You scry 1 and leave it: can you still play it? What if you scry 2 and put both back as
they were?

**Engine.** Scry 1: yes. Scry 2: no, because placing two or more cards reorders them all. **Alternatives.** (a) No in both. (b) Yes in both.

**Found.** An official answer to the scry 2 case, and an earlier one from the same person that points the other way.
- Daniel Kitachewsky, L3, Rules NetRep, Feb 19, 2014, on Courser of Kruphix and a scry 2 (https://apps.magicjudges.org/forum/topic/8535/), read directly. Asked "if I put
  the same card back on top of the libary, is it a new game object?", he answered: "Since cards have been manipulated and the opponent can't tell that the same
  physical card has been put on top, the top card is a new object."
- The same NetRep, Dec 12, 2013, on Skill Borrower and Sensei's Divining Top (https://apps.magicjudges.org/forum/topic/7236/), read directly: "the top card never ceases to be
  revealed, so all players get to know if it changes to another card or not ... If the same card is left on top, Skill Borrower has the same ability; otherwise, it has
  a new ability." This is reading (b).
- Both came before the rule. 701.20d was new in the Kaladesh update (then 701.14c): Kaladesh Update Bulletin, Eli Shiffrin, Wizards, Sept 30, 2016
  (https://magic.wizards.com/en/news/feature/kaladesh-update-bulletin-2016-09-30), read directly. It explains only shuffling and doesn't define "reordered".
- An old forum thread on Temporal Aperture and Divining Top (search) reports an "official" answer that the top card is a new object "regardless of how you rearrange (or
  leave) the cards" (https://www.mtgsalvation.com/forums/magic-fundamentals/magic-rulings/magic-rulings-archives/294059-temporal-aperture-and-sdt).

**Check against the CR.** The brief's reason (the order is chosen in secret, 401.4) is the NetRep's own reason. It also separates the two cases: with one card there is
nothing to hide, since everyone sees whether it goes to the top or the bottom.

**Recommendation: keep. Confidence: high for two or more cards, medium for a single card.** The later NetRep answer is on exactly the scry 2 case and gives the engine's
result and reason. Same as the brief. The entry should record the 2013 answer as the evidence for (b).

---

### 106. Do cards you only looked at become new objects when put back?

**Question.** You look at four cards with Sage Owl and put them back in any order. Are they new objects, as revealed cards would be?

**Engine.** No, recorded as a deviation. **Alternative.** Yes, by the letter of 701.20e with 701.20d.

**Found.** The official explanation of both rules, which shows the letter is intended.
- Kaladesh Update Bulletin, Eli Shiffrin, Wizards, Sept 30, 2016 (https://magic.wizards.com/en/news/feature/kaladesh-update-bulletin-2016-09-30), read directly. On 701.14c (now
  701.20d): "What happens if you're looking at a card in a library and the library's shuffled? How can you possibly randomize the card's position in the library while
  still looking at it? Now we know. You can't look at it anymore. Oh, wait, this rule only applies to 'revealing' cards. Let's fix that." On 701.14d (now 701.20e): "This
  rule defines 'look' as a one-player-sees variation of 'reveal' so that all of the various rules for revealing cards apply to looking at cards without having to repeat
  every one of those rules."

**Check against the CR.** The brief treats this as the letter of the rule against an open question of intent. It isn't open: looking was the very case the rule was
written for. The engine is wrong in principle, and only the lack of any visible effect excuses it. I didn't repeat the brief's search for a card that would show
the difference.

**Recommendation: keep as a listed deviation. Confidence: medium.** The source decides the rule (against the engine), not whether tracking it is worth the work; with no
card that shows the difference, it isn't. Reword the entry: a known departure from the intended rule, not a doubtful reading. Same result as the brief, different grounds.
One thing to check: that a player's view of a looked-at card ends when the library is shuffled, which is the bulletin's actual point.

---

### 107. Can a mutate pile containing a meld card be turned face down?

**Question.** Your Gemrazer mutated over your Graf Rats, a meld card, and Ixidron turns all other creatures face down. Does the pile turn face down?

**Engine.** No. **Alternative.** Only the top card counts, so with Gemrazer on top it does.

**Found.** The CR itself used to answer this, and Wizards says the answer wasn't meant to change.
- CR of Apr 17, 2020 (Ikoria), 721.2j, and CR of Feb 18, 2022, 723.2j, the same words, both read directly
  (https://media.wizards.com/2020/downloads/MagicCompRules%2020200417.pdf, https://media.wizards.com/2022/downloads/MagicCompRules%2020220218.pdf): "A face-up merged permanent
  that contains a double-faced card or meld card can't be turned face down." In those texts meld cards also weren't double-faced cards (712.1b and 713.1b).
- Mystery Booster Commander Edition Update Bulletin, Eric Levine, Wizards, Oct 19, 2026
  (https://magic.wizards.com/en/news/announcements/mystery-booster-commander-edition-update-bulletin), read directly: meld cards were moved under double-faced cards in 2023, when "No
  other functional changes were made to meld cards due to this recategorization"; now "reverting the change we made in 2023 ... No other functional changes were made to the rules
  governing meld cards with this release."

**Check against the CR.** The brief is right, and its guess that "nothing suggests the result was meant to change" is now documented. The words "or meld card" weren't needed while meld
cards counted as double-faced, and nobody put them back in 731.2j when they were split off again.

**Recommendation: keep. Confidence: high.** The rule said so outright whenever meld cards were a separate group, and Wizards states that this split changed nothing else. Same as the
brief, more confident.

---

### 109. Volrath's Shapeshifter with a card that has no mana cost

**Question.** Dryad Arbor (no mana cost, green color indicator) is on top of your graveyard. What are Volrath's Shapeshifter's mana cost and color?

**Decided Nov 5.** It keeps {1}{U}{U} and adds the green indicator: mana value 3, blue and green. **Reading not offered then.** No mana cost: mana value 0, only green.

**Found.** No answer on a card with no mana cost.
- Simon Matthee, The Name of the Rule, Aug 20, 2026 (https://blogs.magicjudges.org/nametherule/intrinsic-abilities/), read directly: "If a text-changing effect sets an object's full text,
  it overwrites almost all the object's characteristic values; one exception are abilities not derived from the object's rules text ... this is another case of giving the object a new
  'identity'". A judge-blog author, not an official answer. It favors the unoffered reading but doesn't discuss missing characteristics.
- Two forum answers about the card (Kitachewsky 2013, https://apps.magicjudges.org/forum/topic/6393/; Scott Marshall 2018, https://apps.magicjudges.org/forum/topic/41272/), read
  directly, don't touch the mana cost.
- Searched: the card with Dryad Arbor, Asmoranomardicadaistinaculdacar, "no mana cost", "full text", "undefined characteristics"; and for where the 2004 ruling came from.

**Check against the CR.** The brief shows the 2004 ruling for the decision and 612.6 against it, but leaves out two texts that also favor the unoffered reading:
- The card's reminder text: "(This creature has that card's name, mana cost, color, types, abilities, power, and toughness.)" Blue and green isn't Dryad Arbor's color.
- Another 2004 ruling on it: "If the top card in your graveyard is a creature card, this card uses the listed characteristics, including color and any other types."

Also, 202.1b treats having no mana cost as a definite state ("Some objects have no mana cost. This normally includes all land cards"), so it is arguable whether it is "undefined" at all.
For the decision: the ruling about undefined characteristics is official, is still in the data, and says plainly that the Shapeshifter "uses the characteristic from its own card".

**Recommendation: ask the user again, with a slight lean to switching to no mana cost, mana value 0, only green. Confidence: low.** The rule, the reminder text and the ruling on color all give
that result; one 2004 ruling gives the other. **Differs from the brief** (confirm, medium). If the user would rather let the specific ruling win, the current decision is defensible.

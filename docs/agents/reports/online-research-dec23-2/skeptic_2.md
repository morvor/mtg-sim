# Skeptic check 2 (Dec 23, 2026)

How to read this. Every quote was opened and read today unless marked (search). CR = data/comprehensive-rules.txt (Nov 6, 2026). A card name with a date is a Wizards ruling from the repo's data; "new" marks a source the researcher
didn't have. CI = Cranial Insertion, weekly judge column, https://www.cranial-insertion.com/article/NUMBER. NetRep = a judge whose answers Wizards treated as official.
Nothing was built or run: what the engine does is read from its code and tests. For case 1 a small script copies the two reduction functions and compares them with the rules for every set of colors.

## 1. `hybrid-half-for-a-reduction`: CONFIRMED (certain)
- **Question.** Stormcatch Mentor makes sorceries cost {1} less. With only blue and red mana, what does Riverwheel Sweep {2/U}{2/R}{2/W} cost? **Now** 4 mana. **By the rules** 3: you announce {U}{R}{2} first, then {1} comes off.
- **Are ordinary castings overcharged? Yes.** "{1} less" runs `reduce_generic_and_hybrid` (`cost_rules.rs`), which turns the first {2/color} symbol in printed order into {1}, whatever colors you have. The check for whether a spell can be
  cast uses the same total, so with exactly three lands the Sweep isn't even offered. It goes wrong when you can make the first symbol's color but not both others: 3 of the 7 color sets, always by one mana. With all three colors the price is right; it never charges too little.
- **For.** CR 601.2b, 601.2f. Reaper King (2008-05-01): "only if you've chosen a method of paying for it that includes generic mana". CI 2150, Callum Milne (NetRep), Dec 5, 2016: "you decide which half of each of those hybrid symbols you're going
  to pay before determining how other effects that modify the cost will apply". CI 4386, Justin Hovdenes (judge), Apr 21, 2025, lists 8 ways to pay for Dragonclaw Strike with {2} less; the engine allows 4 of them.
- **Against.** Nothing but the extra questions. The reason given to the user ("never the worse choice") is wrong.
- **Reach.** 13 cards: ten Standard-legal ones from Tarkir: Dragonstorm (seven verified), Reaper King, The Reaper, King No More, Karn, Gilded Guardian; each with any cost reducer that fits it. Two-color decks playing them meet this. Also Leyline of the Guildpact with Defiler of Vigor, uncastable from W, B and R.
- **Cleaner form.** Announce the halves where Phyrexian symbols already are (601.2b), asking only when a reduction or a minimum cost applies, and let the can-it-be-cast check try each half. The user's Dec 23 answer on row 29 (a {2/G} paid with {G} counts as one mana for Trinisphere) needs the same step. The comparison tool `costs-diff` can't see the fault: it checks that the engine's totals are legal and the cheapest one low enough, not that every legal total is on offer.

## 2. `cast-grant-have-after-cast`: CONFIRMED (certain)
- **Question.** You cast a spell with Treasure mana, so Shadow the Hedgehog gives it split second. Then you sacrifice Shadow to Ashnod's Altar. Does the spell still have split second? **Now** yes; and a spell already on the stack when Shadow arrives doesn't get it. **Proposed** no; and it does.
- **For.** Lorwyn Eclipsed Update Bulletin, Eric Levine (Wizards), Jan 9, 2026, https://magic.wizards.com/en/news/announcements/lorwyn-eclipsed-update-bulletin, on the same wording: "the creature spell lost offspring when Zinnia left the battlefield". Lake Silencio (2023-10-13): "its ability no longer gives spells split second". CR 611.3a-b.
- **New, and it covers both halves:** Cast Through Time (2010-06-15) "needs to be on the battlefield as the spell _finishes_ resolving"; if Warp World puts it onto the battlefield while resolving, "Warp World will rebound".
- **Against.** Nothing. The user kept this as a simplification, to be revisited once Shadow was supported. The Nov 5 question said it wasn't; it had been since Oct 28. So the revisit was already due, and the change doesn't go against what the user decided.
- **Reach.** One card (Shadow, not in default games). Rare.
- **Narrower form.** Do it only for abilities that work on the stack alone (in practice split second). Leave blitz whole: read to the letter, 611.3d keeps only blitz's haste and card draw, so killing Henzie in response would also remove its "sacrifice it" part. That play is far more common than Shadow's.
  Wizards meant the permanent to "continue to have blitz" (Jess Dunks, June 1, 2022, https://archive.ormos.uk/en/articles/feature/2022/06-01-comprehensive-rules-changes). For the same reason keep blitz when Henzie is sacrificed during the casting.

## 3. `if-you-do-any-number-removed`: CONFIRMED (about 90%)
- **Question.** Tetravus: "you may remove any number of +1/+1 counters from this creature. If you do, ..." You say yes and remove zero. Did you do it? **Now** no. **Proposed** yes.
- **For, new.** Sanctum of Calm Waters (2020-06-23), "you may draw X cards ... If you do, discard a card", with X at 0: "you may choose to draw zero cards and discard one, or you may choose not to draw zero cards and not discard a card."
  Halo Forager (2023-04-14), "you may pay {X}. When you do": "X can be 0." The engine follows both (`r_p145_permanents.rs`, `r_p128_reflexive.rs`), so it contradicts itself here. Also CR 107.1c and 118.12.
- **Against.** Removing nothing doesn't sound like doing it, and no ruling has these exact words. But when Wizards wants at least one, newer cards say so: "When you discard one or more cards this way" (Borborygmos and Fblthp).
- **Reach.** No printed card plays differently; one test with a made-up card changes.
- **Narrower form.** Only an optional action where the player says yes and picks zero. Not "exile up to one target creature card ... If you do" with no target chosen: no source says that counts, and Uchuulon would copy itself every turn for nothing (also Mirkwood Nurturer, Jacob Frye).

## 4. `x-in-a-cost-equal-to-a-cards-mana-cost-is-0`, encore only: REFUTED, keep X = 0 (about 75%)
- **Question.** Araumi of the Dead Tide gives Hangarback Walker {X}{X} encore for its mana cost. May you pay more than {0}? **Now** no. **Proposed** yes, for encore only.
- **For the change.** Araumi (2020-11-10, still on Gatherer): "you can choose any value for X, but the value you choose won't apply to the tokens that are created." CI 1037, Carsten Haese (former judge), Sept 16, 2013, on scavenge: "Yes, you can pay more than {G}{G} if you really want to".
- **For 0.** CR 107.3h: told to pay an object's mana cost, "the value of X is treated as 0 unless the object is a spell on the stack". **New:** Back from the Brink (2011-09-22), whose text is Araumi's reminder text ("Exile a creature card from your graveyard and pay its mana cost"): "X is considered to be zero."
  RulesGuru 659 (judge-reviewed), on that card: "He does not have the ability to pay more than {0}. (107.3h)", https://rulesguru.org/?659RGBwnIII1wEoLhGG. Varolz (2013-04-15) and Young Deathclaws (2024-03-08, the newest): "X is 0."
- **Weighing.** One ruling against the rule's words and three rulings on the same instruction. Splitting encore from scavenge would follow one outlier.
- **Reach.** Araumi and Wire Surgeons, neither in default games. Overpaying buys nothing, except with cards that count mana spent or look for {X} in the cost.
- **Register.** Add Back from the Brink, RulesGuru 659, Wire Surgeons and Naktamun. Drop the guess that Araumi's ruling was copied from flashback cards by mistake: CI 1037 shows judges held that view.

## 5a. Priority Boarding's second sentence (premise of `linked-this-way-includes-copies`): CONFIRMED (about 95%)
- **Question.** You roll a die. An opponent destroys Priority Boarding with its trigger on the stack. You still reveal the top card, and it's cheap enough. May you exile and play it? **Now** no. **Proposed** yes.
- **For.** CR 603.12: abilities that trigger "“when [something happens] this way.”" are made by the resolving ability. Trigger Happy (2022-10-07, same set): these "occur in the middle of a paragraph". Explosion of Riches (2020-11-10) calls "Whenever a card is drawn this way" a "reflexive triggered ability".
  Savai Thundermane (2020-04-17), source gone: it "will still trigger".
- **New.** Judges' Rules Tips, Trevor Nunez, Dec 19, 2018, https://blogs.magicjudges.org/rulestips/2018/12/dream-eaters-reflexive-trigger/: "if it’s part of the same block of text, it’s the same ability. This means that if someone kills your Dream Eater in response to the Surveil 4 trigger, you still get to bounce something!"
- **Against.** Nothing. The Nov 4 recommendation said the engine departed from a ruling; there is no such ruling.
- **Reach.** One verified card, only when it leaves or loses its abilities in response. Rare.
- **Form.** Make it a reflexive trigger again, one that works after the enchantment has left (before Nov 4 it didn't either). The entry's answer on copies stays; its reason changes.

## 5b. `counter-choice-excludes-what-cant-have-them`, the extension: bolster CONFIRMED (about 80%); Eye of Doom JUDGMENT, lean the same way (about 65%)
- **Question.** You bolster, and your one creature with the least toughness is Melira's Keepers, which can't have counters. Is it the chosen creature? **Now** nothing is chosen. **Proposed** it is, and gets no counters. Optimus Prime, Autobot Leader shows it: "bolster 2. The chosen creature gains trample".
- **For.** CR 701.39a has two steps: "Choose a creature you control with the least toughness ... Put N +1/+1 counters on that creature." Amass is written the same way, and there it's "the creature you chose, whether or not it received counters" (701.47c).
  The same form with destroying: Metzali (2018-01-19), "A creature with indestructible can be chosen at random. It won't be destroyed."; Zoe Stephenson (NetRep), Apr 8, 2007, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/SMuTzwvvWJQ: "it would be fine to choose the Stuffy Doll"; Eli Shiffrin, CI 1226 (Mar 10, 2014).
- **Against.** Bolster's own ruling (Optimus Prime, 2022-10-14) is worded as one step: "put two +1/+1 counters on the creature with the least toughness". Nobody was found answering for bolster or Eye of Doom by name.
- **Eye of Doom** ("chooses a nonland permanent and puts a doom counter on it"; also Mikey & Mona) is one sentence, so the case is weaker.
- **Reach.** Bolster: only Optimus Prime shows it, and only with Melira's Keepers, Tatterkite, Solemnity or the like. Ordinary games don't meet it. The rest of the entry (Agitator Ant, "put a counter on a creature you control", Promise of Loyalty) is right.

## 5c. `impossible-choice-options-not-offered`, the "partly possible" clause: CONFIRMED (about 95%)
- **Question.** "Discard two cards or sacrifice a creature", with one card in hand and a creature. May you choose to discard? **Now** yes, and you discard the one card. **Proposed** no, while the other option can be done.
- **For.** Remorseless Punishment (2016-01-22): "The player can’t choose to discard two cards unless they have at least two cards in hand." Phantasmagorian (2013-07-01), the same for three. CR 701.17b on milling too many: "If given the choice to do so, they can’t choose to take that action"; 121.2b on drawing.
  Callum Milne (NetRep), May 4, 2019, https://apps.magicjudges.org/forum/topic/49953/: "they cannot choose an option that's illegal or impossible to perform".
- **Against.** Carsten Haese, comment on CI 1392, Sept 8, 2014: "For an effect, impossible+possible equals possible." That is about an option made of two different actions; keep the user's answer for those.
- **Reach.** No card today. Only Remorseless Punishment and Worms of the Earth have such an option, and the engine already asks for the full number there.
- **Form.** In `impossible_options.rs`, a discard or sacrifice of N is impossible with fewer than N to give, not only with none.

## 6a. `reflexive-per-counters-put`, the shortfall: CONFIRMED (about 90%)
- **Question.** Craig Boone: "put two quest counters on Craig Boone. When you do, ...". An opponent's Vorinclex, Monstrous Raider makes it one. Does the second ability trigger? **Now** yes, once. **Proposed** no.
- **For.** Craig Boone (2024-03-08): it triggers "when you put two quest counters on Craig Boone this way". **New:** Dimension X Pizzasaur (2026-01-27), the only other such card: "when you put two +1/+1 counters on the target creature this way".
  The same form falling short: Wick's Patrol (2024-07-26), "you'll mill as many cards as you can, but the reflexive ability won't trigger"; The Royal Scions (2019-10-04), drawing fewer than four, "doesn't trigger".
- **Against.** Dream Eater (2018-10-05) triggers on surveilling fewer than four cards, but surveil has its own rule for that (701.25d). No ruling on counters falling short.
- **Reach.** Two cards, and only against Vorinclex, the one card found that lowers these numbers. Not in ordinary games.
- **Cleaner form.** Drop the exception and keep the rest of the user's rule: once for every N put, rounded down. One of two is then zero times. Same for tokens, where no card can show it.

## 6b. `end-of-combat-on-your-next-turn-without-combat`: JUDGMENT, lean to the change (about 80%)
- **Question.** Brazen Cannonade: "Until end of combat on your next turn, you may play that card." You're made to skip combat that turn. Can you still play it in the second main phase? **Now** yes, until the turn ends. **Proposed** no: it ends with the first main phase.
- **For.** CR 506.8e, on spells castable only before a point in a combat that is skipped: "only before the precombat main phase ends". CR 505.1a: the later main phase is still a postcombat one, "This includes the second main phase of a turn in which the combat phase has been skipped", so the end of combat has been passed.
  **New:** Mandate of Peace (2019-08-23): as the game "skips straight to the postcombat main phase", effects that last until end of combat "expire".
- **Against.** No rule or answer names this duration, and 614.10a ("Anything scheduled for a skipped step, phase, or turn won’t happen") could even make it last longer. The entry's own reason ("no such moment exists") doesn't hold.
- **Reach.** One card, and only when something makes you skip combat (Empty City Ruse, Stonehorn Dignitary). Practically never.
- **Form.** End it as the postcombat main phase begins; that covers turns with and without a combat.

## 7a. `alteration-host-of-two-types`: CONFIRMED (about 90%)
- **Question.** Wild Growth is on an animated Treetop Village. Can Enchantment Alteration move it to a Forest? **Now** no: the host counts as a creature, so Wild Growth can go nowhere. **Proposed** yes: to another creature or another land, the caster's choice.
- **For.** CR 205.2b: "Such objects satisfy the criteria for any effect that applies to any of their card types." The older card text, quoted Sept 10, 2002, https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/WQBqXJYIbGI: "from one creature to another or from one land to another".
  Aminatou's Augury ("a spell of that type", 2018-07-13): "you may cast it as either of those types". Forge and XMage allow both.
- **Against.** Only that "that type" is singular. No source takes the first type named. No source answers this case by name either (rulings back to 1994, judge columns, forum, newsgroup, web searched).
- **Reach.** One card (not in default games), with an Aura on a land creature. Very rare.

## 7b. `mdfc-back-face-up-enters-transformed`: REFUTED, keep "yes, you draw" (about 80%)
- **Question.** You control Corruption of Towashi and play the back-face land of a modal double-faced card. Did a permanent enter transformed, so that you draw? **Now** yes. **Gatherer's ruling** says no.
- **For the engine.** CR 701.27h: a transformed permanent is "a double-faced permanent on the battlefield with its back face up"; 712.2 explains "transformed" as "(with its back face up)". Five Spider-Man cards (2025-09-19) say of a modal card "it will enter transformed": the opposite of the sentence on Gatherer.
- **Against.** Gatherer today, https://gatherer.wizards.com/MOM/en-us/53/corruption-of-towashi: "modal double-faced permanents can't enter transformed, even if they enter with their back faces up." CI 3987 (2023) agrees, under the old rule.
- **Why that ruling doesn't count for more.** Its edit in December 2025 only swapped a term. The Name of the Rule (Simon Matthee, unofficial), Dec 17, 2025, https://blogs.magicjudges.org/nametherule/december-2025-uub/, naming this card: "many rulings still state that modal double-faced cards cannot transform or enter transformed."
- **Reach.** One card (not in default games), but beside it every modal land played by its back face counts.
- **Register.** Replace "no post-update ruling on it" with these facts. Worth reporting to Wizards.

## 8. Row 40, the Hero of Bretagard and Ranar half: CONFIRMED, ask the user again and recommend "it triggers" (about 80%)
- **Question.** You control Hero of Bretagard ("a spell or ability you control exiles one or more permanents") and Rest in Peace. A creature dies in combat and is exiled instead. Does Hero get a counter? **Now** no. **Proposed** yes.
- **For, new.** CR 614.14 and 607.2b speak of an ability that "generates a replacement effect which causes one or more cards to be exiled". Valentin, Nemata and Head of the Hunt say that a creature that "would die, exile it instead. When you do, ...": the ability's controller exiles it, whatever killed it.
  Their rulings: "both Nemata and another effect are trying to exile it instead". So today, with Hero and Head of the Hunt, the engine makes a Wolf because you exiled the creature, and gives Hero nothing because no ability of yours did.
- **Also for.** Jess Dunks (Wizards), June 18, 2021, https://magic.wizards.com/en/news/announcements/oracle-changes-2021-06-18: the text was changed "to match that of Elemental Expressionist", whose own change was about who exiles "when replacement effects get involved" (Apr 20, 2021). CI 3498, Haese, Mar 8, 2021, on the printed text: "You're doing the exiling, so your Hero of Bretagard's ability triggers."
- **Against.** Hero's own ruling (2021-06-18) says the new text "doesn't care which player is exiling the cards and permanents", only whether "you controlled the spell or ability that exiled them". So Haese's answer no longer settles it; whether Rest in Peace's ability is what exiles does, and the CR phrase above says it is.
  Umbra armor (2024-06-07): "Umbra armor doesn't destroy the Aura; rather, it changes the effects of the spell or ability." The engine extends this to every replacement effect. A comment on XMage issue 7572 thinks the new text excludes Rest in Peace (search).
- **Reach.** Hero and Ranar, with Rest in Peace, Kalitas and similar cards, all in default games. After case 1 the likeliest of these to come up.
- **Narrower form.** Only for "exiles": also count the ability whose replacement effect does the exiling. Keep what triggers now, and leave Psychogenic Probe, Widespread Panic and Sacred Ground ("causes") as the user kept them. Two smaller questions stay open: your Murder under an opponent's Rest in Peace, and exiling as a cost.

## Table

| Case | Now | Proposed | Verdict | Sure | Cards; ordinary games? |
|---|---|---|---|---|---|
| 1 hybrid halves and reductions | first {2/color} symbol is reduced | player announces halves first | CONFIRMED | certain | 13 cards and any fitting reducer; yes |
| 2 Shadow the Hedgehog | split second stays after Shadow leaves | ends with Shadow, reaches spells on the stack | CONFIRMED, leave blitz alone | certain | 1; rare |
| 3 "if you do" with zero | not done | done | CONFIRMED | 90% | 0 |
| 4 encore's X | X is 0 | any X for encore | REFUTED, keep | 75% | 2; no |
| 5a Priority Boarding | nothing if it left | still triggers | CONFIRMED | 95% | 1; rare |
| 5b bolster | can't choose it | can, no counters | CONFIRMED | 80% | 1 shows it; no |
| 5b Eye of Doom, Mikey & Mona | can't choose it | can, no counters | JUDGMENT, lean change | 65% | 2; no |
| 5c "discard two" with one card | offered | not offered | CONFIRMED | 95% | 0 |
| 6a Craig Boone, one counter of two | triggers | doesn't | CONFIRMED | 90% | 2; no |
| 6b Brazen Cannonade, no combat | until the turn ends | until the first main phase ends | JUDGMENT, lean change | 80% | 1; no |
| 7a Enchantment Alteration | creature only | creature or land | CONFIRMED | 90% | 1; very rare |
| 7b Corruption of Towashi | draws | doesn't | REFUTED, keep | 80% | 1; yes beside modal lands |
| 8 Hero of Bretagard, Ranar | your Rest in Peace doesn't count | counts | CONFIRMED, ask again | 80% | 2; sometimes |

## What the researchers got wrong or missed
- **Case 1 (d5).** Nothing wrong. It counts only the seven verified cards (13 in all), and doesn't say that row 29's switch needs the same change.
- **Case 2 (d5).** Labelled as strongly against the user, though the user had only put it off until Shadow was supported. It says Henzie's blitz "is kept"; by the rule only its battlefield part is, so a change to the letter would break Henzie. It missed the Cast Through Time ruling, the only one found on a spell already on the stack.
- **Case 3 (d5).** Called medium for want of a direct source. Sanctum of Calm Waters is an official "you may ... If you do" ruling with zero, already tested in the engine.
- **Case 4 (d5; a5 leaned the right way).** Missed Back from the Brink and RulesGuru 659, which tip it back to the user's reading.
- **Case 5c (d2).** Remorseless Punishment isn't the only card with such an option; Worms of the Earth is another. Nothing changes for it.
- **Case 8 (a6).** Right conclusion, but it gives "it isn't always clear to players who is exiling a permanent" (Apr 20, 2021) as the reason these two cards changed; the article says it of Elemental Expressionist alone. The June 18, 2021 article, which it didn't cite, makes the link. It also missed CR 614.14 and the three "exile it instead. When you do" cards, the best evidence there is.
- **Case 7b (d7).** Also leaned to keeping the user's answer.
- Cases 5a, 5b, 6a, 6b, 7a and 7b: every quote I checked was there, and said what was claimed.

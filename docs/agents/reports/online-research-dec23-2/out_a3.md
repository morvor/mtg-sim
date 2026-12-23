# Research round 2, agent a3: 34 rows of brief 2 that the first round leaned "keep" on (Dec 23, 2026)

How to read this. "Read" = the page (or the PDF, or the repo's data) was opened and the words copied from it. "(search)" = seen only in a web search's result. "Round 1" = `online-research-dec23.md`,
whose sources aren't repeated. CR = `data/comprehensive-rules.txt` (Nov 6, 2026). CI = Cranial Insertion (weekly rules column by judges). SE = Board & Card Games Stack Exchange. RG = RulesGuru
(a question database reviewed by judges, read through its public API).

NetReps are the people Wizards appointed to answer rules questions: David DeLaney for the rules newsgroup, by his own post at least since Dec 28, 1997 and until Jan 23, 2006
(https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/aiGOCLNp6Bg, read; his "[WotC] retiring as netrep" post), then Zoe Stephenson, who signs "NetRep rec.games.trading-cards.magic.rules";
Daniel Kitachewsky, Callum Milne and Nathan Long on the judge forum.

Not readable from here today: mtgnexus.com (403), mtgsalvation.com, aetherhub.com. Stack Exchange's API ran out of requests for this address partway through (about 12 hours), so one question is marked as not read.

Verdicts: 27 SETTLED-KEEP, 7 LEAN-KEEP: 8, 21, 24, 30, 35, 77 and 106 (for 106 the rule itself is settled against the engine, but no card shows the difference). None contradicts something the user decided.

---

## Characteristics and layers

### 3. `keyword-counter-of-each-variant` — SETTLED-KEEP
**Question.** Indominus Rex, Alpha discards Knight of Malice (hexproof from white). Which counter does it get? **Engine.** One counter for each hexproof variant.
- **CR 702.1c decides it, and neither the entry nor the brief cites it:** "An effect may state that “the same is true for” a list of keyword abilities or similar. If one of those keyword abilities has variants or
  variables and the effect grants that keyword or counters of that keyword to one or more objects and/or players, it grants each appropriate variant and variable of that keyword." The Rex's text is "The same is true for ... hexproof ...".
- The card by name (both read): "It gets a first strike counter and a hexproof from white counter." Nathan Long (NetRep), CI, Nov 27, 2023, https://www.cranial-insertion.com/article/4137. Breaker of Creation: "It'll get five separate counters."
  Carsten Haese, CI, May 19, 2025, https://www.cranial-insertion.com/article/4398 (the engine does this too). Round 1 had found no CI answer.
- **Reason.** The CR says so in words. **Suspected bug:** the engine does this for hexproof only; see the end.

### 4. `deathtouch-lethal-for-excess-by-damage-dealt` — SETTLED-KEEP
**Question.** A deathtouch creature's damage to a creature is reduced to 0 (Lashknife Barrier) while another source damages it: is 1 damage still "lethal" for Aegar's excess damage? **Engine.** No: only damage actually dealt counts; and yes for
deathtouch damage redirected onto a creature.
- 120.10 compares what "those sources together dealt"; a source that deals 0 "does not deal damage at all" (120.8), so it isn't one of them.
- The ruling is worded by damage dealt every time Wizards has printed it, on ten cards from 2021 to 2026, and once **after** 702.2c became a rule about excess damage (Nov 2025): Archaic's Agony, 2026-03-20: "Even 1 damage dealt to a creature from a source with
  deathtouch is considered lethal damage, so any amount greater than that will cause excess damage to be dealt".
- Side question of round 1 (noncombat deathtouch damage): CI 3484 (Carsten Haese, Feb 15, 2021, read) quotes the ruling and adds "the Magic rules manager has confirmed that this is the intended interaction". The engine already counts any deathtouch source (`excess_damage.rs`).
- **Reason.** The rule compares damage dealt, and the official wording stayed "dealt" after the rule changed.

### 66. `started-effect-continues-after-its-condition-stops` — SETTLED-KEEP (CR text; no printed card)
**Question.** A made-up creature "gets +1/+1 and has flying" as long as you control a creature with power 4 or greater; your only big creature shrinks between the two layers. Does the +1/+1 still apply? **Engine.** Yes.
- 613.6: "If an effect starts to apply in one layer and/or sublayer, it will continue to be applied to the same set of objects in each other applicable layer and/or sublayer". No exception for a condition. RG 807 (read; Wayward Angel under Turn to Frog) applies
  the sentence to an "as long as" ability: "since it's already started to apply, it will continue doing so in later layers." There the ability is removed, not its condition.
- Searched: the judge blog's 52 posts, Outside the Asylum's layer articles, RG by rule: nothing against it.
- **Reason.** The rule's main clause covers it, and nothing printed raises it. Not worth the user's time.

## Combat

### 69. `banding-assigner-may-trample-over` — SETTLED-KEEP
**Question.** Benalish Hero blocks a trampler, so the defending player assigns its damage. May they let the excess through to themselves? **Engine.** Yes, their choice.
- Exactly this question, NetRep (read; round 1 had it from a search): asked whether they could "assign ALL the damage to JUST me", David DeLaney answered, Feb 8, 2000: "No. For -any- to get assigned to you, you have to assign at least lethal
  damage to ALL the blockers of that Trampler. So at most 2 can go straight to you", https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/0upeRsPkP34.
- Again exactly, CI, Nov 21, 2005 (read; the article is credited to Eli Shiffrin, later the rules manager, Thijs van Ommen and Tom Fowler): "you must assign lethal damage – one – to the Hero, but then you can assign the rest divided any way you choose
  between your blocker and you." https://www.cranial-insertion.com/article/45
- Those are older than today's sentence "among any creatures blocking it" (M10, 2009). Thorn Elemental's ruling isn't (2018-04-27): under banding "the defending player decides whether or not the damage is assigned “as though it weren’t blocked”", so
  that sentence doesn't stop the defending player from sending damage past the blockers.
- Against: a 2026 fan article (read) reads the sentence as complete: 702.22j "gives no option to send damage past the blockers", https://krakenthemeta.com/blog/mtg-banding/. (Round 1 said it names no rule; it does.) The independent reference agrees with it.
- **Reason.** Two direct answers and an official ruling under the present wording, against one fan article.

### 70. `band-requirements-on-declared-pairs` — SETTLED-KEEP
**Question.** Serra Angel with Lure attacks in a band with Benalish Hero: must ground creatures block the Hero? And does blocking the Hero satisfy "must be blocked if able" on the Angel? **Engine.** No to both.
- Asked and answered last month with an unblockable creature in the Angel's place (read): "Blighted Agent can't be blocked, so there's no way to block it if able. ... the Hero doesn't have to be blocked if the defending player doesn't want to." The
  Magic judge chat's answer, quoted by murgatroid99, SE, Nov 3, 2026, https://boardgames.stackexchange.com/questions/64664.
- The old Lure ruling is confirmed at its source (read): "If a Lured creature is in a band, only blockers able to block the Lured creature are affected by the Lure. [bethmo]", rec.games.deckmaster, Feb 22, 1994. It later stood on Gatherer (search).
- **Second half, new:** official rulings define "must be blocked if able" as assigning a blocker to that creature: Joraga Invocation (2015-06-22) and Goldenhide Ox (2014-04-26): "the defending player must assign at least one blocker to each of them if possible.
  For example, if two such creatures were attacking and there were two potential blockers, they couldn't both be assigned to block the same attacker."
- Against the second half, weak: an accepted SE answer with score 0, its author "not entirely confident", says one blocker does for two such creatures in a band (Arcanist Lupus, Mar 23, 2024, https://boardgames.stackexchange.com/questions/60883, read).
- **Reason.** Direct answers for Lure, official wording for "must be blocked".

## Copy

### 8. `exiled-cards-copied-only-while-in-exile` — LEAN-KEEP (medium to high)
**Question.** Baron Helmut Zemo's boast exiles black cards as its cost, then "Copy those exiled cards." One leaves exile first (Pull from Eternity; or it's your commander and you put it into the command zone, 903.9a, the likeliest case in play).
Is it copied? **Engine.** No.
- For the engine, three official rulings the entry lacks, besides Isochron Scepter's and Spellweaver Helix's:
  Kaya, Spirits' Justice (2024-02-02), about cards an event exiled, not cards a permanent keeps track of: "If a creature card that was exiled is no longer in exile when Kaya, Spirits' Justice's first ability resolves (perhaps because of Pull from Eternity or a similar
  effect), you can't choose that creature card with that ability." Prototype Portal (2011-01-01): "there is no exiled card (because, perhaps, Riftsweeper's ability caused the exiled card to be put into its owner's library), no token is created." Ludevic,
  Necrogenius (2021-09-24), whose activation cost does the exiling: cards "removed from exile in response to its activated ability" aren't copied.
- **A judge database states this very conflict** (read): Isochron Scepter "can't make a copy, according to a ruling ... This is not quite what the comprehensive rules say, which seem to state that Armani can choose to copy the exiled card, and the game will use its last known
  information ... (608.2h) [607.2a] may be intended to make the phrase "the exiled card" not refer to a specific object, but it's unclear." (RG 1348, tagged "Unsupported answers", https://rulesguru.org/?1348). Another of its answers reads "exiled" as "cards that are currently in the exile zone" (RG 825, Godsend).
- Rule: 607.1c links an ability that both exiles and refers to the exiled cards to itself, and 607.2a then "refers only to cards in the exile zone". Arguable here: Zemo's release note says each activation copies only its own cards.
- Against: 608.2h's last known information in general, and cipher: "the trigger can use its last known information and make a copy", James Bennett (L3), CI, Apr 15, 2013, https://www.cranial-insertion.com/article/855 (read; round 1 had only
  Kitachewsky's answer). The 2026 paradigm ruling ("Even if the card leaves exile, ... the copy will still be created") looks like a third, but paradigm copies the spell, not the card (Name the Rule quiz, Apr 29, 2026, read).
- Not read (API out of requests): SE 58366, "Why don't some cards use last known information for a card that's left exile (e.g. Bishop of Binding)?", Jan 4, 2023. Bishop's own ruling gives X = 0.
- **Reason.** Every official ruling on "exiled cards" wants them still in exile; none is about cards exiled as a cost and copied by the same ability. **Engine inconsistency:** see the end (Osgir).

### 73. `copy-exception-color-retained-from-earlier-copy-effects` — SETTLED-KEEP
**Question.** In response to Vesuvan Doppelganger's upkeep ability, another copy effect makes it a copy of a red creature. Then it copies Serra Angel "except it doesn't copy that creature's color". Red, or its printed blue? **Engine.** Red.
- **The exact case, answered by the NetRep** (read): "the creature becomes a copy of creature A but retains the color that it got from creature B", Zoe Stephenson, Aug 23, 2007, on Dimir Doppelganger's ability used in response to the Vesuvan trigger. She quotes the rule with
  the words "retain their original values" in the same post, so the brief's best argument against was considered. David DeLaney there: "I think so too", and "because the Vesuvan ability says to keep the previous color".
  https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/XUgciwFLvrI
- **The brief's Evil Twin case too:** a blue-black Dimir Doppelganger that became a copy of Vesuvan Doppelganger and then copied Meglonoth is Meglonoth "with the proviso that it's still blue", Stephenson, May 7, 2010,
  https://groups.google.com/g/rec.games.trading-cards.magic.rules/c/aP9_TtTgYFA (read).
- **Reason.** Two NetRep answers on both of the brief's cases; the rule (now 707.9c) still says the same. Round 1 had only a forum line leaning the other way.

## Decisions and policies

### 76. `together-choice-completed-by-the-player` — SETTLED-KEEP (by the user's own answer on row 95)
**Question.** For Jötun Grunt a player picks one card from each of two graveyards, which isn't allowed. What happens? **Engine.** Keeps the first card that fits and asks for its partner.
- No rules source can decide how a program treats a wrong answer (round 1 searched). The user chose this same policy for targets today, row 95: "keep the first targets chosen that can fit and ask the player to complete the group".
- **Reason.** Same question, same answer. The one difference from a table: after a wrong answer the player can't back out of the activation (734.2 lets them).

### 77. `of-chosen-values-chosen-separately` — LEAN-KEEP (no printed card; nothing to ask)
**Question.** A made-up card uses "the power of a creature you control" and later "the toughness of a creature you control": one creature or two choices? **Engine.** A choice each time.
- Searched the Dec 22 card data again: only Stinging Study and the scheme You Will Know True Suffering have such a value, one phrase each. The ruling about having two commanders ("you choose one of your commanders at the time the effect happens") fits the engine.
- **Reason.** Nothing against it, and no card where it matters.

## Players and multiplayer

### 10. `copy-effect-doesnt-see-an-original-out-of-range` — SETTLED-KEEP (CR text)
**Question.** Limited range of influence: Mystic Reflection chose a creature that has since passed to a player out of range. Do creatures entering still copy it? **Engine.** No.
- 801.11: "it gets only information from within its controller’s range of influence. It doesn’t see objects or events outside its controller’s range of influence." 801.13: instructions that can't be carried out are ignored. Last known information (608.2h) is for an object
  that left its zone, which this one didn't.
- CI, 2005 (read), on Ancestral Mask: "the Mask can't see any information from without your teammate's RoI", https://www.cranial-insertion.com/article/36. Newsgroup, SE, RG: nothing on copying.
- **Reason.** The rule is general and plain.

### 11. `processes-of-several-players-one-after-another` — SETTLED-KEEP
**Question.** Divergent Transformations exiles creatures of two players: do they reveal and put their new creatures onto the battlefield at once or one player after the other? **Engine.** One after the other, also for Chaos Mutation and Chaotic Transformation.
- Official for the first card (round 1): "put onto the battlefield sequentially", starting with the active player, printed in 2016 and again in 2023. The other two have the same wording and no contrary ruling; Chaotic Transformation's (2022-09-09) describes one player going
  through the whole process for each of their targets. Judge forum, SE, CI, Ask a Magic Judge: nothing on them.
- **Reason.** An official ruling on the same words.

### 62. `grand-melee-departed-turn-as-the-marker-passes` — SETTLED-KEEP (CR text)
**Question.** Grand Melee: a player with an "until your next turn" effect leaves. When does it end? **Engine.** When a turn marker passes their seat, or, if they would have had to wait for another marker, once that wait would be over.
- 800.4m: the effect lasts "until that turn would have begun"; 807.4c and 807.4d say when a player receiving a marker begins or waits. CI, 2023 (read, https://www.cranial-insertion.com/article/3957) confirms the wait. Newsgroup and judge blog: nothing on departed players.
- **Reason.** It is the two rules applied one after the other; no other reading keeps "would have begun".

## Replacement and prevention

### 21. `create-verbs-of-one-sentence-separate-instructions` — LEAN-KEEP (medium to high)
**Question.** You control Peregrin Took and Frost Fair Lure Fish enters: "create two 1/1 blue Fish creature tokens and create two tapped Treasure tokens." One extra Food or two? **Engine.** Two (one untapped, one tapped).
- **New: the second "create" was added later.** The release notes give the card's text as "create two 1/1 blue Fish creature tokens and two tapped Treasure tokens", one "create"
  (https://magic.wizards.com/en/news/feature/magic-the-gathering-doctor-who-release-notes, read). Gatherer now says "... and create two tapped Treasure tokens" (read). It is the only card that makes tapped and untapped tokens in one sentence. No notice of the change found.
- That supports the engine: with one "create", nobody could say whether the extra Food is tapped (Took's ruling gives it what "the effect creating the token" specifies), and splitting the sentence answers it. But someone reading the printed card would expect one creation.
- By analogy: Blaze Commando's ruling counts events by "the number of times the word “deals” appears"; CI 4030 counts Bestial Menace's single "create" as one event, but Field-Tested Frying Pan's "create a Food token, then create ..." as two.
- **Reason.** The verb Wizards added has to mean something; no source says it outright.

### 87. `as-enters-choices-that-move-nothing-may-take-leaving-objects` — SETTLED-KEEP
**Question.** Eerie Ultimatum returns Phylactery Lich and Thunder-Thrash Elder, and the Elder devours your Ornithopter. May the Lich put its counter on it? May Sutured Ghoul exile the creature just devoured? **Engine.** Lich yes, Ghoul no.
- Wizards ties the rule to moving things (both bulletins read in round 1, the 2026 one again): "the same object can't be chosen to change zones more than once". 614.13a opens with choosing "objects that will also change zones"; a counter moves nothing.
- The Lich's own ruling (2018-07-13) asks for "an artifact you control that’s already on the battlefield". The Ornithopter still is one when the choice is made: sacrifices for devour happen only as the permanent enters (Kitachewsky and Lee, "Enter the Arena", round 1, row 14).
- RG 681 (read) takes the same moment for a permanent about to be devoured while Phylactery Lich enters: "Even if Aron chooses to sacrifice Suncleanser as Feaster of Fools enters, its effect existed immediately before the Phylactery Lich entered the battlefield", so it still stops the Lich's counter.
- Against: 614.13a's second sentence, read alone, bars "any other object entering or leaving any zone". RG 1555 (read) covers only an object that is entering.
- **Reason.** The rule's opening, its official explanation and the Lich's ruling agree. The counter leaves with the Ornithopter anyway.

### 88. `first-draw-in-draw-step-is-a-card-drawn` — SETTLED-KEEP
**Question.** An opponent with Platinum Angel and an empty library fails their normal draw, then Howling Mine tells them to draw. Does your Notion Thief take that draw? **Engine.** No: no card has been drawn yet.
- Callum Milne, NetRep, Jan 6, 2017 (read again): "Notion Thief's ability should be interpreted literally: if the card being drawn would be the first card that player would draw during their draw step, the Thief's ability does not apply. It doesn't matter why that card's being drawn." His example is close:
  "If you dredge your normal draw with a Howling Mine on the battlefield, your opponent's Notion Thief will not steal your Howling Mine draw, because it's the first card you're drawing during your draw step." A failed draw is one more way for the normal draw not to be a card drawn. 121.1 defines drawing as putting the card into the hand; Rules Lawyer's ruling (2025-01-24) says of a failed draw "nothing happens".
- Searched rulings, CI and the newsgroup for failed draws being counted: nothing. Only the independent reference reads it the other way.
- **Reason.** An official answer that the words are literal, applied to a normal draw that drew nothing.

### 94. `prevented-this-way-once-per-instance` — SETTLED-KEEP
**Question.** Awe Strike stops a trampler's damage to your blocker and to you: one life gain or two? **Engine.** One.
- Callum Milne, NetRep, Feb 10, 2015, on Channel Harm (read again): "Since combat damage is simultaneous, there is only one instance of the event “damage (being) dealt to you and permanents you control (…) by sources you don't control” ... It doesn't matter if one or both of the 3/3s is blocked." 615.8 prevents
  "the next instance of damage from that source". 120.4d's example on Awe Strike has one recipient, so it doesn't add to this.
- Newsgroup threads on Awe Strike (2004, read): none has two recipients; none against.
- **Reason.** One instance, one follow-up, by a NetRep on the same structure.

## Stack, casting and costs

### 23. `choice-in-an-activation-cost-is-made-with-the-modes` — SETTLED-KEEP
**Question.** When is Phyrexian Splicer's keyword chosen, given that its first target must have it? **Engine.** With the modes, before targets.
- **Exactly this question** (read): "The abilities you're possibly yoinking from one creature to another are modes for the ability, and you choose a spell or ability's modes before you choose its targets." Aaron Stevenson, CI, June 22, 2009,
  https://www.cranial-insertion.com/article/234. The Tapped Out answer round 1 had from a search is now read and says the same about the target. 601.5 and its 2026 bulletin (read) back it.

### 24. `comparison-with-an-illegal-target-fails` — LEAN-KEEP (medium to high; round 1 said high)
**Question.** Dead Ringers, "Destroy two target nonblack creatures unless either one is a color the other isn't": one target has been sacrificed. Is the other destroyed? **Engine.** No.
- For the engine: 608.2b: "If part of the effect requires information about an illegal target, it fails to determine any such information. Any part of the effect that requires that information won’t happen." Whether anything is destroyed depends on the comparison, and only an action
  can "happen". Orim's Thunder's 2022 ruling applies the rule to a legal target whose damage depends on an illegal one.
- **New: the only direct answer under the present rule says it isn't settled** (read): "Unknown. When Dead Ringers resolve, it can't determine the colors of the Raptor Companion that died. (608.2b) The rules don't explain how to handle situations like this where needed information about a
  specific object cannot be determined." RG 5036, https://rulesguru.org/?5036, tagged "Unsupported answers". It doesn't mention 608.2b's next sentence ("won’t happen"), which arrived together with the one it uses (Magic Origins, July 2015: the comparison of the two CRs, read,
  https://www.yawgatog.com/resources/rules-changes/dtk-ori/).
- The other reading: only the "unless" clause needs the information, so the clause fails and the legal target is destroyed. That was also the result under the old rule (Chris Mihelich, newsgroup, Jan 13, 2002, read: "The second creature dies", by last known information; the withdrawn 2004 rulings, now
  read at Tapped Out).
- Searched: every ruling about an illegal target (none has a condition that depends on one), the judge forum, CI, Wizards' 2015 bulletin (not found).
- **Reason.** The rule's words fit the engine better, but the one source that takes up the card thinks they don't reach it. One card, so hardly worth the user's time.

### 25. `changed-x-on-the-stack-counts-in-mana-value` — SETTLED-KEEP
**Question.** Unbound Flourishing doubles X on the stack: does the spell's mana value change? **Engine.** Yes.
- **Answered outright three times** (all read; round 1 had found none): Charlotte Sable, CI, June 10, 2019, on Walking Ballista: "double the value of X from 2 to 4, meaning that Walking Ballista will have a converted mana cost of 8" (https://www.cranial-insertion.com/article/3029); Carsten Haese,
  June 24, 2019, on Bounteous Kirin: "that changes the converted mana cost of Ugin's Conjurant to 10, so you'll gain 10 life" (.../article/3040); Sable, Dec 2, 2019, on Vial Smasher: "it will have a converted mana cost of 10" (.../article/3172).

### 26. `word-of-command-lands-chosen-before-the-card-is-played` — SETTLED-KEEP
**Question.** How does Word of Command's caster choose the lands the opponent taps? **Engine.** They pick the lands just before the card is cast; the rest is automatic.
- Who chooses is official: Callum Milne, NetRep, May 13, 2015 (read again): "you make all of their game decisions for them". When the program asks is our own policy; no source can decide it. The over-tapping bug round 1 found is already filed (`engine-fixes-dec23-2`, item 2).

### 27. `tap-rather-than-pay-covers-any-mana-of-the-total-cost` — SETTLED-KEEP
**Question.** Heirloom Epic: could a tapped creature pay a colored mana added to its cost? **Engine.** Yes.
- "For each mana in this ability’s activation cost" has no limit, and the 2024-07-26 ruling sets the only one: "You can’t tap more creatures than the amount of mana in the cost", increases included. No printed card adds colored mana to an ability's cost. CI, SE, judge forum: nothing.

### 30. `commander-tax-in-life-separate-payments` — LEAN-KEEP (low; **weaker than round 1 said**)
**Question.** You cast Liesa from the command zone for the third time: "pay 2 life that many times". One payment of 4 life or two of 2? It matters to anything that triggers each time you pay or lose life. **Engine.** Two payments.
- **New, against the engine:**
  - Justin Hovdenes (L2), CI, July 22, 2024, on K'rrik cast with 2 life for each of three symbols (read): "K'rrik's cost is paid all at once, in one lump sum, so Vilis sees you lose 6 life in one go", https://www.cranial-insertion.com/article/4259. Same situation: 2 life several times
    within one total cost.
  - Two CR examples add repeated payments into one amount: 107.4f, two Phyrexian symbols can be paid "by paying 4 life"; 702.24b, "Pay 1 life" for two age counters is "an additional 2 life".
  - The engine itself adds them up in both those cases (the payment plan's single `life` total in `mana.rs`; `kw/cumulative_upkeep.rs`). Liesa is its only exception.
- For the engine: the card's words, "that many times". Plague of Vermin (2008-05-01): "If a player chooses to pay life three different times during this process, ... that counts as three separate instances of losing life, not as one." Lim-Dûl's Vault, "As many times as you choose, you may pay 1 life": eight
  payments trigger Vilis eight times (Ask a Magic Judge, July 28, 2019, read). And round 1's Arena article on Sylvan Library. All of these are effects that repeat, not one cost being paid.
- Searched again for spells with several Phyrexian symbols and abilities that trigger on losing life (judge forum, CI, Ask a Magic Judge, web): CI 4259 is the only answer. Liesa's three rulings don't touch it. The engine itself made one payment until Dec 3.
- **Reason.** The words favor repeating; the way costs are otherwise paid favors one sum. Nearly even, and it changes little: the totals are the same, only the number of triggers differs. If the user prefers one rule for all costs, switching is just as defensible.

### 32. `that-opponent-fixed-as-it-triggers` — SETTLED-KEEP
**Question.** Norn's Decree: Ann's creature hits Bob, and Bob steals it before the ability resolves. Is "that opponent" still Ann? **Engine.** Yes. (The user, Nov 19: "I am really not sure here".)
- The same template with the control change itself, for ward (page read again): "B will still have to pay for the ward trigger ... But if A's creature was a Frost Titan instead ... C would have to pay for Frost Titan's trigger, not B." Nathan Long, CI, Mar 3, 2025, https://www.cranial-insertion.com/article/4365.
- Searched every ruling about a change of control between trigger and resolution: none has a player word move to the new controller. The initiative stays fixed by its own ruling ("the first player takes the initiative", 2022-06-10).
- **Reason.** An answer from a NetRep on the same words, both halves of the engine's line.

## Triggers and durations

### 33. `delayed-abilities-arent-abilities-of-permanents` — SETTLED-KEEP
**Question.** Does Elesh Norn stop an opponent's delayed trigger set up by a permanent (Thunder of Unity)? **Engine.** No.
- **The rules manager has confirmed this reading** of the same words (Teysa Karlov's "a triggered ability of a permanent you control"), on Massacre Girl's delayed trigger: "It triggers once. ... Since that delayed trigger isn't a permanent you control, Teysa won't make it trigger twice", introduced as "a weird one
  that's been confirmed correct by the rules manager", Andrew Villarrubia, CI, July 15, 2019, https://www.cranial-insertion.com/article/3060 (read). Round 1 had the article but not that remark.
- Twice more: "That delayed triggered ability is not a triggered ability of a permanent you control", Carsten Haese, CI, Apr 28, 2025 (.../article/4389); CI 3288 (2020). 603.2d states it for Elesh Norn's other ability. All ten CI answers on Elesh Norn checked: none against.

### 34. `next-turns-upkeep-is-the-next-turns-first` — SETTLED-KEEP
**Question.** Mishra's Bauble: "the next turn's upkeep" when that turn has two upkeeps, or none (Eon Hub)? **Engine.** The first of the two; if none, never.
- Two upkeeps: answered four times (round 1). None: 614.10a: "Anything scheduled for a skipped step, phase, or turn won’t happen. Anything scheduled for the “next” occurrence of something waits". In "the next turn's upkeep" it is the turn that is "next". Alchemist's Gambit's and Chance for Glory's rulings
  say "never triggers" for "that turn's end step", while "your next upkeep" (the Pacts) waits, as many answers say (CI 2784; Ask a Magic Judge, 2013 to 2018, read).
- **Reason.** The rule's two sentences separate the two wordings. No direct answer on the Bauble under Eon Hub exists (newsgroup, forum, SE, CI searched).

### 35. `phase-out-look-back-includes-attachments` — LEAN-KEEP (no printed card; nothing to ask)
**Question.** Would an Aura with "Whenever enchanted creature phases out" see its creature phase out with it? **Engine.** Yes; an unrelated permanent wouldn't (The War Doctor's ruling).
- Checked the Dec 22 data: the only printed "phases out" triggers are The War Doctor, Teferi's Imp and Ertai's Familiar, and rulings or their texts settle all three.
- **Reason.** A made-up card on a rule whose only ruling is about something else.

### 37. `delayed-this-way-triggers-once` — SETTLED-KEEP (CR text)
**Question.** Lagrella leaves and two cards you own come back at once: does each get two +1/+1 counters? **Engine.** Only one of them, your choice.
- 603.7b: "If its trigger event occurs more than once simultaneously and the ability doesn’t have a stated duration, the controller of the delayed triggered ability chooses which event causes the ability to trigger." Confirmed: the sentence was added on purpose between the CR of Aug 10, 2018 and that of
  May 3, 2019 (both PDFs read), as a forum post round 1 couldn't confirm had said.
- Against: one general sentence, "Any creature that enters under your control ... will also get two +1/+1 counters" (Nathan Long, CI, Apr 25, 2022), which doesn't consider two at once.

## Zones and objects

### 43. `aura-equipment-legal-as-each-subtype` — SETTLED-KEEP
**Question.** Mycosynth Lattice and Bludgeon Brawl make Wild Growth on a Forest an Aura Equipment. What happens to it? **Engine.** It becomes unattached, then goes to the graveyard at the next check; it must be legal as both an Aura and an Equipment.
- **Exactly this, step by step** (read): "It'd be illegal for the equipment to be attached to it, so it'd become unattached, and then since it's also an aura that's not attached to anything, it'd be put into your graveyard as a state-based action. If on the other hand it was attached to a Dryad Arbor
  (a land creature) it'd be fine", Cascabel, SE, Feb 26, 2016, https://boardgames.stackexchange.com/questions/29071; the accepted answer there (Vilmar, score 10) reaches the same end.
- Ask a Magic Judge, June 14, 2013 (read): "if the Auraquipment is ever on something it can't legally enchant, it'll fall off."
- Against a side example in (a): the entry says Darksteel Garrison under Bludgeon Brawl can equip only a land creature, being a Fortification Equipment. RG 603 (read; from Judging FTW) says Bludgeon Brawl's "is an Equipment" overwrites the subtype Fortification (205.1a), so it can equip any creature. The engine
  follows the card's own ruling (2011-06-01), "The affected artifacts retain their other types and abilities." That choice isn't in the register; it should be a line in this entry.
- (c) entering by the Aura rules: 301.5e's "an Equipment that isn't also an Aura". (d) Animate Dead staying on a graveyard card: only the letter of 704.5n ("an illegal permanent or ... a player"); nobody discusses it.
- **Reason.** Two answers give the engine's steps; the Dec 11 reference's reading (it stays on the Forest) has no support.

### 44. `unenterable-aura-not-chosen` — SETTLED-KEEP
**Question.** Show and Tell: may you pick Pacifism with nothing to enchant? **Engine.** It isn't offered.
- Official on four cards, 2020 to 2025 (texts checked): "If the Aura can’t legally be attached to anything, you can’t choose to put it onto the battlefield". The check for choices of several cards (Genesis Ultimatum) is already filed (`engine-fixes-dec23-2`, item 9).

### 47. One "create" naming several kinds of tokens is one creation — SETTLED-KEEP (agrees with the user's Nov 20 answer it extends)
**Question.** Bestial Menace with Peregrin Took: one extra Food or three? **Engine.** One.
- On the card itself: with Bestial Menace's wording "you would only draw one card as all three of its tokens are created as one event", Justin Hovdenes (L2), CI, June 19, 2023, https://www.cranial-insertion.com/article/4030 (text checked). 614.5 then gives Took one chance.

### 103. `land-play-replaced-by-its-own-instead-is-played` — SETTLED-KEEP (follows from the user's answer on row 104)
**Question.** You play Lotus Vale and sacrifice two lands, so its own "instead" puts it onto the battlefield. Did you play a land (Horn of Greed)? **Engine.** Yes.
- The user decided today that the land was played even if it ends up in the graveyard or exile; then it was played when it arrives. RG 147 (read) agrees with that answer: "Regardless of what zone Dryad Arbor moved to, it was still played as Amari's land play (116.2a)". The 2026 Horn of Greed note makes "the special action of playing a land" the test (round 1). Newsgroup threads on City of Traitors with Scorched Ruins (1998, read) take it as
  played, under older wordings. No source against.

### 105. `library-reorder-which-cards` — SETTLED-KEEP
**Question.** Temporal Aperture revealed your top card. You scry 1 and leave it, or scry 2 and put both back: can you still play it? **Engine.** Scry 1 yes, scry 2 no.
- Scry 2: Kitachewsky, NetRep, Feb 19, 2014 (read again), on exactly this: "the top card is a new object." New: RG 556 (read), Sensei's Divining Top with the card left on top: 401.6 and/or 701.20d "are intended to apply to this situation, even though their current wording doesn't."
- Scry 1: only "reordered" cards become new objects (701.20d), and nothing was. CI, Nov 9, 2015 (Callum Milne, read), of a scry 1 left on top: "that will end up being the same card you just looked at".
- Against: Kitachewsky's earlier answer (2013, round 1), which only looks at whether the card is the same.

### 106. `looked-at-library-cards-stay-the-same-objects` — LEAN-KEEP, as a listed deviation (the rule itself is settled AGAINST the engine)
**Question.** You look at four cards with Sage Owl and put them back: are they new objects, as revealed cards would be? **Engine.** No, a listed deviation.
- Wizards wrote 701.20e so that "all of the various rules for revealing cards apply to looking at cards" (Kaladesh bulletin, round 1), so by the rule they are new objects.
- Searched the Dec 22 data for anything that follows one particular card in a library: only Temporal Aperture, which reveals its card. So no game can show the difference.
- **For the user, at most:** is a known, invisible departure from the rule acceptable? (Recommended: yes. Change the entry so that it says the engine departs from the rule, not that the rule is unclear.)

### 107. `meld-component-of-a-merged-permanent-is-on-the-battlefield` — SETTLED-KEEP
**Question.** Gemrazer mutated over Graf Rats, a meld card: can Ixidron turn the pile face down? **Engine.** No.
- Bulletin of Oct 19, 2026 (read again), on taking meld cards out of the double-faced ones: "No other functional changes were made to the rules governing meld cards with this release." Before, the rule named them ("a double-faced card or meld card can't be turned face down", 2020 and 2022, round 1). 713.7 still
  forbids turning a meld card on the battlefield face down.

---

## Rows that aren't SETTLED-KEEP

| Row | Verdict | Strength | Reason | Contradicts the user? |
|---:|---|---|---|---|
| 8 | LEAN-KEEP | medium to high | five official rulings want the card still in exile; none is on this template; cipher answers go the other way | no |
| 21 | LEAN-KEEP | medium to high | Wizards split the sentence into two "create"s after printing; no direct answer | no |
| 24 | LEAN-KEEP | medium to high | 608.2b's words fit the engine; the only direct modern answer says "Unknown" | no |
| 30 | LEAN-KEEP | low | "that many times" against a CI answer, two CR examples and the engine's own handling of other costs | no |
| 35 | LEAN-KEEP | no printed card | nothing to ask | no |
| 77 | LEAN-KEEP | no printed card | nothing to ask | no |
| 106 | LEAN-KEEP as a listed deviation | high that the rule is against the engine | no printed card shows the difference, so following the rule would change nothing visible | no |

Only row 30 is close enough to be worth a question. Rows 8, 21 and 24 could be put to the user as one-line confirmations.

## Engine bugs and inconsistencies suspected (from reading code; nothing was run)

1. **Trample's variant is left out** (CR 702.1c, 702.19c: "Trample over planeswalkers is a variant of trample"). Indominus Rex and Kathril make variant counters for hexproof only (`variant_counters` and `variant_entry_counters` in `oracle/patterns/keyword_repetition.rs` match
   `KeywordKind::Hexproof`). With Thrasta, Tempest's Roar (trample and trample over planeswalkers) discarded or in the graveyard, a "trample over planeswalkers" counter is missing; `layers::keyword_counter_name` has no name for it.
2. **"The exiled card" of a cost is treated two ways** (row 8). Zemo's cards aren't copied once they leave exile (`copy_cards` skips objects that aren't live), but token copies seem to be made from last known information: `token_copy_sources` doesn't check that the card is still
   there, for Osgir, the Reconstructor, Dollhouse of Horrors, Tawnos, Solemn Survivor, Back from the Brink and The Miniaturizer. Same words, same question: they should agree, whichever way row 8 goes.
3. **Repeated life payments** (row 30): summed for Phyrexian mana and cumulative upkeep, separate for Liesa. Decide one way or say in the entry why Liesa differs.
4. **Bludgeon Brawl and other artifact subtypes** (row 43): the engine adds Equipment and keeps Food, Treasure, Vehicle or Fortification, as the card's ruling says; 205.1a and RG 603 say "is an Equipment" replaces the other artifact types. Not a bug if the ruling is followed, but an unregistered choice.
5. **Cipher** (already filed, `engine-fixes-dec23-2`, item 6): a second answer for a copy after the card has left exile, CI 855 (James Bennett, Apr 15, 2013).

## Found along the way, outside my rows: a list of questions the rules leave open

RulesGuru tags 58 questions "Unsupported answers": its judges think the CR doesn't answer them, or answers them wrongly. I saved them with their answers in
`a3/guru_unsupported.txt`. Rows 8, 24 and 105 above are the only ones of mine on it. A search of the register by card name and topic found no entry on these, so the engine
probably takes a reading nobody recorded (I didn't check what it does):
- 303: "since your last turn" (Volunteer Militia, Premature Burial) before you've had a turn. 5149: "didn't attack during your last turn" (Giant Turtle) after Karn restarts the game.
- 745: Remand on a spell whose countering Guile replaces. 1640: Morality Shift's exchange when Leyline of the Void replaces half of it. 1222: two Auras with umbra armor, each to be destroyed in another's place.
- 770 and 1038: whether a regeneration shield, or Yawgmoth's Will's "this turn", ends in the cleanup step with the other "this turn" effects (nearest entry: `this-turn-delayed-triggers-end-with-until-end-of-turn-effects`).
- 921: Kira, Great Glass-Spinner targeted by two abilities put on the stack together. 2139: two Gravebane Zombies dying together, order on top of the library.
- 1025: Altered Ego copying Gadwick: X of the entering ability. 2810: which mana cost turns a manifested card face up under Metamorphic Alteration. 2984: Cornered Market and a Vesuva that would enter as a copy.
- 1131 and 1132: an Aura that is colorless only on the battlefield (Thran Lens) and a creature with protection from colorless (nearest entry: `zone-change-to-battlefield-as-it-would-exist`).
- 498, 1210 and 1211: is "all creatures attack (or block) if able" one requirement or one per creature? 5507: "attacked with two or more creatures this turn" (Minas Tirith) when they attacked in different combats.
- 2045: counters Polukranos, Unchained loses when Questing Beast's damage can't be prevented. 3657: Lightning Coils destroyed before its ability resolves. 1998: dependency between two text changes.
- 13 has an official answer (Jess Dunks on Twitter, linked there; I read only RulesGuru's account): Phyrexian Ingester gets nothing from an exiled card that isn't a creature card, such as a Vehicle that was a creature.

## Additions for the register entries

- 3: CR 702.1c; CI 4137 and 4398. 8: RG 1348; Kaya's, Prototype Portal's and Ludevic's rulings; 607.1c with 607.2a; the commander case. 21: the printed wording from the release notes. 23: CI 234. 24: RG 5036 (against), and the date the rule changed (July 2015). 25: CI 3029, 3040, 3172. 30: CI 4259, 107.4f's and 702.24b's examples, Plague of Vermin's ruling.
- 33: CI 3060, confirmed by the rules manager. 43: SE 29071; RG 603 (against the Fortification example). 69: DeLaney 2000 and CI 45, now read; the fan article does cite 702.22j. 70: SE 64664, the "assign at least one blocker" rulings. 73: Stephenson 2007 and 2010. 105: RG 556. 37: the date the sentence was added.

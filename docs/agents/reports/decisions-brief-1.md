# Decisions brief (Dec 3): every open question, answerable in one pass

**Replaced on Dec 23 by `docs/agents/reports/decisions-brief-2.md`**, which has every row of this one brought up to
date, and the questions that came up since.

Work item `decisions-brief-1` (brief: `docs/agents/items/decisions-brief-1.md`). This document is
for the user, and for anyone the user wants to show it to. It changes no engine behavior and no
decision. Its only change to the register is to the "Rules" fields of 25 provisional entries:
they now quote rulings of their cards that they had missed (listed in "The Rules fields
corrected", near the end).

## How to answer

- Every question has a number. The summary table gives each in one line, with a recommendation
  and a confidence.
- You can answer in one line: "Accept all recommendations except 12 and 48." For each
  exception, say what you want instead; each question's section gives the other options.
- **Recommendations.** *Keep*: keep what the engine does now. *Switch*: change the engine to the
  alternative named. *Close call*: the sources point both ways; the brief still says which way
  it leans ("close call, lean keep"), and accepting a close call means accepting its lean. For
  the yes/no questions (rows 46–61): *yes* or *no*, or the option named.
- **Confidence.** *High*: a rule or ruling nearly settles it. *Medium*: the recommended reading
  is the better-supported one. *Low*: the sources are close to evenly split.
- **Rows 1–45 and row 62** are the 46 provisional entries of the interpretation register
  (`docs/interpretations/*.md`). Each one is something the engine already does and that a
  reasonable judge could rule the other way. **Rows 46–61** are the other open questions. Row 62
  landed (from work item gaps-fixes-3) while this brief was being reviewed, so it comes last.
- **Where each recommendation comes from** is said in its section: the register entry itself,
  the report or item that wrote it (`docs/agents/reports/`, `docs/agents/items/`), or "this
  brief" when the sources give no leaning and the brief adds its own.
- **Quotations.** Every line that starts with ">" is a word-for-word quotation, checked by script
  (`scripts/check_brief_quotes.py`; results in the last section). Rulings are Scryfall's (the
  data of 2026-09-24), given with their publication dates. Rules are from the Comprehensive
  Rules (CR) effective 2026-09-25, the version in `data/`.

**A few terms.**
- *Ruling*: an official note by Wizards of the Coast on how a card works, dated.
- *Register entry*: one written-down judgment call, with the rules, the decision, the
  alternatives and the tests that hold it in place. *Provisional* means it waits for you.
- *APNAP order*: the player whose turn it is acts first, then the others in turn order
  (CR 101.4).
- *Replacement effect*: an effect that changes an event as it happens ("instead"; CR 614).
- *State-based actions*: checks the game makes automatically, such as a creature with 0
  toughness going to the graveyard (CR 704).
- *Delayed triggered ability*: an ability a spell or ability sets up to trigger later ("At the
  beginning of the next end step, ...", "When that creature dies this turn, ..."; CR 603.7).
- *Last known information*: what an object looked like just before it left its zone (CR 608.2h).
- *Range of influence*: a multiplayer option (Grand Melee, Emperor) where each player sees and
  affects only players seated near them (CR 801).

## Summary table

| # | Question in one line | Recommendation | Confidence |
|---:|---|---|---|
| 1 | `entry-types-added-after-what-the-effect-says-it-is`: a card returns as "a Spirit Detective" while Master Biomancer makes it enter "as a Mutant": is it a Spirit Detective Mutant? | keep (yes, both) | medium |
| 2 | `static-effect-continuing-after-its-source-leaves-keeps-its-objects`: after Titania's Song leaves, does its lingering effect also catch artifacts that come later? | close call, lean switch (yes, it catches them) | low |
| 3 | `keyword-counter-of-each-variant`: Indominus Rex discards cards with hexproof and with hexproof from black: a counter of each? | keep (one of each) | medium |
| 4 | `deathtouch-lethal-for-excess-by-damage-dealt`: for "excess damage", does deathtouch count the damage assigned or the damage actually dealt? | keep (dealt) | medium |
| 5 | `could-attack-if-its-cost-to-attack-could-be-paid`: Season of the Witch: "could" a creature under Propaganda attack, if its controller could have paid? | close call, lean keep (yes) | low |
| 6 | `could-block-judged-as-the-exchange-happens`: General Jarkeld's blocker swap: judged as it resolves, so a blocker tapped since can't switch? And is menace ignored? | keep for tapped blockers; close call, lean switch for menace (count it) | medium; low |
| 7 | `camouflage-piles-judged-creature-by-creature`: Camouflage's random piles: does a lone creature block an attacker with menace? | keep (yes) | low |
| 8 | `exiled-cards-copied-only-while-in-exile`: Baron Helmut Zemo: is a card that left exile before the ability resolves still copied? | keep (no) | medium |
| 9 | `kept-for-counters-none-able-all-sacrificed`: Promise of Loyalty when none of a player's creatures can get a counter: are all sacrificed? | keep (yes) | medium |
| 10 | `copy-effect-doesnt-see-an-original-out-of-range`: Mystic Reflection's chosen creature passes out of range: no copy? | keep (no copy) | medium |
| 11 | `processes-of-several-players-one-after-another`: Divergent Transformations hits two players' creatures: one player's process after the other? | keep (one after the other) | medium |
| 12 | `entering-event-includes-its-controller-for-range`: a battle whose controller is out of range but whose protector is in range enters: does "whenever another permanent enters" see it? | switch (yes, it sees it) | medium |
| 13 | `departed-players-next-turn`: a player who left the game had a skipped turn coming: does that turn end their "until your next turn" effects? | keep (no) | medium |
| 14 | `entry-effects-of-a-leaving-source`: an entry effect whose source leaves partway through the entry: does it still apply? | keep (yes) | medium |
| 15 | `face-down-entry-checked-as-the-face-down-card`: Yedora returns a creature card face down as a Forest: does Grafdigger's Cage stop it? | keep (no) | medium |
| 16 | `entry-order-chosen-before-control-changes`: creatures entering together under Gather Specimens: who orders their entry effects? | close call, lean switch (the new controller) | low |
| 17 | `replacement-chain-step-bound`: cut one event's chain of replacement effects after 4,097 steps (a safety net no game reaches)? | keep | high |
| 18 | `delayed-counters-for-damage-prevented-this-way`: Sacred Boon: one end-step trigger that puts all its counters at once? | keep | medium |
| 19 | `single-source-lethal-damage-from-this-turns-damage`: Ogre Enforcer: each source's share read from this turn's damage? | keep | medium |
| 20 | `as-though-infect-checked-once-for-simultaneous-damage`: Phyrexian Unlife: damage dealt all at once that takes you from 1 to below 0 is all ordinary damage? | keep | high |
| 21 | `create-verbs-of-one-sentence-separate-instructions`: "create two Fish and create two Treasures": two creations (Peregrin Took adds two Foods)? | keep | medium |
| 22 | `entering-counter-addition-goes-to-the-controllers-part`: Hardened Scales' extra counter when two players put counters on an entering creature: always to the controller's part? | close call, lean switch (the controller chooses) | low |
| 23 | `choice-in-an-activation-cost-is-made-with-the-modes`: Phyrexian Splicer: the keyword is chosen before the targets? | keep | medium |
| 24 | `comparison-with-an-illegal-target-fails`: Dead Ringers with one target gone: nothing is destroyed? | keep | medium |
| 25 | `changed-x-on-the-stack-counts-in-mana-value`: Unbound Flourishing doubles X on the stack: does the spell's mana value use the doubled X? | keep (yes) | medium |
| 26 | `word-of-command-lands-chosen-before-the-card-is-played`: Word of Command: its caster picks the player's lands to tap, one at a time, before the card is cast? | keep | medium |
| 27 | `tap-rather-than-pay-covers-any-mana-of-the-total-cost`: Heirloom Epic: can a tapped creature pay a colored mana of the cost? | keep (yes) | medium |
| 28 | `exiled-this-way-yours-missing`: Triple Triad with your library empty: nothing is playable? | keep | high |
| 29 | `minimum-total-cost-counts-symbols-before-the-ways-are-applied`: Trinisphere: does a Phyrexian symbol paid with 2 life still count as one mana? | close call, lean switch (no: Gitaxian Probe paid with life costs {3}) | low |
| 30 | `commander-tax-in-life-separate-payments`: Liesa's commander tax in life is several separate payments of 2 life? | keep | medium |
| 31 | `only-as-colorless-before-other-spend-permissions`: Celestial Dawn with Mycosynth Lattice: may your nonwhite mana pay a colored cost? | close call, lean switch (no) | low |
| 32 | `that-opponent-fixed-as-it-triggers`: Norn's Decree, Coveted Jewel: is "that opponent" the one named as it triggered, even after a control change? | keep (yes; decide it) | medium |
| 33 | `delayed-abilities-arent-abilities-of-permanents`: does Elesh Norn stop an opponent's delayed triggered abilities? | keep (no) | medium |
| 34 | `next-turns-upkeep-is-the-next-turns-first`: "at the beginning of the next turn's upkeep" means the first upkeep of the next turn, or never? | keep | medium |
| 35 | `phase-out-look-back-includes-attachments`: an Aura phasing out with its creature sees the creature phase out? (no printed card) | keep | low |
| 36 | `rule-condition-source-left-battlefield`: Johan leaves during combat: do attacking creatures tap again? | keep (yes) | medium |
| 37 | `delayed-this-way-triggers-once`: Lagrella's "When an exiled card enters under your control this way" triggers only once? | keep | medium |
| 38 | `choosing-targets-includes-changing-them`: Psychic Battle: does changing a spell's targets count as choosing targets? | keep (yes) | medium |
| 39 | `this-turn-delayed-triggers-end-with-until-end-of-turn-effects`: Graceful Reprieve: does "when it dies this turn" catch a death in the cleanup step? | close call, lean keep (no) | low |
| 40 | `modified-event-caused-only-by-a-resolving-spell-or-ability`: a Darksteel Colossus sacrificed as a cost is shuffled in: did "a spell or ability" cause the shuffle (Psychogenic Probe)? | close call, lean keep (no) | low |
| 41 | `top-card-conditions-read-an-unrevealed-card`: Vampire Nocturnus: does "the top card is black" read a top card not yet revealed? | close call, lean keep (yes) | low |
| 42 | `legend-rule-groups-shared-names-transitively`: legend rule, Spy Kit creature sharing a name with two others: keep one or two? | close call, lean switch (two) | low |
| 43 | `aura-equipment-legal-as-each-subtype`: an Aura that is also an Equipment: where it can be, and when it falls off | keep | low |
| 44 | `unenterable-aura-not-chosen`: Show and Tell: is an Aura with nothing to enchant offered? | keep (no) | medium |
| 45 | `shuffle-instead-shuffled-by-the-owner`: a stolen Darksteel Colossus goes to its owner's library: who shuffles it in? | close call, lean switch (its controller) | low |
| 46 | "If you do" after a replaced token creation: `reflexive-trigger-per-specified-token` against CR 118.12 | switch to 118.12 (option A) | high |
| 47 | One "create" naming several kinds of tokens is one creation (the extension of the decided `for-each-tokens-counters-life-one-event`) | yes, accept | medium |
| 48 | Krenko's Buzzcrusher: which of two entries governs its per-land search? | keep the decided `choices-for-each-player-made-in-turn` | medium |
| 49 | Thieves' Auction's two rulings on an Aura with nothing to enchant | keep the engine's combined reading | medium |
| 50 | Open a conflict case (ruling-conflicts-15) on the "each player" rulings that act one player at a time? | yes | medium |
| 51 | Run judge-audit-3 over the hand-written cards' tests the second audit didn't see? | yes | medium |
| 52 | Confirm the five decided entries that name no decider | yes | high |
| 53 | Rulings stopping signal: accept "exhausted" as done for the rulings criterion (C1)? | yes, with judge-audit-3 as the independent check | medium |
| 54 | D3: the verified-card count | report it only (not a done criterion) | medium |
| 55 | D6: when to refresh the data (now with a newer CR, effective 2026-11-06) | after the engine is settled, as decided | high |
| 56 | The four deviations with no recorded review by you | accept all four | high |
| 57 | Charismatic Conqueror's endless loop against "0 failures" in the final sweep (C6) | excuse it as a registered known loop | high |
| 58 | Unpark roundtrip-probe-1 and property-tests-3? | yes, once `compile-manual-*` is done | medium |
| 59 | Reword the mutation criterion (C5) to count only mutants that aren't equivalent? | yes | high |
| 60 | D2: review the ruling discrepancy log and report to Wizards | keep it for the end, as decided | high |
| 61 | The "Revisit later" list | no action now; revisit before "done" | high |
| 62 | `grand-melee-departed-turn-as-the-marker-passes`: in Grand Melee, a departed player's next turn "would have begun" as a turn marker passes their seat (or once another marker stops making them wait), not only when the marker's new holder starts? | keep | medium |

## Part 1: the 45 provisional register entries

Each section gives: the question in plain words; what the engine does now; the other reading(s);
the rules that decide it and every ruling of the cards involved that bears on it, quoted; the
recommendation, with where it comes from; and the cards affected. "Other rulings" notes say what
a card's remaining rulings are about, so you can see none was left out. The register entry
itself (linked by its id) has the full text, the code and the tests.

### Characteristics and layers (rows 1–3)

#### 1. `entry-types-added-after-what-the-effect-says-it-is`

**Question.** Otherworldly Escort dies and comes back saying "It's a Spirit Detective. (It's no
longer a Human.)". Master Biomancer says creatures enter "as a Mutant in addition to its other
types". Both set the returning creature's types. Which wins: is it a Spirit Detective Mutant, or
only a Spirit Detective?

> Oracle, Otherworldly Escort: "When this creature dies, if it's not a Spirit, return it to the battlefield under its owner's control with four charge counters on it. It's a Spirit Detective. (It's no longer a Human.)"
>
> Oracle, Master Biomancer: "Each other creature you control enters with a number of additional +1/+1 counters on it equal to this creature's power and as a Mutant in addition to its other types."

**The engine now.** A Spirit Detective Mutant. Master Biomancer's effect changes the entering
event, and the event already includes "It's a Spirit Detective"; "in addition to its other types"
then adds Mutant. (So Metallic Mimic naming Mutant gives it a counter.)

**The alternative.** Give the Mutant type the timestamp of Master Biomancer's static ability
(613.7a), which is earlier than the returning effect's (613.7b). Then "It's a Spirit Detective"
overwrites it: a Spirit Detective only, and Metallic Mimic gives no counter.

**Rules.**

> CR 611.2e: "If a resolving spell or ability both puts a nontoken permanent onto the battlefield and creates a continuous effect stating that the permanent “is [characteristic],” that it “has [characteristic],” or that it doesn’t have a particular characteristic, that continuous effect applies simultaneously with the permanent entering the battlefield."
>
> CR 613.7n: "If a continuous effect generated by a static ability of an object and a continuous effect generated by a resolving spell or ability that applies to that object would receive a timestamp simultaneously, such as due to an effect that puts that object onto the battlefield and sets its characteristics (see rule 611.2e), the continuous effect from the object’s own static ability receives an earlier relative timestamp."
>
> CR 613.7a: "A continuous effect generated by a static ability has the same timestamp as the object the static ability is on, or the timestamp of the effect that created the ability, whichever is later."
>
> CR 614.1c: "Effects that read “[This permanent] enters with . . . ,” “As [this permanent] enters . . . ,” or “[This permanent] enters as . . . “ are replacement effects."
>
> CR 614.12: "To determine which replacement effects apply and how they apply, check the characteristics of the permanent as it would exist on the battlefield, taking into account replacement effects that have already modified how it enters the battlefield"

**Rulings.** Otherworldly Escort has none. Master Biomancer has one:

> Master Biomancer (2013-01-24): "To determine how many additional +1/+1 counters a creature enters with, use Master Biomancer's power as that creature is entering."

The cards whose counters depend on the type the creature enters as (added to the entry's Rules
field by this brief):

> Grumgully, the Generous (2019-10-04): "If a non-Human creature enters the battlefield as a copy of a Human creature, it won't get a +1/+1 counter. Similarly, if a Human enters as a non-Human creature, it will get a +1/+1 counter."
>
> Metallic Mimic (2017-02-09): "Even though Metallic Mimic is a Shapeshifter, other Shapeshifter creatures you control won't get a +1/+1 counter unless you chose Shapeshifter as Metallic Mimic entered the battlefield. If you do, that creature must be entering the battlefield as a Shapeshifter to get a +1/+1 counter. It won't get a +1/+1 counter if it enters the battlefield as a copy of a non-Shapeshifter creature."

The Master, Transcendent, the other "It's a ..." returner the entry names, on how its 611.2e
effect beats the creature's own abilities (also added by this brief):

> The Master, Transcendent (2024-03-08): "The Master's last ability will override any characteristic-defining abilities the creature has that set its power and/or toughness. For example, if you put a Robobrain War Mind onto the battlefield with The Master's last ability, its base power and toughness will be 3/3, and the number of cards in your hand won't affect its power at all."

(Grumgully's two other rulings restate its ability and say that creatures entering at the same time
as it get no counter; Metallic Mimic's three others are about choosing the type and about creatures
entering at the same time as it. Of The Master's ten others, one says that counters and other effects
that change power and toughness still apply to the creature; nine are about rad counters and milling.)

**Recommendation: keep. Confidence: medium.** No rule dates the result of an "enters as"
replacement effect against a 611.2e effect. The engine's reading gives Master Biomancer's words,
"in addition to its other types", their plain meaning: the types the creature is entering with.
Under the alternative those words would do nothing for every 611.2e returner. Source: the entry's
Why; registered by work item mutation-2's replacement.rs run (docs/MUTATION.md), which gives no
leaning.

**Cards affected.** Otherworldly Escort and The Master, Transcendent (and other "It's a [type]"
returners) with Master Biomancer; Metallic Mimic and Grumgully, the Generous, which look at the
entering creature's types.

#### 2. `static-effect-continuing-after-its-source-leaves-keeps-its-objects`

**Question.** Titania's Song's effect "continues until end of turn" after the Song leaves the
battlefield. Does the continuing effect apply only to the artifacts it was affecting when the Song
left, or, still being the Song's static effect, to every noncreature artifact until end of turn,
including one that enters later?

> Oracle, Titania's Song: "Each noncreature artifact loses all abilities and becomes an artifact creature with power and toughness each equal to its mana value. If this enchantment leaves the battlefield, this effect continues until end of turn."

**The engine now.** Locked: only the artifacts it was affecting as the Song left. A noncreature
artifact that enters later that turn keeps its abilities.

**The alternative.** The literal CR reading: the card changes only the duration (101.1). The
effect is still the static ability's effect, which isn't "locked in" (611.3a), so until end of
turn it applies to every noncreature artifact at each moment, a newcomer included.

**Rules.**

> CR 611.3a: "A continuous effect generated by a static ability isn’t “locked in”; it applies at any given moment to whatever its text indicates."
>
> CR 611.3b: "The effect applies at all times that the permanent generating it is on the battlefield or the object generating it is in the appropriate zone."
>
> CR 611.2c: "If a continuous effect generated by the resolution of a spell or ability modifies the characteristics or changes the controller of any objects, the set of objects it affects is determined when that continuous effect begins. After that point, the set won’t change. (Note that this works differently than a continuous effect from a static ability.)"
>
> CR 101.1: "Whenever a card’s text directly contradicts these rules, the card takes precedence. The card overrides only the rule that applies to that specific situation."
>
> CR 611.3d: "If the effect also grants that object an ability that functions only on the battlefield, that ability lasts as long as stated by the effect granting that permission or ability. If no duration is stated, it lasts until the end of the game. This is an exception to rules 611.3a–b."

**Rulings.** Titania's Song's one ruling is about summoning sickness, not about this:

> Titania's Song (2008-08-01): "A noncreature permanent that turns into a creature can attack, and its {T} abilities can be activated, only if its controller has continuously controlled that permanent since the beginning of their most recent turn. It doesn't matter how long the permanent has been a creature."

No other card has this wording, and no ruling of any date addresses the continuing effect (the
entry's search; Mind Stone, the test's artifact, has no rulings).

**Recommendation: close call, lean switch. Confidence: low.** The entry itself says "The literal
CR text leans toward the alternative", and the blind judge of judge audit 2 answered with the
alternative at medium confidence:

> Register static-effect-continuing-after-its-source-leaves-keeps-its-objects, Why: "The literal CR text leans toward the alternative; the audit judge (m-135) answered with it at medium confidence. Provisional, for the user to decide."
>
> docs/agents/reports/judge-audit-2.md: "The judge said yes, with medium confidence: the continuing effect is still the static ability's effect, which 611.3a says isn't locked in, and 611.3c applies it as a permanent enters."

For keeping the engine, the entry's Why recalls the card's original printed wording, where the
artifacts "return to normal" after the turn (that text isn't in the repository's data); it points to
the locked reading. Switching would change one assertion of one test
(`the_effect_continues_until_end_of_turn_after_it_leaves`, q4).

**Cards affected.** Titania's Song only.

#### 3. `keyword-counter-of-each-variant`

**Question.** Indominus Rex, Alpha enters with "a hexproof counter" if a discarded card "has
hexproof". If the discarded cards have hexproof and hexproof from black, does it get one hexproof
counter, or one counter of each (hexproof, hexproof from black)?

> Oracle, Indominus Rex, Alpha: "As Indominus Rex enters, discard any number of creature cards. It enters with a flying counter on it if a card discarded this way has flying. The same is true for first strike, double strike, deathtouch, hexproof, haste, indestructible, lifelink, menace, reach, trample, and vigilance."

**The engine now.** One counter of each variant (since gaps-fixes-2, Dec 3).

**The alternatives.** One hexproof counter for any variant (the engine before): "has hexproof"
finds a hexproof-from card (702.11e), and the counter named is a hexproof counter. Or a counter
only for plain hexproof.

**Rules.**

> CR 122.1b: "A keyword counter on a permanent or on a card in a zone other than the battlefield causes that object to gain that keyword. The keywords that a keyword counter can be are flying, first strike, double strike, deathtouch, decayed, exalted, haste, hexproof, indestructible, lifelink, menace, reach, shadow, trample, and vigilance, as well as any variants of those keywords. See rule 613.1f."
>
> CR 702.11d: "“Hexproof from [quality]” is a variant of the hexproof ability."
>
> CR 702.11e: "Any effect that looks for a card with hexproof will find a card with a “hexproof from [quality]” ability."

**Rulings.**

> Indominus Rex, Alpha (2023-11-10): "Indominus Rex's first ability will give it only one of each kind of counter, even if you discard more than one creature card with the relevant ability."

Kathril, Aspect Warper, worded the same way ("Put a flying counter on any creature you control if a
creature card in your graveyard has flying. Repeat this process for ..."):

> Kathril, Aspect Warper (2020-06-23): "If cards in your graveyard have multiple hexproof abilities (such as hexproof, hexproof from white, and hexproof from black), a counter of each variant kind will be put onto a creature."
>
> Kathril, Aspect Warper (2020-04-17): "You check once for each keyword. If you have two creature cards with flying in your graveyard, you put just one flying counter on a creature you control, not two."

(The second of those was missing from the entry; added by this brief.) The test's card with
hexproof from black:

> Knight of Grace (2018-04-27): "If an effect says that a creature loses hexproof or can be targeted as though it didn't have hexproof, this applies to hexproof from black as well."
>
> Knight of Grace (2018-04-27): ""Hexproof from [quality]" is a variant of the hexproof ability. "Hexproof from black" means "This permanent can't be the target of black spells your opponents control or abilities of black sources your opponents control.""

(Indominus Rex's other two rulings are about its draw ability; Kathril's other two about its timing
and which creatures get the counters; Knight of Grace's third about its +1/+0; Gladecover Scout has none.)

**Recommendation: keep. Confidence: medium.** Kathril's ruling answers the question for the same
wording, and 122.1b makes each variant a keyword counter of its own. Source: the entry (decided
by the worker of gaps-fixes-2 by this analogy).

**Cards affected.** Indominus Rex, Alpha (Kathril, Aspect Warper is settled by its own ruling).

### Combat (rows 4–7)

#### 4. `deathtouch-lethal-for-excess-by-damage-dealt`

**Question.** Abilities like Aegar's trigger on "excess damage". With deathtouch, any damage
"assigned" counts as lethal (702.2c). If a deathtouch creature's combat damage to a creature is
reduced to 0 (Lashknife Barrier) or redirected elsewhere (Lancers en-Kor), while another source
damages the creature at the same time, is 1 still lethal for it? And is deathtouch damage
redirected onto a creature lethal for that creature?

**The engine now.** By the damage actually dealt: damage reduced to 0 isn't dealt (120.8),
redirected damage is dealt to its new recipient. So neither makes 1 lethal for the creature it was
assigned to, and redirected deathtouch damage does make 1 lethal for the creature it lands on.

**The alternative.** By the assignment (702.2c's word "assigned"): the original creature has 1 as
lethal whatever happens to the damage; a creature receiving redirected deathtouch damage doesn't.

**Rules.**

> CR 702.2c: "Any nonzero amount of combat damage assigned to a creature by a source with deathtouch is considered to be lethal damage for the purposes of determining if excess damage is being dealt."
>
> CR 120.10: "Some triggered abilities check whether a permanent has been dealt excess damage. These abilities check after the permanent has been dealt damage by one or more sources. If those sources together dealt an amount of damage to a creature greater than lethal damage, excess damage equal to the difference was dealt to that creature."
>
> CR 120.8: "If a source would deal 0 damage, it does not deal damage at all."
>
> CR 614.9: "Some effects replace damage dealt to one battle, creature, planeswalker, or player with the same damage dealt to another battle, creature, planeswalker, or player; such effects are called redirection effects."

**Rulings.**

> Aegar, the Freezing Flame (2021-02-05): "Even 1 damage dealt to a creature from a source with deathtouch is considered lethal damage, so any amount greater than that will cause excess damage to be dealt, even if the total amount of damage isn't greater than the creature's toughness. Note that a source of damage having deathtouch has no effect on damage dealt to planeswalkers."
>
> Aegar, the Freezing Flame (2021-02-05): "A creature has been dealt excess damage if one or more sources deal more damage to it than the minimum amount of damage required to be lethal damage. In most cases, this means damage greater than its toughness, but consider the damage already dealt to it that turn."
>
> Lancers en-Kor (2013-07-01): "When you redirect combat damage it is still combat damage."

(The last two were missing from the entry; added by this brief. Aegar's other four rulings are
about planeswalkers, battles and who dealt the damage; Lancers en-Kor's other four, Captain's
Maneuver's two and Harm's Way's five are about the limits of their redirection; Lashknife Barrier
and Benevolent Unicorn have none.)

**Recommendation: keep. Confidence: medium.** 120.10 and Aegar's ruling speak of damage "dealt";
702.2c's "assigned" fits the usual case, where damage is dealt as assigned. Source: the entry's
Why; registered by mutation-2's replacement.rs run, with no leaning.

**Cards affected.** Aegar, the Freezing Flame and the other excess-damage abilities, with Lashknife
Barrier, Benevolent Unicorn, Lancers en-Kor, Captain's Maneuver, Harm's Way.

#### 5. `could-attack-if-its-cost-to-attack-could-be-paid`

**Question.** Season of the Witch destroys untapped creatures that didn't attack, "except for
creatures that couldn't attack". Could a creature attack if it can attack only when its
controller pays a cost (Propaganda, Ghostly Prison)?

> Oracle, Season of the Witch: "At the beginning of the end step, destroy all untapped creatures that didn't attack this turn, except for creatures that couldn't attack."
>
> Oracle, Propaganda: "Creatures can't attack you unless their controller pays {2} for each creature they control that's attacking you."

**The engine now.** It could, if its controller could have paid the cost when the declare
attackers step began (for some player, planeswalker or battle it could attack), each creature's
cost judged alone. If the cost couldn't be paid, it couldn't attack.

**The alternatives.** (A) No creature that has to pay could attack: nobody is required to pay
(508.1d), and rulings let such a creature stay home even when it "must attack". (B) Every such
creature could attack, payable or not (the old hand-written card's reading).

**Rules.**

> CR 508.1: "If at any point during the declaration of attackers, the active player is unable to comply with any of the steps listed below, the declaration is illegal"
>
> CR 508.1d: "If a creature can’t attack unless a player pays a cost, that player is not required to pay that cost, even if attacking with that creature would increase the number of requirements being obeyed."
>
> CR 508.1h: "If any of the chosen creatures require paying costs to attack, or if any optional costs to attack were chosen, the active player determines the total cost to attack."

**Rulings.**

> Season of the Witch (2013-09-20): "At the beginning of every end step, regardless of whose turn it is, the second ability triggers. When it resolves every creature that could have been declared as an attacker during that turn’s Declare Attackers Step but wasn’t will be destroyed."
>
> Season of the Witch (2013-09-20): "A creature won’t be destroyed if it was unable to attack that turn, even if you had a way to enable it to attack. For example, a creature that had summoning sickness wouldn’t be destroyed even if you had a way to give it haste."
>
> Propaganda (2004-10-04): "Paying this cost is not an instant or any other kind of ability, it is an additional cost on the declaration of the attacker."
>
> Propaganda (2004-10-04): "The payment is made during the declare attackers step at the same time you are declaring the attacker."
>
> Archangel of Tithes (2015-06-22): "If you control an untapped Archangel of Tithes, your opponents can choose to not attack with a creature that must attack if able. The same is true with respect to an attacking Archangel of Tithes and a creature that must block if able."
>
> Norn's Annex (2011-06-01): "If you control Norn's Annex, your opponents can choose not to attack with a creature with an ability that says it must attack."
>
> Norn's Annex (2011-06-01): "The controller of each creature attacking you or a planeswalker you control pays either {W} or 2 life as attackers are being declared."
>
> Norn's Annex (2011-06-01): "If you're at 1 life or less, you can't pay 2 life."
>
> Ghostly Prison (2014-02-01): "Unless some effect explicitly says otherwise, a creature that can't attack you can still attack a planeswalker you control."
>
> Windborn Muse (2022-12-08): "Creatures may still attack planeswalkers you control without their controller paying a cost."

The second Season of the Witch ruling and every ruling here from Norn's Annex down were missing
from the entry (it said the cards' rulings "say nothing more about it"); added by this brief.
**The second Season ruling matters:** a creature that was "unable to attack" isn't destroyed "even
if you had a way to enable it to attack". Paying Propaganda's cost could be called such a way
(alternative A); but paying it is part of declaring the attack (Propaganda's rulings), not an
effect you would have had to create first, like the ruling's haste. (Propaganda's other rulings
are about several attacks, several Propagandas, Two-Headed Giant and planeswalkers, the last in the
same words as Ghostly Prison's above; Ghostly Prison's other is about Two-Headed Giant; Norn's
Annex's other six are about paying several attack costs and about Phyrexian mana.)

**Recommendation: close call, lean keep. Confidence: low.** The Season ruling's test is whether
the creature "could have been declared as an attacker", and a creature whose cost can be paid
can be declared. Source: the review of compile-manual-combat, which registered it and left it
open:

> docs/agents/items/compile-manual-combat.md: "Provisional entry `could-attack-if-its-cost-to-attack-could-be-paid` (the alternatives: every creature with a cost to attack couldn't, by 508.1d's analogy; or every one could, the hand-written reading) awaits a decision."

**Cards affected.** Season of the Witch, with Propaganda, Ghostly Prison, Windborn Muse, Norn's
Annex, Archangel of Tithes and other costs to attack.

#### 6. `could-block-judged-as-the-exchange-happens`

**Question.** General Jarkeld swaps the blockers of two attackers "if each of those creatures could
be blocked by all creatures that the other is blocked by". Is that judged as the ability resolves,
with the blockers as they are now (a blocker that has become tapped couldn't block), as Sorrow's
Path's rulings judge the same question? And does a limit on how many creatures block an attacker
(menace: at least two) count?

> Oracle, General Jarkeld: "{T}: Choose two target blocked attacking creatures. If each of those creatures could be blocked by all creatures that the other is blocked by, each creature that's blocking exactly one of those attacking creatures stops blocking it and is blocking the other attacking creature."
>
> Oracle, Sorrow's Path: "{T}: Choose two target blocking creatures controlled by the same opponent. If each of those creatures could block all creatures that the other is blocking, remove both of them from combat. Each one then blocks all creatures the other was blocking."

**The engine now.** Both cards are judged as the ability resolves: evasion, protection, blocking
restrictions and being tapped count; costs to block don't. Each blocker is judged alone, so menace
isn't counted: Jarkeld can leave a creature with menace blocked by one creature.

**The alternatives.** Judge Jarkeld as though the blockers were untapped (the old hand-written
reading: they were legal when declared, and 506.4b keeps a tapped blocker blocking). Or judge the
blockers an attacker would end up with as a block, so menace counts ("other blocking restrictions"
in Sorrow's Path's ruling).

**Rules.**

> CR 509.1a: "The chosen creatures must be untapped and they can’t also be battles."
>
> CR 509.1b: "The defending player checks each creature they control to see whether it’s affected by any restrictions (effects that say a creature can’t block, or that it can’t block unless some condition is met). If any restrictions are being disobeyed, the declaration of blockers is illegal."
>
> CR 506.4b: "Tapping or untapping a creature that’s already been declared as an attacker or blocker doesn’t remove it from combat and doesn’t prevent its combat damage."
>
> CR 702.111b: "A creature with menace can’t be blocked except by two or more creatures."

**Rulings.**

> Sorrow's Path (2009-10-01): "When determining whether a creature could block all creatures the other is blocking, take into account evasion abilities (like flying), protection abilities, and other blocking restrictions, as well as abilities that allow a creature to block multiple creatures or block as though a certain condition were true. Take into account whether those creatures are tapped, but not whether they have costs to block (since those apply only as blockers are declared)."
>
> Sorrow's Path (2009-10-01): "The first ability can target any two blocking creatures a single opponent controls. Whether those creatures could block all creatures the other is blocking isn’t determined until the ability resolves."
>
> Sorrow's Path (2009-10-01): "When the first ability resolves, if all the creatures that one of the targeted creatures was blocking have left combat, then the other targeted creature is considered to be able to block all creatures the first creature is blocking. If the ability has its full effect, the second creature will be removed from combat but not returned to combat; it doesn’t block anything."

(The third was missing from the entry; added by this brief. Sorrow's Path's other four are about
its triggers and what a "blocking creature" is.) General Jarkeld's two say nothing about it:

> General Jarkeld (2004-10-04): "Does not undo any abilities which triggered due to the declaration of blockers. A creature which is switched away still has any triggered abilities resolve on it."
>
> General Jarkeld (2004-10-04): "The new blocker does not trigger any abilities which trigger on creatures becoming blockers, because the creatures were already blockers and the simple change of who is blocking does not trigger such abilities."

**Recommendation: keep for tapped blockers (medium); close call, lean switch for menace (low).**
For tapped blockers, Sorrow's Path's ruling on the same question is the closest source, and 509.1a
makes being untapped a condition of blocking. For menace, the same ruling counts "evasion
abilities" and "other blocking restrictions", and menace is an evasion ability that limits how an
attacker can be blocked; the engine judging each blocker alone is what the hand-written abilities
did, not a reading a source supports. Source: for tapped blockers, the entry's Why; the menace lean is
this brief's. The compile-manual-combat item, whose review left both parts open, gives no leaning:

> docs/agents/items/compile-manual-combat.md: "Blocks made by Camouflage's piles and by the exchanges of blocks are judged creature by creature (`can_block`), so the limits on how many creatures block an attacker (menace) aren't applied: provisional entries `camouflage-piles-judged-creature-by-creature` and (extended) `could-block-judged-as-the-exchange-happens` await a decision."

**Cards affected.** General Jarkeld, Sorrow's Path.

#### 7. `camouflage-piles-judged-creature-by-creature`

**Question.** Camouflage replaces the declaration of blockers with random piles: "Each creature in a
pile that can block the creature that pile is assigned to does so." Does a lone creature in the
pile of an attacker with menace block it?

> Oracle, Camouflage: "This turn, instead of declaring blockers, each defending player chooses any number of creatures they control and divides them into a number of piles equal to the number of attacking creatures for whom that player is the defending player."
>
> Oracle, Camouflage: "Assign each pile to a different one of those attacking creatures at random. Each creature in a pile that can block the creature that pile is assigned to does so."

**The engine now.** Yes: each creature is judged alone (can it block at all, evasion, protection,
restrictions); limits on how many creatures block an attacker restrict a declaration of blockers,
which the piles replace.

**The alternative.** Apply the limits to each pile as a block: too few able creatures and none
blocks; too many and the defending player chooses which do.

**Rules.**

> CR 509.1b: "If any restrictions are being disobeyed, the declaration of blockers is illegal."
>
> CR 702.111b: "A creature with menace can’t be blocked except by two or more creatures."

**Rulings.** Camouflage has none.

**Recommendation: keep. Confidence: low.** The card asks the question of "each creature in a
pile", and the CR checks menace against a declaration of blockers, which Camouflage replaces.
Note that row 6's menace part leans the other way for Jarkeld; the two cards' wordings differ
("could be blocked by all creatures" judges the set, "each creature ... that can block" judges
one creature). Source: the review of compile-manual-combat (registered what the card does; no
leaning).

**Cards affected.** Camouflage.

### Copy (row 8)

#### 8. `exiled-cards-copied-only-while-in-exile`

**Question.** Baron Helmut Zemo's boast exiles black cards as its cost, then "Copy those exiled
cards". If one of them leaves exile before the ability resolves, is it still copied?

> Oracle, Baron Helmut Zemo: "Boast — Exile any number of black cards from your graveyard with fifteen or more black mana symbols among their mana costs: Copy those exiled cards. You may cast up to three of the copies without paying their mana costs."

**The engine now.** No: only the cards still in exile are copied (one that left is a new object
elsewhere, 400.7).

**The alternative.** Copy it from its last known information (608.2h), as God-Eternal Kefnet's
ruling does for a card that left the hand.

**Rules.**

> CR 400.7: "An object that moves from one zone to another becomes a new object with no memory of, or relation to, its previous existence. This rule has the following exceptions."
>
> CR 400.7j: "If an effect causes an object to move to a public zone, other parts of that effect can find that object. If the cost of a spell or ability causes an object to move to a public zone, that spell or ability’s effects can find that object."
>
> CR 608.2h: "If the effect requires information from a specific object, including the source of the ability itself, the effect uses the current information of that object if it’s in the public zone it was expected to be in; if it’s no longer in that zone, or if the effect has moved it from a public zone to a hidden zone, the effect uses the object’s last known information."

**Rulings.** Baron Helmut Zemo has none. The closest case, Isochron Scepter (an ability copying a
card its source exiled earlier):

> Isochron Scepter (2020-08-07): "If Isochron Scepter leaves the battlefield while the activated ability is on the stack, the ability can still make a copy. On the other hand, if the imprinted card leaves the exile zone while the activated ability is on the stack, the copy can't be made."

The other way, God-Eternal Kefnet (a card revealed as it was drawn):

> God-Eternal Kefnet (2019-05-03): "If the card leaves your hand before Kefnet's triggered ability resolves, you'll copy it using its last known information."
>
> God-Eternal Kefnet (2019-05-03): "The copy is created in and cast from your hand."

(Isochron Scepter's four other rulings are about casting the copy; Kefnet's sixteen others are about
its other abilities. Spellbinder, Elite Arcanist, Saruman of Many Colors, Surge to Victory and
Zethi, which also copy a card exiled earlier, have no ruling on the card leaving exile.)

**Recommendation: keep. Confidence: medium.** Isochron Scepter's ruling is the same shape (a
card exiled earlier by the same source, then copied); Kefnet's is about a card an event named,
not one named by the zone it is in. Source: the entry's Why (registered by register-sweep-2, no
leaning).

**Cards affected.** Baron Helmut Zemo.

### Decisions and policies (row 9)

#### 9. `kept-for-counters-none-able-all-sacrificed`

**Question.** Promise of Loyalty: "Each player puts a vow counter on a creature they control and
sacrifices the rest." You decided (Nov 20) that a creature that can't have the counter can't be
chosen for it. What happens to a player whose creatures all can't have counters (Melira's Keepers;
creatures under Solemnity)?

> Oracle, Promise of Loyalty: "Each player puts a vow counter on a creature they control and sacrifices the rest. Each of those creatures can't attack you or planeswalkers you control for as long as it has a vow counter on it."

**The engine now.** They put no counter (they can't), so no creature is "the one", and all their
creatures are sacrificed.

**The alternative.** They still choose a creature (no counter goes on it, 609.3) and keep it,
sacrificing only the others.

**Rules.**

> CR 608.2d: "The player can’t choose an option that’s illegal or impossible"
>
> CR 609.3: "If an effect attempts to do something impossible, it does only as much as possible."

**Rulings.**

> Promise of Loyalty (2021-04-16): "Each player, including you, must put a vow counter on a creature they control if able. They can't choose to opt out and sacrifice all of their creatures. The creature you put a vow counter on will remember its promise if another player gains control of it."
>
> Agitator Ant (2020-04-17): "If a creature can't have +1/+1 counters put on it, its controller can't choose it just to have it become goaded. If it can have counters put on it but replacement effects cause it not to receive +1/+1 counters, it doesn't become goaded."
>
> Solemnity (2017-07-14): "If the cost of an ability or an additional cost of a spell requires putting counters on an artifact, creature, enchantment, or land, that cost can’t be paid. If a resolving spell or ability says that a player may put counters on one of those objects, that player can’t choose to do so."
>
> Melira's Keepers (2011-06-01): "Melira's Keepers can't have any kind of counters placed on it, not just -1/-1 counters."
>
> Melira's Keepers (2011-06-01): "If Melira's Keepers would enter with a counter on it, it simply enters without that counter."

The nearest ruling for the alternative, on an instruction to put a counter that can't be put: the
player fails to put it and the rest of the instruction still happens (609.3). It names the permanent,
so it says nothing about choosing one:

> Solemnity (2017-07-14): "While resolving a cumulative upkeep trigger of a permanent, you’ll fail to put a counter on that permanent, then you may pay for the age counters already on it. If it has no age counters on it, you may pay {0}."

(Agitator Ant's ruling and Solemnity's two were missing from the entry, which cites Agitator Ant's in
its Why; added by this brief, the cumulative upkeep one by its review. Promise of Loyalty's two others are
about a counter removed or moved; Melira's Keepers' two others about infect and copies; Agitator Ant's
six others about its own choice ("if any") and goad; Solemnity's eight others about counters already
there, replacement effects that would put counters (they may still be applied), tribute, cards off the
battlefield, infect, wither, and permanents entering with or under it.)

**Recommendation: keep. Confidence: medium.** Agitator Ant's ruling rules out choosing a creature
that can't have the counters, and "the rest" are then all of them. Note what keeping means: under
Solemnity, Promise of Loyalty is a wrath for everyone. Source: the entry; registered by
user-decisions-nov20b, whose review checked every ruling of the two cards and every ruling with
"the rest" and "counter".

**Cards affected.** Promise of Loyalty, with Melira's Keepers, Solemnity and other "can't have
counters" effects.

### Players and multiplayer (rows 10–13)

#### 10. `copy-effect-doesnt-see-an-original-out-of-range`

**Question.** With the limited range of influence option, Mystic Reflection chose a creature within
range. Before creatures enter, a player out of range gains control of that creature (Ray of
Command). Do the entering creatures still copy it?

> Oracle, Mystic Reflection: "Choose target nonlegendary creature. The next time one or more creatures or planeswalkers enter this turn, they enter as copies of the chosen creature."

**The engine now.** No: the effect gets the copiable values as the creatures enter, and it can't
see an object out of range (801.11), so the copy instruction is ignored (801.13).

**The alternatives.** Copy it anyway (it was chosen in range, and copying only reads values;
801.10 is about affecting objects). Or copy it as it last was within range, like a creature that
left the battlefield (the second ruling below).

**Rules.**

> CR 801.11: "If a spell or ability requires information from the game, it gets only information from within its controller’s range of influence. It doesn’t see objects or events outside its controller’s range of influence."
>
> CR 801.13: "The limited range of influence option can cause the modified event to contain instructions that can’t be carried out, in which case the player simply ignores the impossible instructions."
>
> CR 801.10: "Spells and abilities can’t affect objects or players outside their controller’s range of influence."

**Rulings.**

> Mystic Reflection (2021-02-05): "In most cases, the copiable values of the target creature won’t change between Mystic Reflection resolving and the next time one or more creatures or planeswalkers enter the battlefield. In some unusual cases, they might, and if they do, use the copiable values of the creature at the time the permanents enter the battlefield."
>
> Mystic Reflection (2021-02-05): "If Mystic Reflection resolves, but the target creature leaves the battlefield before the next time one or more creatures or planeswalkers enter the battlefield, use the copiable values of the target creature as it last existed on the battlefield to determine what the entering permanents copy."

(Its nine others are about foretell, the order of entry effects and what is copied; Ray of
Command's three are about tapping; Clone's eight, about what Clone copies, include "Clone's ability
doesn't target the chosen creature.")

**Recommendation: keep. Confidence: medium.** 801.11 is general: the effect gets "only
information from within its controller’s range". Source: the entry; registered by mutation-2's
replacement.rs run, with no leaning.

**Cards affected.** Mystic Reflection and other "enter as copies of the chosen creature" effects,
in Emperor, Grand Melee and other limited-range games.

#### 11. `processes-of-several-players-one-after-another`

**Question.** Divergent Transformations exiles two creatures; "For each of those creatures, its
controller reveals cards ... until they reveal a creature card, puts that card onto the
battlefield, then shuffles". When the two creatures belong to different players, do the players do
this at the same time, step by step, or one player after the other?

> Oracle, Divergent Transformations: "Exile two target creatures. For each of those creatures, its controller reveals cards from the top of their library until they reveal a creature card, puts that card onto the battlefield, then shuffles the rest into their library."

**The engine now.** One player after the other, in APNAP order, each doing the whole process
before the next starts. "Each player ..." instructions are different: each step is done by all
players at once (608.2e). The difference shows when the first creature affects the second's entry
(Grafdigger's Cage) or would see it enter (Soul Warden).

**The alternatives.** (A) Step by step at once, as 608.2e and 608.2f's words suggest (608.2f's
example ties "can't be processed simultaneously" to one library); Divergent Transformations'
rulings would then be logged as inconsistent with the CR. (B) Divergent Transformations by its
rulings, (A) for Chaos Mutation and Chaotic Transformation, which have no ruling on two players.

**Rules.**

> CR 608.2e: "Some spells and abilities have multiple steps or actions, denoted by separate sentences or clauses, that involve multiple players. In these cases, the choices for the first action are made in APNAP order, and then the first action is processed simultaneously. Then the choices for the second action are made in APNAP order, and then that action is processed simultaneously, and so on. See rule 101.4."
>
> CR 608.2f: "Some spells and abilities include actions taken on multiple players and/or objects. In most cases, each such action is processed simultaneously. If the action can’t be processed simultaneously, it’s instead processed considering each affected player or object individually. APNAP order is used to make the primary determination of the order of those actions."
>
> CR 608.2f: "As Soulfire Eruption resolves, the player can’t exile the top card of their library multiple times at the same time, so they first choose which target they are considering, then they exile the top card of their library, and finally Soulfire Eruption deals damage to that target."
>
> CR 101.4: "If multiple players would make choices and/or take actions at the same time, the active player (the player whose turn it is) makes any choices required, then the next player in turn order (usually the player seated to the active player’s left) makes any choices required, followed by the remaining nonactive players in turn order. Then the actions happen simultaneously."
>
> CR 701.44d: "If multiple permanents are instructed to explore at the same time, the first player in APNAP order who controls (or, in the case of a permanent no longer on the battlefield, last controlled; see rule 701.44c) one or more of those permanents chooses one of them and it explores. Then this process is repeated for each remaining instruction to explore."
>
> CR 701.55d: "If more than one player is instructed to face a villainous choice, the entire process described in rule 701.55a is performed for each of those players one at a time in APNAP order. This is an exception to rule 608.2e."

**Rulings.** On the card itself:

> Divergent Transformations (2016-11-08): "The two creatures that are put onto the battlefield are put onto the battlefield sequentially. Triggered abilities of the second won't see the first enter the battlefield."
>
> Divergent Transformations (2016-11-08): "If two players' creatures are exiled this way, start with the player whose turn it is. If that player controlled a creature exiled this way, that player follows the process on Divergent Transformations to replace it. If not, proceed to the next player in turn order. Repeat until the players who controlled the exiled creatures have each replaced those creatures."
>
> Divergent Transformations (2016-11-08): "If one player's creatures are exiled this way, that player repeats this process twice."
>
> Divergent Transformations (2016-11-08): "Any abilities that trigger during the resolution of Divergent Transformations will wait to be put onto the stack until Divergent Transformations finishes resolving. An ability that triggers on the first creature entering the battlefield may target the second creature and vice versa."

On the same wording without two players:

> Chaotic Transformation (2022-09-09): "If a player controls multiple permanents that were exiled this way, that player first chooses which target they’re considering, then they reveal cards until they reveal a card that shares a type with that permanent as it last existed on the battlefield, then they put that card onto the battlefield and shuffle. They then repeat this process for the remaining targets they controlled."
>
> Chaos Mutation (2022-10-07): "The phrase "target creatures controlled by different players" means that no two targets may be controlled by the same player."

On 608.2f's own example (missing from the entry; added by this brief):

> Soulfire Eruption (2020-11-10): "As Soulfire Eruption resolves, if you have chosen multiple targets (and we really hope you have), those targets will be handled one at a time in turn order. Start with targets that are either the player whose turn it is (probably you) or permanents that player controls. You choose the relative order of targets within that group. For whichever target you select first, exile the top card of your library, then Soulfire Eruption deals damage to that target. Repeat this process for each subsequent target in the group. After that group is done, move on to targets that are either the next player in turn order or permanents they control. Again, you choose the relative order of targets in that group. Repeat the whole process for each other player."

"Each player" instructions, all at once:

> Collision of Realms (2022-02-18): "All creatures are shuffled into their owners' libraries at the same time. Then all players who shuffled nontoken creatures into their library this way reveal cards. Then all creature cards revealed this way enter the battlefield at the same time. Then all other cards are put on the bottom of their owners' libraries. Any abilities that triggered during this process are then put on the stack, starting by those controlled by the active player in an order of that player's choice, then continuing with each other player's abilities in turn order. The last player to put their abilities on the stack will be the first player to have their abilities resolve. A player who controls no creatures or who controls only creature tokens will still shuffle their library."
>
> Warp World (2009-10-01): "4) Each player puts all artifact, land, and creature cards revealed this way onto the battlefield. All of these cards enter at the same time."
>
> Indomitable Creativity (2017-02-09): "All of the exiled cards are put onto the battlefield at the same time."
>
> Pir's Whim (2018-06-08): "When Pir’s Whim resolves and your friends perform their actions, first the next friend in turn order (or, if it’s a friend’s turn, that friend) searches their library for a land without revealing the card they choose, then each other friend in turn order does the same. Then all the lands are put onto the battlefield at the same time."
>
> Pir's Whim (2018-06-08): "When Pir’s Whim resolves and your foes perform their actions, first the next foe in turn order (or, if it’s a foe’s turn, that foe) chooses an artifact or enchantment they control, then each other foe in turn order does the same, then all chosen permanents are sacrificed at the same time. Foes will know choices made by earlier players when making their choices."

"Each player" instructions, one player at a time (see also row 50):

> Rootweaver Druid (2020-11-10): "When the triggered ability resolves, first the next opponent in turn order (or, if it's an opponent's turn, the opponent whose turn it is) decides whether or not to search their library and puts the land cards onto the battlefield as instructed. Each opponent will know what players before them did when deciding what they are going to do. Then each player who searched their library shuffles it."
>
> Círdan the Shipwright (2023-06-16): "After the votes are revealed, first the player whose turn it is draws a card for each vote they received, then each other player in turn order does so. Then, if the first player received no votes, they may put a permanent card from their hand onto the battlefield. Then each other player in turn order does the same."

Several players' processes, one at a time (villainous choice):

> Hunted by The Family (2023-10-13): "If a spell or ability requires multiple players to face a villainous choice, the result is a little different from other effects in Magic. In that case, the first player in turn order makes their choice and the action for that choice is performed before the next player makes their choice. Then each of the remaining players repeat this process in turn order."

What changes between the two readings (missing from the entry; added by this brief):

> Soul Warden (2025-01-24): "If this creature enters at the same time as one or more other creatures, its ability will trigger for each of those other creatures."
>
> Hakbal of the Surging Soul (2023-11-10): "If you control multiple Merfolk, you choose the order in which they explore. Make sure it's clear which Merfolk is exploring before you reveal any cards."
>
> Hakbal of the Surging Soul (2023-11-10): "Each of your Merfolk creatures will explore during the resolution of Hakbal of the Surging Soul's first ability. Players won't be able to respond between the explores."

(The entry quotes every ruling of Divergent Transformations, Chaotic Transformation, Chaos Mutation,
Collision of Realms and Warp World. Of those not quoted here, Divergent Transformations' four others
are about its cost, its targets and a library with no creature card; Warp World's nine others spell
out its other steps, each done by every player at once, and cover tokens, commanders and triggers
waiting until it has finished resolving; Chaotic Transformation's and Collision of Realms' others say
the targets are exiled at once and each player reveals one creature card at most. The other cards'
remaining rulings are about their own details: votes, friends and foes, explore, villainous choices,
Soulfire Eruption's exiled cards, and what Indomitable Creativity and Rootweaver Druid do when a player
has fewer cards to find or nothing destroyed.)

**Recommendation: keep. Confidence: medium.** Work item ruling-conflicts-14 investigated this with
an investigator and a separate skeptic; both concluded that nothing settles it and recommended
keeping the engine:

> docs/agents/items/ruling-conflicts-14.md: "My recommendation on 1: keep R1, and mark the entry decided if you agree."
>
> docs/agents/items/ruling-conflicts-14.md: "Divergent Transformations' rulings are the only Wizards text on exactly this case. They are current on Gatherer and were printed again in 2023, in notes that did update other reprints' notes."
>
> docs/agents/items/ruling-conflicts-14.md: "Chaotic Transformation and Chaos Mutation should follow Divergent Transformations. Their wording is the same, and cards worded alike should play alike."

Krenko's Buzzcrusher, which this entry's reading would also cover, is row 48.

**Cards affected.** Divergent Transformations, Chaotic Transformation and Chaos Mutation when two
or more players' permanents are exiled.

#### 12. `entering-event-includes-its-controller-for-range`

**Question.** With the limited range of influence option, a battle enters. Its controller is out of
my range, its protector is in it. Does my "Whenever another permanent enters" see it? A battle is
"within range" through its protector (801.2d); the question is whether the battle's controller is
also part of the entering event.

**The engine now.** The controller is part of every entering event, so the battle isn't seen.

**The alternative.** The event is what the trigger condition names, here the permanent alone, as
you decided for combat triggers (`range-combat-trigger-events`, Oct 21). The battle is in range
through its protector, so the ability triggers.

**Rules.**

> CR 801.7: "A triggered ability doesn’t trigger unless its trigger event happens entirely within the range of influence of its source’s controller."
>
> CR 801.7a: "If a trigger event includes an object moving out of or into a player’s range of influence, use the game state before or after the event as appropriate to determine whether the triggered ability will trigger. See rules 603.6 and 603.10."
>
> CR 801.2d: "An object is within a player’s range of influence if it’s controlled by that player or by another player within that many seats of that player. In addition, a battle is within a player’s range of influence if it’s protected by that player or by another player within that many seats of that player."
>
> CR 310.9a: "As a battle enters the battlefield, its controller chooses a player to be its protector."

**Rulings.** None: Invasion of Belenon (the test's battle) has none, and no ruling in the data
mentions a range of influence together with a battle or a protector (the entry's search, checked
again for this brief).

**Recommendation: switch. Confidence: medium.** Your own decision for combat triggers says the
event consists of what the trigger condition describes:

> Register range-combat-trigger-events, Decision: "Decided by the user, Oct 21: as in the example, only what the trigger condition names."

The review of register-sweep-2 noted that this reasoning points to the alternative here:

> docs/agents/reports/register-sweep-2.md: "`entering-event-includes-its-controller-for-range` (the user's reasoning for combat triggers, "the event consists of what the trigger condition describes", points to the alternative, as the entry says, but the user decided combat triggers only)"

The source is that report; the "switch" is this brief's, for consistency with your Oct 21
decision. It only matters for battles (for any other permanent the two checks are one).

**Cards affected.** Battles entering in limited-range games, against abilities that trigger on a
permanent entering.

#### 13. `departed-players-next-turn`

**Question.** A player leaves the game while a turn of theirs was going to be skipped (Chronatog's
"You skip your next turn." was waiting, or an extra turn of theirs was coming under Gerrard's
Hourglass Pendant). Their "until your next turn" effects last until their next turn "would have
begun" (800.4m). Is the skipped turn that "next turn"?

> Oracle, Gerrard's Hourglass Pendant: "If a player would begin an extra turn, that player skips that turn instead."

**The engine now.** No: their next turn is the first one that would have begun had they stayed.
A turn a skip effect would have skipped uses that effect up and doesn't count (614.10a).

**The alternative.** A skip effect has nothing to skip for a player who has left (none of their
turns begins anyway, 800.4k), so the next turn is the first that comes, skipped or not; the
effects would end a turn (or a round) earlier.

**Rules.**

> CR 800.4k: "If a player who has left the game would begin a turn, that turn doesn’t begin."
>
> CR 800.4m: "When a player leaves the game, any continuous effects with durations that last until that player’s next turn or until a specific point in that turn will last until that turn would have begun. They neither expire immediately nor last indefinitely."
>
> CR 614.10a: "Anything scheduled for a skipped step, phase, or turn won’t happen. Anything scheduled for the “next” occurrence of something waits for the first occurrence that isn’t skipped. If two effects each cause a player to skip their next occurrence, that player must skip the next two; one effect will be satisfied in skipping the first occurrence, while the other will remain until another occurrence can be skipped."
>
> CR 702.26n: "If a phased-out permanent phased out under the control of a player who has left the game, that permanent phases in during the next untap step after that player’s next turn would have begun."

**Rulings.**

> Mass Diminish (2019-08-23): "In a multiplayer game, if you leave the game after Mass Diminish resolves but before your next turn begins, its effect lasts until your next turn would have begun. It neither expires immediately nor lasts indefinitely."
>
> Gerrard's Hourglass Pendant (2022-09-09): "Extra turns can still be created while Gerrard’s Hourglass Pendant is on the battlefield. They’re not skipped until they would begin, so if Gerrard’s Hourglass Pendant leaves the battlefield before that happens, the extra turns will be unaffected."
>
> Ugin's Nexus (2014-09-20): "Extra turns can still be created while Ugin's Nexus is on the battlefield. They're not skipped until they would begin, so if Ugin's Nexus leaves the battlefield before that happens, the extra turns will be unaffected."
>
> Stranglehold (2011-09-22): "If an opponent’s extra turn is created while Stranglehold is on the battlefield, but Stranglehold leaves the battlefield before that turn would begin, that opponent takes the extra turn as normal."
>
> Magosi, the Waterveil (2009-10-01): "If you somehow activate Magosi’s third and fourth abilities during the same turn, the effects will cancel each other out. The turn you skip is the next one you would take, which is the turn created by Magosi’s fourth ability. It doesn’t matter in which order the abilities resolved."
>
> Chronosavant (2006-09-25): "If Chronosavant is in your graveyard, you can activate this ability multiple times in response to itself. The first one that resolves will return Chronosavant to the battlefield and make you skip your next turn. The others will just make you skip turns."

(Ugin's Nexus', Stranglehold's, Magosi's and Chronosavant's were missing from the entry; added by
this brief. None speaks of a player who has left. The cards' other rulings are about other parts of the cards:
the Pendant's return ability, Mass Diminish's power and flashback, Stranglehold's searches,
Magosi's costs.)

**Recommendation: keep. Confidence: medium.** 800.4m measures the duration by when the turn "would
have begun", a question about what would have happened had the player stayed, and a skipped turn
would not have begun. Source: the entry's Why; registered by mutation-2's turn.rs run (its review
fixed the implementer's first version, which counted the skipped extra turn).

**Cards affected.** Effects lasting until a departed player's next turn and permanents phased out
under them, when they left with a skip waiting (Chronatog, Lethal Vapors, Chronosavant, Meditate,
Magosi, the Waterveil) or an extra turn coming under Gerrard's Hourglass Pendant, Ugin's Nexus or
Stranglehold.

### Replacement and prevention (rows 14–22)

#### 14. `entry-effects-of-a-leaving-source`

**Question.** While a permanent's entry is being modified, one effect (Rescuer Sphinx returning a
permanent to hand; devour's sacrifice) makes the source of another entry effect leave. Rhythm of
the Wild's ruling says such an effect still applies, and you decided (Nov 20) to keep every effect
determined as the entry was proposed. What about an effect that only became applicable at a later
step (after a copy effect, or after Master Biomancer made it a Mutant so that Metallic Mimic naming
Mutant applies) and whose source then leaves?

> Oracle, Rescuer Sphinx: "As this creature enters, you may return a nonland permanent you control to its owner's hand. If you do, this creature enters with a +1/+1 counter on it."

**The engine now.** It still applies: the engine keeps, at each step, the effects that applied just
before their source left (if they still apply to the permanent as it would now exist).

**The alternatives.** Keep only the effects determined as the event was proposed (the engine before
mutation-2's merge): a Clone entering as Rescuer Sphinx that returns Grumgully would lose
Grumgully's counter. Or treat the leaving permanent as still there until the entry is done (more
than the ruling says).

**Rules.**

> CR 614.12: "To determine which replacement effects apply and how they apply, check the characteristics of the permanent as it would exist on the battlefield, taking into account replacement effects that have already modified how it enters the battlefield (see rule 616.1)"
>
> CR 616.1f: "Once the chosen effect has been applied, this process is repeated (taking into account only replacement or prevention effects that would now be applicable) until there are no more left to apply."
>
> CR 616.2: "A replacement or prevention effect can become applicable to an event as the result of another replacement or prevention effect that modifies the event."
>
> CR 611.3b: "The effect applies at all times that the permanent generating it is on the battlefield or the object generating it is in the appropriate zone."

**Rulings.**

> Rhythm of the Wild (2019-05-03): "If Rhythm of the Wild leaves the battlefield at the same time that a nontoken creature enters the battlefield (most likely because that creature has a replacement effect, such as that of Rescuer Sphinx), that creature still gets a +1/+1 counter or haste."
>
> Rescuer Sphinx (2019-05-03): "You choose whether to return a nonland permanent and which one to return for Rescuer Sphinx’s ability while it’s entering the battlefield. No player may take actions between the time you choose which permanent to return and the time Rescuer Sphinx is on the battlefield with a +1/+1 counter."
>
> Rescuer Sphinx (2019-05-03): "If the returned permanent had an ability that would otherwise have triggered when Rescuer Sphinx enters the battlefield (such as that of Kronch Wrangler), that ability won’t trigger."
>
> Clone (2025-10-02): "Any enters abilities of the copied creature will trigger when Clone enters. Any "as [this creature] enters" or "[this creature] enters with" abilities of the chosen creature will also work."
>
> Grumgully, the Generous (2019-10-04): "If a non-Human creature enters the battlefield as a copy of a Human creature, it won't get a +1/+1 counter. Similarly, if a Human enters as a non-Human creature, it will get a +1/+1 counter."
>
> Metallic Mimic (2017-02-09): "Even though Metallic Mimic is a Shapeshifter, other Shapeshifter creatures you control won't get a +1/+1 counter unless you chose Shapeshifter as Metallic Mimic entered the battlefield. If you do, that creature must be entering the battlefield as a Shapeshifter to get a +1/+1 counter. It won't get a +1/+1 counter if it enters the battlefield as a copy of a non-Shapeshifter creature."
>
> Master Biomancer (2013-01-24): "To determine how many additional +1/+1 counters a creature enters with, use Master Biomancer's power as that creature is entering."

(The cards' other rulings are about creatures entering at the same time as their sources, riot's
choices, choosing a creature type and what Clone copies.)

**Recommendation: keep. Confidence: medium.** It applies your Nov 20 decision (what happens to an
effect's source doesn't stop it; what the permanent now enters as does) to every step, not only the
first. Your Nov 20 decision was itself low-confidence and is on the "Revisit later" list (row 61).
Source: the entry; registered by mutation-2's replacement.rs run.

**Cards affected.** Rescuer Sphinx and devour creatures with Rhythm of the Wild, Grumgully, Metallic
Mimic or Master Biomancer; Clone and other "enter as a copy" creatures copying them.

#### 15. `face-down-entry-checked-as-the-face-down-card`

**Question.** Yedora returns a dying creature "to the battlefield face down ... It's a Forest land."
Grafdigger's Cage says creature cards in graveyards can't enter the battlefield. Is the card checked
as the face-up creature card in the graveyard, or as the face-down Forest land card it becomes
before it enters?

> Oracle, Yedora, Grave Gardener: "Whenever another nontoken creature you control dies, you may return it to the battlefield face down under its owner's control. It's a Forest land. (It has no other types or abilities.)"
>
> Oracle, Grafdigger's Cage: "Creature cards in graveyards and libraries can't enter the battlefield."

**The engine now.** As the face-down card: a Forest land card, which the Cage (and Weathered
Runestone) don't stop and Soulless Jailer ("Permanent cards in graveyards can't enter the
battlefield.") does.

**The alternative.** Check the face-up card in the graveyard (the rulings' "Look at the card as it
exists in your graveyard"): the Cage, Kunoros and Weathered Runestone stop Yedora's return.

**Rules.**

> CR 708.3: "Objects that are put onto the battlefield face down are turned face down before they enter the battlefield"
>
> CR 708.2: "Face-down spells and face-down permanents have no characteristics other than those listed by the ability or rules that allowed the spell or permanent to be face down."
>
> CR 701.40a: "To manifest a card, turn it face down. It becomes a 2/2 face-down creature card with no text, no name, no subtypes, and no mana cost."

**Rulings.**

> Yedora, Grave Gardener (2021-04-16): "The face-down card has no name or colors. Its only type is land, its only subtype is Forest, and its only ability is "{T}: Add {G}.""
>
> Grafdigger's Cage (2019-07-12): "Look at the card as it exists in your graveyard to determine whether it can enter the battlefield. For example, Sculpting Steel can be put onto the battlefield as a copy of a creature, but Phyrexian Metamorph can't be put onto the battlefield, even if it would copy a noncreature artifact."
>
> Grafdigger's Cage (2019-07-12): "Manifesting a card from a graveyard or library is an impossible action while Grafdigger's Cage is on the battlefield."
>
> Weathered Runestone (2021-02-05): "Look at the card as it exists in your graveyard or library to determine whether it can enter the battlefield. If it’s a double-faced card, use its front-face characteristics only."
>
> Weathered Runestone (2021-02-05): "Players can still play lands from graveyards if an effect allows them to. Similarly, effects can put land cards onto the battlefield from any zone."
>
> Kunoros, Hound of Athreos (2020-01-24): "Look at the card as it exists in your graveyard to determine whether it can enter the battlefield. For example, Sculpting Steel (a noncreature card in the graveyard) can be put onto the battlefield as a copy of a creature, but Phyrexian Metamorph (a creature card in the graveyard) can’t be put onto the battlefield, even if it would copy a noncreature artifact. A Theros Beyond Death God creature card can’t be put onto the battlefield regardless of your devotion to its colors."
>
> Soulless Jailer (2023-02-04): "Putting a permanent card onto the battlefield from a graveyard is an impossible action while Soulless Jailer is on the battlefield."

(Weathered Runestone's second was missing from the entry; added by this brief. The cards' other
rulings are about casting spells or playing lands from graveyards and libraries, and Yedora's about
turning the Forest face up.)

**Recommendation: keep. Confidence: medium.** The Cage's manifest ruling only works if the
face-down card is what's checked: manifesting a land card from a graveyard is impossible under the
Cage because the manifested card is "a 2/2 face-down creature card" by then. Source: the entry's
Why; registered by mutation-2's replacement.rs run.

**Cards affected.** Yedora, Grave Gardener with Grafdigger's Cage, Kunoros, Weathered Runestone and
Soulless Jailer.

#### 16. `entry-order-chosen-before-control-changes`

**Question.** When several of a player's permanents enter together and the order of their entry
effects can matter, the player they enter under picks the order (your decision of Nov 20). If an
effect changes that player partway (an opponent's Gather Specimens), who picks: the player they
were going to enter under, or the one they now enter under?

> Oracle, Gather Specimens: "If a creature would enter the battlefield under an opponent's control this turn, it enters under your control instead."

**The engine now.** The player they would enter under when the event is proposed. Example: P0's
Rise of the Dark Realms puts Thief of Blood and Sin, Unending Cataclysm onto the battlefield; P1's
Gather Specimens makes both enter under P1; P0 still picks the order.

**The alternative.** The player they would enter under when the choice is made: Gather Specimens
applies first to each permanent (its ruling), so P1 would pick.

**Rules.**

> CR 616.1: "If two or more replacement and/or prevention effects are attempting to modify the way an event affects an object or player, the affected object’s controller (or its owner if it has no controller) or the affected player chooses one to apply, following the steps listed below. If two or more players have to make these choices at the same time, choices are made in APNAP order (see rule 101.4)."
>
> CR 616.1f: "Once the chosen effect has been applied, this process is repeated (taking into account only replacement or prevention effects that would now be applicable) until there are no more left to apply."

**Rulings.**

> Gather Specimens (2008-10-01): "The Gather Specimens replacement effect is applied before any other replacement effects that would also modify how the creature enters. These are usually worded "as [this creature] enters" or "[this creature] enters with." For example, if your Gather Specimens has resolved, then the following things are true: -- If a creature with devour would enter under an opponent's control, you choose and sacrifice your creatures as it enters under your control. -- If Voice of All would enter under an opponent's control, you choose a color as it enters under your control. -- If Clone would enter under an opponent's control, you choose which creature it copies as it enters under your control. -- If a Wizard would enter under an opponent's control and that player controls Sage of Fables, the Wizard will not enter with a +1/+1 counter on it as it enters under your control. -- If a Wizard would enter under an opponent's control and you control Sage of Fables, the Wizard will enter with a +1/+1 counter on it as it enters under your control."
>
> Gather Specimens (2008-10-01): "If two or more players have each cast Gather Specimens during the same turn and a creature would enter, the creature's would-be controller (the controller of the creature spell, for example) chooses one of the applicable Gather Specimens to apply. Then the new would-be controller of the creature repeats this process among the remaining Gather Specimens, and so on, until there are no more possible Gather Specimens effects to apply."
>
> Crafty Cutpurse (2018-01-19): "Crafty Cutpurse’s replacement effect is applied before any other replacement effects that would also modify how the token enters the battlefield. For example, if an opponent controls Anointed Procession, your Crafty Cutpurse’s effect applies before that of Anointed Procession and you won’t get twice as many tokens."
>
> Crafty Cutpurse (2018-01-19): "If two or more players each have resolved Crafty Cutpurse’s triggered ability and a token would be created, the token’s would-be controller chooses one of the applicable Crafty Cutpurse effects to apply. Then the new would-be controller of the token repeats this process among the remaining Crafty Cutpurse effects, and so on, until there are no more possible such effects to apply. Each effect can be applied to the token only once this way."
>
> Thief of Blood (2015-11-04): "If more than one Thief of Blood enters the battlefield at the same time, you can apply the replacement effect of any of them. That one will enter with additional +1/+1 counters due to its own ability and the others will not."

(Crafty Cutpurse's two were missing from the entry, which names the card in its Affects; added by
this brief. The entry quotes all nine of Gather Specimens' rulings and all of Thief of Blood's and
Sin's; Crafty Cutpurse's other five are about tokens created attacking, abilities they gain and
several players' Cutpurses.)

**Recommendation: close call, lean switch. Confidence: low.** Gather Specimens' ruling has it apply
"before any other replacement effects", and the would-be controller makes the choices among the
effects that follow; once Gather Specimens has applied to each permanent, the player they are
entering under is P1. No rule or ruling speaks of ordering several permanents. The engine asks the
order before any effect applies because that is where its machinery asks it. Source: this brief
(the entry and register-sweep-2's report give no leaning).

**Cards affected.** Two or more creatures with entry effects that read or change the game (Thief of
Blood, Sin, Clone, devour), entering together under a player whose opponent cast Gather Specimens
that turn; Crafty Cutpurse's tokens likewise.

#### 17. `replacement-chain-step-bound` (a deviation from the CR)

**Question.** The CR repeats the replacement process "until there are no more left to apply",
however many effects there are. The engine stops one event's chain after 4,097 steps, as a safety
net against a defect that would loop forever. Is that acceptable?

**The engine now.** At most 4,097 effects applied to one event; more would be cut (4,098 Hardened
Scales on one counter event).

**The alternatives.** No bound (exact; a defect would hang the game). A bound tied to the number of
effects that exist (exact; costs counting them for each event).

**Rules.**

> CR 616.1f: "Once the chosen effect has been applied, this process is repeated (taking into account only replacement or prevention effects that would now be applicable) until there are no more left to apply."
>
> CR 614.5: "A replacement effect doesn’t invoke itself repeatedly; it gets only one opportunity to affect an event or any modified events that may replace that event."

**Rulings.**

> Hardened Scales (2023-09-01): "Each additional Hardened Scales you control will increase the number of +1/+1 counters placed on a creature you control by one."

(Its other two rulings are about entering counters and the order of effects.)

**Recommendation: keep (as a documented deviation). Confidence: high.** No game reaches it: each
effect applies to an event at most once (614.5), so a chain is as long as the number of effects
that apply, and 300 Hardened Scales are applied in full in a test. Source: the entry; registered by
register-sweep-2 as a knowing deviation. (Row 56 asks about the other deviations.)

**Cards affected.** No realistic game.

#### 18. `delayed-counters-for-damage-prevented-this-way`

**Question.** Sacred Boon prevents the next 3 damage to a creature and, "At the beginning of the next
end step, put a +0/+1 counter on that creature for each 1 damage prevented this way." How many
delayed triggers are there, and when are the counters counted?

> Oracle, Sacred Boon: "Prevent the next 3 damage that would be dealt to target creature this turn. At the beginning of the next end step, put a +0/+1 counter on that creature for each 1 damage prevented this way."
>
> Oracle, Scars of the Veteran: "Prevent the next 7 damage that would be dealt to any target this turn. If it's a creature, put a +0/+1 counter on it for each 1 damage prevented this way at the beginning of the next end step."

**The engine now.** One delayed trigger, set up as the spell resolves, that puts all the counters at
once, counting all the damage the shield prevented by the time it resolves. Scars of the Veteran's
"if it's a creature" is checked when the counters are put. With nothing prevented, no counter.

**The alternatives.** (1) A delayed trigger each time the shield prevents damage. (2) One per 1
damage prevented, each putting one counter (the engine before Dec 2). (3) Scars' condition checked
as the spell resolves.

**Rules.**

> CR 603.7a: "Delayed triggered abilities are created during the resolution of spells or abilities, as the result of a replacement effect being applied, or as a result of a static ability that allows a player to take an action."
>
> CR 615.7: "Such effects count only the amount of damage; the number of events or sources dealing it doesn’t matter."

**Rulings.** Neither card has any.

**Recommendation: keep. Confidence: medium.** The text is one instruction of the spell, and 615.7
counts a shield's damage as one amount. Source: the entry; registered by gaps-fixes-1.

**Cards affected.** Sacred Boon, Scars of the Veteran.

#### 19. `single-source-lethal-damage-from-this-turns-damage`

**Question.** Ogre Enforcer dies to lethal damage only if "lethal damage dealt by a single source is
marked on it". The engine stores marked damage as one number. How much of it came from each source?

> Oracle, Ogre Enforcer: "This creature can't be destroyed by lethal damage unless lethal damage dealt by a single source is marked on it."

**The engine now.** Each source's share is the damage it dealt this creature this turn (from the
turn's damage events), capped by the damage still marked. Damage kept from an earlier turn (by an
effect that keeps damage past cleanup) belongs to no source.

**The alternatives.** Count only damage dealt while the creature had the ability (the old
hand-written card). Or keep an exact per-source record on every permanent, carried across turns.

**Rules.**

> CR 120.6: "All damage marked on a permanent is removed when it regenerates (see rule 701.19, “Regenerate”) and during the cleanup step (see rule 514.2)."
>
> CR 704.5g: "If a creature has toughness greater than 0, it has damage marked on it, and the total damage marked on it is greater than or equal to its toughness, that creature has been dealt lethal damage and is destroyed. Regeneration can replace this event."

**Rulings.**

> Ogre Enforcer (2004-10-04): "The check for nonlethal damage is done on a per-source basis. So each source’s damage is checked independently and it is not possible to team up sources (such as creatures) in order to kill it."

(Its other ruling is about toughness 0.)

**Recommendation: keep. Confidence: medium.** It is exact in every case but a regeneration in the
middle of one turn, or damage kept past a cleanup step; both need unusual combinations. Source: the
entry; registered with the card's compilation (compile-manual-rule-statics).

**Cards affected.** Ogre Enforcer.

#### 20. `as-though-infect-checked-once-for-simultaneous-damage`

**Question.** Phyrexian Unlife: "As long as you have 0 or less life, all damage is dealt to you as
though its source had infect." Three attackers deal combat damage at once to a player at 1 life; the
first would take them below 0. Is the rest dealt as poison?

> Oracle, Phyrexian Unlife: "You don't lose the game for having 0 or less life. / As long as you have 0 or less life, all damage is dealt to you as though its source had infect. (Damage is dealt to you in the form of poison counters.)"

**The engine now.** No: damage dealt at the same time is dealt at once, so the condition is checked
once, against the life total before it. All of it is ordinary damage; later damage is poison.

**The alternative.** Check the life total before each source's damage in turn (the old hand-written
card).

**Rules.**

> CR 510.2: "Second, all combat damage that’s been assigned is dealt simultaneously."
>
> CR 120.3b: "Damage dealt to a player by a source with infect causes that source’s controller to give the player that many poison counters."

**Rulings.**

> Phyrexian Unlife (2011-06-01): "Phyrexian Unlife won’t affect damage that reduces your life total from a positive number to 0 or less. For example, if you’re at 3 life and are dealt 5 damage, you’ll end up at -2 life. The next time you’re dealt damage, it will be dealt as though its source had infect."

(Its other three are about losing the game and paying life.)

**Recommendation: keep. Confidence: high.** The damage is simultaneous (510.2), and the ruling says
it is "the next time you're dealt damage" that counts as infect. Source: the entry; registered with
the card's compilation.

**Cards affected.** Phyrexian Unlife.

#### 21. `create-verbs-of-one-sentence-separate-instructions`

**Question.** Frost Fair Lure Fish: "create two 1/1 blue Fish creature tokens and create two tapped
Treasure tokens". One creation of four tokens, or two creations? It matters to Peregrin Took (one
Food or two) and to "one or more tokens enter" triggers (one batch or two).

> Oracle, Frost Fair Lure Fish: "When this creature enters, create two 1/1 blue Fish creature tokens and create two tapped Treasure tokens."
>
> Oracle, Peregrin Took: "If one or more tokens would be created under your control, those tokens plus an additional Food token are created instead."

**The engine now.** Two creations: each "create" is its own instruction. With Peregrin Took, a Food
with the Fish and a tapped Food with the Treasures. (One "create" naming several kinds, like Bestial
Menace's, is one creation: row 47.)

**The alternative.** One creation per sentence: one Food, which would have to be both tapped (like
the Treasures) and untapped (like the Fish).

**Rules.**

> CR 608.2c: "The controller of the spell or ability follows its instructions in the order written."

**Rulings.**

> Peregrin Took (2023-06-16): "The additional Food tokens won't have any abilities the other tokens were created with. Anything else specified in the effect creating the token (such as tapped or "Exile that token at end of combat") applies to both the original tokens and the Food."
>
> Blaze Commando (2013-04-15): "Blaze Commando’s ability triggers each time an instant or sorcery spell you control deals damage (or, put another way, the number of times the word “deals” appears in its instructions), no matter how much damage is dealt or how many players or permanents are dealt damage. For example, if you cast Punish the Enemy and it “deals 3 damage to target player or planeswalker and 3 damage to target creature,” Blaze Commando’s ability will trigger once and you’ll get two Soldier tokens."
>
> Anointed Procession (2017-04-18): "If an effect creates more than one kind of token, it’ll create twice as many of each kind. For example, if you cast Bestial Menace while controlling Anointed Procession, you’ll create two Snake tokens, two Wolf tokens, and two Elephant tokens."

Chatterfang, an affected card the entry names, has the same words as Peregrin Took's (added to the
entry by this brief's review):

> Chatterfang, Squirrel General (2021-06-18): "The additional Squirrel tokens won't have any abilities the other tokens were created with. Anything else specified in the effect creating the token (such as tapped, attacking, "That token gains haste," or "Exile that token at end of combat") applies to both the original tokens and the Squirrels."

(Frost Fair Lure Fish's two rulings are about foretell; Peregrin Took's other six about who creates
the tokens and Food; Chatterfang's other four about who creates or controls the tokens, the kinds it
applies to and its forestwalk in Commander; Blaze Commando's other about spells that make other
objects deal damage; Anointed Procession's other five, Xorn's one and Academy Manufactor's four about
several copies of them, the tokens' own entry abilities and later instructions, and Clue tokens not
being an investigation; one of Anointed Procession's says the doubled tokens enter together (quoted
in row 47), and one is a story note.)

**Recommendation: keep. Confidence: medium.** Blaze Commando's ruling counts events by the verb, and
Peregrin Took's ruling gives the added Food what "the effect creating the token" specifies, which
is unambiguous only with one creation per "create". Source: the entry (decided by the review of
gaps-fixes-2).

**Cards affected.** Frost Fair Lure Fish (the only card with two "create"s and nothing else in one
sentence), with Peregrin Took, Xorn, Academy Manufactor, Chatterfang and "one or more tokens enter"
triggers.

#### 22. `entering-counter-addition-goes-to-the-controllers-part`

**Question.** A creature with tribute enters with +1/+1 counters put by two players: the opponent who
paid tribute and its controller (Master Biomancer). The engine treats each player's counters as a
separate part, so that Vorinclex, Monstrous Raider can halve the opponent's part and double its own
controller's. Hardened Scales adds one counter to the whole event once (614.5). Which part gets the
extra counter?

> Oracle, Hardened Scales: "If one or more +1/+1 counters would be put on a creature you control, that many plus one +1/+1 counters are put on it instead."
>
> Oracle, Vorinclex, Monstrous Raider: "If you would put one or more counters on a permanent or player, put twice that many of each of those kinds of counters on that permanent or player instead. / If an opponent would put one or more counters on a permanent or player, they put half that many of each of those kinds of counters on that permanent or player instead, rounded down."

**The engine now.** Always the first part, the controller's. Example: P1's Vorinclex, P0's Hardened
Scales and Master Biomancer (power 2), P1 paying tribute 1 on P0's Fanatic of Xenagos. P0's part is
2 halved, then one more (2), or 2 plus one, then halved (1); P1's part is 1 doubled (2): 4 or 3
counters in all.

**The alternative.** The controller chooses which part gets it (616.1): in the example, P1's part (1
plus one, then doubled: 4) with P0's 2 halved (1), for 5 counters. (Adding up the parts first isn't
open: the rulings make who puts the counters matter.)

**Rules.**

> CR 122.6a: "If an object enters the battlefield with counters on it, the effect causing the object to be given counters may specify which player puts those counters on it. If the effect doesn’t specify a player, the object’s controller puts those counters on it."
>
> CR 702.104a: "Tribute is a static ability that functions as the creature with tribute is entering the battlefield. “Tribute N” means “As this creature enters, choose an opponent. That player may put an additional N +1/+1 counters on it as it enters.”"
>
> CR 614.5: "A replacement effect doesn’t invoke itself repeatedly; it gets only one opportunity to affect an event or any modified events that may replace that event."
>
> CR 616.1: "If two or more replacement and/or prevention effects are attempting to modify the way an event affects an object or player, the affected object’s controller (or its owner if it has no controller) or the affected player chooses one to apply, following the steps listed below. If two or more players have to make these choices at the same time, choices are made in APNAP order (see rule 101.4)."

**Rulings.**

> Hardened Scales (2023-09-01): "If two or more effects attempt to modify how many counters would be put on a creature you control, you choose the order to apply those effects, no matter who controls the sources of those effects."
>
> Vorinclex, Monstrous Raider (2021-02-05): "Unlike many similar effects, Vorinclex cares deeply about who is putting the counters on the permanent or player to determine which of its two last abilities applies."
>
> Fanatic of Xenagos (2017-04-18): "For effects that check which player put counters on the entering creature, the player chosen to pay tribute puts those counters on it, not the creature’s controller."

(The entry quotes all of Hardened Scales', Vorinclex's, Master Biomancer's and Fanatic of Xenagos's
rulings; the others are about the order of effects and tribute's timing.)

**Recommendation: close call, lean switch. Confidence: low.** 616.1 gives the affected object's
controller the choices about how replacement effects apply, and the rulings give the controller the
order "no matter who controls the sources"; "always the controller's part" is a default the engine
picked, not a reading a source supports. Against switching: the case lives inside a deviation you
accepted for now (`entering-counter-modifiers-after-enters-with`, Nov 12, on the "Revisit later"
list), so it may be better fixed together with it. Source: this brief; register-sweep-3's review
corrected the alternatives and gave no leaning:

> docs/agents/reports/register-sweep-3.md: "The alternative is the controller choosing the part, 616.1 (5 counters in the example)"

**Cards affected.** A tribute creature entering with its controller's counters too, with Hardened
Scales (or another "that many plus one") and Vorinclex (or another effect that depends on who puts
the counters).

### Stack, casting and costs (rows 23–31)

#### 23. `choice-in-an-activation-cost-is-made-with-the-modes`

**Question.** Phyrexian Splicer's cost includes "Choose flying, first strike, trample, or shadow",
and its first target must have the chosen ability. Costs are paid after targets are chosen. When is
the keyword chosen?

> Oracle, Phyrexian Splicer: "{2}, {T}, Choose flying, first strike, trample, or shadow: Until end of turn, target creature with the chosen ability loses it and another target creature gains it."

**The engine now.** As it is activated, with the modes, before targets (the ability is compiled as one
mode per keyword).

**The alternative.** Targets first, the keyword while paying the cost; the first target checked only
on resolution.

**Rules.**

> CR 601.2b: "If the value of that variable is defined in the text of the spell by a choice that player would make later in the announcement or resolution of the spell, that player makes that choice at this time instead of that later time."
>
> CR 601.2c: "The player announces their choice of an appropriate object or player for each target the spell requires."
>
> CR 601.2h: "The player pays the total cost."

**Rulings.**

> Phyrexian Splicer (2004-10-04): "If the target which is having the ability removed does not have that ability during the resolution of this effect, then this effect still grants the chosen ability. The reason is that the second target is still legal even if the first one is not."

(Its only ruling.)

**Recommendation: keep. Confidence: medium.** A target's requirement must be known when it is chosen
(601.2c), and 601.2b already moves choices the announcement depends on to the start. Source: the
entry; registered by compile-manual-grammar.

**Cards affected.** Phyrexian Splicer.

#### 24. `comparison-with-an-illegal-target-fails`

**Question.** Dead Ringers: "Destroy two target nonblack creatures unless either one is a color the
other isn't." If one target has become illegal and the other is still legal, is the legal one
destroyed?

> Oracle, Dead Ringers: "Destroy two target nonblack creatures unless either one is a color the other isn't. They can't be regenerated."

**The engine now.** No: nothing is destroyed. Destroying either depends on comparing both colors,
and the illegal target's information can't be determined (608.2b).

**The alternative.** Only the "unless" part needs the illegal target, so it can't establish that the
colors differ, and the legal target is destroyed (the old hand-written card).

**Rules.**

> CR 608.2b: "If part of the effect requires information about an illegal target, it fails to determine any such information. Any part of the effect that requires that information won’t happen."

**Rulings.**

> Dead Ringers (2004-10-04): "Both of the target creatures must be exactly the same color or combination of colors. Both being colorless is also okay. If they differ in any way, you can still cast the spell, but it does not do anything on resolution."
>
> Dead Ringers (2004-10-04): "Colors are checked on resolution."
>
> Orim's Thunder (2022-12-08): "If Orim's Thunder is kicked, but the artifact or enchantment is an illegal target as Orim's Thunder tries to resolve, Orim's Thunder won't be able to determine the artifact or enchantment's mana value. No damage will be dealt to the target creature, even if it remained a legal target. If only the creature has become an illegal target, the artifact or enchantment will still be destroyed. (If both targets become illegal, Orim's Thunder won't resolve at all.)"

(Orim's Thunder's other seven are about kicker.)

**Recommendation: keep. Confidence: medium.** Orim's Thunder's ruling reads 608.2b the same way for a
legal target whose fate depends on an illegal one. Source: the entry; added by the review of
compile-manual-grammar.

**Cards affected.** Dead Ringers.

#### 25. `changed-x-on-the-stack-counts-in-mana-value`

**Question.** Unbound Flourishing doubles the X of a permanent spell already on the stack. Is the
spell's mana value then computed with the doubled X, or with the X announced when it was cast
(202.3e: "the number chosen for it")?

> Oracle, Unbound Flourishing: "Whenever you cast a permanent spell with a mana cost that contains {X}, double the value of X."

**The engine now.** The doubled X: Hangarback Walker cast with X=1 has mana value 2, then 4 once the
trigger resolves.

**The alternative.** 202.3e's words: the announced X (mana value stays 2). It matters only to
mana-value checks after the doubling while the spell is on the stack (Spell Blast, Minor Misstep,
Powerbalance, Teval).

**Rules.**

> CR 202.3e: "When calculating the mana value of an object with an {X} in its mana cost, X is treated as 0 while the object is not on the stack, and X is treated as the number chosen for it while the object is on the stack."
>
> CR 107.3a: "While a spell is on the stack, any X in its mana cost or in any alternative cost or additional cost it has equals the announced value."
>
> CR 107.3c: "Note that the value of X may change while that spell or ability is on the stack."
>
> CR 107.3i: "Normally, all instances of X on an object have the same value at any given time."

**Rulings.**

> Unbound Flourishing (2019-06-14): "Unbound Flourishing raises the value of X for permanent spells, but you don't pay any more mana."
>
> Unbound Flourishing (2019-06-14): "If the value chosen for X is 0, Unbound Flourishing will double the value to 0 for permanent spells, and copy other spells and abilities."
>
> Geometer's Arthropod (2026-03-20): "In some rare cases, the value of X for the spell on the stack may be different than the value that was chosen when you cast it. For example, if you control Unbound Flourishing (an enchantment with "Whenever you cast a permanent spell with a mana cost that contains {X}, double the value of X.") the value of X may have been doubled. In those cases, use the value of X as the spell exists on the stack at the time Geometer's Arthropod's ability resolves to determine the value of X for Geometer's Arthropod's ability."
>
> Geometer's Arthropod (2026-03-20): "Geometer's Arthropod's ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack without resolving. In that case, use the value of X as that spell last existed on the stack to determine the value of X for Geometer's Arthropod's ability."
>
> Bounteous Kirin (2005-06-01): "If the Spirit or Arcane spell has {X} in the mana cost, then you use the value of {X} on the stack. For example, Shining Shoal costs {X}{W}{W}. If you choose X = 2, then Shining Shoal’s mana value is 4. Shining Shoal also has an ability that says “You may exile a white card with mana value X from your hand rather than pay Shining Shoal’s mana cost”; if you choose to pay the alternative cost and exile a card with mana value 2, then X is 2 while Shining Shoal is on the stack and its mana value is 4."
>
> Teval, Arbiter of Virtue (2025-04-04): "If a spell on the stack has an {X} in its mana cost, use the value of X chosen as it was cast to determine that spell’s mana value."
>
> Minor Misstep (2023-02-04): "While a spell with {X} in its mana cost is on the stack, use the value of X that was chosen when it was cast to determine its mana value. Normally, this means that a spell with {X} in its mana cost will have a mana value greater than 1."
>
> Powerbalance (2024-06-07): "If an opponent casts a spell with {X} in its mana cost, use the value of X that was chosen when it was cast to determine its mana value."
>
> Drown in the Loch (2019-10-04): "For spells with {X} in their mana costs, use the value chosen for X to determine the spell's mana value."
>
> Void Winnower (2015-08-25): "For spells with {X} in their mana costs, use the value chosen for X to determine if the spell's mana value is even or not. For example, your opponent could cast Endless One (with mana cost {X}) with X equal to 5, but not with X equal to 6."
>
> Spell Blast (2013-07-01): "If the target spell has {X} in its mana cost, include the value chosen for that X when determining the value of the {X} in Spell Blast's mana cost. For example, if you wish to counter Volcanic Geyser (a spell with mana cost {X}{R}{R}) whose X is 7, you'll need to choose 9 for Spell Blast's X and pay {9}{U}."
>
> Hangarback Walker (2015-06-22): "The value of each X in Hangarback Walker's mana cost must be equal. For example, if X is 2, you'll pay {4} to cast Hangarback Walker and it will enter the battlefield with two +1/+1 counters on it."

(The second Geometer's Arthropod ruling and the Void Winnower, Spell Blast and Hangarback Walker
rulings were missing from the entry; added by this brief. Drown in the Loch's words are on 14 other
cards. Unbound Flourishing's other twelve rulings are about copies and the order of triggers.)

**Recommendation: keep. Confidence: medium.** The card's "double the value of X" overrides the
announced value (101.1), every X on the spell has one value (107.3i), and the only ruling that looks
at a doubled X from outside, Geometer's Arthropod's (2026), uses "the value of X as the spell exists
on the stack". The rulings that say "chosen" were written when X on the stack was always the chosen
number. Source: judge audit 2 (the judge agreed with the engine at medium confidence; the
adjudicator rated it ambiguous):

> docs/agents/reports/judge-audit-2.md: "The judge agreed with the test (mana value 4) but with medium confidence, and the adjudicator rated the point ambiguous."

**Cards affected.** Unbound Flourishing (the only card that changes a spell's X after it is
announced) with permanent spells with {X} (Hangarback Walker, Endless One, Stonecoil Serpent,
Hydroid Krasis), while they are on the stack.

#### 26. `word-of-command-lands-chosen-before-the-card-is-played` (a policy)

**Question.** Word of Command makes a player play a card, tapping only their lands for mana, and its
ruling says the caster chooses which lands. The engine pays mana costs automatically and has no
"choose lands" step inside casting. How does the caster choose?

> Oracle, Word of Command: "The player plays that card if able. While doing so, the player can activate mana abilities only if they're from lands that player controls"

**The engine now.** Before the card is cast, the caster picks the player's lands one at a time (and
which mana ability of each); the rest is paid automatically. If the lands picked make the card
uncastable, the activations are undone and the card is cast with automatic payment ("plays that card
if able").

**The alternatives.** A payment step inside casting (exact timing; needs a decision the agent protocol
doesn't have). Keep fully automatic payment (the ruling's choice not given). After an undo, ask again.

**Rules.**

> CR 601.2g: "If the total cost includes a mana payment, the player then has a chance to activate mana abilities (see rule 605, “Mana Abilities”). Mana abilities must be activated before costs are paid."
>
> CR 723.5: "While controlling another player, a player makes all choices and decisions the controlled player is allowed to make or is told to make by the rules or by any objects."
>
> CR 733.1: "If a player takes an illegal action or starts to take an action but can’t legally complete it, the entire action is reversed and any payments already made are canceled."

**Rulings.**

> Word of Command (2009-10-01): "You do get to choose which lands get tapped. You can make them choose an optional mana generating ability of the land that they tap, such as making them tap and sacrifice the land instead of just tap it."
>
> Word of Command (2011-01-01): "You must order your opponent to play the chosen card if it is possible to do so."
>
> Word of Command (2011-01-01): "During the resolution of this spell, that player plays the chosen card."
>
> Word of Command (2011-01-01): "If there is a non-mana way to cast a spell, as with Pitch Spells, you may require that way to be used if it is possible to do so."
>
> Word of Command (2011-01-01): "You control the player while this spell is resolving, which means you get to see anything they can see. If that player is required to search their library as part of playing the card or as part of its resolution if it's cast as a spell, then you can see the cards in that player's library as well."

(The last three were missing from the entry; added by this brief. Its seven others are about what
can be chosen, seeing cards and responding.)

**Recommendation: keep. Confidence: medium.** It gives the caster the choice the ruling gives,
within the engine's automatic payment; it differs from exact timing only when a cost of the spell
depends on those lands. Source: the entry; registered by gaps-inventory.

**Cards affected.** Word of Command.

#### 27. `tap-rather-than-pay-covers-any-mana-of-the-total-cost`

**Question.** Heirloom Epic: "For each mana in this ability's activation cost, you may tap an untapped
creature you control rather than pay that mana." Its printed cost is generic ({4}). If an effect adds
colored mana to the cost, can a tapped creature pay a colored mana?

> Oracle, Heirloom Epic: "{4}, {T}: Draw a card. For each mana in this ability's activation cost, you may tap an untapped creature you control rather than pay that mana. Activate only as a sorcery."

**The engine now.** Yes: each tapped creature pays one mana of the total cost, of any kind, the hardest
symbols first (Phyrexian symbols last).

**The alternatives.** Only generic mana (the old hand-written card). Or ask which symbol each creature
pays.

**Rules.**

> CR 602.1e: "If a spell or ability that refers to the “activation cost” of an ability modifies how a player may pay that cost, that modification applies to the total cost of that ability, even if that cost is increased and/or decreased by other effects. See rules 602.2b and 601.2f."
>
> CR 702.51a: "For each colored mana in this spell’s total cost, you may tap an untapped creature of that color you control rather than pay that mana. For each generic mana in this spell’s total cost, you may tap an untapped creature you control rather than pay that mana."
>
> CR 702.126a: "For each generic mana in this spell’s total cost, you may tap an untapped artifact you control rather than pay that mana."

**Rulings.**

> Heirloom Epic (2024-07-26): "You can’t tap more creatures than the amount of mana in the cost of Heirloom Epic’s ability. Effects that increase or reduce the activation cost of Heirloom Epic’s ability apply before costs are paid and will increase or decrease the total number of creatures you can tap."
>
> Heirloom Epic (2024-07-26): "If a creature you control has a mana ability with {T} in the cost, activating that ability to pay the activation cost of Heirloom Epic’s ability will result in the creature being tapped before you pay the ability’s costs. You won’t be able to tap it again rather than pay one of the mana in Heirloom Epic’s activation cost. Similarly, if you sacrifice a creature to activate a mana ability while activating Heirloom Epic’s ability, that creature won’t be on the battlefield when you pay the ability’s activation cost, so you won’t be able to tap that creature rather than pay one of the mana in the activation cost."
>
> Heirloom Epic (2024-07-26): "You can tap any untapped creature you control rather than pay a mana in the activation cost of Heirloom Epic’s ability, even one you haven’t controlled continuously since the beginning of your most recent turn."

(Its three rulings, all of them; none limits it to generic mana.)

**Recommendation: keep. Confidence: medium.** The text says "each mana"; convoke and improvise, which
do limit the mana, say so in their own words. Source: the entry (the worker of compile-manual-casting-costs;
its review checked it against convoke and improvise and kept it).

**Cards affected.** Heirloom Epic, with an effect that adds colored mana to its activation cost.

#### 28. `exiled-this-way-yours-missing`

**Question.** Triple Triad lets you play "the card you own exiled this way and each other card exiled
this way with lesser mana value than it". If your library was empty, no card of yours was exiled. May
you play the others?

> Oracle, Triple Triad: "At the beginning of your upkeep, each player exiles the top card of their library. Until end of turn, you may play the card you own exiled this way and each other card exiled this way with lesser mana value than it without paying their mana costs."

**The engine now.** No: there is no card of yours to compare with.

**The alternatives.** Compare with mana value 0 (the same result). Allow every exiled card (ignores
the comparison).

**Rules.**

> CR 202.3e: "When calculating the mana value of an object with an {X} in its mana cost, X is treated as 0 while the object is not on the stack, and X is treated as the number chosen for it while the object is on the stack."

**Rulings.**

> Triple Triad (2025-06-06): "You follow all timing rules for cards played this way. For example, if the exiled card is a land card, you may play it only during your main phase while the stack is empty and only if you have an available land play remaining."
>
> Triple Triad (2025-06-06): "If an exiled card has {X} in its mana cost, X is 0 for the purpose of determining its mana value."

(Both of its rulings.)

**Recommendation: keep. Confidence: high.** Source: the entry (the worker of compile-manual-casting-costs).

**Cards affected.** Triple Triad.

#### 29. `minimum-total-cost-counts-symbols-before-the-ways-are-applied`

**Question.** Trinisphere makes every spell cost at least three mana. Gitaxian Probe costs {U/P}, which
can be paid with {U} or 2 life, and the way is announced before the total cost is set (601.2b). If the
player announces 2 life, is the "mana component" one mana (Probe costs {2} and 2 life) or none (Probe
costs {3} and 2 life)?

> Oracle, Trinisphere: "As long as this artifact is untapped, each spell that would cost less than three mana to cast costs three mana to cast."

**The engine now.** The symbol counts as one mana however it is paid: {2} and 2 life. A {2/G} symbol
paid with {G} counts as two mana (Wildgrowth Archaic paid {G}{G} costs {G}{G}).

**The alternative.** Count the mana the announced payment will actually spend: {3} and 2 life
(Wildgrowth Archaic: {1}{G}{G}).

**Rules.**

> CR 107.4f: "A Phyrexian mana symbol represents a cost that can be paid either with one mana of its color or by paying 2 life."
>
> CR 118.13a: "If the mana cost of a spell or the activation cost of an activated ability contains a mana symbol that can be paid in multiple ways, the choice of how to pay for that symbol is made as its controller proposes that spell or ability (see rule 601.2b)."
>
> CR 601.2b: "If a cost that will be paid as the spell is being cast includes Phyrexian mana symbols, the player announces whether they intend to pay 2 life or a corresponding colored mana cost for each of those symbols."
>
> CR 601.2f: "Once the total cost is determined, any effects that directly affect the total cost are applied."

**Rulings.**

> Trinisphere (2020-08-07): "To determine the total cost of a spell, start with the mana cost or alternative cost you're paying, add any cost increases, then apply any cost reductions. Finally, apply Trinisphere's effect if the mana component of the spell's cost is less than three mana. The mana value of the spell remains unchanged, no matter what the total cost to cast it was."
>
> Trinisphere (2020-08-07): "If Trinisphere leaves the battlefield or becomes tapped or untapped as a cost to cast a spell, this cost is paid after you've locked in the total cost."
>
> Gitaxian Probe (2011-06-01): "As you cast a spell or activate an activated ability with one or more Phyrexian mana symbols in its cost, you choose how to pay for each Phyrexian mana symbol at the same time you would choose modes or choose a value for X."
>
> Dismember (2024-06-07): "A Phyrexian mana symbol contributes 1 toward the mana value of a card, even if life is paid for it. Specifically, Dismember's mana value is always 3."
>
> Mental Misstep (2011-06-01): "Each Phyrexian mana symbol in a spell's mana cost contributes 1 to that spell's mana value. For example, Mental Misstep's mana value is 1, regardless of how its cost was paid."
>
> Wildgrowth Archaic (2026-03-20): "For each of the hybrid mana symbols in Wildgrowth Archaic's mana cost, you can choose to pay either {2} or {G}. If you choose to pay {2}, you can still use green mana to pay for one or both of the generic mana in that cost."

(All but Trinisphere's were missing from the entry; added by this brief. Gitaxian Probe's words are on
every Phyrexian-mana card of its set. Dismember's and Mental Misstep's are about mana value, not the
cost.)

**Recommendation: close call, lean switch. Confidence: low.** The way of paying is fixed before the
total cost is determined (601.2b, 118.13a, Gitaxian Probe's ruling), so when Trinisphere looks at
"the mana component of the spell's cost", a symbol announced as 2 life pays no mana. The review of
compile-manual-casting-costs implemented this switch and then took it back for you:

> Register minimum-total-cost-counts-symbols-before-the-ways-are-applied, Alternatives: "The review of compile-manual-casting-costs implemented this and took it back for the user: it changes a reading an audit test pins, and the engine would have to decide the ways it leaves to the automatic payment ("either way", the default answer) before the minimum applies."

For keeping: a Phyrexian symbol is a colored mana symbol of the cost (107.4f), the reading you took for
cost reductions on Nov 11 (`phyrexian-symbol-colored-reduction`). Source: the entry and that review;
the lean is this brief's.

**Cards affected.** Trinisphere with Phyrexian-mana spells (Gitaxian Probe, Gut Shot, Mental Misstep,
Mutagenic Growth, Dismember, Surgical Extraction) and with Wildgrowth Archaic.

#### 30. `commander-tax-in-life-separate-payments`

**Question.** Liesa, Shroud of Dusk: "pay 2 life that many times" instead of the commander tax. One
payment of 2 life times the number, or that many payments of 2 life? It matters to effects that
replace or trigger on paying life (Ashiok, Wicked Manipulator; Font of Agonies).

> Oracle, Liesa, Shroud of Dusk: "Rather than pay {2} for each previous time you've cast this spell from the command zone this game, pay 2 life that many times."

**The engine now.** That many separate payments, one after another; each needs the life the earlier
ones left.

**The alternative.** One payment of the total (the engine before Dec 3).

**Rules.**

> CR 903.8: "A commander cast from the command zone costs an additional {2} for each previous time the player casting it has cast it from the command zone that game."
>
> CR 119.4: "If a cost or effect allows a player to pay an amount of life greater than 0, the player may do so only if their life total is greater than or equal to the amount of the payment. If a player pays life, the payment is subtracted from their life total; in other words, the player loses that much life."
>
> CR 601.2h: "The player pays the total cost. First, they pay all costs that don’t involve random elements or moving objects from the library to a public zone, in any order. Then they pay all remaining costs in any order. Partial payments are not allowed. Unpayable costs can’t be paid."

**Rulings.**

> Liesa, Shroud of Dusk (2020-11-10): "Liesa's first ability isn't optional. You can't choose to pay mana to cover the "commander tax," even if you have that mana available."
>
> Liesa, Shroud of Dusk (2020-11-10): "Liesa's first ability applies only to the "commander tax." If there are any other additional costs to cast Liesa, those costs must be paid as normal."
>
> Ashiok, Wicked Manipulator (2023-09-01): "Ashiok, Wicked Nightmare's first ability isn't optional. You can't choose to pay life instead of exiling cards from the top of your library while you control Ashiok, and you can't split the payment between life and cards."
>
> Ashiok, Wicked Manipulator (2023-09-01): "If you would pay life while you control Ashiok and your library does not have at least that many cards in it, you'll just pay life as normal."
>
> Ashiok, Wicked Manipulator (2023-09-01): "Ashiok's first ability doesn't allow you to attempt to pay an amount of life greater than your current life total."
>
> Font of Agonies (2019-01-25): "The first ability of Font of Agonies is a triggered ability, not an activated ability. It doesn’t allow you to pay life whenever you want; rather, you need some other way of paying life, such as with Blood Crypt’s ability."
>
> Font of Agonies (2019-01-25): "An effect that causes you to pay life uses the word “pay.” If an effect allows you to choose to lose life or to be dealt damage without using the word “pay,” you’re not paying life."

(Liesa's third is about her last ability. None speaks of several payments of life in one cost.)

**Recommendation: keep. Confidence: medium.** "That many times" repeats the payment, as "{2} for each
previous time" adds that many {2}. Source: the entry (the worker of gaps-fixes-2; its review fixed the
payability check).

**Cards affected.** Liesa, Shroud of Dusk, with Ashiok, Wicked Manipulator, Font of Agonies and other
effects on paying life.

#### 31. `only-as-colorless-before-other-spend-permissions`

**Question.** Celestial Dawn: "You may spend other mana only as though it were colorless mana."
Another effect lets you spend mana as though it were any color: Quicksilver Elemental (blue mana, for
its own abilities) or Mycosynth Lattice (any mana). With both, may your nonwhite mana pay a colored
cost?

> Oracle, Celestial Dawn: "You may spend white mana as though it were mana of any color. You may spend other mana only as though it were colorless mana."
>
> Oracle, Mycosynth Lattice: "Players may spend mana as though it were mana of any color."
>
> Oracle, Quicksilver Elemental: "You may spend blue mana as though it were mana of any color to pay the activation costs of this creature's abilities."

**The engine now.** A mix: the mana counts as colorless first, then the other permission applies to it
as colorless mana. Quicksilver Elemental's permission (for blue mana) no longer reaches it; Mycosynth
Lattice's (for any mana) does.

**The alternatives.** (A) 609.4a: both permissions usable; blue mana pays Quicksilver Elemental's
colored costs despite Celestial Dawn. (B) 101.2: Celestial Dawn's "only" restricts every permission,
Mycosynth Lattice's included.

**Rules.**

> CR 609.4: "For purposes of that effect, treat the game exactly as if the stated condition were true. For all other purposes, treat the game normally."
>
> CR 609.4a: "If two effects state that a player may (or a creature can) do the same thing “as though” different conditions were true, both conditions could apply. If one “as though” effect satisfies the requirements for another “as though” effect, then both effects will apply."
>
> CR 609.4b: "If an effect allows a player to spend mana “as though it were mana of any [type or color],” this affects only how the player may pay a cost. It doesn’t change that cost, and it doesn’t change what mana was actually spent to pay that cost. The same is true for effects that say “mana of any type can be spent.”"
>
> CR 101.2: "When a rule or effect allows or directs something to happen, and another effect states that it can’t happen, the “can’t” effect takes precedence."

**Rulings.**

> Celestial Dawn (2006-09-25): "Mana produced by spells you control and nonland permanents you control isn't affected by Celestial Dawn. Llanowar Elves will produce {G}, for example. However, any colored mana may be spent only on the colorless part of costs."
>
> Celestial Dawn (2006-09-25): "If you have unspent nonwhite mana when Celestial Dawn enters, you still have that mana, but you can spend it only on the colorless part of costs."
>
> Celestial Dawn (2004-10-04): "If you pay white mana to activate an ability that can only be activated by spending another color of mana, then any limitations on activating the ability (such as the number of times it can be activated each turn) still apply as if you spent the proper color."
>
> Mycosynth Lattice (2004-12-01): "The Lattice’s third ability lets players spend even colorless mana as though it had a color. However, it doesn’t remove restrictions on the mana. For example, Mycosynth Lattice doesn’t allow mana from Vedalken Engineer to be used to cast a nonartifact spell."

(The entry quotes every ruling of Celestial Dawn, Quicksilver Elemental, Grell Philosopher and
Mycosynth Lattice; the others are about colors, land types and gaining abilities.)

**Recommendation: close call, lean switch to (B). Confidence: low.** Celestial Dawn's "only" limits how
the other mana may be spent, and 101.2 lets such a "can't" beat a permission like Mycosynth Lattice's.
Under the engine's reading, red mana is spent as though it were blue, which is more than "only as
though it were colorless". The entry says the rulings lean the same way:

> Register only-as-colorless-before-other-spend-permissions, Why: "Celestial Dawn's rulings ("any colored mana may be spent only on the colorless part of costs") and Mycosynth Lattice's ("doesn’t remove restrictions on the mana") lean toward (B), 609.4a's first sentence toward (A)."

For keeping the engine: the entry rests it on 609.4 and 609.4a's second sentence, and register-sweep-3's
review found that no ruling speaks of a second permission:

> Register only-as-colorless-before-other-spend-permissions, Why: "609.4 treats the game "exactly as if the stated condition were true" for that effect, and 609.4a's second sentence lets one "as though" effect satisfy another's requirements: once the mana is spent as though it were colorless, it satisfies a permission for mana (colorless mana is mana) but not one for blue mana."
>
> docs/agents/reports/register-sweep-3.md: "none addresses another permission, Lattice's example is a restriction of the mana itself (106.6) where Celestial Dawn's is on the player's spending, and 609.4a's second sentence supports the engine's reading. Left provisional; the entry says the rulings lean to (B)."

Switching to (B) changes only the Mycosynth Lattice side (and Chromatic Orrery, Manascape Refractor,
Oath of Nissa, Agatha's Soul Cauldron); for Quicksilver Elemental the engine already gives (B)'s
answer. Source: the lean is this brief's. The entry (the worker of register-sweep-3, accepted by its
review) registers the engine's reading and names the rulings' lean; the review left it provisional.

**Cards affected.** Celestial Dawn with Quicksilver Elemental, Grell Philosopher, Mycosynth Lattice,
Chromatic Orrery, Manascape Refractor, Oath of Nissa.

### Triggers and durations (rows 32–40)

#### 32. `that-opponent-fixed-as-it-triggers`

**Question.** Norn's Decree: "Whenever one or more creatures an opponent controls deal combat damage
to you, that opponent gets a poison counter." Coveted Jewel: "... that player draws three cards and
gains control of this artifact." If the creatures change control before the ability resolves (the
Jewel's controller steals an unblocked attacker in response), is "that opponent" still the opponent
whose creatures they were when it triggered (call it F), or their controller when it resolves (R)?
You asked for deeper research on Nov 19:

> Register that-opponent-fixed-as-it-triggers, Decision: "Provisional (the user, Nov 19: "I am really not sure here"; research item ruling-research-2 found no source that decides it)."

> Oracle, Norn's Decree: "Whenever one or more creatures an opponent controls deal combat damage to you, that opponent gets a poison counter."
>
> Oracle, Coveted Jewel: "Whenever one or more creatures an opponent controls attack you and aren't blocked, that player draws three cards and gains control of this artifact. Untap it."

**The engine now.** F for every player word ("that player", "that opponent", "they") that points back
to the trigger condition's "an opponent" (Norn's Decree, Coveted Jewel, ward, Blood Seeker, Michiko
Konda and others). R for object words ("its controller", "that spell's controller", "the controller
of those creatures"), as the rulings on those wordings say. The initiative is kept F (open).

**The alternatives.** R for the player words too (a stolen creature would make the Decree's own
controller "that opponent"). F for the object words too (against their rulings). R for the
initiative (CR 726.2 words it "the controller of those creatures").

**Rules.**

> CR 603.4: "If the ability triggers, it checks the stated condition again as it resolves."
>
> CR 608.2h: "If the effect requires information from a specific object, including the source of the ability itself, the effect uses the current information of that object if it’s in the public zone it was expected to be in"
>
> CR 608.2k: "If an ability’s effect refers to a specific untargeted object that has been previously referred to by that ability’s cost or trigger condition, it still affects that object even if the object has changed characteristics."
>
> CR 702.21a: "Ward is a triggered ability. Ward [cost] means “Whenever this permanent becomes the target of a spell or ability an opponent controls, counter that spell or ability unless that player pays [cost].”"
>
> CR 725.2: "“Whenever a creature deals combat damage to the monarch, its controller becomes the monarch.”"
>
> CR 726.2: "“Whenever one or more creatures a player controls deal combat damage to the player who has the initiative, the controller of those creatures takes the initiative,”"

**Rulings.** None addresses a control change for any of these cards (two research items read every
ruling of the 146 cards with this construction). The nearest, kept (F-like):

> Canal Courier (2016-08-23): "If the triggered ability that causes the monarch to draw a card goes on the stack, and a different player becomes the monarch before that ability resolves, the first player will still draw the card."
>
> Emberwilde Captain (2020-11-10): "If another player becomes the monarch after Emberwilde Captain's last ability triggers but before it resolves, the ability will resolve as normal. The player who attacked you will be dealt damage, even if that player was the one who became the monarch."
>
> Archaeomancer's Map (2021-04-16): "The last ability triggers only if that opponent controls more lands than you after the land enters the battlefield. The ability will check again as it tries to resolve. If that opponent doesn't still control more lands than you at that time, the ability won't resolve."
>
> Coveted Jewel (2018-07-13): "If more than one opponent attacks you at the same time, Coveted Jewel's last ability triggers for each of them. You choose which player ends up with Coveted Jewel, but each of them draws three cards and has a chance to activate its mana ability."
>
> Bronze Bombshell (2006-05-01): "Bronze Bombshell deals 7 damage only if it was sacrificed as a result of its ability. If it leaves the battlefield or changes controllers before the ability resolves, it can’t be sacrificed and won’t deal damage."
>
> Charismatic Conqueror (2023-11-10): "If the permanent is tapped as the ability resolves, the opponent can't choose to tap it, so you'll create a Vampire token. Similarly, if it's no longer on the battlefield as the ability resolves, they can't choose to tap it, and you'll create a Vampire token."

Read on resolution (object words, R):

> Tainted Aether (2004-10-04): "If the creature changes controllers before this ability resolves, its new controller has to sacrifice something."
>
> Ankh of Mishra (2004-10-04): "It determines the land's controller at the time the ability resolves. If the land leaves the battlefield before the ability resolves, the land's last controller before it left is used."
>
> Celestial Mantle (2009-10-01): "At the time the ability triggers, determine which creature Celestial Mantle is enchanting. As the ability resolves, determine who currently controls that creature (or, if it’s no longer on the battlefield, determine who controlled it when it left). That’s the player whose life total is doubled. It doesn’t matter who controls Celestial Mantle, who controlled the creature at the time the ability triggered, or what creature Celestial Mantle enchants at the time the ability resolves."
>
> Relic Putrescence (2011-01-01): "When the enchanted artifact becomes tapped, Relic Putrescence’s ability triggers. The player who gets the poison counter is the player who, at the time the ability resolves, controls the artifact that became tapped. If that artifact is no longer on the battlefield, its last existence on the battlefield is checked to determine its controller. It doesn’t matter whether Relic Putrescence is still on the battlefield as the ability resolves, what artifact it’s enchanting at that time, who controlled the artifact at the time it became tapped, or who tapped it."
>
> Archfiend of Spite (2019-08-23): "The player who loses life or permanents is the player who controls the source as Archfiend of Spite's triggered ability resolves. In some rare cases, this may not be the same player who controlled the source as it dealt damage. If the source is no longer in the zone it was in as it dealt damage, the source's last known information is used to determine who controlled it."
>
> Plague Fiend (2004-10-04): "The creature’s controller gets the option to pay when the triggered ability resolves."
>
> Prince of Thralls (2008-10-01): "It doesn’t matter whose graveyard the permanent is put into as long as an opponent controlled it when it last existed on the battlefield."

Targets re-checked on resolution (the Mutiny contrast, below):

> Dwarven Sea Clan (2008-08-01): "If control of the targeted creature changes between the activating and resolution of the ability (ie, while it's on the stack), then the player who must control an Island as the ability resolves is the creature's new controller."
>
> Simic Guildmage (2006-05-01): "For the first ability, if the two target creatures aren’t controlled by the same player when the ability resolves, the ability does nothing. The player who controls the two creatures doesn’t have to be the same player who controlled them when the ability was activated, and that player doesn’t have to be Simic Guildmage’s controller."
>
> Bioshift (2013-01-24): "If one of the two creatures is an illegal target when Bioshift tries to resolve, or if the creatures are controlled by different players at that time, no counters will move."
>
> Skulking Killer (2021-11-19): "Skulking Killer's ability triggers even if all your opponents control more than one creature. If the targeted creature's controller controls any other creatures as the ability resolves, the ability won't do anything. Notably, that player could cast a creature spell with flash or create a creature token in response to avoid the -2/-2 effect."
>
> Mutiny (2018-01-19): "If either or both targets are illegal when Mutiny resolves, no creature will deal or be dealt damage."

A paraphrase of ward:

> Bronze Guardian (2021-04-16): "Once a ward ability has triggered, it doesn't matter if the artifact loses ward (most likely because Bronze Guardian leaves the battlefield in response) before the ability resolves. The controller of the spell or ability will still have to pay {2} or the spell or ability will be countered."

Norn's Decree's only ruling:

> Norn's Decree (2023-02-04): "A player is poisoned if that player has one or more poison counters."

(Charismatic Conqueror's, Plague Fiend's, Prince of Thralls', Dwarven Sea Clan's, Simic Guildmage's,
Bioshift's, Skulking Killer's and Mutiny's were missing from the entry, which cites the target
rulings in its Why; added by this brief, and Norn's Decree's dated.) The one expert answer found on
the web (work item web-research-1) draws the engine's line for ward against Frost Titan:

> docs/agents/research/web-answers-nov20.md: "Ward says "that player pays X", so the player who cast the spell targeting the creature will be the one who pays. However, Frost Titan says "its controller pays {2} [image]", which means that the spell's controller when the trigger resolves will have to pay."

**Recommendation: keep F, and mark it decided. Confidence: medium.** Research item ruling-research-2
put F at about 70% (investigator) and 60–65% (skeptic); web-research-1 recommends deciding it:

> docs/agents/research/web-answers-nov20.md: "decide F for the player-referring "that player" / "that opponent" / "they" whose antecedent is the trigger condition's "an opponent" (or "a player", "enchanted player"), with the object-based "its controller" read on resolution, as the engine does now."
>
> docs/agents/research/web-answers-nov20.md: "Keep the initiative as it is (fixed, matching the release notes' "the first player" and the designation card's "that player"), or leave that part provisional"

ruling-research-2 also asked you four sub-questions; this brief's suggested answers:
(1) F (above). (2) Your Mutiny decision of Nov 5 ("nothing in the rules locks the referent in when
targets are chosen") was about targets, which 608.2b checks again on resolution; read it as about
targets only, or it would overturn F. (3) Keep the initiative fixed (its own card says "that
player"). (4) Confirm the two changes to R the research made for consistency: a stolen spell's new
controller pays Frost Titan's {2} or is dealt Bonecrusher Giant's 2 damage, and a creature stolen
after dealing combat damage to the monarch makes its new controller the monarch.

**Cards affected.** F: Norn's Decree, Coveted Jewel, every ward card, Blood Seeker, Suture Priest,
Michiko Konda, Truth Seeker, Charismatic Conqueror, Tunnel Ignus, Trespasser's Curse and about 20
more. R: Tainted Aether, Ankh of Mishra, Celestial Mantle, Relic Putrescence, Archfiend of Spite,
Frost Titan, Bonecrusher Giant, the monarch and about 20 more.

#### 33. `delayed-abilities-arent-abilities-of-permanents`

**Question.** Elesh Norn, Mother of Machines: "Permanents entering don't cause abilities of permanents
your opponents control to trigger." Does that stop an opponent's delayed triggered ability whose source
is a permanent (Thunder of Unity's "Whenever a creature you control enters this turn, ...")?

> Oracle, Elesh Norn, Mother of Machines: "If a permanent entering causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time. / Permanents entering don't cause abilities of permanents your opponents control to trigger."

**The engine now.** No: a delayed triggered ability isn't an ability any permanent has, though a
permanent can be its source. (Elesh Norn's first ability doesn't double it either: 603.2d says so.)
Torpor Orb and Hushbringer, which speak of all triggered abilities, do stop it.

**The alternative.** Read "abilities of permanents your opponents control" as abilities whose source
is such a permanent: Elesh Norn would stop it while its source is on the battlefield.

**Rules.**

> CR 603.2d: "An effect that states a triggered ability of an object triggers additional times refers only to triggered abilities that object has, not to any delayed or reflexive triggered abilities (see rule 603.7 and rule 603.12) that may be created by abilities the object has."
>
> CR 113.1a: "An object’s abilities are defined by its rules text or by the effect that created it."
>
> CR 603.7e: "If an activated or triggered ability creates a delayed triggered ability, the source of that delayed triggered ability is the same as the source of that other ability."

**Rulings.**

> Elesh Norn, Mother of Machines (2023-02-04): "Elesh Norn's abilities don't look at who controls the permanent entering the battlefield, only who controls the permanent that has the triggered ability. For example, if you control Elesh Norn and a permanent with the ability "Whenever a creature enters the battlefield, you gain 1 life," a creature entering the battlefield under an opponent's control will cause that ability to trigger twice."
>
> Elesh Norn, Mother of Machines (2023-02-04): "Elesh Norn's second and third ability each affects a permanent's own enters-the-battlefield triggered abilities as well as other triggered abilities that trigger when that permanent enters the battlefield. Such triggered abilities start with "when" or "whenever." Some keyword abilities also include a triggered ability that happens when a permanent enters the battlefield, such as For Mirrodin!"
>
> Torpor Orb (2024-04-12): "Torpor Orb stops a creature's own enters-the-battlefield triggered abilities as well as other triggered abilities that would trigger when a creature enters the battlefield."
>
> Hushbringer (2019-10-04): "Hushbringer affects a creature's own triggered abilities as well as other triggered abilities that trigger when that creature enters the battlefield or dies. Such triggered abilities start with "when" or "whenever.""

(The last three were missing from the entry; added by this brief, and the first one dated. Elesh
Norn's other nine are about linked abilities, several Elesh Norns and replacement effects; Torpor
Orb's and Hushbringer's others are about which events they cover.)

**Recommendation: keep. Confidence: medium.** Elesh Norn's two abilities use the same words, and
603.2d settles their meaning for the first; her ruling looks at "the permanent that has the
triggered ability". Source: the entry; registered by mutation-2's triggers.rs run.

**Cards affected.** Elesh Norn, Mother of Machines against delayed triggered abilities that trigger on
a permanent entering (Thunder of Unity's chapters II and III).

#### 34. `next-turns-upkeep-is-the-next-turns-first`

**Question.** Two phrases name an upkeep: "at the beginning of the next upkeep" (Archangel Avacyn)
and "at the beginning of the next turn's upkeep" (Heal, Mishra's Bauble and about 55 others). Which
upkeep does each mean when a turn has extra upkeep steps (Paradox Haze), and what if the next turn
has no upkeep (Eon Hub)?

> Oracle, Heal: "Draw a card at the beginning of the next turn's upkeep."
>
> Oracle, Eon Hub: "Players skip their upkeep steps."

**The engine now.** "The next upkeep": the next upkeep step to begin, even later in the same turn.
"The next turn's upkeep": the first upkeep step of the next turn that isn't skipped (Chronatog's
skipped turn doesn't count). If that turn has no upkeep step, it never triggers.

**The alternatives.** (a) Read both phrases alike (the engine before Nov 20). (b) With the next turn's
upkeep skipped, wait for a later turn's first upkeep (603.7b's "the next time its trigger event
occurs"; defensible). (c) With the next turn skipped, never trigger.

**Rules.**

> CR 603.7b: "A delayed triggered ability will trigger only once—the next time its trigger event occurs—unless it has a stated duration, such as “this turn.”"
>
> CR 500.11: "Some effects can cause a step, phase, or turn to be skipped. To skip a step, phase, or turn is to proceed past it as though it didn’t exist. See rule 614.10."
>
> CR 614.10a: "Anything scheduled for a skipped step, phase, or turn won’t happen. Anything scheduled for the “next” occurrence of something waits for the first occurrence that isn’t skipped. If two effects each cause a player to skip their next occurrence, that player must skip the next two; one effect will be satisfied in skipping the first occurrence, while the other will remain until another occurrence can be skipped."

**Rulings.**

> Paradox Haze (2006-09-25): "Abilities that trigger "at the beginning of [your] upkeep" will trigger at the beginning of each additional upkeep as well."
>
> Paradox Haze (2006-09-25): "If an effect causes the enchanted player to skip their upkeep step, this ability won't trigger."
>
> Archangel Avacyn (2016-04-08): "Archangel Avacyn's delayed triggered ability triggers at the beginning of the next upkeep regardless of whose turn it is."
>
> Heal (2009-10-01): "You draw a card at the beginning of the next turn’s upkeep after Heal resolves, regardless of whether 1 damage was actually prevented."
>
> Eon Hub (2004-12-01): "The upkeep step is skipped entirely. The turn proceeds from untap step to draw step."
>
> Eon Hub (2004-12-01): "Upkeep-triggered abilities don't trigger, and "activate only during your upkeep" abilities can't be activated."
>
> Balduvian Rage (2020-08-07): "If the target creature is an illegal target by the time Balduvian Rage tries to resolve, the spell won't resolve. You won't draw a card next turn."
>
> Prophecy (2004-10-04): "The shuffling and drawing of a card next upkeep happens even if the card is not a land."

(Eon Hub's two were missing from the entry; added by this brief, and Paradox Haze's quote made
word for word. None of the rulings of the 55 "next turn's upkeep" cards speaks of extra, skipped or later
upkeeps; Eon Hub's third is about triggers from the untap step.)

**Recommendation: keep. Confidence: medium.** The words name the upkeep of a particular turn, the
next one, and 614.10a says what is scheduled for a skipped step won't happen. Source: the entry
(small-fixes-7, whose review kept alternative (b) as the reason it is provisional).

**Cards affected.** Heal, Mishra's Bauble, Urza's Bauble, Lodestone Bauble and about 50 other "next
turn's upkeep" cards; Archangel Avacyn and the other "next upkeep" cards.

#### 35. `phase-out-look-back-includes-attachments`

**Question.** "Abilities that trigger when a permanent phases out look back in time" (603.10b). When
several permanents phase out together, does each see the others? The War Doctor's ruling says no.
And does an Aura that phases out with its creature see the creature phase out?

**The engine now.** The look-back covers the permanent phasing out and what's attached to it: an
Aura's "Whenever enchanted creature phases out" sees its creature; an unrelated permanent phasing out
at the same time doesn't (The War Doctor's ruling).

**The alternatives.** (A) Extend The War Doctor's ruling to attachments: the Aura doesn't see it. (B)
Everyone sees everyone (against the ruling).

**Rules.**

> CR 603.10b: "Abilities that trigger when a permanent phases out look back in time."
>
> CR 702.26g: "When a permanent phases out, any Auras, Equipment, or Fortifications attached to that permanent phase out at the same time."
>
> CR 702.26b: "Except for rules and effects that specifically mention phased-out permanents, a phased-out permanent is treated as though it does not exist."

**Rulings.**

> The War Doctor (2023-10-13): "If The War Doctor phases out at the same time as any other permanents, its first ability won't trigger."
>
> Teferi's Imp (2004-10-04): "There is no negative effect if you can’t discard when it phases out. You still get to draw a card when it phases in."
>
> Ertai's Familiar (2008-04-01): "Activating the activated ability will prevent Ertai’s Familiar from phasing out for any reason, not just due to its own phasing ability."
>
> Spatial Binding (2012-07-01): "If used on an Aura and the permanent enchanted by that Aura phases out, the Aura will not phase out. It will stay on the battlefield and then immediately be put into the graveyard since the permanent it was enchanting is phased out."

(The entry quotes every ruling of the four cards.)

**Recommendation: keep. Confidence: low, and it matters for no card.** No printed Aura, Equipment or
Fortification has a phase-out trigger; the question only fixes what the compiler would do with one.
Source: the entry; registered by register-sweep-2.

**Cards affected.** No printed card (The War Doctor, Teferi's Imp and Ertai's Familiar play by their
texts and rulings either way).

#### 36. `rule-condition-source-left-battlefield`

**Question.** Johan: "attacking doesn't cause creatures you control to tap this combat if Johan is
untapped." If Johan leaves the battlefield during that combat, before attackers are declared, do
attacking creatures tap?

> Oracle, Johan: "At the beginning of combat on your turn, you may have Johan gain "Johan can't attack" until end of combat. If you do, attacking doesn't cause creatures you control to tap this combat if Johan is untapped."

**The engine now.** Yes: "untapped" is a status only permanents have (110.5), so once Johan is gone
the condition is false.

**The alternative.** Use Johan's last known information (untapped as it left), so creatures keep
attacking without tapping.

**Rules.**

> CR 110.5: "A permanent’s status is its physical state. There are four status categories, each of which has two possible values: tapped/untapped, flipped/unflipped, face up/face down, and phased in/phased out. Each permanent always has one of these values for each of these categories."
>
> CR 608.2h: "If an effect requires information from the game (such as the number of creatures on the battlefield), the answer is determined only once, when the effect is applied."

**Rulings.** Johan has none.

**Recommendation: keep. Confidence: medium.** The condition is checked again and again while the
effect lasts, and describes a permanent's current status; 608.2h is about information an effect
uses once as it is applied. Source: the entry; registered with the card's compilation.

**Cards affected.** Johan.

#### 37. `delayed-this-way-triggers-once`

**Question.** Lagrella exiles creatures of different players "until Lagrella leaves the battlefield.
When an exiled card enters under your control this way, put two +1/+1 counters on it." If two cards
you own come back together, does each get the counters?

> Oracle, Lagrella, the Magpie: "When Lagrella enters, exile any number of other target creatures controlled by different players until Lagrella leaves the battlefield. When an exiled card enters under your control this way, put two +1/+1 counters on it."

**The engine now.** It triggers once (you choose for which card): it is a delayed triggered ability
without a duration, and 603.7b says such an ability triggers once even for simultaneous events.

**The alternatives.** (A) Each returning card gets the counters (what the card probably means). (B)
Give the ability a duration (not in its text).

**Rules.**

> CR 603.7b: "A delayed triggered ability will trigger only once—the next time its trigger event occurs—unless it has a stated duration, such as “this turn.” If its trigger event occurs more than once simultaneously and the ability doesn’t have a stated duration, the controller of the delayed triggered ability chooses which event causes the ability to trigger."
>
> CR 610.3c: "An object returned to the battlefield this way returns under its owner’s control unless otherwise specified."

**Rulings.**

> Lagrella, the Magpie (2022-04-29): "The last part of Lagrella's ability is a delayed triggered ability that is set up as its enters-the-battlefield ability resolves. It will trigger when Lagrella leaves the battlefield even if it's somehow lost its abilities or become a copy of something else."
>
> Lagrella, the Magpie (2022-04-29): ""This way" refers to cards entering the battlefield as a result of Lagrella leaving the battlefield."
>
> Oblivion Sower (2015-08-25): "Oblivion Sower's ability allows you to put any land cards the player owns from exile onto the battlefield, regardless of how those cards were exiled."

(Lagrella's second ruling's quote made word for word, and Oblivion Sower's added, by this brief: the
entry names Oblivion Sower as an effect that would also trigger it, a known gap. Oblivion Sower's
other ruling is about face-down cards.)

**Recommendation: keep. Confidence: medium.** 603.7b's second sentence covers exactly this case. It
rarely arises: at most one creature you control is exiled ("controlled by different players"), so it
needs a card you own that another player controlled. Source: the entry; registered with the card's
compilation (compile-manual-triggers-memory).

**Cards affected.** Lagrella, the Magpie.

#### 38. `choosing-targets-includes-changing-them`

**Question.** Psychic Battle: "Whenever a player chooses one or more targets, ..." Does a player
changing a spell's targets (Deflection, Redirect) choose targets? Does a copy of a spell?

> Oracle, Psychic Battle: "Whenever a player chooses one or more targets, each player reveals the top card of their library. The player who reveals the card with the greatest mana value may change the target or targets. If two or more cards are tied for greatest, the target or targets remain unchanged. Changing targets this way doesn't trigger abilities of permanents named Psychic Battle."

**The engine now.** Yes for casting, activating and triggering with targets, and for a player choosing
new targets (changing at least one) with an effect or for a copy they may retarget. No for a copy that
keeps its targets, a target an effect names (Spellskite) and a random reselection (Grip of Chaos).

**The alternatives.** (A) Only targets chosen as a spell or ability is put on the stack (the card's
last sentence would mean nothing). (B) Also a player keeping the targets when allowed to change them.
(C) Every copy with targets.

**Rules.**

> CR 601.2c: "The player announces their choice of an appropriate object or player for each target the spell requires."
>
> CR 115.7: "Some effects allow a player to change the target(s) of a spell or ability, and other effects allow a player to choose new targets for a spell or ability."
>
> CR 707.10c: "Some effects copy a spell or ability and state that its controller may choose new targets for the copy. The player may leave any number of the targets unchanged, even if those targets would be illegal. If the player chooses to change some or all of the targets, the new targets must be legal. Once the player has decided what the copy’s targets will be, the copy is put onto the stack with those targets."

**Rulings.**

> Psychic Battle (2004-10-04): "You can change all, some, or none of the targets."
>
> Psychic Battle (2004-10-04): "You can't change the number of targets, choose an illegal target, or make something get targeted more than once."
>
> Deflection (2004-10-04): "You choose the spell to target on announcement, but you pick the new target for that spell on resolution."
>
> Deflection (2004-10-04): "Once the spell resolves, the new target is considered to be targeted by the deflected spell. This will trigger any effects which trigger on being targeted."
>
> Redirect (2010-08-15): "You may change any number of the targets, including all of them or none of them. If, for one of the targets, you can’t choose a new legal target, then it remains unchanged (even if the current target is illegal)."
>
> Grip of Chaos (2004-10-04): "The ability triggers when a spell or ability is put on the stack, and this target-changing ability itself goes on the stack. This means that the spell or ability keeps its original target until this ability resolves. You determine the new target when this ability resolves, at which time the set of legal targets may have changed."
>
> Spellskite (2020-08-07): "If the spell or ability has multiple instances of the word “target,” you choose which one target you're changing to Spellskite as Spellskite's ability resolves."

(All but Psychic Battle's were missing from the entry; added by this brief. Psychic Battle's other two
are about revealing and mana value. Grip of Chaos's "You determine the new target" is at random, which
the engine doesn't count as a player's choice.)

**Recommendation: keep. Confidence: medium.** The card's own last sentence presupposes that changing
targets triggers it. Source: the entry; registered with the card's compilation.

**Cards affected.** Psychic Battle.

#### 39. `this-turn-delayed-triggers-end-with-until-end-of-turn-effects`

**Question.** Graceful Reprieve: "When target creature dies this turn, return that card to the
battlefield". In the cleanup step, "until end of turn" effects end (514.2), then state-based actions
are checked (514.3a). If the creature dies then (its Giant Growth ended), does Reprieve catch it?

> Oracle, Graceful Reprieve: "When target creature dies this turn, return that card to the battlefield under its owner's control."

**The engine now.** No: "this turn" delayed triggers end at 514.2 with the "until end of turn" effects,
after the events of that moment are checked (so an ending control effect is still seen, as Stolen
Uniform's ruling needs).

**The alternative.** They last through the whole turn, cleanup included: Reprieve returns the creature
(and its trigger gives priority and another cleanup step, 514.3a).

**Rules.**

> CR 514.2: "Second, the following actions happen simultaneously: all damage marked on permanents (including phased-out permanents) is removed and all “until end of turn” and “this turn” effects end. This turn-based action doesn’t use the stack."
>
> CR 514.3a: "At this point, the game checks to see if any state-based actions would be performed and/or any triggered abilities are waiting to be put onto the stack"
>
> CR 603.7b: "unless it has a stated duration, such as “this turn.”"

**Rulings.**

> Graceful Reprieve (2017-03-14): "Graceful Reprieve’s effect works only once. If the targeted creature leaves the battlefield and is then returned to the battlefield, it’s considered to be a new creature. If that new creature is put into a graveyard, it won’t come back a second time."
>
> Graceful Reprieve (2017-03-14): "Graceful Reprieve can target a token creature, but since tokens cease to exist after they leave the battlefield, it won’t be returned to the battlefield."
>
> Stolen Uniform (2025-06-06): "The reflexive triggered ability will trigger any time you lose control of that Equipment this turn, whether it's because the "until end of turn" duration ended or because someone else gained control of the Equipment with another effect."
>
> Golden Guardian (2018-01-19): "Once Golden Guardian's activated ability has resolved, it will return to the battlefield transformed if it dies for any reason in that turn."

(Golden Guardian's was missing from the entry; added by this brief. It leans to the alternative: "in
that turn" includes the cleanup step. Its other two rulings are about the fight and about Golden
Guardian leaving the battlefield before its ability resolves. Searing Blood's one ruling ("If the
target creature dies that turn, ...") and Kelsien's three don't speak of the cleanup step; Fatal
Fissure's six are about earthbend; Make Your Mark has none.)

**Recommendation: close call, lean keep. Confidence: low.** 514.2 ends "this turn" effects at that
point, and the ability was created with that duration; Golden Guardian's "for any reason in that turn"
wasn't written with cleanup in mind but reads the other way. Source: the entry (register-sweep-3,
whose review left it provisional):

> docs/agents/reports/register-sweep-3.md: "Runed Terror's (2024-11-08) and Y'shtola Rhul's (2025-06-06) are about effects, not delayed triggered abilities. Left provisional."

**Cards affected.** "This turn" delayed triggers (Graceful Reprieve, Fatal Fissure, Make Your Mark,
Searing Blood, Kelsien, Golden Guardian) whose event happens in the cleanup step.

#### 40. `modified-event-caused-only-by-a-resolving-spell-or-ability`

**Question.** Psychogenic Probe: "Whenever a spell or ability causes a player to shuffle their
library, ..." A Darksteel Colossus sacrificed to Ashnod's Altar (a cost) or put into a graveyard with 0
toughness (a state-based action) is shuffled into its owner's library by its own replacement effect.
Did "a spell or ability" cause that shuffle? The same for Hero of Bretagard ("a spell or ability you
control exiles ...") with Kalitas, Traitor of Ghet exiling a creature that would die.

> Oracle, Psychogenic Probe: "Whenever a spell or ability causes a player to shuffle their library, this artifact deals 2 damage to that player."
>
> Oracle, Darksteel Colossus: "If Darksteel Colossus would be put into a graveyard from anywhere, reveal Darksteel Colossus and shuffle it into its owner's library instead."

**The engine now.** Only a spell or ability resolving as the event happens causes it, and the
replacement effect's result keeps that cause. A cost, a state-based action, and the replacement
effect's own ability cause nothing. So no Probe trigger after Ashnod's Altar or 0 toughness; one when
Glimpse the Unthinkable mills the Colossus.

**The alternatives.** (A) A cost causes what paying it does (Firesong and Sunspeaker's ruling): Probe
triggers after Ashnod's Altar. (B) The replacement effect's own ability causes its modified event
(609.1; Cosi's Trickster's ruling): every case triggers.

**Rules.**

> CR 609.1: "Static abilities may create one or more continuous effects."
>
> CR 614.6: "If an event is replaced, it never happens. A modified event occurs instead, which may in turn trigger abilities."
>
> CR 603.7f: "If a static ability generates a replacement effect which causes a delayed triggered ability to be created, the source of that delayed triggered ability is the object with that static ability."
>
> CR 118.1: "To pay a cost, a player carries out the instructions specified by the spell, ability, or effect that contains that cost."

**Rulings.** For the engine:

> Felidar Umbra (2024-06-07): "If a spell or ability says that it would "destroy" a creature enchanted with an Aura that has umbra armor, that spell or ability is what causes the Aura to be destroyed instead. Umbra armor doesn't destroy the Aura; rather, it changes the effects of the spell or ability. On the other hand, if a spell or ability deals lethal damage to a creature enchanted with an Aura that has umbra armor, the game rules regarding lethal damage cause the Aura to be destroyed, not that spell or ability."
>
> Guerrilla Tactics (2004-10-04): "Discarding as a cost to cast a spell will not trigger the ability. Only discarding as an effect will trigger the ability."
>
> Psychic Purge (2004-10-04): "Discarding as a cost to cast a spell will not trigger the ability. Only discarding as an effect will trigger the ability."

For (A):

> Firesong and Sunspeaker (2018-04-27): "A spell causes you to gain life if its cost or effect instructs you to gain life or if an instruction in its cost or effect is modified by a replacement effect and the modified event includes you gaining life. If a spell's cost or effect instructs a source with lifelink you control to deal damage, that spell causes that life gain as well."

For (B):

> Cosi's Trickster (2009-10-01): "Cosi’s Trickster’s ability triggers when an opponent shuffles their library because that player was instructed to do so by a spell or ability that specifically contains the word “shuffle” in its text or (in the case of a keyword ability) in its rules."

On the cards that ask the cause:

> Psychogenic Probe (2009-02-01): "This ability will trigger even if the player’s library is empty at the time they are supposed to shuffle it."
>
> Widespread Panic (2013-10-17): "Widespread Panic’s ability is put onto the stack after the library is shuffled."
>
> Darksteel Colossus (2013-07-01): "Lethal damage, damage from a source with deathtouch, and effects that say "destroy" won't cause a creature with indestructible to be put into the graveyard. However, a creature with indestructible can be put into the graveyard for a number of reasons. The most likely reasons are if it's sacrificed or if its toughness is 0 or less. (In these cases, of course, Darksteel Colossus would be shuffled into its owner's library instead of being put into its owner's graveyard.)"

(The entry quotes every ruling of its 22 cards, Lich's Mirror's eighteen and Felidar Umbra's twelve
included; none of Psychogenic Probe, Widespread Panic, the self-shuffling cards, Lich's Mirror,
Kalitas, Rest in Peace, Hero of Bretagard, Ranar or Sacred Ground says which reading holds.)

**Recommendation: close call, lean keep. Confidence: low.** Felidar Umbra's ruling reads replacement
effects the engine's way, and Guerrilla Tactics' and Psychic Purge's say a cost doesn't count; Firesong
and Sunspeaker's says a spell's cost does. Source: the review of register-sweep-3, which first changed
the engine to (B), then found Felidar Umbra's ruling and reverted:

> docs/agents/reports/register-sweep-3.md: "So it is a reading with three answers, not a plain bug: the change was reverted before it was committed, and the entry registers the engine's behavior with both alternatives"

**Cards affected.** Psychogenic Probe, Widespread Panic and Sacred Ground with Darksteel Colossus,
Blightsteel Colossus, Progenitus, Legacy Weapon, Nexus of Fate and Lich's Mirror; Hero of Bretagard
and Ranar the Ever-Watchful with Kalitas or Rest in Peace (the commoner case).

### Zones and objects (rows 41–45)

#### 41. `top-card-conditions-read-an-unrevealed-card`

**Question.** Vampire Nocturnus: "As long as the top card of your library is black, ...". While you
cast a spell from the top of your library (Future Sight), the new top card isn't revealed until the
spell is cast (401.5). Does the condition read that card meanwhile? (Fling, cast from the top, with a
black card under it, sacrifices Vampire Nocturnus: does it deal 5 or 3?)

> Oracle, Vampire Nocturnus: "As long as the top card of your library is black, this creature and other Vampire creatures you control get +2/+1 and have flying."

**The engine now.** It reads the card (it is the top card, revealed or not): Fling deals 5.

**The alternative.** Treat an unrevealed top card as no card for these conditions, as you decided for
the abilities Conspicuous Snoop and Skill Borrower get from the top card
(`unrevealed-top-card-grants-no-abilities`, Nov 20): Fling deals 3.

**Rules.**

> CR 401.5: "If the top card of the player’s library changes while a spell is being cast, the new top card won’t be revealed and can’t be looked at until the spell becomes cast (see rule 601.2i)."

**Rulings.**

> Vampire Nocturnus (2013-04-15): "If the top card of your library changes while you're casting a spell, playing a land, or activating an ability, the new top card won't be revealed until you finish doing so."
>
> Fling (2024-04-12): "Use the sacrificed creature's power as it last existed on the battlefield to determine how much damage Fling deals."
>
> Conspicuous Snoop (2020-06-23): "If the top card of your library changes while you're casting a spell, playing a land, or activating an ability, you don't reveal the new top card until you finish doing so. This means that if you cast the top card of your library, you can't look at the next one until you're done paying for that spell. While the top card isn't revealed, Conspicuous Snoop doesn't have any abilities of that card."
>
> Skill Borrower (2008-10-01): "If the top card of your library changes while you’re activating one of Skill Borrower’s activated abilities gained from that card, the ability will still be activated and will resolve normally even though Skill Borrower has lost that ability."

(Skill Borrower's was missing from the entry; added by this brief. The entry quotes every ruling of
Vampire Nocturnus, Crown of Convergence, Mul Daya Channelers, Future Sight and Fling.)

**Recommendation: close call, lean keep. Confidence: low.** 401.5 limits what players may see, not
what the card is; Snoop's ruling is about abilities taken from the card, which you extended only to
Skill Borrower. For switching: consistency with that decision. Source: register-sweep-2's review; the lean is
this brief's:

> docs/agents/reports/register-sweep-2.md: "`top-card-conditions-read-an-unrevealed-card` (Conspicuous Snoop's ruling is about abilities taken from the card, extended by the user to Skill Borrower only)"

**Cards affected.** Vampire Nocturnus, Crown of Convergence, Mul Daya Channelers, while a spell is
cast, an ability activated or a special action taken that changes the top card.

#### 42. `legend-rule-groups-shared-names-transitively`

**Question.** Memnite equipped with Spy Kit has the names of Grizzly Bears and Hill Giant, which share
no name with each other; under Leyline of Singularity all three are legendary. The legend rule
applies to "two or more legendary permanents with the same name". Do you keep one of the three, or
one per name (so you may keep the Bears and the Giant and lose only Memnite)?

> Oracle, Spy Kit: "Equipped creature gets +1/+1 and has all names of nonlegendary creature cards in addition to its name."

**The engine now.** One group (joined through Memnite): you keep one of the three.

**The alternative.** By name: for each shared name you keep one; a permanent not kept for every name
it shares goes. Here you may keep the Bears and the Giant.

**Rules.**

> CR 704.5j: "If two or more legendary permanents with the same name are controlled by the same player, that player chooses one of them, and the rest are put into their owners’ graveyards. This is called the “legend rule.”"
>
> CR 201.2a: "Two or more objects have the same name if they have at least one name in common, even if one or more of those objects have additional names."
>
> CR 612.7: "One card (Spy Kit) states that an object has “all names of nonlegendary creature cards.” This changes the text that represents the object’s name. That object has the name of each nonlegendary creature card in the Oracle card reference. (See rule 108.1.)"

**Rulings.**

> Kamahl, Pit Fighter (2004-10-04): "The Legend rule only applies to two legendary permanents with identical names. If the names are different, even if they depict the same character, the rule does not apply."
>
> Pia Nalaar (2016-09-20): "The “legend rule” cares about legendary permanents with the exact same English name. The Kaladesh™ card Pia Nalaar and the Magic Origins™ card Pia and Kiran Nalaar have different names, so you can control both at the same time."
>
> Oath of Nissa (2016-01-22): "The “legend rule” checks the full names of legendary permanents. You can control Oath of Gideon and Oath of Chandra at the same time, for example."
>
> Leyline of Singularity (2013-07-01): "The "legend rule" says that if a player controls two or more legendary permanents with the same name, that player chooses one of them and the rest are put into their owners' graveyards. Notably, if you control Leyline of Singularity and two or more creature tokens with the same name, only one of the tokens will be allowed to remain on the battlefield."
>
> Spy Kit (2016-08-23): "The set of names the equipped creature has includes the names of all nonlegendary creature cards in the Oracle card reference, including the back faces of double-faced cards. Notably, the equipped creature won't gain the names of tokens, such as Zombie Token, Goblin Token, and similar. It also won't gain the names of noncreature cards that have become creatures, such as a Wandering Fumarole that has become a creature."

(Kamahl's, Pia Nalaar's and Oath of Nissa's were missing from the entry, which cites them in its Why;
added by this brief. None speaks of names shared through a third permanent.)

**Recommendation: close call, lean switch. Confidence: low.** 201.2a makes "the same name" a relation
between two objects, which the by-name reading follows; the one group makes you lose more than the
rule needs. Source: register-sweep-2's review:

> docs/agents/reports/register-sweep-2.md: "`legend-rule-groups-shared-names-transitively` (201.2a read strictly makes only the pairs "the same name", which favors the alternative, as the entry says, but 704.5j doesn't say how overlapping groups are resolved, and the per-name reading would need a new decision: a reading for the user)"

**Cards affected.** Legendary permanents with several names: a legendary creature with Spy Kit (or any
creature with Spy Kit under Leyline of Singularity), a Room with both doors unlocked under Leyline of
Singularity.

#### 43. `aura-equipment-legal-as-each-subtype`

**Question.** Bludgeon Brawl makes noncreature artifacts Equipment; Mycosynth Lattice makes Auras
artifacts. So an Aura can be an Aura Equipment. (a) What can it be attached to? (b) An Aura Equipment
legal as an Aura but not as an Equipment (Wild Growth on a Forest): straight to the graveyard, or
first unattached? (c) What may it enter attached to? (d) Animate Dead, attached to a creature card in a
graveyard: does it fall off?

> Oracle, Bludgeon Brawl: "Each noncreature, non-Equipment artifact is an Equipment with equip {X} and "Equipped creature gets +X/+0," where X is that artifact's mana value."

**The engine now.** (a) Only where it's legal as each of its subtypes. (b) It becomes unattached
(704.5n), then goes to the graveyard at the next check (704.5m). (c) It enters by the Aura rules alone,
then (b). (d) No: 704.5n is about permanents and players.

**The alternatives.** (b) Both in the first check, straight to the graveyard. (c) Only where it could be
attached as each subtype. (d) Animate Dead falls off and the creature stays in the graveyard.

**Rules.**

> CR 701.3a: "An Aura, Equipment, or Fortification can’t be attached to an object or player it couldn’t enchant, equip, or fortify, respectively."
>
> CR 303.4c: "If an Aura is enchanting an illegal object or player as defined by its enchant ability and other applicable effects"
>
> CR 303.4d: "An Aura that’s also a creature can’t enchant anything. If this occurs somehow, the Aura becomes unattached, then is put into its owner’s graveyard."
>
> CR 704.5m: "If an Aura is attached to an illegal object or player, or is not attached to an object or player, that Aura is put into its owner’s graveyard."
>
> CR 704.5n: "If an Equipment or Fortification is attached to an illegal permanent or to a player, it becomes unattached from that permanent or player. It remains on the battlefield."
>
> CR 301.5e: "If an effect attempts to put an Equipment that isn’t also an Aura (see rule 303.4i) onto the battlefield attached to either an object it can’t legally equip or an object that is undefined, the Equipment enters the battlefield unattached. If the Equipment is a token, it’s created and enters the battlefield unattached."
>
> CR 303.4i: "If an effect attempts to put an Aura onto the battlefield attached to either an object or player it can’t legally enchant or an object or player that is undefined, the Aura remains in its current zone, unless that zone is the stack. In that case, the Aura is put into its owner’s graveyard instead of entering the battlefield. If the Aura is a token, it isn’t created."

**Rulings.**

> Bludgeon Brawl (2011-06-01): "While Bludgeon Brawl is on the battlefield, an Aura enchantment that somehow becomes an artifact in addition to its other types will also become an Equipment. Any of its abilities that refer to either “enchanted creature” or “equipped creature” refer to the creature it’s currently attached to. It can be attached to other creatures using its equip ability. If you try to attach the Aura Equipment to a creature it can’t legally be attached to, it remains where it is. If the creature it’s attached to becomes an illegal permanent for it to enchant, the Aura Equipment will be put into its owner’s graveyard as a state-based action."
>
> Mycosynth Lattice (2009-10-01): "The Lattice’s first ability causes Auras to become artifacts. Combined with March of the Machines from the Mirrodin set, this can then make those Auras become creatures. An Aura that’s also a creature can’t enchant anything. It’s unattached the next time state-based actions are checked, and then immediately put into its owner’s graveyard as a second state-based action."
>
> Danitha, Benalia's Hope (2022-09-09): "If you attempt to put an Aura onto the battlefield this way and Danitha is no longer on the battlefield or that Aura can't legally be attached to Danitha, that Aura does not enter the battlefield at all. Instead, it will stay in its previous zone."
>
> Danitha, Benalia's Hope (2022-09-09): "Conversely, if you attempt to put a non-Aura Equipment onto the battlefield this way and Danitha is no longer on the battlefield or that Equipment can't legally be attached to Danitha, that Equipment will enter the battlefield unattached."
>
> Animate Dead (2016-06-08): "Animate Dead is an Aura, albeit with an unusual enchant ability. You target a creature card in a graveyard when you cast it. It enters the battlefield attached to that card. Then it returns that card to the battlefield, and attaches itself to the card again (since the card is a new object on the battlefield). Animate Dead itself never moves into a graveyard during this process."
>
> March of the Machines (2004-12-01): "If an Equipment becomes a creature, it can no longer equip a creature. If it's currently attached to a creature, it becomes unattached (but remains on the battlefield). You can activate the Equipment's equip ability, but it won't do anything."
>
> Dance of the Dead (2008-04-01): "If the creature card put onto the battlefield has protection from black (or anything that prevents this from legally being attached), this won't be able to attach to it. Then this will go to the graveyard as a state-based action, causing the creature to be sacrificed."
>
> Spellweaver Volute (2007-05-01): "The Aura will be on the battlefield attached to a card in a different zone. The Aura won't be in the graveyard. The enchanted card won't be on the battlefield."

(The last three were missing from the entry; added by this brief. The entry quotes every ruling of
Bludgeon Brawl, Mycosynth Lattice, Encroaching Mycosynth, Animate Dead, Replenish, Wild Growth,
Danitha, Darksteel Garrison and Dan Lewis's relevant ones.)

**Recommendation: keep. Confidence: low.** 303.4d resolves the nearest overlap (an Aura that's also a
creature) the same way: unattached, then to the graveyard. For (c), Danitha's two rulings apply the
Equipment rule only to a "non-Aura Equipment", as 301.5e does. Source: the entry; registered by
mutation-2's sba.rs run (its review added (c) and (d)).

**Cards affected.** Auras made artifacts (Mycosynth Lattice, Encroaching Mycosynth) under Bludgeon
Brawl or Dan Lewis; Fortifications under Bludgeon Brawl.

#### 44. `unenterable-aura-not-chosen`

**Question.** Show and Tell: "Each player may put an artifact, creature, enchantment, or land card from
their hand onto the battlefield." May a player choose an Aura that has nothing it could enchant (it
then stays in hand, 303.4g), or isn't it offered, so they choose another card?

> Oracle, Show and Tell: "Each player may put an artifact, creature, enchantment, or land card from their hand onto the battlefield."

**The engine now.** It isn't offered. (A choice of several cards at once, like Eerie Ultimatum's, is
left as it is: an Aura among them may be chosen and stays where it is.)

**The alternative.** Offer it; the player who chooses it loses their choice.

**Rules.**

> CR 303.4g: "If an Aura is entering the battlefield and there is no legal object or player for it to enchant, the Aura remains in its current zone, unless that zone is the stack. In that case, the Aura is put into its owner’s graveyard instead of entering the battlefield. If the Aura is a token, it isn’t created."

**Rulings.**

> Thieves' Auction (2004-10-04): "You can’t pick a card that can’t legally be returned to the battlefield. If there are no cards that can be legally returned, then you can’t pick one."
>
> Thieves' Auction (2005-08-01): "If you choose an Aura, you can put it on any permanent it can legally enchant. If there is nothing it can legally enchant, it remains exiled, and it can still be chosen by you or another player later in the auction. If there comes a point where only Auras and no legal permanents left, they stay exiled permanently."
>
> Eerie Ultimatum (2025-04-04): "If an Aura is put onto the battlefield without being cast, the Aura’s controller-to-be chooses what it will enchant as it enters the battlefield. An Aura put onto the battlefield this way doesn’t target anything (so it could be attached to an opponent’s permanent with hexproof, for example), but the Aura’s enchant ability restricts what it can be attached to. If the Aura can’t legally be attached to anything, it remains in its current zone."
>
> Eerie Ultimatum (2025-04-04): "An Aura being put onto the battlefield this way can’t enchant anything else that is being put onto the battlefield at the same time."
>
> Show and Tell (2004-10-04): "If the cards being put onto the battlefield also require choices, those choices are made after all players choose their card. The active player makes choices for their card (if any), then the other players (if any) in turn order."

(Show and Tell's other two are about when cards are chosen; none speaks of Auras, and neither do the
rulings of Hunted Wumpus, Tempting Wurm, Eureka or Hypergenesis. Thieves' Auction's two rulings are
row 49.)

**Recommendation: keep. Confidence: medium.** Thieves' Auction's 2004 ruling says such a card can't be
picked in a one-card choice; Show and Tell's choice is the same kind. Source: the entry (gaps-fixes-2).

**Cards affected.** Show and Tell, Hunted Wumpus and other "each player may put a card onto the
battlefield" effects; Thieves' Auction and other one-card choices.

#### 45. `shuffle-instead-shuffled-by-the-owner`

**Question.** Darksteel Colossus: "reveal Darksteel Colossus and shuffle it into its owner's library
instead." The sentence names no player. If P0 controls P1's Colossus (Control Magic) and sacrifices
it, who shuffles it into P1's library? It matters to "whenever an opponent shuffles their library"
(Cosi's Trickster).

**The engine now.** The card's owner shuffles it in; the player it moves away from (P0) reveals it.
(A resolving spell's own move, Nexus of Fate, is its controller's.) So P0's Cosi's Trickster gets a
counter (P1 shuffled).

**The alternatives.** (A) The replacement effect's controller (P0) does the whole thing, shuffling
P1's library, which no "shuffles their library" ability sees. (B) The owner does all of it, the
reveal too.

**Rules.**

> CR 614.6: "A modified event occurs instead, which may in turn trigger abilities."
>
> CR 608.2c: "The controller of the spell or ability follows its instructions in the order written."
>
> CR 109.5: "For a static ability, this is the current controller of the object it’s on."
>
> CR 108.4a: "If anything asks for the controller of a card that doesn’t have one (because it’s not a permanent or spell), use its owner instead."

**Rulings.**

> Darksteel Colossus (2013-07-01): "Lethal damage, damage from a source with deathtouch, and effects that say "destroy" won't cause a creature with indestructible to be put into the graveyard. However, a creature with indestructible can be put into the graveyard for a number of reasons. The most likely reasons are if it's sacrificed or if its toughness is 0 or less. (In these cases, of course, Darksteel Colossus would be shuffled into its owner's library instead of being put into its owner's graveyard.)"
>
> Green Sun's Zenith (2016-06-08): "If you own Green Sun's Zenith, but an opponent casts it (due to Knowledge Pool's effect, for example), that opponent searches their library for an appropriate creature card, then shuffles that library. That opponent then shuffles Green Sun's Zenith into your library. You won't shuffle any library in this case."
>
> Green Sun's Zenith (2016-06-08): "In most cases, if you own Green Sun's Zenith and cast it, you'll shuffle your library twice. In practice, shuffling once is sufficient, but effects that care about you shuffling your library (like Psychogenic Probe, for example) will see that you've shuffled twice."
>
> Cosi's Trickster (2009-10-01): "Cosi’s Trickster’s ability triggers when an opponent shuffles their library because that player was instructed to do so by a spell or ability that specifically contains the word “shuffle” in its text or (in the case of a keyword ability) in its rules."
>
> Nexus of Fate (2018-07-13): "Nexus of Fate’s last ability applies if it would be put into a graveyard in any way, including while it’s resolving."

(Green Sun's Zenith's two were missing from the entry, which cites the first in its Why; added by
this brief. The entry quotes every ruling of the five self-shuffling cards and of the four shuffle
watchers; none names who shuffles.)

**Recommendation: close call, lean switch to (A). Confidence: low.** No rule says who performs a static
ability's modified event; by analogy, 608.2c and Green Sun's Zenith's ruling have the player who
carries out the instruction shuffle another player's library. The review of register-sweep-3 noted
that 109.5 supports (A):

> docs/agents/reports/register-sweep-3.md: "109.5's "you" of a static ability (its object's controller) supports (A), which the entry gives. Left provisional."

Source: the entry ("(A) ... is as reasonable") and that review; the lean is this brief's.

**Cards affected.** Darksteel Colossus, Blightsteel Colossus, Progenitus, Legacy Weapon and Nexus of Fate
put into a graveyard while another player controls them, with Cosi's Trickster or Psychic Surgery.

## Part 2: the other open questions (rows 46–61)

### 46. "If you do" after a replaced token creation: `reflexive-trigger-per-specified-token` against CR 118.12

**Question.** Turntimber Ranger: "you may create a 2/2 green Wolf creature token. If you do, put a
+1/+1 counter on this creature." With Divine Visitation, an Angel is created instead of the Wolf. Did
you "do" it? Your decision of Nov 12 (`reflexive-trigger-per-specified-token`) says no: the entry's
Decision contains, in passing, that "If you do" fails here. Judge audit 2 found that this contradicts
CR 118.12, which checks whether the player chose to pay the cost, "regardless of what events actually
occurred". The same issue made a test wrong (case cr-09: Containment Priest exiling cards "each player
who does" returned, which should still count as returned).

> Oracle, Turntimber Ranger: "Whenever this creature or another Ally you control enters, you may create a 2/2 green Wolf creature token. If you do, put a +1/+1 counter on this creature."
>
> Oracle, Divine Visitation: "If one or more creature tokens would be created under your control, that many 4/4 white Angel creature tokens with flying and vigilance are created instead."
>
> Register reflexive-trigger-per-specified-token, Decision: "If any were created, "When you do" happened (and "If you do" holds: Turntimber Ranger's "you may create a 2/2 green Wolf creature token. If you do, put a +1/+1 counter on this creature" puts none when Divine Visitation creates an Angel instead)"

**The options** (from the item that will fix it, `docs/agents/items/if-you-do-replaced-action.md`):

> docs/agents/items/if-you-do-replaced-action.md: "**(A) Follow 118.12** (recommended by the audit): Turntimber Ranger gets its counter when Divine Visitation creates an Angel instead; the entry's "If you do" parenthetical is removed and the entry keeps only the "When you do" counting, which Ajani's ruling supports."
>
> docs/agents/items/if-you-do-replaced-action.md: "**(B) Keep the Nov 12 decision for tokens**: then "If you do" after a replaced token creation is a knowing deviation from 118.12, which the entry must say (rules quoted), and the cr-09 fix must decide whether moves follow 118.12 while token creations don't. The audit found no basis for treating them differently."

Either way the reflexive "When you do" stays as decided (it is event-based, 603.12, and Ajani's
ruling covers it).

**Rules.**

> CR 118.12: "The “If [a player] [does, doesn’t, or can’t]” clause checks whether the player chose to pay an optional cost or started to pay a mandatory cost, regardless of what events actually occurred."
>
> CR 118.12: "Due to Gather Specimens, it enters the battlefield under your opponent’s control instead of yours. However, since you chose to pay the cost, Dermoplasm is still returned to its owner’s hand."
>
> CR 118.11: "The actions performed when paying a cost may be modified by effects. Even if they are, meaning the actions that are performed don’t match the actions that are called for, the cost has still been paid."
>
> CR 603.12: "These reflexive triggered abilities follow the rules for delayed triggered abilities (see rule 603.7), except that they’re checked immediately after being created and trigger based on whether the trigger event or events occurred earlier during the resolution of the spell or ability that created them."

**Rulings.** The reflexive ruling the Nov 12 decision extended:

> Ajani, Nacatl Avenger (2024-06-07): "In a case where you create more than one Cat Warrior creature token with Ajani, Nacatl Avenger's second ability (for example, because of the effect of Doubling Season), the reflexive ability will trigger once for each Cat Warrior you made this way. If a replacement effect causes you to create different tokens instead (for example, the effect of Divine Visitation), the creation of those tokens won't cause the reflexive ability to trigger."

Replaced actions still count as done ("if you do" / costs):

> Psychic Vortex (2008-04-01): "Psychic Vortex’s cumulative upkeep ability has you draw cards as a cost. If you choose to do so, and some or all of those draws are replaced by replacement effects, you are still considered to have paid the cumulative upkeep cost."
>
> The Celestus (2021-09-24): "If you choose to draw a card with The Celestus but some effect replaces that card draw with something else, you will still have to discard a card."
>
> Sylvan Library (2022-12-08): "If you choose to draw two cards, then replace one or more of those draws with some other effect, the rest of Sylvan Library’s ability still happens. If you’ve actually drawn only one card that turn, you must choose that card and either pay 4 life or put it on top of your library. If you haven’t actually drawn any cards that turn, the rest of the ability has no effect."
>
> Stall for Time (2022-09-09): "If untapping a permanent is part of a cost (such as that of Halo Fountain's first ability), you may pay that cost by "untapping" a tapped permanent with a stun counter on it. The stun counter will be removed and the creature will remain tapped. However, the cost will still be paid."
>
> Divine Visitation (2018-10-05): "The token's characteristics are entirely replaced by a 4/4 white Angel creature token with flying and vigilance. It doesn't have any abilities the token would have been created with. Anything else specified in the effect creating the token (such as tapped, attacking, "That token gains haste," or "Exile that token at end of combat") still applies."

(Turntimber Ranger's one ruling is about when its counter arrives. The item file lists every ruling
found both ways, with the ones where "if you do" fails all about an action that couldn't start:
Standstill, Booby Trap, Ib Halfheart, Vanish into Memory.)

**Recommendation: option (A), follow 118.12. Confidence: high.** It is what 118.12 and its Dermoplasm
example say, and what every ruling about a replaced action says; the Nov 12 parenthetical rested on no
rule or ruling. The source is judge audit 2 and the item:

> docs/agents/reports/judge-audit-2.md: "That entry says Turntimber Ranger's "If you do" fails when Divine Visitation creates an Angel, and it rests on no rule or ruling. The user decides that entry."

Saying yes unblocks item `if-you-do-replaced-action` (held for you, `docs/agents/items/gaps-fixes-3.md`).

### 47. One "create" naming several kinds of tokens is one creation (extending `for-each-tokens-counters-life-one-event`)

**Question.** You decided on Nov 20 that one "for each" instruction's tokens are one creation
(`for-each-tokens-counters-life-one-event`: "Yes I believe this is correct"). Work item gaps-fixes-2
(Dec 3) applied the same reading, by analogy, to one "create" that names several kinds of tokens
(Bestial Menace), a case you didn't see: with Peregrin Took it now makes one Food, not three. Do you
accept the extension?

> Oracle, Bestial Menace: "Create a 1/1 green Snake creature token, a 2/2 green Wolf creature token, and a 3/3 green Elephant creature token."
>
> Register for-each-tokens-counters-life-one-event, Decision: "The engine does so since gaps-fixes-2 (Dec 3), which applied this entry by analogy to this shape, a case the user didn't see (until then each kind was a creation of its own, three Foods)."

**Rules.**

> CR 608.2f: "In most cases, each such action is processed simultaneously."
>
> CR 614.5: "A replacement effect doesn’t invoke itself repeatedly; it gets only one opportunity to affect an event or any modified events that may replace that event."

**Rulings.**

> Anointed Procession (2017-04-18): "If an effect creates more than one kind of token, it’ll create twice as many of each kind. For example, if you cast Bestial Menace while controlling Anointed Procession, you’ll create two Snake tokens, two Wolf tokens, and two Elephant tokens."
>
> Anointed Procession (2017-04-18): "All of the tokens enter the battlefield simultaneously. They’ll be created with the same name, color, type and subtype, abilities, power, toughness, and so on."
>
> Peregrin Took (2023-06-16): "The additional Food tokens won't have any abilities the other tokens were created with. Anything else specified in the effect creating the token (such as tapped or "Exile that token at end of combat") applies to both the original tokens and the Food."

(Bestial Menace has none.)

**Recommendation: yes, accept. Confidence: medium.** Anointed Procession's ruling treats Bestial
Menace's sentence as one effect that "creates more than one kind of token"; two "create"s in one
sentence stay two creations (row 21). Source: the register entry and gaps-fixes-2; register-sweep-3
cited it:

> docs/agents/reports/register-sweep-3.md: "it also covers one "create" naming several kinds as one creation, which the user's `for-each-tokens-counters-life-one-event` says it extends by analogy"

### 48. Krenko's Buzzcrusher: which entry governs its per-land search?

**Question.** "For each land destroyed this way, its controller may search their library for a basic
land card, put it onto the battlefield tapped, then shuffle." Two register entries pull different ways:
the decided `choices-for-each-player-made-in-turn` (Nov 19) names the card and has the searches made
as searches (the players search at once, 701.23i; one player's several searches are one search,
701.23h); the provisional `processes-of-several-players-one-after-another` (row 11) would make each
land's search-put-shuffle a process done one player after another. Work item gaps-fixes-2 switched the
card to the second and switched it back, holding it for you.

> Oracle, Krenko's Buzzcrusher: "When this creature enters, for each player, destroy up to one nonbasic land that player controls. For each land destroyed this way, its controller may search their library for a basic land card, put it onto the battlefield tapped, then shuffle."
>
> Register choices-for-each-player-made-in-turn, Affects: "The planned searches: Krenko's Buzzcrusher (one search per player), From the Ashes and Wave of Vitriol (a player who lost several lands searches once for all of them)."
>
> Register processes-of-several-players-one-after-another, Affects: "the line between one action and a process is the ability's structure, a search with its destination and its shuffle being one `Effect::Search`, so Krenko's Buzzcrusher's "For each land destroyed this way, its controller may search their library for a basic land card, put it onto the battlefield tapped, then shuffle.", by this entry's reading a process of several steps like Chaos Mutation's, is performed for all its players at once"
>
> docs/agents/engine-gaps.md: "The two entries conflict for this card; the user decides which applies."

**Rules.**

> CR 701.23h: "An effect may instruct a player to search a library for one or more cards more than once before instructing a player to shuffle that library. This is the same as a single instruction for that player to search that library for all those cards. The player searches that library only once."
>
> CR 701.23i: "If multiple players search at once, each of those players looks at the appropriate cards at the same time, then those players decide in APNAP order (see rule 101.4) which card to find."
>
> CR 608.2f: "If the action can’t be processed simultaneously, it’s instead processed considering each affected player or object individually."

**Rulings.**

> Krenko's Buzzcrusher (2024-02-02): "None of the nonbasic lands are targets of Krenko's Buzzcrusher's triggered ability."

(Its only ruling.) Searches by several players, done together:

> Pir's Whim (2018-06-08): "When Pir’s Whim resolves and your friends perform their actions, first the next friend in turn order (or, if it’s a friend’s turn, that friend) searches their library for a land without revealing the card they choose, then each other friend in turn order does the same. Then all the lands are put onto the battlefield at the same time."

**Recommendation: keep the decided `choices-for-each-player-made-in-turn` (the players search at
once). Confidence: medium.** The CR has a rule for exactly this, several players searching at once
(701.23i), and searching with "put it onto the battlefield, then shuffle" is the usual search wording
that rule was written for; Pir's Whim's ruling has its friends' lands enter together. Each player
loses at most one land, so each searches once. Divergent Transformations' reveal-until process (row 11)
has no such rule and its own rulings. Source: this brief; the item files give none.

### 49. Thieves' Auction's two rulings on an Aura with nothing to enchant

**Question.** Thieves' Auction exiles all nontoken permanents; then each player in turn picks one and
puts it onto the battlefield. A 2004 ruling says a card that can't be put onto the battlefield can't
be picked; a 2005 ruling says that if you choose an Aura with nothing to enchant, "it remains exiled,
and it can still be chosen ... later". Do they disagree, and which does the engine follow?

> Oracle, Thieves' Auction: "Exile all nontoken permanents. Starting with you, each player chooses one of the exiled cards and puts it onto the battlefield tapped under their control. Repeat this process until all cards exiled this way have been chosen."

**The rulings.**

> Thieves' Auction (2004-10-04): "You can’t pick a card that can’t legally be returned to the battlefield. If there are no cards that can be legally returned, then you can’t pick one."
>
> Thieves' Auction (2005-08-01): "If you choose an Aura, you can put it on any permanent it can legally enchant. If there is nothing it can legally enchant, it remains exiled, and it can still be chosen by you or another player later in the auction. If there comes a point where only Auras and no legal permanents left, they stay exiled permanently."
>
> Thieves' Auction (2004-10-04): "An Aura put onto the battlefield this way does not target the permanent it is placed upon."
>
> CR 303.4g: "If an Aura is entering the battlefield and there is no legal object or player for it to enchant, the Aura remains in its current zone, unless that zone is the stack. In that case, the Aura is put into its owner’s graveyard instead of entering the battlefield. If the Aura is a token, it isn’t created."

**The engine now.** It reads the two together: such an Aura isn't offered while nothing could be
enchanted, and is offered again once something could (`unenterable-aura-not-chosen`, row 44):

> Register unenterable-aura-not-chosen, Decision: "Thieves' Auction's two rulings disagree: the 2004 one says such a card can't be picked, the 2005 one ("If you choose an Aura ... If there is nothing it can legally enchant, it remains exiled, and it can still be chosen by you or another player later in the auction") can be read as letting it be chosen and staying exiled; the engine reads the two together"

**The alternatives.** Follow the 2005 ruling literally: a player may choose such an Aura, which stays
exiled, and the pick is used up. Or log the pair in the ruling discrepancy log as inconsistent.

**Recommendation: keep the engine's combined reading. Confidence: medium.** Read together, the 2005
ruling says what happens to an Aura that can't yet enter (it stays in the pool for later), and the 2004
ruling says it can't be the pick meanwhile; nothing then contradicts. No log entry is needed under
that reading. Source: the register entry (gaps-fixes-2's review); held for you in gaps-fixes-3's brief:

> docs/agents/items/gaps-fixes-3.md: "Krenko's Buzzcrusher and Thieves' Auction (held for the user)"

### 50. The "each player" rulings that act one player at a time: open conflict case ruling-conflicts-15?

**Question.** The skeptic of ruling-conflicts-14 found that Wizards' rulings on "each player" (or
"each opponent") instructions disagree. Pir's Whim's and Collision of Realms' rulings, like CR 608.2e,
have each step done by everyone at once. Rootweaver Druid's and Círdan the Shipwright's have the
players act one at a time. The engine follows Rootweaver Druid's ruling but not Círdan's (its players
put their permanents onto the battlefield at once). Should this become a conflict case (an
investigation like ruling-conflicts-14, ending in a recommendation to you)?

> docs/agents/items/ruling-conflicts-14.md: "Should it become a conflict case? Rootweaver Druid's and Círdan the Shipwright's rulings act one player at a time, while Pir's Whim's, Collision of Realms' and 608.2e act at once. The engine follows Rootweaver Druid's ruling and doesn't follow Círdan the Shipwright's."

**Rules.**

> CR 608.2e: "Some spells and abilities have multiple steps or actions, denoted by separate sentences or clauses, that involve multiple players. In these cases, the choices for the first action are made in APNAP order, and then the first action is processed simultaneously. Then the choices for the second action are made in APNAP order, and then that action is processed simultaneously, and so on. See rule 101.4."
>
> CR 101.4: "Then the actions happen simultaneously."

**Rulings.** One player at a time:

> Rootweaver Druid (2020-11-10): "When the triggered ability resolves, first the next opponent in turn order (or, if it's an opponent's turn, the opponent whose turn it is) decides whether or not to search their library and puts the land cards onto the battlefield as instructed. Each opponent will know what players before them did when deciding what they are going to do. Then each player who searched their library shuffles it."
>
> Círdan the Shipwright (2023-06-16): "After the votes are revealed, first the player whose turn it is draws a card for each vote they received, then each other player in turn order does so. Then, if the first player received no votes, they may put a permanent card from their hand onto the battlefield. Then each other player in turn order does the same."

At once:

> Pir's Whim (2018-06-08): "When Pir’s Whim resolves and your friends perform their actions, first the next friend in turn order (or, if it’s a friend’s turn, that friend) searches their library for a land without revealing the card they choose, then each other friend in turn order does the same. Then all the lands are put onto the battlefield at the same time."
>
> Collision of Realms (2022-02-18): "All creatures are shuffled into their owners' libraries at the same time. Then all players who shuffled nontoken creatures into their library this way reveal cards. Then all creature cards revealed this way enter the battlefield at the same time. Then all other cards are put on the bottom of their owners' libraries. Any abilities that triggered during this process are then put on the stack, starting by those controlled by the active player in an order of that player's choice, then continuing with each other player's abilities in turn order. The last player to put their abilities on the stack will be the first player to have their abilities resolve. A player who controls no creatures or who controls only creature tokens will still shuffle their library."
>
> Oracle, Rootweaver Druid: "When this creature enters, each opponent may search their library for up to three basic land cards. They each put one of those cards onto the battlefield tapped under your control and the rest onto the battlefield tapped under their control."
>
> Oracle, Círdan the Shipwright: "Each player draws a card for each vote they received. Each player who received no votes may put a permanent card from their hand onto the battlefield."

**Recommendation: yes, open ruling-conflicts-15. Confidence: medium.** Your rule of Nov 4–5 is that the
CR and the rulings should not contradict and that contradictions are recorded; here two rulings
contradict 608.2e as most rulings read it, and the engine follows one of the two and not the other,
which a conflict case would make consistent. Both are noted, not investigated, in
`docs/RULING_DISCREPANCIES.md` ("Not yet investigated"). Cost: one investigation session. Source: the
skeptic's question; the yes is this brief's.

### 51. Judge audit 3 over the hand-written cards' unaudited tests?

**Question.** Judge audit 2 audited one test per hand-written card (153 tests). A test it didn't pick
(Magnetic Web's) turned out wrong when a describer flagged it. Should a third audit check the rest?

> docs/agents/reports/judge-audit-2.md: "The other tests of those files, 231 tests in 117 files, were not audited."
>
> docs/agents/reports/judge-audit-2.md: "a third pass over them, since this one found an error in the only one it looked at."

**Recommendation: yes. Confidence: medium.** The one extra test looked at had an error, so the
unaudited 231 are likely to hold a few more; judge audits are also the cheapest independent check left
(row 53). Many of those cards have since been compiled (`compile-manual-*`), which makes their tests the
main guard on the compiled behavior. Source: judge audit 2's recommendation.

### 52. The five decided entries that name no decider

**Question.** Five entries were decided when written but don't say by whom, so docs/DECISIONS.md lists
them apart. Register-sweep-3 left them for a later sweep:

> docs/agents/reports/register-sweep-3.md: "Five entries added since register-sweep-2's Part 2 name no decider"

Git history shows who wrote them:
- `power-value-capped` (a deviation: Mathemagics' 2^X capped at 65,536 cards): compile-manual-grammar (Dec 2).
- `ability-damage-cant-be-prevented-while-it-resolves` (Volcano Hellion's "The damage can't be
  prevented" is about that damage only): compile-manual-grammar (Dec 2).
- `state-trigger-for-each-object` (Bomb Squad's state trigger, once per creature):
  compile-manual-triggers-memory (Dec 3).
- `with-this-ability-is-this-objects-ability` (Kodama of the East Tree's "with this ability" is this
  object's ability): compile-manual-triggers-memory (Dec 3).
- `shuffle-into-owners-library-by-the-instructions-player` (the player following "shuffle it into its
  owner's library" shuffles that library): gaps-inventory (Dec 2); it rests on rulings (Green Sun's
  Zenith's, Elixir of Immortality's).

> Register power-value-capped, Why: "No library has anywhere near 65,536 cards"
>
> Register ability-damage-cant-be-prevented-while-it-resolves, Why: ""The damage" refers back to the damage the sentence before it deals; nothing in the text extends it to the source's other damage."
>
> Register state-trigger-for-each-object, Why: "The effect refers to "that creature" and "its controller""
>
> Register with-this-ability-is-this-objects-ability, Why: "607.2c's model of an object remembering what its ability did, applied to an ability linked to itself."
>
> Register shuffle-into-owners-library-by-the-instructions-player, Why: "720.3d, Green Sun's Zenith's and Elixir of Immortality's rulings settle it for their wordings"

**Recommendation: yes, confirm all five; a worker then adds a "Decided by the worker of item ... ,
accepted by its review" line to each (no behavior changes). Confidence: high.** Each follows its card's
text (or, for the last, its rulings), and none was disputed by its review. Source: this brief
(register-sweep-3 left them for the next sweep and gives no leaning).

### 53. The rulings stopping signal (criterion C1)

**Question.** The plan's "done" signal for rulings was: no rulings left and five comparable rulings
items in a row with no engine fix. The rulings are exhausted, but the last items still found bugs, and
there are no rulings left to run, so the signal can't fall any more. Accept "exhausted" as done for
C1, or add a new oracle (a comparison with Forge or XMage)?

> docs/agents/reports/finish-line-review-1.md: "The rulings pool is exhausted (11 open texts, all with a reason) while the yield is higher than on Nov 9. Accept "exhausted" as done for C1, or add an oracle: the plan names a Forge/XMage comparison, not chosen on Oct 14. (A second independent audit pass, such as judge-audit-2 over a larger sample, is the cheaper option within the current methods.)"
>
> docs/agents/finish-line-plan.md: "If the oracles are exhausted and the yield has not fallen, the next oracle to consider is the one method not chosen on Oct 14, a comparison with Forge or XMage"

**Recommendation: yes, accept "exhausted" for C1, and use judge audits (judge-audit-3, row 51) as the
independent check instead of Forge/XMage. Confidence: medium.** The rulings' yield can't be measured
any more, and a Forge/XMage comparison would be a new, large project. Source: finish-line-review-1's
cheaper option.

### 54. D3: the verified-card count

**Question.** "Verified" cards (every check passed, every ability structure exercised by a test) are a
headline number. Should raising it be a done criterion, and by which approach? You asked what
"verified" means (Nov 10) and left it undecided.

> docs/agents/finish-line-plan.md: "**D3:** the user asked what "verified" means here (answered in chat on Nov 10); undecided, report the count meanwhile."
>
> docs/agents/finish-line-plan.md: "(3) for the finish line, and (2) afterwards if the user wants the headline raised"

**Recommendation: report it only (option 3); not a done criterion. Confidence: medium.** "Exercised" is
not "asserted", and raising the count buys bookkeeping, not correctness. Source: the finish-line plan's
recommendation.

### 55. D6: when to refresh the data (now including a newer CR)

**Question.** You decided (Nov 10): no data refresh until the project is in a settled state. Since then
Wizards published a CR effective 2026-11-06 (a new rule 713, Meld Cards, so 713–733 become 714–734).
When should the data and the CR be refreshed?

> docs/agents/finish-line-plan.md: "**D6:** no data refresh until the project is in a settled state."
>
> docs/agents/research/web-answers-nov20.md: "The repository's CR is effective 2026-09-25; Wizards now publishes one effective 2026-11-06"
>
> docs/agents/research/web-answers-nov20.md: "The rules these questions use are unchanged in wording. **Recommendation:** a data-update item, outside this one (the register's and the tests' citations of 713–733 would move with it)."

**Recommendation: as decided, after the engine is settled (once `compile-manual-*` and the mutation
runs have landed), the Scryfall data and the new CR together, in one data-update item. Confidence:
high.** The renumbering touches many `cr!` citations, best done once. Source: your D6 and
web-research-1.

### 56. The four deviations with no recorded review by you

**Question.** Of the register's deviations (knowing differences from the CR), four have no record of
your review:

> docs/agents/reports/finish-line-review-1.md: "4 have no record of the user's review (`default-card-name`, `unbounded-number-ceiling`, `concede-with-priority`, `division-after-cost-amount`): D5's "read the deviations" isn't recorded as done."

- `default-card-name`: an agent that names no valid card names nothing.
- `unbounded-number-ceiling`: "choose a number" goes up to 1,000,000.
- `concede-with-priority`: a player concedes only when they have priority.
- `division-after-cost-amount`: Captain America's divided damage, set by the Equipment unattached as
  its cost, is divided right after the cost is paid.

> Register default-card-name, Why: "Accepted: naming nothing never helps the player who failed to name a card, and the engine makes no strategic choices."
>
> Register unbounded-number-ceiling, Why: "A million is beyond every life total, library, card count or mana value of a real game"
>
> Register concede-with-priority, Why: "Accepted: conceding a moment later, at the next priority, never changes the outcome for the conceding player"
>
> Register division-after-cost-amount, Why: "A player announcing the division already knows which Equipment they'll unattach; dividing right after paying gives the same outcomes without reordering the payment"

**Recommendation: accept all four as documented deviations. Confidence: high.** None changes an
outcome a player could want. Source: each entry's Why (above); finish-line-review-1 only notes that
your review isn't recorded. (Two other deviations are also yours to read, both covered elsewhere:
`replacement-chain-step-bound`, row 17, and `power-value-capped`, row 52.)

### 57. Charismatic Conqueror's loop against "0 failures" in the final sweep (C6)

**Question.** Two Charismatic Conquerors a side make a loop that grows forever; the engine plays it to
the action limit (a draw), so those games run slow and fail the final sweep's "0 failures". Loops are
post-finish work (your D4). Excuse that card's games, or do the loops work first?

> docs/agents/reports/finish-line-review-1.md: "with loops left to post-finish work (D4), Charismatic Conqueror's growing loop will make the final sweep's games fail as slow again, so C6's "0 failures" needs either that card's games excused as a registered known loop or the loops work done first."

**Recommendation: excuse its games as a registered known loop (`growing-loops-run-to-the-limit`).
Confidence: high.** It keeps D4's order (loops after "done") and the reason is on record. Source:
this brief (finish-line-review-1 names both options without a leaning).

### 58. Unpark roundtrip-probe-1 and property-tests-3?

**Question.** You parked both on Nov 10 ("round trip and verification can wait"). The done criteria you
accepted the same day include the round trip (C2) and the properties (C4), which these items serve.

> docs/agents/verification-plan.md: "roundtrip-probe-1 (A5) and property-tests-3 (B2): "round trip and verification can wait"; the user thinks verification isn't strictly necessary. C4 still needs the existing 8 properties re-run on the final code."
>
> docs/agents/reports/finish-line-review-1.md: "**roundtrip-probe-1** (2 sessions), then **roundtrip-pairs-7 …** (about 19 sessions at 150 cards"
>
> docs/agents/reports/finish-line-review-1.md: "**property-tests-3** (4–5 sessions)."

**Recommendation: yes, unpark both once `compile-manual-*` has landed (the probe first). Confidence:
medium.** Without them C2 and C4 can't be met as worded; once the hand-written cards are compiled, the
round trip covers them too, so the probe is worth more then. If you would rather not spend the
sessions, say so, and C2 and C4 should be reworded instead. Source: finish-line-review-1's plan (items
6 and 8); the timing is this brief's.

### 59. Reword the mutation criterion (C5)

**Question.** C5 asks every core file to kill 90% of its sampled mutants. A file whose surviving
mutants are all "equivalent" (they change nothing a game can see) can't reach it.

> docs/agents/reports/finish-line-review-1.md: "As worded, the target can't be met by permissions.rs: its 41 equivalent survivors count as missed, which caps it at 81.9% (186 of 227), though every non-equivalent mutant is killed. Counting the kill rate over non-equivalent mutants would make the target reachable"

**Recommendation: yes, count the kill rate over mutants that aren't equivalent. Confidence: high.**
Every survivor is still classified, so nothing is hidden. Source: finish-line-review-1.

### 60. D2: the ruling discrepancy log and the report to Wizards

**Question.** The log (`docs/RULING_DISCREPANCIES.md`, 81 entries, nearly all "open for review") lists
rulings the engine doesn't follow in full, for a human to check and report to Wizards. You postponed it
to the end on Nov 10.

> docs/agents/finish-line-plan.md: "**D2:** postponed until the project is done. Review the log and report to Wizards then."

**Recommendation: keep it for the end, as decided. Confidence: high.** Entries are still being added;
reviewing once, at the end, is cheaper. (Row 50 would add to it.)

### 61. The "Revisit later" list

**Question.** Eleven readings you accepted for now but want to look at again before calling the
project done (buyback reductions, returned-card values, a phased-out source, loops, counter modifiers
on an entering permanent, the combat requirement search, "N or more" block triggers, Shadow
Puppeteers' subtype, Ixidron's entering effects, the "for as long as" cases, a modal spell's X). They
are in `docs/agents/finish-line-plan.md` §5 and `docs/DECISIONS.md` ("Revisit later").

> docs/agents/finish-line-plan.md: "Readings the user accepted for now, but wants to look at again before calling the project done:"

**Recommendation: no action now; revisit them together just before "done" (after the data refresh,
row 55). Confidence: high.** Rows 14 and 22 of this brief touch two of them (Ixidron's entering
effects; counter modifiers on an entering permanent).

## Part 3: the entry that landed during the review (row 62)

#### 62. `grand-melee-departed-turn-as-the-marker-passes`

**Question.** Grand Melee is the variant for ten or more players in which several players take their
turns at the same time; a turn marker marks each turn being taken (CR 807.4). When a turn ends, its
marker passes to the next player on the left who is still in the game, over the seats of players who
have left. A player who has left still has effects lasting "until your next turn" (Mass Diminish,
Teferi's Protection): they last until that turn "would have begun" (800.4m). In Grand Melee, when is
that: as the marker passes over the departed player's seat, or only when the player who takes the
marker begins their turn, which may have to wait for another marker (807.4d)?

**The engine now.** As the marker passes over their seat, if they could have begun their turn then (no
other turn marker held within the three seats to their left). Otherwise as soon as none is: when the
player four seats to their left takes the other marker (807.4d), which is no later than the new holder
of the marker begins their turn. Their phased-out permanents phase in during the untap step of that
marker's next turn, close to but not exactly 702.26n's "next untap step" (a known approximation, listed
for gaps-fixes-4).

**The alternatives.** (1) Only as the marker's new holder begins their turn (the engine before
gaps-fixes-3): the effects can outlast the moment the turn would have begun by that player's whole
wait. (2) No further turns at all for a departed player, since the marker never comes to them: their
effects would last forever, which 800.4m rules out.

**Rules.**

> CR 807.4c: "After a player ends their turn, that player passes the turn marker to the player on their left. If a player with a turn marker leaves the game during their turn, the player to their left takes the turn marker after that turn ends. If a player with a turn marker leaves the game before their turn begins, the player to their left takes the turn marker immediately."
>
> CR 807.4d: "A player who receives a turn marker can’t begin their turn if any player in the three seats to their left has a turn marker. If this is the case, that player waits until the player four seats to their left takes the other turn marker."
>
> CR 800.4m: "When a player leaves the game, any continuous effects with durations that last until that player’s next turn or until a specific point in that turn will last until that turn would have begun. They neither expire immediately nor last indefinitely."
>
> CR 800.4k: "If a player who has left the game would begin a turn, that turn doesn’t begin."
>
> CR 800.4i: "If an effect requires information from the game about actions players have taken during their “last turn,” it can find the actions that were taken by a player who has left the game only until that player’s next turn after leaving the game would have begun."
>
> CR 702.26n: "If a phased-out permanent phased out under the control of a player who has left the game, that permanent phases in during the next untap step after that player’s next turn would have begun."

**Rulings.** None speaks of Grand Melee's turn markers: the only rulings that name Grand Melee (Blood
Tyrant's and Elbrus, the Binding Blade's) are about winning the game under the limited range of
influence option, and the card named Grand Melee has none. On a departed player's next turn (about
twenty other cards have rulings in nearly the same words; none of them speaks of Grand Melee):

> Mass Diminish (2019-08-23): "In a multiplayer game, if you leave the game after Mass Diminish resolves but before your next turn begins, its effect lasts until your next turn would have begun. It neither expires immediately nor lasts indefinitely."
>
> Blink Dog (2021-07-23): "If an opponent gains control of your Blink Dog, activates its Teleport ability, and the duration of the control-change effect expires before it phases in, Blink Dog phases in under your control as that opponent's next untap step begins. If they leave the game before their next untap step, Blink Dog phases in as the next untap step begins after their turn would have begun."
>
> Teferi's Protection (2017-08-25): "If you gain control of another player's permanent and it phases out, if the duration of the control-change effect expires before it phases in, that permanent phases in under that other player's control as your next untap step begins. If you leave the game before your next untap step, it phases in as the next untap step begins after your turn would have begun."

(Teferi's Protection's was missing from the entry, which names the card in its Affects; added by this
brief's review. Its other rulings are about phasing, protection from everything and a life total that
can't change; one of them ("If your untap step is somehow skipped as your next turn begins, ...") has
its "until your next turn" end as that turn begins while its permanents phase in at the next untap step
the player actually has, as 702.26n separates the two for a departed player. Blink Dog's seven others
are about phasing; Mass Diminish's eleven others are about its power and toughness and flashback.)

**Recommendation: keep. Confidence: medium.** 800.4m asks when the turn "would have begun" had the
player stayed in their seat; the marker would then have come to them, and 807.4d alone says whether
they begin at once or wait. It is row 13's reading (the turn that would have begun had they stayed)
applied to Grand Melee's markers. Source: the entry's Why; registered by gaps-fixes-3, whose review
added the waiting case and gave no other leaning.

**Cards affected.** Grand Melee games in which a player leaves with an effect lasting until their next
turn or a point in it (Mass Diminish, Teferi's Protection), with permanents phased out under them, or
with "last turn" information about them.

## The Rules fields corrected (25 of the 46 entries)

**How they were found.** `python3 scripts/check_brief_quotes.py rules-fields` lists, for every
provisional entry, the cards it names anywhere in its text and every ruling of those cards (all
dates), marking each as quoted in the entry's Rules field or not. Of the rulings not quoted, each was
read against the entry's question. Those that bear on it were added to the Rules field, word for word
with their dates, after the marker "(Added by work item decisions-brief-1, Dec 3, which found them
missing here:)". No Decision, Status or other field was changed, except that one sentence of row 5's
Rules field said the cards' rulings "say nothing more about it", which was no longer true; it now names
the six rulings that were missing. Rulings about other parts of a card (its other abilities, Two-Headed Giant,
foretell, kicker and the like) were not added; the sections above say what they are about. The review
of this item added three more, each after a marker beginning "(Added by the review of work item
decisions-brief-1, Dec 3, which found it missing here:": Solemnity's ruling on cumulative upkeep (row
9), Chatterfang's (row 21), a card the entry names only as "Chatterfang", which the script's name
search doesn't find, and Teferi's Protection's (row 62, the entry that landed during the review).

| Row | Entry | Rulings added | Cards (dates) |
|---:|---|---:|---|
| 1 | `entry-types-added-after-what-the-effect-says-it-is` | 3 | Grumgully, the Generous (2019-10-04); Metallic Mimic (2017-02-09); The Master, Transcendent (2024-03-08) |
| 3 | `keyword-counter-of-each-variant` | 1 | Kathril, Aspect Warper (2020-04-17) |
| 4 | `deathtouch-lethal-for-excess-by-damage-dealt` | 2 | Aegar, the Freezing Flame (2021-02-05); Lancers en-Kor (2013-07-01) |
| 5 | `could-attack-if-its-cost-to-attack-could-be-paid` | 6 | Season of the Witch (2013-09-20); Norn's Annex (2011-06-01) ×3; Ghostly Prison (2014-02-01); Windborn Muse (2022-12-08) |
| 6 | `could-block-judged-as-the-exchange-happens` | 1 | Sorrow's Path (2009-10-01) |
| 9 | `kept-for-counters-none-able-all-sacrificed` | 3 | Agitator Ant (2020-04-17); Solemnity (2017-07-14) ×2 (one by the review) |
| 11 | `processes-of-several-players-one-after-another` | 5 | Soulfire Eruption (2020-11-10); Soul Warden (2025-01-24); Hakbal of the Surging Soul (2023-11-10) ×2; Pir's Whim (2018-06-08) |
| 13 | `departed-players-next-turn` | 4 | Ugin's Nexus (2014-09-20); Stranglehold (2011-09-22); Magosi, the Waterveil (2009-10-01); Chronosavant (2006-09-25) |
| 15 | `face-down-entry-checked-as-the-face-down-card` | 1 | Weathered Runestone (2021-02-05) |
| 16 | `entry-order-chosen-before-control-changes` | 2 | Crafty Cutpurse (2018-01-19) ×2 |
| 21 | `create-verbs-of-one-sentence-separate-instructions` | 1 | Chatterfang, Squirrel General (2021-06-18) (by the review) |
| 25 | `changed-x-on-the-stack-counts-in-mana-value` | 4 | Geometer's Arthropod (2026-03-20); Void Winnower (2015-08-25); Spell Blast (2013-07-01); Hangarback Walker (2015-06-22) |
| 26 | `word-of-command-lands-chosen-before-the-card-is-played` | 3 | Word of Command (2011-01-01) ×3 |
| 29 | `minimum-total-cost-counts-symbols-before-the-ways-are-applied` | 4 | Dismember (2024-06-07); Mental Misstep (2011-06-01); Gitaxian Probe (2011-06-01); Wildgrowth Archaic (2026-03-20) |
| 32 | `that-opponent-fixed-as-it-triggers` | 8 | Dwarven Sea Clan (2008-08-01); Simic Guildmage (2006-05-01); Bioshift (2013-01-24); Skulking Killer (2021-11-19); Mutiny (2018-01-19); Plague Fiend (2004-10-04); Prince of Thralls (2008-10-01); Charismatic Conqueror (2023-11-10) |
| 33 | `delayed-abilities-arent-abilities-of-permanents` | 3 | Elesh Norn, Mother of Machines (2023-02-04); Torpor Orb (2024-04-12); Hushbringer (2019-10-04) |
| 34 | `next-turns-upkeep-is-the-next-turns-first` | 2 | Eon Hub (2004-12-01) ×2 |
| 37 | `delayed-this-way-triggers-once` | 1 | Oblivion Sower (2015-08-25) |
| 38 | `choosing-targets-includes-changing-them` | 5 | Deflection (2004-10-04) ×2; Grip of Chaos (2004-10-04); Redirect (2010-08-15); Spellskite (2020-08-07) |
| 39 | `this-turn-delayed-triggers-end-with-until-end-of-turn-effects` | 1 | Golden Guardian (2018-01-19) |
| 41 | `top-card-conditions-read-an-unrevealed-card` | 1 | Skill Borrower (2008-10-01) |
| 42 | `legend-rule-groups-shared-names-transitively` | 3 | Kamahl, Pit Fighter (2004-10-04); Pia Nalaar (2016-09-20); Oath of Nissa (2016-01-22) |
| 43 | `aura-equipment-legal-as-each-subtype` | 3 | March of the Machines (2004-12-01); Dance of the Dead (2008-04-01); Spellweaver Volute (2007-05-01) |
| 45 | `shuffle-instead-shuffled-by-the-owner` | 2 | Green Sun's Zenith (2016-06-08) ×2 |
| 62 | `grand-melee-departed-turn-as-the-marker-passes` | 1 | Teferi's Protection (2017-08-25) (by the review) |

70 rulings in all (67 by the item, 3 by its review). Also corrected, in the same entries: two quotations that weren't word for word
(row 34's Paradox Haze ruling and row 37's Lagrella ruling had their inner quote marks written with
backslashes), and two quoted rulings that had no date (row 33's Elesh Norn ruling, 2023-02-04; row
32's Norn's Decree ruling, 2023-02-04, quoted there from the release notes).

**The ones that change the picture**, rather than adding support: row 5 (Season of the Witch's "even
if you had a way to enable it to attack", which the entry said didn't exist and which can be read for
alternative A), row 39 (Golden Guardian's "if it dies for any reason in that turn", which leans to the
alternative), row 29 (Gitaxian Probe's ruling that the way of paying a Phyrexian symbol is chosen with
the modes, before the total cost), row 13 (Magosi's "The turn you skip is the next one you would
take") and row 11 (Soulfire Eruption's ruling, the source of 608.2f's own example, ordering a
per-object process by APNAP). The review adds row 9 (Solemnity's ruling that a counter that can't be
put is skipped and the rest of the instruction goes on, the alternative's mechanism, though with no
creature to choose). Several others were already cited in the entries' Why lines but not quoted
(rows 9, 32, 42, 45).

**The 21 entries left unchanged**, where every unquoted ruling of the named cards is about something
else: rows 2, 7, 8, 10, 12, 14, 17, 18, 19, 20, 22, 23, 24, 27, 28, 30, 31, 35, 36, 40 and 44 (rows
7, 12, 18, 36: the cards have no rulings at all).

## How the quotations were checked

Every quotation line of this brief (a line starting with ">") was checked by
`python3 scripts/check_brief_quotes.py quotes docs/agents/reports/decisions-brief-1.md`:
CR quotes against `data/comprehensive-rules.txt` (the rule's own text and its examples), rulings
against `data/rulings.jsonl.gz` (the card found by name, the ruling by text and date), Oracle text
against `data/oracle_cards.jsonl.gz`, register quotes against the named entry's field, and other
quotes against the named file. A quote may leave text out with "..."; each piece must then be found,
in order, and be at least 15 characters long. A quote may not name this brief as its source.
Whitespace runs (including markdown line wraps) count as one space; nothing else is normalized. The
result on the final text of this brief:

```
523 quotations checked (cr 159, file 43, oracle 60, register 20, ruling 241); 0 problems
```

(No quotation of this brief leaves text out: each is a whole rule, ruling, Oracle text or passage, or
a run of words found whole in it; every ruling is quoted whole.) The 25 corrected Rules fields were
checked the same way after the edit: each of the 70 added rulings is found word for word, with its
date, in `data/rulings.jsonl.gz`, and `rules-fields` marks each one as quoted (all but Chatterfang's,
whose card it doesn't find). `cargo test -p mtg-data` and `mtg-tools interpretations --check` pass.

## Entries that landed while this brief was written

One. When the item was written, the main branch had not moved since the item was filed (it was still
at ef9e682c, "items: decisions-brief-1"), and the register had 263 entries, 45 of them provisional.
When its review merged the main branch again (Dec 3), work item gaps-fixes-3 had landed with two
entries: `keyword-cost-instruction-casts-that-way` (decided) and
`grand-melee-departed-turn-as-the-marker-passes` (provisional), which is row 62. The register now has
265 entries, 46 of them provisional, and all 46 are above. None of the 45 entries in rows 1–45
changed in that merge.

Sessions still running as this brief was written (compile-manual-procedures,
compile-manual-triggers-memory-2, gaps-fixes-3 and the mutation runs) may add provisional entries
after it. `cargo run --release -q -p mtg-tools -- interpretations --check` lists the provisional
entries at any time, and `docs/INTERPRETATIONS.md` has them under "Provisional entries".


## Review (Dec 3)

**What the review checked.**
- Completeness: `mtg-tools interpretations --check` (263 entries, 45 provisional, 0 problems)
  against the table: the 45 provisional entries are rows 1–45, and every other question the item
  lists is one of rows 46–61. After merging the main branch (265 entries, 46 provisional, 0
  problems), the one new provisional entry is row 62, written and checked the same way.
- Each section's "the engine now", alternatives, source and registrant against the entry's
  Decision, Alternatives and Why, the item reports and the commit that added the entry.
- The quotations: the script read, run again, and tried on a corrupted copy of the brief (a changed
  word, date, rule number, quote mark, Oracle word, register field and report passage: each caught).
  Two ways it could pass a quote it shouldn't were closed: a quote naming the checked file itself as
  its source, and a quote cut with "..." into a few short words. A second checker, written apart
  from the script and allowing no "...", agrees: 523 quotations, every ruling quoted whole. The 70
  rulings added to the register were checked by text and date the same way.
- Missing rulings: every ruling of every card each section names, read against its question, and
  every "has none" or "no ruling" claim checked against the data (no ruling for Otherworldly Escort,
  Mind Stone, Gladecover Scout, Lashknife Barrier, Benevolent Unicorn, Camouflage, Baron Helmut Zemo,
  Zethi, Invasion of Belenon, Sacred Boon, Scars of the Veteran, Johan, Bestial Menace, Make Your
  Mark, Hunted Wumpus or Tempting Wurm; no other card has Titania's Song's wording; no ruling names a
  range of influence together with a battle or a protector).
- The register: only "- Rules:" lines changed (25), by additions, but for row 5's one sentence and
  the four quotes made word for word.
- Your standing policies: no row turns on "an opponent chooses", on a ruling older than battles or
  than the Dominaria Oracle changes, or on a ruling contradicting its card's Oracle text.

**Found and changed.**
1. Row 31: the lean toward (B) was given as the entry's, but the entry registers the engine's
   reading; the section now says the lean is this brief's and quotes the engine's argument and the
   review's.
2. Rows 6 (menace), 52, 56 and 57 gave no source; they now say whose recommendation it is.
3. Rulings: Solemnity's cumulative upkeep ruling (row 9, the nearest one for the alternative),
   Chatterfang's (row 21) and Teferi's Protection's (row 62) were missing from both the brief and the
   entries, and are added to both;
   Divergent Transformations' ruling on triggers (row 11) and Danitha's second ruling (row 43), in the
   entries already, are now quoted here too.
4. Notes on the "other rulings" that said the wrong thing: row 1 (one of The Master's is about power
   and toughness), row 11 (Warp World's other steps were called "costs, targets and tokens") and row
   39 (Golden Guardian's); rows 9 and 21 now summarize every card's other rulings.
5. The script: the two loopholes above closed; its help says that a card named only in part is not
   found by `rules-fields`.
6. Row 62 (`grand-melee-departed-turn-as-the-marker-passes`, from gaps-fixes-3) added to the table and
   as Part 3; every ruling that names Grand Melee or a departed player's next turn was searched for.
